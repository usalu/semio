//! ⏱️ Measures matching and rewriting on seeded graphs and the longest turn of a frame budget.
use std::time::{Duration, Instant};

use semio_s_trinity_port_graph_rewriting::*;

const FRAME_BUDGET: u32 = 2_000;

struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % bound
    }
}

/// 🎲️ Every node gets three outgoing edges to near nodes; every tenth node closes a directed triangle.
fn graph(count: usize) -> PortGraph {
    let mut random = Random(7);
    let id = |index: usize| format!("n{index:06}");
    let ports = || vec![Port { id: "in".into(), direction: PortDirection::In, ..Port::default() }, Port { id: "out".into(), direction: PortDirection::Out, ..Port::default() }];
    let nodes = (0..count).map(|index| Node { id: id(index), kind: ["A", "B", "C"][index % 3].into(), x: index as f64, ports: ports(), ..Node::default() }).collect();
    let mut edges = Vec::new();
    let mut join = |from: usize, to: usize, kind: &str| {
        let end = |node: usize, port: &str| Endpoint { node: id(node), port: Some(port.into()) };
        edges.push(Edge { id: format!("e{:07}", edges.len()), kind: kind.into(), source: end(from, "out"), target: end(to, "in"), ..Edge::default() });
    };
    for index in 0..count {
        for _ in 0..3 {
            join(index, (index + 1 + random.below(50)) % count, "k");
        }
        if index % 10 == 0 {
            let (second, third) = ((index + 1) % count, (index + 2) % count);
            join(index, second, "t");
            join(second, third, "t");
            join(third, index, "t");
        }
    }
    PortGraph::from_parts(nodes, edges).unwrap()
}

/// 🏛️ A domain that links the unnamed port kinds, so every match is examined.
fn domain(rewrite: Rewrite, any: bool) -> Rewrite {
    if any { rewrite.with_domain(Domain { links: Some(vec![PortLink::default()]), exclusive_ports: false, ..Domain::default() }) } else { rewrite }
}

/// 📐️ The benchmark rules relabel every matched edge, so exhaustive runs make progress.
fn rule(variables: &[&str], links: &[(&str, &str, &str)], kind: &str, mode: Mode, any: bool) -> Rule {
    let port = |id: &str| PatternPort { id: id.into(), direction: any.then_some(if id == "in" { PortDirection::In } else { PortDirection::Out }), any, ..PatternPort::default() };
    let side = |label: &str| PatternGraph {
        nodes: variables.iter().map(|var| PatternNode { var: (*var).into(), ports: ["in", "out"].map(port).into(), ..PatternNode::default() }).collect(),
        edges: links
            .iter()
            .map(|(var, source, target)| PatternEdge {
                var: (*var).into(),
                kind: Some(label.into()),
                source: Endpoint { node: (*source).into(), port: Some("out".into()) },
                target: Endpoint { node: (*target).into(), port: Some("in".into()) },
                directed: true,
                ensure: false,
            })
            .collect(),
    };
    let strategy = Strategy { mode, limits: Limits { steps: 200, elements: 1_000_000, matches: 1_000_000 }, ..Strategy::default() };
    Rule { left: side(kind), right: side("done"), strategy, ..Rule::default() }
}

#[derive(Default)]
struct Turns {
    total: Duration,
    longest: Duration,
}

impl Turns {
    fn time<T>(&mut self, turn: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let result = turn();
        let spent = start.elapsed();
        self.total += spent;
        self.longest = self.longest.max(spent);
        result
    }
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.0
}

fn main() {
    let patterns: [(&str, &[&str], &[(&str, &str, &str)], &str, bool); 4] = [
        ("edge", &["a", "b"], &[("e", "a", "b")], "k", false),
        ("triangle", &["a", "b", "c"], &[("e", "a", "b"), ("f", "b", "c"), ("g", "c", "a")], "t", false),
        ("star", &["a", "b", "c", "d"], &[("e", "a", "b"), ("f", "a", "c"), ("g", "a", "d")], "k", false),
        ("any-port edge with domain", &["a", "b"], &[("e", "a", "b")], "k", true),
    ];
    println!("frame budget: {FRAME_BUDGET} units");
    println!("| nodes | edges | pattern | first match ms | all matches ms | matches | longest search turn ms | exhaustive steps | ms per step | first step ms | all-mode matches | all-mode step ms | longest rewrite turn ms |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for count in [1_000, 10_000] {
        let host = graph(count);
        for (name, variables, links, kind, any) in patterns {
            let mut search = MatchSearch::new(&rule(variables, links, kind, Mode::Once, any), &Properties::new()).unwrap();
            if any {
                search = search.with_domain(Domain { links: Some(vec![PortLink::default()]), ..Domain::default() });
            }
            let mut searching = Turns::default();
            let mut first = None;
            loop {
                let done = searching.time(|| search.advance(&host, FRAME_BUDGET)).is_ready();
                if first.is_none() && !search.matches().is_empty() {
                    first = Some(searching.total);
                }
                if done {
                    break;
                }
            }
            let mut rewriting = Turns::default();
            let mut run = |mode: Mode| {
                let mut rewrite = domain(Rewrite::new(host.clone(), rule(variables, links, kind, mode, any), Properties::new(), None).unwrap(), any);
                let mut turns = Turns::default();
                let mut first_step = None;
                loop {
                    let progress = turns.time(|| rewrite.advance(FRAME_BUDGET));
                    if first_step.is_none() && !rewrite.steps().is_empty() {
                        first_step = Some(turns.total);
                    }
                    if matches!(progress, Progress::Done(_)) {
                        break;
                    }
                }
                rewriting.longest = rewriting.longest.max(turns.longest);
                let applied = rewrite.steps().first().map_or(0, |step| step.matches.len());
                (turns.total, rewrite.steps().len(), first_step.unwrap_or_default(), applied)
            };
            let (total, steps, first_step, _) = run(Mode::Exhaustive);
            let (all_total, _, _, applied) = run(Mode::All);
            println!(
                "| {count} | {} | {name} | {:.3} | {:.1} | {} | {:.2} | {steps} | {:.3} | {:.2} | {applied} | {:.1} | {:.2} |",
                host.edge_count(),
                milliseconds(first.unwrap_or_default()),
                milliseconds(searching.total),
                search.matches().len(),
                milliseconds(searching.longest),
                milliseconds(total.saturating_sub(first_step)) / steps.saturating_sub(1).max(1) as f64,
                milliseconds(first_step),
                milliseconds(all_total),
                milliseconds(rewriting.longest),
            );
        }
    }
}
