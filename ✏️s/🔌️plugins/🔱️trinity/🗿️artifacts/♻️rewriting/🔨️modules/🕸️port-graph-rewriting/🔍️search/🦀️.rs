//! 🔍️ Budgeted backtracking subgraph matching with a selectivity-ordered plan and canonical result order.
use std::collections::BTreeMap;
use std::sync::Arc;
use std::task::Poll;

use crate::diagnose::{diagnose, Diagnostic, DiagnosticCode, Severity};
use crate::expression::{finite, Elements, Expression};
use crate::graph::PortGraph;
use crate::model::{Dangling, Match, Node, PatternGraph, PatternNode, Port, PortDirection, Properties, Rule, Value};

#[derive(Clone)]
pub(crate) struct Link {
    pub var: String,
    pub kind: Option<String>,
    pub ends: [usize; 2],
    pub ports: [Option<String>; 2],
    pub directed: bool,
    pub ensure: bool,
}

#[derive(Clone, Default)]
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
    group: String,
    condition: Option<Expression>,
    pattern: Pattern,
    nodes: Vec<(usize, usize)>,
    edges: Vec<(usize, usize)>,
}

/// 🧱️ A connected group of ensured elements, reused or created as a whole; `pattern` lists the ensured nodes first.
pub(crate) struct Component {
    pub pattern: Pattern,
    pub nodes: Vec<usize>,
}

fn components(left: &Pattern, right: &Pattern) -> Vec<Component> {
    let nodes: Vec<usize> = (0..right.nodes.len()).filter(|&index| right.nodes[index].ensure && left.node(&right.nodes[index].var).is_none()).collect();
    let edges: Vec<usize> = (0..right.edges.len()).filter(|&index| right.edges[index].ensure && left.edge(&right.edges[index].var).is_none()).collect();
    let mut label: Vec<usize> = (0..right.nodes.len()).collect();
    for &edge in &edges {
        let [from, to] = right.edges[edge].ends;
        if nodes.contains(&from) && nodes.contains(&to) && label[from] != label[to] {
            let (keep, drop) = (label[from].min(label[to]), label[from].max(label[to]));
            label.iter_mut().filter(|other| **other == drop).for_each(|other| *other = keep);
        }
    }
    let owner = |edge: usize| right.edges[edge].ends.iter().find(|end| nodes.contains(end)).map(|&end| label[end]);
    let mut groups: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
    for &node in nodes.iter().filter(|&&node| label[node] == node) {
        groups.push((nodes.iter().copied().filter(|&other| label[other] == node).collect(), edges.iter().copied().filter(|&edge| owner(edge) == Some(node)).collect()));
    }
    groups.extend(edges.iter().copied().filter(|&edge| owner(edge).is_none()).map(|edge| (Vec::new(), vec![edge])));
    groups
        .into_iter()
        .map(|(nodes, edges)| {
            let mut pattern = Pattern { nodes: nodes.iter().map(|&node| right.nodes[node].clone()).collect(), edges: Vec::new() };
            for &edge in &edges {
                let mut link = right.edges[edge].clone();
                for end in &mut link.ends {
                    let var = &right.nodes[*end].var;
                    *end = pattern.node(var).unwrap_or_else(|| {
                        pattern.nodes.push(PatternNode { var: var.clone(), ..PatternNode::default() });
                        pattern.nodes.len() - 1
                    });
                }
                pattern.edges.push(link);
            }
            Component { pattern, nodes }
        })
        .collect()
}

/// 🧿️ The bit mask of node fields the rule reads or assigns.
fn counted_fields(rule: &Rule) -> u8 {
    let bit = |property: &str| ["name", "x", "y", "width", "height"].iter().position(|field| *field == property).map_or(0, |field| 1_u8 << field);
    let mut mask = rule.assignments.iter().fold(0, |mask, assignment| mask | bit(&assignment.property));
    let conditions = rule.condition.iter().chain(rule.forbidden.iter().filter_map(|forbidden| forbidden.condition.as_ref()));
    for expression in conditions.chain(rule.assignments.iter().map(|assignment| &assignment.value)) {
        expression.walk(&mut |part| {
            if let Expression::Property { property, .. } = part {
                mask |= bit(property);
            }
        });
    }
    mask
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
    pub ensured: Vec<Component>,
    pub counted: u8,
    pub may_be_idle: bool,
}

impl Program {
    pub(crate) fn new(rule: Rule, bindings: Properties) -> Result<Arc<Self>, Vec<Diagnostic>> {
        let mut problems: Vec<_> = diagnose(&rule).into_iter().filter(|problem| problem.severity == Severity::Error).collect();
        let sound = problems.is_empty();
        let parameters = rule.condition.iter().chain(rule.forbidden.iter().filter_map(|forbidden| forbidden.condition.as_ref()));
        for expression in parameters.chain(rule.assignments.iter().map(|assignment| &assignment.value)).filter(|_| sound) {
            expression.walk(&mut |part| {
                if let Expression::Parameter(name) = part {
                    let code = match bindings.get(name) {
                        None => DiagnosticCode::UnboundParameter,
                        Some(value) if !finite(value) => DiagnosticCode::NonFiniteNumber,
                        Some(_) => return,
                    };
                    let problem = Diagnostic::error(code, None);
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
            .map(|forbidden| {
                let side = &forbidden.pattern;
                let pattern = Pattern::new(side, &rule.left.nodes);
                let nodes = pattern.nodes.iter().enumerate().filter_map(|(index, node)| left.node(&node.var).map(|other| (index, other))).collect();
                let edges = pattern.edges.iter().enumerate().filter_map(|(index, edge)| left.edge(&edge.var).map(|other| (index, other))).collect();
                Forbidden { group: forbidden.group.clone(), condition: forbidden.condition.clone(), pattern, nodes, edges }
            })
            .collect();
        let deleted_nodes: Vec<usize> = (0..left.nodes.len()).filter(|&index| right.node(&left.nodes[index].var).is_none()).collect();
        let deleted_edges: Vec<usize> = (0..left.edges.len()).filter(|&index| right.edge(&left.edges[index].var).is_none()).collect();
        let removed_ports = (0..left.nodes.len())
            .filter_map(|index| {
                let after = &right.nodes[right.node(&left.nodes[index].var)?];
                let removed: Vec<_> = left.nodes[index].ports.iter().filter(|port| !after.ports.iter().any(|other| other.id == port.id)).map(|port| port.id.clone()).collect();
                (!removed.is_empty()).then_some((index, removed))
            })
            .collect();
        let creates = right.nodes.iter().any(|node| !node.ensure && left.node(&node.var).is_none()) || right.edges.iter().any(|edge| !edge.ensure && left.edge(&edge.var).is_none());
        let may_be_idle = deleted_nodes.is_empty() && deleted_edges.is_empty() && !creates;
        let ensured = components(&left, &right);
        let counted = counted_fields(&rule);
        Ok(Arc::new(Self { rule, bindings, left, right, forbidden, deleted_nodes, deleted_edges, removed_ports, ensured, counted, may_be_idle }))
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

/// 🪟️ Elements addressed by variable, as expressions see them.
pub(crate) struct View<'a> {
    pub graph: &'a PortGraph,
    pub node: &'a dyn Fn(&str) -> Option<String>,
    pub edge: &'a dyn Fn(&str) -> Option<String>,
}

impl Elements for View<'_> {
    fn property(&self, var: &str, property: &str) -> Value {
        match (self.node)(var) {
            Some(id) => self.graph.node(&id).and_then(|node| node_property(node, property)),
            None => (self.edge)(var).and_then(|id| edge_property(self.graph, &id, property)),
        }
        .unwrap_or_default()
    }

    fn port_property(&self, var: &str, port: &str, property: &str) -> Value {
        let found = (self.node)(var).and_then(|id| self.graph.node(&id)?.ports.iter().find(|other| other.id == port));
        found.and_then(|port| port_property(port, property)).unwrap_or_default()
    }

    fn degree(&self, var: &str) -> Value {
        (self.node)(var).map_or(Value::Null, |id| Value::Number(self.graph.degree(&id) as f64))
    }
}

fn port_property(port: &Port, property: &str) -> Option<Value> {
    Some(match property {
        "id" => Value::String(port.id.clone()),
        "kind" => Value::String(port.kind.clone()),
        "direction" => Value::String(match port.direction {
            PortDirection::In => "in".into(),
            PortDirection::Out => "out".into(),
            PortDirection::Undirected => "undirected".into(),
        }),
        _ => port.properties.get(property)?.clone(),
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
pub(crate) enum Tick {
    Working,
    Found,
    Branch,
    Exhausted,
}

pub(crate) struct Matcher {
    plan: Vec<Op>,
    deepest: usize,
    partial: (Vec<Option<String>>, Vec<Option<String>>),
    frames: Vec<Frame>,
    pub(crate) nodes: Vec<Option<String>>,
    pub(crate) edges: Vec<Option<String>>,
    node_seeds: Vec<Option<String>>,
    edge_seeds: Vec<Option<String>>,
    node_exclusions: Vec<String>,
    edge_exclusions: Vec<String>,
    started: bool,
    announced: bool,
}

impl Matcher {
    pub(crate) fn new(pattern: &Pattern, graph: &PortGraph, node_seeds: Vec<Option<String>>, edge_seeds: Vec<Option<String>>) -> Self {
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
        Self { deepest: 0, partial: (Vec::new(), Vec::new()), plan, frames: Vec::new(), nodes: vec![None; node_seeds.len()], edges: vec![None; edge_seeds.len()], node_seeds, edge_seeds, node_exclusions: Vec::new(), edge_exclusions: Vec::new(), started: false, announced: false }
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

    pub(crate) fn tick(&mut self, pattern: &Pattern, graph: &PortGraph, injective: bool, best: Option<&[String]>) -> Tick {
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
        if depth + 1 > self.deepest {
            self.deepest = depth + 1;
            self.partial = (self.nodes.clone(), self.edges.clone());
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
    Forbidden { index: usize, matcher: Option<Matcher> },
    Condition,
    Identification,
    Dangling { entry: usize, port: usize, cursor: Option<(String, String)> },
}

/// 🪦️ The latest filter that rejected a complete structural embedding, in check order.
#[derive(Clone, PartialEq, PartialOrd)]
enum Rejection {
    Forbidden,
    Condition,
    Identification,
    Dangling,
}

#[derive(Default)]
struct Trace {
    structural: bool,
    rejection: Option<Rejection>,
    rejected: (Vec<Option<String>>, Vec<Option<String>>),
    group: String,
}

/// ❓️ Why a rule has no match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MissReason {
    NoCandidate,
    KindMissing,
    PortMissing,
    NotConnected,
    NotInjective,
    ConditionFalse,
    Forbidden { group: String },
    Dangling,
    Inadmissible,
}

/// 🧩️ The largest partial match, the variable that could not be bound and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explanation {
    pub partial: Match,
    pub element: Option<String>,
    pub reason: MissReason,
}

fn pairs<'a>(vars: impl Iterator<Item = &'a String>, ids: &[Option<String>]) -> BTreeMap<String, String> {
    vars.zip(ids).filter_map(|(var, id)| Some((var.clone(), id.clone()?))).collect()
}

fn named(pattern: &Pattern, nodes: &[Option<String>], edges: &[Option<String>]) -> Match {
    Match { nodes: pairs(pattern.nodes.iter().map(|node| &node.var), nodes), edges: pairs(pattern.edges.iter().map(|edge| &edge.var), edges), ports: BTreeMap::new() }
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
    trace: Trace,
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
        Self { matcher: None, seeds, check: None, pending: BTreeMap::new(), flush: None, first, limit, found: Vec::new(), end: None, trace: Trace::default() }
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
                Verdict::Reject(rejection, group) => {
                    if self.trace.rejection.as_ref().is_none_or(|furthest| &rejection > furthest) {
                        self.trace.rejection = Some(rejection);
                        self.trace.rejected = (matcher.nodes.clone(), matcher.edges.clone());
                        self.trace.group = group;
                    }
                }
                Verdict::Accept => self.accept(program),
            }
            return;
        }
        let best = self.first.then(|| self.pending.keys().next().map(|key| &key[..program.left.nodes.len()])).flatten();
        match matcher.tick(&program.left, graph, injective, best) {
            Tick::Working => {}
            Tick::Found => {
                self.trace.structural = true;
                self.check = Some(Stage::Forbidden { index: 0, matcher: None });
            }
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
            ports: BTreeMap::new(),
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
    Reject(Rejection, String),
}

fn check(program: &Program, graph: &PortGraph, matcher: &Matcher, stage: Stage) -> Verdict {
    let injective = program.rule.strategy.injective;
    let image = |ids: &[Option<String>], index: usize| ids[index].clone().unwrap_or_default();
    let reject = |rejection| Verdict::Reject(rejection, String::new());
    match stage {
        Stage::Forbidden { index, matcher: inner } => {
            let Some(forbidden) = program.forbidden.get(index) else { return Verdict::Continue(Stage::Condition) };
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
                Tick::Found => {
                    let node = |var: &str| match forbidden.pattern.node(var) {
                        Some(index) => inner.nodes[index].clone(),
                        None => program.left.node(var).and_then(|index| matcher.nodes[index].clone()),
                    };
                    let edge = |var: &str| match forbidden.pattern.edge(var) {
                        Some(index) => inner.edges[index].clone(),
                        None => program.left.edge(var).and_then(|index| matcher.edges[index].clone()),
                    };
                    let view = View { graph, node: &node, edge: &edge };
                    let holds = forbidden.condition.as_ref().is_none_or(|condition| condition.evaluate(&program.bindings, &view) == Value::Bool(true));
                    if holds {
                        Verdict::Reject(Rejection::Forbidden, forbidden.group.clone())
                    } else {
                        Verdict::Continue(Stage::Forbidden { index, matcher: Some(inner) })
                    }
                }
                Tick::Exhausted => Verdict::Continue(Stage::Forbidden { index: index + 1, matcher: None }),
                _ => Verdict::Continue(Stage::Forbidden { index, matcher: Some(inner) }),
            }
        }
        Stage::Condition => {
            let Some(condition) = &program.rule.condition else { return Verdict::Continue(Stage::Identification) };
            let node = |var: &str| program.left.node(var).and_then(|index| matcher.nodes[index].clone());
            let edge = |var: &str| program.left.edge(var).and_then(|index| matcher.edges[index].clone());
            if condition.evaluate(&program.bindings, &View { graph, node: &node, edge: &edge }) == Value::Bool(true) {
                Verdict::Continue(Stage::Identification)
            } else {
                reject(Rejection::Condition)
            }
        }
        Stage::Identification => {
            let clash = |ids: &[Option<String>], deleted: &[usize]| {
                deleted.iter().any(|&gone| ids.iter().enumerate().any(|(index, id)| !deleted.contains(&index) && id == &ids[gone]))
            };
            if !injective && (clash(&matcher.nodes, &program.deleted_nodes) || clash(&matcher.edges, &program.deleted_edges)) {
                return reject(Rejection::Identification);
            }
            Verdict::Continue(Stage::Dangling { entry: 0, port: 0, cursor: None })
        }
        Stage::Dangling { entry, port, cursor } => {
            let refuses = program.rule.strategy.dangling == Dangling::Refuse;
            let deleted = program.deleted_nodes.len();
            if !refuses || entry >= deleted + program.removed_ports.len() {
                return Verdict::Accept;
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
                        return reject(Rejection::Dangling);
                    }
                    Verdict::Continue(Stage::Dangling { entry, port, cursor: Some((other.to_string(), edge.to_string())) })
                }
                None if only.is_some() => Verdict::Continue(Stage::Dangling { entry, port: port + 1, cursor: None }),
                None => Verdict::Continue(Stage::Dangling { entry: entry + 1, port: 0, cursor: None }),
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
        self.exclude(others(&outer.nodes, &forbidden.nodes), others(&outer.edges, &forbidden.edges));
    }

    /// ⛔️ Ids no free variable may take.
    pub(crate) fn exclude(&mut self, nodes: Vec<String>, edges: Vec<String>) {
        self.node_exclusions = nodes;
        self.edge_exclusions = edges;
    }
}

enum Diagnosis {
    Kinds,
    Ports { index: usize, cursor: Option<String> },
    Structure(Option<Matcher>),
}

/// 🔭️ A budgeted search for the applicable matches of a rule, in canonical order.
pub struct MatchSearch {
    program: Arc<Program>,
    search: Search,
    diagnosis: Diagnosis,
    explanation: Option<Explanation>,
}

impl MatchSearch {
    /// 🆕️ Prepares a search; `advance` must always see the same graph.
    ///
    /// # Errors
    /// Reports rule errors and unbound parameters.
    pub fn new(rule: &Rule, bindings: &Properties) -> Result<Self, Vec<Diagnostic>> {
        let program = Program::new(rule.clone(), bindings.clone())?;
        let search = Search::all(&program, program.rule.strategy.limits.matches as usize);
        Ok(Self { program, search, diagnosis: Diagnosis::Kinds, explanation: None })
    }

    /// ⏩️ Works for at most `budget` units; a search without a match also explains why before it is ready.
    pub fn advance(&mut self, graph: &PortGraph, budget: u32) -> Poll<SearchEnd> {
        for _ in 0..budget {
            match self.search.end {
                None => self.search.tick(&self.program, graph),
                Some(SearchEnd::Complete) if self.search.found.is_empty() && self.explanation.is_none() => self.diagnose(graph),
                Some(_) => break,
            }
        }
        match self.search.end {
            Some(end) if end == SearchEnd::Truncated || !self.search.found.is_empty() || self.explanation.is_some() => Poll::Ready(end),
            _ => Poll::Pending,
        }
    }

    /// 📇️ Matches found so far; always a canonical prefix while the search has not been truncated.
    #[must_use]
    pub fn matches(&self) -> &[Match] {
        &self.search.found
    }

    /// 🗣️ Why there is no match, once a search ended without one.
    #[must_use]
    pub fn explanation(&self) -> Option<Explanation> {
        self.explanation.clone()
    }

    fn explain(&mut self, reason: MissReason, element: Option<String>) {
        let (nodes, edges) = match &self.search.matcher {
            Some(matcher) if element.is_some() => &matcher.partial,
            _ => &self.search.trace.rejected,
        };
        self.explanation = Some(Explanation { partial: named(&self.program.left, nodes, edges), element, reason });
    }

    /// 🔬️ One unit of finding the reason of a miss.
    fn diagnose(&mut self, graph: &PortGraph) {
        let program = Arc::clone(&self.program);
        let left = &program.left;
        match &mut self.diagnosis {
            Diagnosis::Kinds => {
                let node = left.nodes.iter().find(|node| node.kind.as_ref().is_some_and(|kind| graph.kind_count(Some(kind)) == 0)).map(|node| node.var.clone());
                let edge = || left.edges.iter().find(|edge| edge.kind.as_ref().is_some_and(|kind| graph.edge_kind_count(kind) == 0)).map(|edge| edge.var.clone());
                match node.or_else(edge) {
                    Some(var) => self.explain(MissReason::KindMissing, Some(var)),
                    None => self.diagnosis = Diagnosis::Ports { index: 0, cursor: None },
                }
            }
            Diagnosis::Ports { index, cursor } => {
                let Some(pattern) = left.nodes.get(*index) else {
                    self.diagnosis = Diagnosis::Structure(None);
                    return;
                };
                match graph.next_node(pattern.kind.as_deref(), cursor.as_deref()).map(str::to_string) {
                    Some(id) if graph.node(&id).is_some_and(|node| admits(pattern, node)) => self.diagnosis = Diagnosis::Ports { index: *index + 1, cursor: None },
                    Some(id) => *cursor = Some(id),
                    None => {
                        let reason = if graph.node_count() == 0 { MissReason::NoCandidate } else { MissReason::PortMissing };
                        self.explain(reason, Some(pattern.var.clone()));
                    }
                }
            }
            Diagnosis::Structure(relaxed) => {
                let injective = program.rule.strategy.injective;
                let stuck = self.search.matcher.as_ref().and_then(|matcher| matcher.plan.get(matcher.deepest)).map(|op| match *op {
                    Op::Node(index) => left.nodes[index].var.clone(),
                    Op::Edge(index, _) => left.edges[index].var.clone(),
                });
                if self.search.trace.structural {
                    let reason = match self.search.trace.rejection {
                        Some(Rejection::Forbidden) => MissReason::Forbidden { group: self.search.trace.group.clone() },
                        Some(Rejection::Identification | Rejection::Dangling) => MissReason::Dangling,
                        _ => MissReason::ConditionFalse,
                    };
                    self.explain(reason, None);
                } else if !injective {
                    self.explain(MissReason::NotConnected, stuck);
                } else {
                    let matcher = relaxed.get_or_insert_with(|| Matcher::new(left, graph, vec![None; left.nodes.len()], vec![None; left.edges.len()]));
                    match matcher.tick(left, graph, false, None) {
                        Tick::Found => self.explain(MissReason::NotInjective, stuck),
                        Tick::Exhausted => self.explain(MissReason::NotConnected, stuck),
                        _ => {}
                    }
                }
            }
        }
    }
}
