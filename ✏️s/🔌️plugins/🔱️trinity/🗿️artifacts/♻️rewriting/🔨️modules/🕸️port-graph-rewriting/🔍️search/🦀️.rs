//! 🔍️ Budgeted backtracking subgraph matching with a selectivity-ordered plan and canonical result order.
use std::collections::BTreeMap;
use std::sync::Arc;
use std::task::Poll;

use crate::diagnose::{diagnose, Diagnostic, DiagnosticCode, Severity};
use crate::expression::{finite, Expression};
use crate::graph::PortGraph;
use crate::model::{Dangling, Match, Node, PatternGraph, PatternNode, Properties, Rule, Value};

pub(crate) struct Link {
    pub var: String,
    pub kind: Option<String>,
    pub ends: [usize; 2],
    pub ports: [Option<String>; 2],
    pub directed: bool,
    pub ensure: bool,
}

#[derive(Default)]
pub(crate) struct Pattern {
    pub nodes: Vec<PatternNode>,
    pub edges: Vec<Link>,
}

impl Pattern {
    fn new(side: &PatternGraph, inherited: &[PatternNode]) -> Self {
        let mut nodes = side.nodes.clone();
        for end in side.edges.iter().flat_map(|edge| [&edge.source.node, &edge.target.node]) {
            if !nodes.iter().any(|node| &node.var == end) && inherited.iter().any(|node| &node.var == end) {
                nodes.push(PatternNode { var: end.clone(), ..PatternNode::default() });
            }
        }
        let position = |var: &str| nodes.iter().position(|node| node.var == var).unwrap_or_default();
        let edges = side
            .edges
            .iter()
            .map(|edge| Link {
                var: edge.var.clone(),
                kind: edge.kind.clone(),
                ends: [position(&edge.source.node), position(&edge.target.node)],
                ports: [edge.source.port.clone(), edge.target.port.clone()],
                directed: edge.directed,
                ensure: edge.ensure,
            })
            .collect();
        Self { nodes, edges }
    }

    pub(crate) fn node(&self, var: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.var == var)
    }

    pub(crate) fn edge(&self, var: &str) -> Option<usize> {
        self.edges.iter().position(|edge| edge.var == var)
    }
}

struct Forbidden {
    pattern: Pattern,
    nodes: Vec<(usize, usize)>,
    edges: Vec<(usize, usize)>,
}

/// 🗜️ A validated rule with variables resolved to indices.
pub(crate) struct Program {
    pub rule: Rule,
    pub bindings: Properties,
    pub left: Pattern,
    pub right: Pattern,
    forbidden: Vec<Forbidden>,
    pub deleted_nodes: Vec<usize>,
    pub deleted_edges: Vec<usize>,
    pub removed_ports: Vec<(usize, Vec<String>)>,
}

impl Program {
    pub(crate) fn new(rule: Rule, bindings: Properties) -> Result<Arc<Self>, Vec<Diagnostic>> {
        let mut problems: Vec<_> = diagnose(&rule).into_iter().filter(|problem| problem.severity == Severity::Error).collect();
        let parameters = rule.condition.iter().chain(rule.assignments.iter().map(|assignment| &assignment.value));
        for expression in parameters {
            expression.walk(&mut |part| {
                if let Expression::Parameter(name) = part {
                    let code = match bindings.get(name) {
                        None => DiagnosticCode::UnboundParameter,
                        Some(value) if !finite(value) => DiagnosticCode::NonFiniteNumber,
                        Some(_) => return,
                    };
                    let problem = Diagnostic::error(code, Some(name.clone()));
                    if !problems.contains(&problem) {
                        problems.push(problem);
                    }
                }
            });
        }
        if !problems.is_empty() {
            return Err(problems);
        }
        let left = Pattern::new(&rule.left, &[]);
        let right = Pattern::new(&rule.right, &[]);
        let forbidden = rule
            .forbidden
            .iter()
            .map(|side| {
                let pattern = Pattern::new(side, &rule.left.nodes);
                let nodes = pattern.nodes.iter().enumerate().filter_map(|(index, node)| left.node(&node.var).map(|other| (index, other))).collect();
                let edges = pattern.edges.iter().enumerate().filter_map(|(index, edge)| left.edge(&edge.var).map(|other| (index, other))).collect();
                Forbidden { pattern, nodes, edges }
            })
            .collect();
        let deleted_nodes = (0..left.nodes.len()).filter(|&index| right.node(&left.nodes[index].var).is_none()).collect();
        let deleted_edges = (0..left.edges.len()).filter(|&index| right.edge(&left.edges[index].var).is_none()).collect();
        let removed_ports = (0..left.nodes.len())
            .filter_map(|index| {
                let after = &right.nodes[right.node(&left.nodes[index].var)?];
                let removed: Vec<_> = left.nodes[index].ports.iter().filter(|port| !after.ports.iter().any(|other| other.id == port.id)).map(|port| port.id.clone()).collect();
                (!removed.is_empty()).then_some((index, removed))
            })
            .collect();
        Ok(Arc::new(Self { rule, bindings, left, right, forbidden, deleted_nodes, deleted_edges, removed_ports }))
    }
}

/// 📖️ Reads a readable property of a node or edge.
pub(crate) fn node_property(node: &Node, property: &str) -> Option<Value> {
    Some(match property {
        "id" => Value::String(node.id.clone()),
        "kind" => Value::String(node.kind.clone()),
        "name" => Value::String(node.name.clone()),
        "x" => Value::Number(node.x),
        "y" => Value::Number(node.y),
        "width" => Value::Number(node.width),
        "height" => Value::Number(node.height),
        _ => node.properties.get(property)?.clone(),
    })
}

pub(crate) fn edge_property(graph: &PortGraph, id: &str, property: &str) -> Option<Value> {
    let edge = graph.edge(id)?;
    Some(match property {
        "id" => Value::String(edge.id.clone()),
        "kind" => Value::String(edge.kind.clone()),
        _ => edge.properties.get(property)?.clone(),
    })
}

/// 🔎️ Whether a node satisfies the kind and port constraints of a pattern node.
pub(crate) fn admits(pattern: &PatternNode, node: &Node) -> bool {
    pattern.kind.as_ref().is_none_or(|kind| kind == &node.kind)
        && pattern.ports.iter().all(|wanted| {
            node.ports.iter().any(|port| {
                port.id == wanted.id && wanted.kind.as_ref().is_none_or(|kind| kind == &port.kind) && wanted.direction.is_none_or(|direction| direction == port.direction)
            })
        })
}

#[derive(Clone, Copy)]
enum Op {
    Node(usize),
    Edge(usize, usize),
}

#[derive(Default)]
struct Frame {
    cursor: Option<(String, String)>,
    node: Option<usize>,
    edge: Option<usize>,
    closed: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Tick {
    Working,
    Found,
    Branch,
    Exhausted,
}

struct Matcher {
    plan: Vec<Op>,
    frames: Vec<Frame>,
    nodes: Vec<Option<String>>,
    edges: Vec<Option<String>>,
    node_seeds: Vec<Option<String>>,
    edge_seeds: Vec<Option<String>>,
    node_exclusions: Vec<String>,
    edge_exclusions: Vec<String>,
    started: bool,
    announced: bool,
}

impl Matcher {
    fn new(pattern: &Pattern, graph: &PortGraph, node_seeds: Vec<Option<String>>, edge_seeds: Vec<Option<String>>) -> Self {
        let count = |index: usize| graph.kind_count(pattern.nodes[index].kind.as_deref());
        let mut bound: Vec<bool> = node_seeds.iter().map(Option::is_some).collect();
        let mut used = vec![false; pattern.edges.len()];
        let mut plan: Vec<Op> = (0..bound.len()).filter(|&index| bound[index]).map(Op::Node).collect();
        if plan.is_empty() && !bound.is_empty() {
            bound[0] = true;
            plan.push(Op::Node(0));
        }
        loop {
            let edge = (0..used.len())
                .filter(|&index| !used[index] && pattern.edges[index].ends.iter().any(|&end| bound[end]))
                .map(|index| {
                    let link = &pattern.edges[index];
                    let side = usize::from(!bound[link.ends[0]]);
                    let other = link.ends[1 - side];
                    let cost = (usize::from(!bound[other]), if bound[other] { 0 } else { count(other) }, usize::from(link.ports[side].is_none()), index);
                    (cost, index, side)
                })
                .min();
            if let Some((_, index, side)) = edge {
                used[index] = true;
                bound[pattern.edges[index].ends[1 - side]] = true;
                plan.push(Op::Edge(index, side));
            } else if let Some(index) = (0..bound.len()).filter(|&index| !bound[index]).min_by_key(|&index| (count(index), index)) {
                bound[index] = true;
                plan.push(Op::Node(index));
            } else {
                break;
            }
        }
        Self { plan, frames: Vec::new(), nodes: vec![None; node_seeds.len()], edges: vec![None; edge_seeds.len()], node_seeds, edge_seeds, node_exclusions: Vec::new(), edge_exclusions: Vec::new(), started: false, announced: false }
    }

    fn admit_node(&self, pattern: &Pattern, graph: &PortGraph, injective: bool, index: usize, id: &str) -> bool {
        self.node_seeds[index].as_deref().is_none_or(|seed| seed == id)
            && !(injective && self.nodes.iter().any(|other| other.as_deref() == Some(id)))
            && (self.node_seeds[index].is_some() || !self.node_exclusions.iter().any(|other| other == id))
            && graph.node(id).is_some_and(|node| admits(&pattern.nodes[index], node))
    }

    fn take_edge(&mut self, pattern: &Pattern, graph: &PortGraph, injective: bool, index: usize, id: &str) -> Option<Option<usize>> {
        let link = &pattern.edges[index];
        let edge = graph.edge(id)?;
        if self.edge_seeds[index].as_deref().is_some_and(|seed| seed != id)
            || link.kind.as_ref().is_some_and(|kind| kind != &edge.kind)
            || (injective && self.edges.iter().any(|other| other.as_deref() == Some(id)))
            || (self.edge_seeds[index].is_none() && self.edge_exclusions.iter().any(|other| other == id))
        {
            return None;
        }
        let ends = [[&edge.source, &edge.target], [&edge.target, &edge.source]];
        for oriented in &ends[..if link.directed { 1 } else { 2 }] {
            let mut bound = None;
            let fits = (0..2).all(|side| {
                let (var, end) = (link.ends[side], oriented[side]);
                if link.ports[side].is_some() && link.ports[side] != end.port {
                    return false;
                }
                match &self.nodes[var] {
                    Some(image) => image == &end.node,
                    None => {
                        let admitted = self.admit_node(pattern, graph, injective, var, &end.node);
                        if admitted {
                            self.nodes[var] = Some(end.node.clone());
                            bound = Some(var);
                        }
                        admitted
                    }
                }
            });
            if fits {
                self.edges[index] = Some(id.to_string());
                return Some(bound);
            }
            if let Some(var) = bound {
                self.nodes[var] = None;
            }
        }
        None
    }

    fn tick(&mut self, pattern: &Pattern, graph: &PortGraph, injective: bool, best: Option<&[String]>) -> Tick {
        if self.plan.is_empty() {
            return if std::mem::replace(&mut self.started, true) { Tick::Exhausted } else { Tick::Found };
        }
        if self.frames.is_empty() {
            if std::mem::replace(&mut self.started, true) {
                return Tick::Exhausted;
            }
            self.frames.push(Frame::default());
        }
        let depth = self.frames.len() - 1;
        if depth == 0 && !self.announced {
            self.announced = true;
            return Tick::Branch;
        }
        let frame = &mut self.frames[depth];
        if let Some(index) = frame.node.take() {
            self.nodes[index] = None;
        }
        if let Some(index) = frame.edge.take() {
            self.edges[index] = None;
        }
        let op = self.plan[depth];
        let closed = frame.closed;
        let after = frame.cursor.as_ref();
        let candidate = match op {
            _ if closed => None,
            Op::Node(index) => match &self.node_seeds[index] {
                Some(seed) => after.is_none().then(|| (seed.clone(), String::new())),
                None => graph.next_node(pattern.nodes[index].kind.as_deref(), after.map(|cursor| cursor.0.as_str())).map(|id| (id.to_string(), String::new())),
            },
            Op::Edge(index, side) => {
                let link = &pattern.edges[index];
                let from = self.nodes[link.ends[side]].as_deref().unwrap_or_default();
                let port = if link.directed { link.ports[side].as_deref() } else { None };
                graph.next_link(from, port, after).map(|(other, edge)| (other.to_string(), edge.to_string()))
            }
        };
        let Some(candidate) = candidate else {
            self.frames.pop();
            return if self.frames.is_empty() { Tick::Exhausted } else { Tick::Working };
        };
        if depth == 0 {
            self.announced = false;
        }
        let (taken, node, edge) = match op {
            Op::Node(index) => {
                let admitted = self.admit_node(pattern, graph, injective, index, &candidate.0);
                if admitted {
                    self.nodes[index] = Some(candidate.0.clone());
                }
                (admitted, admitted.then_some(index), None)
            }
            Op::Edge(index, _) => match self.take_edge(pattern, graph, injective, index, &candidate.1) {
                Some(node) => (true, node, Some(index)),
                None => (false, None, None),
            },
        };
        let frame = &mut self.frames[depth];
        frame.cursor = Some(candidate);
        frame.node = node;
        frame.edge = edge;
        if !taken {
            return Tick::Working;
        }
        if let (Some(best), Some(index)) = (best, node) {
            let worse = self.nodes.iter().map_while(Option::as_ref).zip(best).enumerate().find(|(_, (image, other))| image != other);
            if let Some((first, _)) = worse.filter(|(_, (image, other))| image > other) {
                self.frames[depth].closed = first == index;
                return Tick::Working;
            }
        }
        if depth + 1 == self.plan.len() {
            Tick::Found
        } else {
            self.frames.push(Frame::default());
            Tick::Working
        }
    }
}

enum Stage {
    Condition,
    Identification,
    Dangling { entry: usize, port: usize, cursor: Option<(String, String)> },
    Forbidden { index: usize, matcher: Option<Matcher> },
}

/// 🏁️ How a search ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchEnd {
    Complete,
    Truncated,
}

#[derive(Clone, Copy)]
enum Flush {
    Branch,
    Last,
    Truncate,
}

/// ⛏️ A resumable enumeration of the applicable matches of one graph.
pub(crate) struct Search {
    matcher: Option<Matcher>,
    seeds: (Vec<Option<String>>, Vec<Option<String>>),
    check: Option<Stage>,
    pending: BTreeMap<Vec<String>, Match>,
    flush: Option<Flush>,
    first: bool,
    limit: usize,
    pub found: Vec<Match>,
    pub end: Option<SearchEnd>,
}

impl Search {
    /// 🥇️ Stops at the first match in canonical order.
    pub(crate) fn first(program: &Program) -> Self {
        Self::new(program, true, usize::MAX)
    }

    /// 🧺️ Collects every match up to a limit.
    pub(crate) fn all(program: &Program, limit: usize) -> Self {
        Self::new(program, false, limit)
    }

    fn new(program: &Program, first: bool, limit: usize) -> Self {
        let seeds = (vec![None; program.left.nodes.len()], vec![None; program.left.edges.len()]);
        Self { matcher: None, seeds, check: None, pending: BTreeMap::new(), flush: None, first, limit, found: Vec::new(), end: None }
    }

    /// 📌️ Checks one given match; `None` when it does not name exactly the left variables.
    pub(crate) fn seeded(program: &Program, given: &Match) -> Option<Self> {
        let mut search = Self::first(program);
        if given.nodes.len() != program.left.nodes.len() || given.edges.len() != program.left.edges.len() {
            return None;
        }
        for (seed, node) in search.seeds.0.iter_mut().zip(&program.left.nodes) {
            *seed = Some(given.nodes.get(&node.var)?.clone());
        }
        for (seed, edge) in search.seeds.1.iter_mut().zip(&program.left.edges) {
            *seed = Some(given.edges.get(&edge.var)?.clone());
        }
        Some(search)
    }

    /// 🌰️ Whether the search only checks a given match.
    pub(crate) fn is_seeded(&self) -> bool {
        self.seeds.0.iter().chain(&self.seeds.1).any(Option::is_some)
    }

    /// ⏱️ Does one unit of work.
    pub(crate) fn tick(&mut self, program: &Program, graph: &PortGraph) {
        if self.end.is_some() {
            return;
        }
        if let Some(flush) = self.flush {
            self.drain(flush);
            return;
        }
        let injective = program.rule.strategy.injective;
        let matcher = self.matcher.get_or_insert_with(|| Matcher::new(&program.left, graph, self.seeds.0.clone(), self.seeds.1.clone()));
        if let Some(stage) = self.check.take() {
            match check(program, graph, matcher, stage) {
                Verdict::Continue(stage) => self.check = Some(stage),
                Verdict::Reject => {}
                Verdict::Accept => self.accept(program),
            }
            return;
        }
        let best = self.first.then(|| self.pending.keys().next().map(|key| &key[..program.left.nodes.len()])).flatten();
        match matcher.tick(&program.left, graph, injective, best) {
            Tick::Working => {}
            Tick::Found => self.check = Some(Stage::Condition),
            Tick::Branch => self.flush = (!self.pending.is_empty()).then_some(Flush::Branch),
            Tick::Exhausted => self.flush = Some(Flush::Last),
        }
    }

    fn drain(&mut self, flush: Flush) {
        if let Some((_, next)) = self.pending.pop_first() {
            if self.found.len() == self.limit {
                self.end = Some(SearchEnd::Truncated);
                return;
            }
            self.found.push(next);
            if self.first {
                self.end = Some(SearchEnd::Complete);
            }
            return;
        }
        self.flush = None;
        match flush {
            Flush::Branch => {}
            Flush::Last => self.end = Some(SearchEnd::Complete),
            Flush::Truncate => self.end = Some(SearchEnd::Truncated),
        }
    }

    fn accept(&mut self, program: &Program) {
        let Some(matcher) = &self.matcher else { return };
        let images = |ids: &[Option<String>]| ids.iter().flatten().cloned().collect::<Vec<_>>();
        let (nodes, edges) = (images(&matcher.nodes), images(&matcher.edges));
        let found = Match {
            nodes: program.left.nodes.iter().map(|node| node.var.clone()).zip(nodes.iter().cloned()).collect(),
            edges: program.left.edges.iter().map(|edge| edge.var.clone()).zip(edges.iter().cloned()).collect(),
        };
        let key: Vec<String> = nodes.into_iter().chain(edges).collect();
        if self.first {
            if self.pending.keys().next().is_none_or(|best| &key < best) {
                self.pending.clear();
                self.pending.insert(key, found);
            }
            return;
        }
        self.pending.insert(key, found);
        if self.found.len() + self.pending.len() > self.limit {
            self.flush = Some(Flush::Truncate);
        }
    }
}

enum Verdict {
    Continue(Stage),
    Accept,
    Reject,
}

fn check(program: &Program, graph: &PortGraph, matcher: &Matcher, stage: Stage) -> Verdict {
    let injective = program.rule.strategy.injective;
    let image = |ids: &[Option<String>], index: usize| ids[index].clone().unwrap_or_default();
    match stage {
        Stage::Condition => {
            let Some(condition) = &program.rule.condition else { return Verdict::Continue(Stage::Identification) };
            let lookup = |var: &str, property: &str| match program.left.node(var) {
                Some(index) => node_property(graph.node(&image(&matcher.nodes, index))?, property),
                None => edge_property(graph, &image(&matcher.edges, program.left.edge(var)?), property),
            };
            match condition.evaluate(&program.bindings, &lookup) {
                Ok(Value::Bool(true)) => Verdict::Continue(Stage::Identification),
                _ => Verdict::Reject,
            }
        }
        Stage::Identification => {
            let clash = |ids: &[Option<String>], deleted: &[usize]| {
                deleted.iter().any(|&gone| ids.iter().enumerate().any(|(index, id)| !deleted.contains(&index) && id == &ids[gone]))
            };
            if !injective && (clash(&matcher.nodes, &program.deleted_nodes) || clash(&matcher.edges, &program.deleted_edges)) {
                return Verdict::Reject;
            }
            Verdict::Continue(Stage::Dangling { entry: 0, port: 0, cursor: None })
        }
        Stage::Dangling { entry, port, cursor } => {
            let refuses = program.rule.strategy.dangling == Dangling::Refuse;
            let deleted = program.deleted_nodes.len();
            if !refuses || entry >= deleted + program.removed_ports.len() {
                return Verdict::Continue(Stage::Forbidden { index: 0, matcher: None });
            }
            let (node, only) = match program.deleted_nodes.get(entry) {
                Some(&node) => (node, None),
                None => {
                    let (node, ports) = &program.removed_ports[entry - deleted];
                    (*node, Some(ports))
                }
            };
            let name = only.and_then(|ports| ports.get(port));
            if only.is_some() && name.is_none() {
                return Verdict::Continue(Stage::Dangling { entry: entry + 1, port: 0, cursor: None });
            }
            match graph.next_link(&image(&matcher.nodes, node), name.map(String::as_str), cursor.as_ref()) {
                Some((other, edge)) => {
                    if !matcher.edges.iter().any(|id| id.as_deref() == Some(edge)) {
                        return Verdict::Reject;
                    }
                    Verdict::Continue(Stage::Dangling { entry, port, cursor: Some((other.to_string(), edge.to_string())) })
                }
                None if only.is_some() => Verdict::Continue(Stage::Dangling { entry, port: port + 1, cursor: None }),
                None => Verdict::Continue(Stage::Dangling { entry: entry + 1, port: 0, cursor: None }),
            }
        }
        Stage::Forbidden { index, matcher: inner } => {
            let Some(forbidden) = program.forbidden.get(index) else { return Verdict::Accept };
            let mut inner = inner.unwrap_or_else(|| {
                let mut nodes = vec![None; forbidden.pattern.nodes.len()];
                let mut edges = vec![None; forbidden.pattern.edges.len()];
                forbidden.nodes.iter().for_each(|&(own, left)| nodes[own] = matcher.nodes[left].clone());
                forbidden.edges.iter().for_each(|&(own, left)| edges[own] = matcher.edges[left].clone());
                let mut inner = Matcher::new(&forbidden.pattern, graph, nodes, edges);
                if injective {
                    inner.excluded(forbidden, matcher);
                }
                inner
            });
            match inner.tick(&forbidden.pattern, graph, injective, None) {
                Tick::Found => Verdict::Reject,
                Tick::Exhausted => Verdict::Continue(Stage::Forbidden { index: index + 1, matcher: None }),
                _ => Verdict::Continue(Stage::Forbidden { index, matcher: Some(inner) }),
            }
        }
    }
}

impl Matcher {
    /// 🚷️ Keeps free forbidden variables away from every element of the match.
    fn excluded(&mut self, forbidden: &Forbidden, outer: &Matcher) {
        let others = |ids: &[Option<String>], shared: &[(usize, usize)]| {
            ids.iter().enumerate().filter(|(index, _)| !shared.iter().any(|&(_, left)| left == *index)).filter_map(|(_, id)| id.clone()).collect()
        };
        self.node_exclusions = others(&outer.nodes, &forbidden.nodes);
        self.edge_exclusions = others(&outer.edges, &forbidden.edges);
    }
}

/// 🔭️ A budgeted search for the applicable matches of a rule, in canonical order.
pub struct MatchSearch {
    program: Arc<Program>,
    search: Search,
}

impl MatchSearch {
    /// 🆕️ Prepares a search; `advance` must always see the same graph.
    ///
    /// # Errors
    /// Reports rule errors and unbound parameters.
    pub fn new(rule: &Rule, bindings: &Properties) -> Result<Self, Vec<Diagnostic>> {
        let program = Program::new(rule.clone(), bindings.clone())?;
        let search = Search::all(&program, program.rule.strategy.limits.matches as usize);
        Ok(Self { program, search })
    }

    /// ⏩️ Works for at most `budget` units.
    pub fn advance(&mut self, graph: &PortGraph, budget: u32) -> Poll<SearchEnd> {
        for _ in 0..budget {
            if self.search.end.is_some() {
                break;
            }
            self.search.tick(&self.program, graph);
        }
        self.search.end.map_or(Poll::Pending, Poll::Ready)
    }

    /// 📇️ Matches found so far; always a canonical prefix while the search has not been truncated.
    #[must_use]
    pub fn matches(&self) -> &[Match] {
        &self.search.found
    }
}
