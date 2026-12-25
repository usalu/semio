//! ✍️ A budgeted rule run that never exposes half a step.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::diagnose::{Diagnostic, DiagnosticCode, Severity};
use crate::graph::PortGraph;
use crate::isomorphism::{same_node, Isomorphism};
use crate::model::{Edge, Effect, Endpoint, Match, Mode, Node, Port, PortDirection, Properties, Rule, Target, Value};
use crate::search::{Component, edge_property, node_property, Link, Matcher, Program, Search, SearchEnd, Tick, View};

/// 🔂️ One committed step: the applied matches and their effects in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub matches: Vec<Match>,
    pub effects: Vec<Effect>,
}

/// 🏆️ Why a run ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Converged,
    /// 🎉️ The strategy's `times` steps were made.
    Completed,
    StepLimit,
    SizeLimit,
    MatchLimit,
    Cycle { start: u32, period: u32 },
    Cancelled,
    Refused(Diagnostic),
}

/// 📈️ State of a run after a turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    Running { steps: u32, elements: u32 },
    Done(Outcome),
}

#[derive(Clone, Copy, Default, PartialEq, PartialOrd)]
struct Position {
    step: usize,
    effect: usize,
}

struct Log {
    steps: Vec<Step>,
    inverses: Vec<Vec<Effect>>,
}

/// 🪞️ The working copy, which trails or rewinds the committed graph effect by effect.
struct Shadow {
    graph: PortGraph,
    copied: bool,
    copy_node: Option<String>,
    copy_edge: Option<String>,
    at: Position,
}

impl Shadow {
    fn advance(&mut self, front: &PortGraph, log: &Log, target: usize) -> Result<bool, Diagnostic> {
        if !self.copied {
            if let Some(id) = front.next_node(None, self.copy_node.as_deref()) {
                if let Some(node) = front.node(id) {
                    self.graph.insert_node(node.clone())?;
                }
                self.copy_node = Some(id.to_string());
            } else if let Some(edge) = front.next_edge(self.copy_edge.as_deref()) {
                self.graph.insert_edge(edge.clone())?;
                self.copy_edge = Some(edge.id.clone());
            } else {
                self.copied = true;
            }
            return Ok(false);
        }
        if self.at.step >= target {
            return Ok(true);
        }
        let effects = &log.steps[self.at.step].effects;
        match effects.get(self.at.effect) {
            Some(effect) => {
                self.graph.apply(effect)?;
                self.at.effect += 1;
            }
            None => self.at = Position { step: self.at.step + 1, effect: 0 },
        }
        Ok(false)
    }

    fn rewind(&mut self, log: &Log, target: usize) -> Result<bool, Diagnostic> {
        if self.at <= (Position { step: target, effect: 0 }) {
            return Ok(true);
        }
        if self.at.effect == 0 {
            self.at = Position { step: self.at.step - 1, effect: log.steps[self.at.step - 1].effects.len() };
        } else {
            self.at.effect -= 1;
            self.graph.apply(&log.inverses[self.at.step][self.at.effect])?;
        }
        Ok(false)
    }
}

enum Stage {
    Evaluate(usize),
    DeleteEdges(usize),
    Dangling(usize),
    Ports { entry: usize, port: usize },
    DeleteNodes(usize),
    Preserve(usize),
    Reuse { index: usize, search: Option<Box<Reuse>> },
    Nodes(usize),
    Edges(usize),
    Assign(usize),
    Done,
}

/// 🔁️ The search for one ensured group among existing elements.
struct Reuse {
    matcher: Matcher,
    best: Option<(Vec<String>, Vec<Option<String>>, Vec<Option<String>>)>,
}

/// 🧱️ One step being built: the applied matches, their effects and the state of the match at hand.
struct Application {
    matches: Vec<Match>,
    used: BTreeSet<(bool, String)>,
    effects: Vec<Effect>,
    inverses: Vec<Effect>,
    ignored: BTreeSet<usize>,
    current: Match,
    before: usize,
    stage: Stage,
    nodes: BTreeMap<String, String>,
    edges: BTreeMap<String, String>,
    reused: BTreeSet<(bool, String)>,
    values: Vec<Value>,
}

impl Application {
    fn new() -> Self {
        Self {
            matches: Vec::new(),
            used: BTreeSet::new(),
            effects: Vec::new(),
            inverses: Vec::new(),
            ignored: BTreeSet::new(),
            current: Match::default(),
            before: 0,
            stage: Stage::Done,
            nodes: BTreeMap::new(),
            edges: BTreeMap::new(),
            reused: BTreeSet::new(),
            values: Vec::new(),
        }
    }

    fn images(found: &Match) -> impl Iterator<Item = (bool, String)> + '_ {
        found.nodes.values().map(|id| (true, id.clone())).chain(found.edges.values().map(|id| (false, id.clone())))
    }

    fn overlaps(&self, found: &Match) -> bool {
        Self::images(found).any(|image| self.used.contains(&image))
    }

    fn begin(&mut self, found: Match) {
        self.nodes.clone_from(&found.nodes);
        self.edges.clone_from(&found.edges);
        self.current = found;
        self.before = self.effects.len();
        self.reused.clear();
        self.values.clear();
        self.stage = Stage::Evaluate(0);
    }

    /// 🏷️ Records the finished match when it changed something.
    fn finish(&mut self) -> bool {
        let changed = self.effects.len() > self.before;
        if changed {
            self.used.extend(Self::images(&self.current));
            self.matches.push(std::mem::take(&mut self.current));
        }
        changed
    }

    fn emit(&mut self, graph: &mut PortGraph, effect: Effect) -> Result<(), Diagnostic> {
        self.inverses.push(graph.apply(&effect)?);
        self.effects.push(effect);
        Ok(())
    }

    fn drop_edge(&mut self, graph: &mut PortGraph, id: &str) -> Result<(), Diagnostic> {
        if graph.edge(id).is_some() {
            self.emit(graph, Effect::DeleteEdge(id.to_string()))?;
        }
        Ok(())
    }

    /// ⏱️ Does one unit of work on the match at hand and returns its cost; `None` once it is applied.
    fn tick(&mut self, program: &Program, front: &PortGraph, shadow: &mut PortGraph, counter: &mut u64) -> Result<Option<usize>, Diagnostic> {
        let (left, right) = (&program.left, &program.right);
        let image = |ids: &BTreeMap<String, String>, var: &str| ids.get(var).cloned().unwrap_or_default();
        let done = self.effects.len();
        let mut cost = 1;
        match std::mem::replace(&mut self.stage, Stage::Done) {
            Stage::Evaluate(index) => match program.rule.assignments.get(index) {
                Some(assignment) => {
                    let node = |var: &str| self.current.nodes.get(var).cloned();
                    let edge = |var: &str| self.current.edges.get(var).cloned();
                    let value = assignment.value.evaluate(&program.bindings, &View { graph: front, node: &node, edge: &edge });
                    self.values.push(value);
                    self.stage = Stage::Evaluate(index + 1);
                }
                None => self.stage = Stage::DeleteEdges(0),
            },
            Stage::DeleteEdges(index) => match program.deleted_edges.get(index) {
                Some(&edge) => {
                    self.drop_edge(shadow, &image(&self.edges, &left.edges[edge].var))?;
                    self.stage = Stage::DeleteEdges(index + 1);
                }
                None => self.stage = Stage::Dangling(0),
            },
            Stage::Dangling(index) => match program.deleted_nodes.get(index) {
                Some(&node) => {
                    let id = image(&self.nodes, &left.nodes[node].var);
                    match shadow.next_link(&id, None, None).map(|(_, edge)| edge.to_string()) {
                        Some(edge) => {
                            self.drop_edge(shadow, &edge)?;
                            self.stage = Stage::Dangling(index);
                        }
                        None => self.stage = Stage::Dangling(index + 1),
                    }
                }
                None => self.stage = Stage::Ports { entry: 0, port: 0 },
            },
            Stage::Ports { entry, port } => match program.removed_ports.get(entry) {
                Some((node, ports)) => match ports.get(port) {
                    Some(name) => {
                        let id = image(&self.nodes, &left.nodes[*node].var);
                        match shadow.next_link(&id, Some(name), None).map(|(_, edge)| edge.to_string()) {
                            Some(edge) => {
                                self.drop_edge(shadow, &edge)?;
                                self.stage = Stage::Ports { entry, port };
                            }
                            None => self.stage = Stage::Ports { entry, port: port + 1 },
                        }
                    }
                    None => self.stage = Stage::Ports { entry: entry + 1, port: 0 },
                },
                None => self.stage = Stage::DeleteNodes(0),
            },
            Stage::DeleteNodes(index) => match program.deleted_nodes.get(index) {
                Some(&node) => {
                    let id = image(&self.nodes, &left.nodes[node].var);
                    if shadow.node(&id).is_some() {
                        self.emit(shadow, Effect::DeleteNode(id))?;
                    }
                    self.stage = Stage::DeleteNodes(index + 1);
                }
                None => self.stage = Stage::Preserve(0),
            },
            Stage::Preserve(index) => match right.nodes.get(index) {
                Some(after) => {
                    if let Some(before) = left.node(&after.var) {
                        let id = image(&self.nodes, &after.var);
                        let node = shadow.node(&id).cloned().ok_or_else(|| Diagnostic::error(DiagnosticCode::UnknownElement, Some(id.clone())))?;
                        if let Some(kind) = after.kind.as_ref().filter(|kind| **kind != node.kind) {
                            cost += shadow.degree(&id);
                            self.emit(shadow, Effect::SetKind { node: id.clone(), kind: kind.clone() })?;
                        }
                        let mut ports = node.ports.clone();
                        ports.retain(|port| after.ports.iter().any(|other| other.id == port.id) || !left.nodes[before].ports.iter().any(|other| other.id == port.id));
                        for wanted in &after.ports {
                            match ports.iter_mut().find(|port| port.id == wanted.id) {
                                Some(port) => {
                                    wanted.kind.iter().for_each(|kind| port.kind.clone_from(kind));
                                    wanted.direction.iter().for_each(|&direction| port.direction = direction);
                                }
                                None => ports.push(new_port(&wanted.id, wanted.kind.as_deref(), wanted.direction)),
                            }
                        }
                        if ports != node.ports {
                            cost += shadow.degree(&id);
                            self.emit(shadow, Effect::SetPorts { node: id, ports })?;
                        }
                    }
                    self.stage = Stage::Preserve(index + 1);
                }
                None => self.stage = Stage::Reuse { index: 0, search: None },
            },
            Stage::Reuse { index, search } => match program.ensured.get(index) {
                Some(component) => self.stage = self.reuse(program, shadow, index, component, search),
                None => self.stage = Stage::Nodes(0),
            },
            Stage::Nodes(index) => match right.nodes.get(index) {
                Some(after) => {
                    if left.node(&after.var).is_none() && !self.nodes.contains_key(&after.var) {
                        self.create_node(program, front, shadow, counter, index)?;
                    }
                    self.stage = Stage::Nodes(index + 1);
                }
                None => self.stage = Stage::Edges(0),
            },
            Stage::Edges(index) => match right.edges.get(index) {
                Some(link) => {
                    if !self.reused.contains(&(false, link.var.clone())) {
                        self.edge(program, front, shadow, counter, link)?;
                    }
                    self.stage = Stage::Edges(index + 1);
                }
                None => self.stage = Stage::Assign(0),
            },
            Stage::Assign(index) => match program.rule.assignments.get(index) {
                Some(assignment) => {
                    let var = &assignment.var;
                    let value = self.values[index].clone();
                    if left.node(var).is_some() {
                        let id = image(&self.nodes, var);
                        if let Some(node) = shadow.node(&id) {
                            match node_effect(node, &assignment.property, value) {
                                Ok(Some(effect)) => {
                                    cost += shadow.degree(&id);
                                    self.emit(shadow, effect)?;
                                }
                                Ok(None) => {}
                                Err(()) => {
                                    self.ignored.insert(index);
                                }
                            }
                        }
                    } else if left.edge(var).is_some() {
                        let id = image(&self.edges, var);
                        let value = (value != Value::Null).then_some(value);
                        if shadow.edge(&id).is_some() && edge_property(shadow, &id, &assignment.property) != value {
                            self.emit(shadow, Effect::SetProperty { target: Target::Edge(id), property: assignment.property.clone(), value })?;
                        }
                    }
                    self.stage = Stage::Assign(index + 1);
                }
                None => return Ok(None),
            },
            Stage::Done => return Ok(None),
        }
        Ok(Some(cost + self.effects.len() - done))
    }

    fn holds(&self, program: &Program, var: &str, read: impl Fn(&str) -> Option<Value>) -> bool {
        let node = program.right.node(var).is_some();
        let wanted = program.rule.assignments.iter().zip(&self.values).filter(|(assignment, value)| assignment.var == var && !(node && ignores(&assignment.property, value)));
        wanted.into_iter().all(|(assignment, value)| read(&assignment.property).unwrap_or_default() == *value)
    }

    /// ♻️ One unit of looking for an ensured group; the smallest images win.
    fn reuse(&mut self, program: &Program, shadow: &PortGraph, index: usize, component: &Component, search: Option<Box<Reuse>>) -> Stage {
        let next = Stage::Reuse { index: index + 1, search: None };
        let injective = program.rule.strategy.injective;
        let pattern = &component.pattern;
        let mut search = match search {
            Some(search) => search,
            None => {
                let seeds: Vec<Option<String>> = pattern.nodes.iter().enumerate().map(|(own, node)| (own >= component.nodes.len()).then(|| self.nodes.get(&node.var).cloned()).flatten()).collect();
                if seeds.iter().enumerate().any(|(own, seed)| own >= component.nodes.len() && seed.is_none()) {
                    return next;
                }
                let mut matcher = Matcher::new(pattern, shadow, seeds, vec![None; pattern.edges.len()]);
                if injective {
                    let taken = |ids: &BTreeMap<String, String>, matched: &BTreeMap<String, String>| ids.values().cloned().chain(matched.values().cloned()).collect();
                    matcher.exclude(taken(&self.nodes, &self.current.nodes), taken(&self.edges, &self.current.edges));
                }
                Box::new(Reuse { matcher, best: None })
            }
        };
        let best = search.best.as_ref().map(|best| best.0.as_slice());
        match search.matcher.tick(pattern, shadow, injective, best) {
            Tick::Exhausted => {
                let Some((_, nodes, edges)) = search.best.take() else { return next };
                for (node, id) in pattern.nodes.iter().zip(nodes).take(component.nodes.len()) {
                    self.reused.insert((true, node.var.clone()));
                    self.nodes.extend(id.map(|id| (node.var.clone(), id)));
                }
                for (link, id) in pattern.edges.iter().zip(edges) {
                    self.reused.insert((false, link.var.clone()));
                    self.edges.extend(id.map(|id| (link.var.clone(), id)));
                }
                return next;
            }
            Tick::Found => {
                let (nodes, edges) = (&search.matcher.nodes, &search.matcher.edges);
                let nodes_hold = pattern.nodes.iter().zip(nodes).take(component.nodes.len()).all(|(node, id)| {
                    let found = id.as_ref().and_then(|id| shadow.node(id));
                    found.is_some_and(|found| self.holds(program, &node.var, |property| node_property(found, property)))
                });
                let edges_hold = pattern.edges.iter().zip(edges).all(|(link, id)| {
                    id.as_ref().is_some_and(|id| self.holds(program, &link.var, |property| edge_property(shadow, id, property)))
                });
                let key: Vec<String> = nodes.iter().chain(edges).flatten().cloned().collect();
                if nodes_hold && edges_hold && search.best.as_ref().is_none_or(|best| key < best.0) {
                    search.best = Some((key, nodes.clone(), edges.clone()));
                }
            }
            Tick::Working | Tick::Branch => {}
        }
        Stage::Reuse { index, search: Some(search) }
    }

    fn create_node(&mut self, program: &Program, front: &PortGraph, shadow: &mut PortGraph, counter: &mut u64, index: usize) -> Result<(), Diagnostic> {
        let (left, right) = (&program.left, &program.right);
        let pattern = &right.nodes[index];
        let id = fresh(counter, &pattern.var, |id| shadow.node(id).is_some());
        let position = right.nodes[..index].iter().filter(|node| left.node(&node.var).is_none()).count();
        let original = |var: &str| self.current.nodes.get(var).and_then(|id| front.node(id));
        let mut node = Node {
            id: id.clone(),
            kind: pattern.kind.clone().unwrap_or_default(),
            ports: pattern.ports.iter().map(|port| new_port(&port.id, port.kind.as_deref(), port.direction)).collect(),
            ..Node::default()
        };
        if let Some(replaced) = program.deleted_nodes.get(position).and_then(|&gone| original(&left.nodes[gone].var)) {
            (node.x, node.y, node.width, node.height) = (replaced.x, replaced.y, replaced.width, replaced.height);
        } else {
            let (mut x, mut y, count) = left.nodes.iter().filter_map(|node| original(&node.var)).fold((0.0, 0.0, 0_u32), |(x, y, count), node| (x + node.x, y + node.y, count + 1));
            if count > 0 {
                (x, y) = (x / f64::from(count), y / f64::from(count));
            }
            node.x = x + 80.0 * (position - program.deleted_nodes.len() + 1) as f64;
            node.y = y + 80.0;
        }
        for (at, (assignment, value)) in program.rule.assignments.iter().zip(&self.values).enumerate().filter(|(_, (assignment, _))| assignment.var == pattern.var) {
            if ignores(&assignment.property, value) {
                self.ignored.insert(at);
                continue;
            }
            match (assignment.property.as_str(), value) {
                ("name", Value::String(name)) => node.name.clone_from(name),
                ("x", Value::Number(number)) => node.x = *number,
                ("y", Value::Number(number)) => node.y = *number,
                ("width", Value::Number(number)) => node.width = *number,
                ("height", Value::Number(number)) => node.height = *number,
                (property, Value::Null) => {
                    node.properties.remove(property);
                }
                (property, value) => {
                    node.properties.insert(property.to_string(), value.clone());
                }
            }
        }
        self.nodes.insert(pattern.var.clone(), id);
        self.emit(shadow, Effect::CreateNode(node))
    }

    /// 🪡️ Where a right endpoint lands, inheriting the port the matched edge had on the same variable.
    fn endpoint(&self, program: &Program, link: &Link, side: usize, matched: Option<&(usize, [Endpoint; 2])>) -> Endpoint {
        let var = &program.right.nodes[link.ends[side]].var;
        let inherited = matched.and_then(|(before, ends)| {
            let old = &program.left.edges[*before];
            let from = [side, 1 - side].into_iter().find(|&at| &program.left.nodes[old.ends[at]].var == var)?;
            let port = ends[from].port.clone()?;
            let node = program.left.nodes[old.ends[from]].var.as_str();
            let removed = program.removed_ports.iter().any(|(index, ports)| program.left.nodes[*index].var == node && ports.contains(&port));
            (!removed).then_some(port)
        });
        Endpoint { node: self.nodes.get(var).cloned().unwrap_or_default(), port: link.ports[side].clone().or(inherited) }
    }

    /// 🔀️ Creates a right edge, or re-routes and re-kinds a preserved one.
    fn edge(&mut self, program: &Program, front: &PortGraph, shadow: &mut PortGraph, counter: &mut u64, link: &Link) -> Result<(), Diagnostic> {
        if let Some(before) = program.left.edge(&link.var) {
            let id = self.edges.get(&link.var).cloned().unwrap_or_default();
            let Some(old) = front.edge(&id) else { return Ok(()) };
            let pattern = &program.left.edges[before];
            let fits = [&old.source, &old.target].into_iter().enumerate().all(|(side, end)| {
                self.current.nodes.get(&program.left.nodes[pattern.ends[side]].var) == Some(&end.node) && pattern.ports[side].as_ref().is_none_or(|port| Some(port) == end.port.as_ref())
            });
            let ends = if fits { [old.source.clone(), old.target.clone()] } else { [old.target.clone(), old.source.clone()] };
            let matched = (before, ends);
            let (source, target) = (self.endpoint(program, link, 0, Some(&matched)), self.endpoint(program, link, 1, Some(&matched)));
            let kind = link.kind.clone().unwrap_or_else(|| old.kind.clone());
            let kept = source == old.source && target == old.target;
            let swapped = !link.directed && source == old.target && target == old.source;
            if shadow.edge(&id).is_some() && kind == old.kind && (kept || swapped) {
                return Ok(());
            }
            let (source, target) = if swapped { (target, source) } else { (source, target) };
            let properties = shadow.edge(&id).map_or_else(|| old.properties.clone(), |edge| edge.properties.clone());
            self.drop_edge(shadow, &id)?;
            return self.emit(shadow, Effect::CreateEdge(Edge { id, kind, source, target, properties }));
        }
        let (source, target) = (self.endpoint(program, link, 0, None), self.endpoint(program, link, 1, None));
        let id = fresh(counter, &link.var, |id| shadow.edge(id).is_some());
        let mut properties = Properties::new();
        for (assignment, value) in program.rule.assignments.iter().zip(&self.values).filter(|(assignment, _)| assignment.var == link.var) {
            if *value == Value::Null {
                properties.remove(&assignment.property);
            } else {
                properties.insert(assignment.property.clone(), value.clone());
            }
        }
        self.edges.insert(link.var.clone(), id.clone());
        self.emit(shadow, Effect::CreateEdge(Edge { id, kind: link.kind.clone().unwrap_or_default(), source, target, properties }))
    }
}

fn new_port(id: &str, kind: Option<&str>, direction: Option<PortDirection>) -> Port {
    Port { id: id.to_string(), kind: kind.unwrap_or_default().to_string(), direction: direction.unwrap_or_default(), properties: Properties::new() }
}

fn fresh(counter: &mut u64, var: &str, used: impl Fn(&str) -> bool) -> String {
    loop {
        *counter += 1;
        let id = format!("{var}-{counter}");
        if !used(&id) {
            return id;
        }
    }
}

/// 🙈️ Whether a node field cannot take the value, so the write is ignored.
fn ignores(property: &str, value: &Value) -> bool {
    match property {
        "name" => !matches!(value, Value::String(_)),
        "x" | "y" | "width" | "height" => !matches!(value, Value::Number(_)),
        _ => false,
    }
}

/// ✒️ The effect of writing to a preserved node: `None` when nothing changes, `Err` when a field cannot take the value.
fn node_effect(node: &Node, property: &str, value: Value) -> Result<Option<Effect>, ()> {
    if ignores(property, &value) {
        return Err(());
    }
    let id = node.id.clone();
    let effect = match (property, value) {
        ("name", Value::String(name)) => (name != node.name).then(|| Effect::Rename { node: id, name }),
        ("x", Value::Number(x)) => (x != node.x).then(|| Effect::Move { node: id, x, y: node.y }),
        ("y", Value::Number(y)) => (y != node.y).then(|| Effect::Move { node: id, x: node.x, y }),
        ("width", Value::Number(width)) => (width != node.width).then(|| Effect::Resize { node: id, width, height: node.height }),
        ("height", Value::Number(height)) => (height != node.height).then(|| Effect::Resize { node: id, width: node.width, height }),
        (property, value) => {
            let value = (value != Value::Null).then_some(value);
            (node.properties.get(property) != value.as_ref()).then(|| Effect::SetProperty { target: Target::Node(id), property: property.to_string(), value })
        }
    };
    Ok(effect)
}

/// 🪞️ How many of the latest earlier graphs with an equal hash a step is compared with.
const ALIKE: usize = 8;

struct Verification {
    start: usize,
    earlier: Vec<usize>,
    step: usize,
    effect: usize,
    isomorphism: Option<Isomorphism>,
    identical: bool,
}

/// 🔎️ A search whose matches are consumed one by one while a step is built.
struct Matching {
    search: Search,
    next: usize,
    application: Application,
}

enum State {
    Find(Box<Matching>),
    Apply(Box<Matching>),
    Rewind(Vec<usize>),
    Verify(Box<Verification>),
    Done(Outcome),
}

/// 🔄️ A resumable run of one rule on an owned graph.
pub struct Rewrite {
    program: Arc<Program>,
    front: PortGraph,
    shadow: Shadow,
    log: Log,
    seen: BTreeMap<(u64, usize, usize), Vec<usize>>,
    warnings: Vec<Diagnostic>,
    warned: BTreeSet<usize>,
    counter: u64,
    isomorphism_bound: Option<u32>,
    state: State,
}

impl Rewrite {
    /// 🆕️ Prepares a run; `selected` only matters for the `once` mode.
    ///
    /// # Errors
    /// Reports rule errors and unbound parameters.
    pub fn new(graph: PortGraph, rule: Rule, bindings: Properties, selected: Option<Match>) -> Result<Self, Vec<Diagnostic>> {
        let program = Program::new(rule, bindings)?;
        let strategy = program.rule.strategy;
        let state = match selected.filter(|_| strategy.mode == Mode::Once) {
            Some(selected) => Search::seeded(&program, &selected).map_or_else(|| State::Done(invalid_selection()), |search| State::Find(Box::new(Matching { search, next: 0, application: Application::new() }))),
            None => find(&program),
        };
        let state = if strategy.mode == Mode::Exhaustive && strategy.times == Some(0) { State::Done(Outcome::Completed) } else { state };
        let seen = BTreeMap::from([(key(&graph, program.counted), vec![0])]);
        let shadow = Shadow { graph: PortGraph::new(), copied: false, copy_node: None, copy_edge: None, at: Position::default() };
        Ok(Self { program, front: graph, shadow, log: Log { steps: Vec::new(), inverses: Vec::new() }, seen, warnings: Vec::new(), warned: BTreeSet::new(), counter: 0, isomorphism_bound: None, state })
    }

    /// 🎛️ Overrides how many units one isomorphism check may take before it gives up.
    pub fn set_isomorphism_bound(&mut self, units: u32) {
        self.isomorphism_bound = Some(units);
    }

    /// ⏩️ Works for about `budget` units.
    pub fn advance(&mut self, budget: u32) -> Progress {
        let mut left = budget as usize;
        while left > 0 && !matches!(self.state, State::Done(_)) {
            left = left.saturating_sub(self.tick());
        }
        match &self.state {
            State::Done(outcome) => Progress::Done(outcome.clone()),
            _ => Progress::Running { steps: self.log.steps.len() as u32, elements: self.front.len() as u32 },
        }
    }

    /// 🛑️ Ends the run and keeps the last committed graph.
    pub fn cancel(&mut self) {
        if !matches!(self.state, State::Done(_)) {
            self.state = State::Done(Outcome::Cancelled);
        }
    }

    /// 🖼️ The last committed graph.
    #[must_use]
    pub fn graph(&self) -> &PortGraph {
        &self.front
    }

    /// 🧾️ Committed steps in order.
    #[must_use]
    pub fn steps(&self) -> &[Step] {
        &self.log.steps
    }

    /// ⚠️ What a run ignored, each once.
    #[must_use]
    pub fn warnings(&self) -> &[Diagnostic] {
        &self.warnings
    }

    fn tick(&mut self) -> usize {
        let state = std::mem::replace(&mut self.state, State::Done(Outcome::Cancelled));
        match self.step(state) {
            Ok((state, cost)) => {
                self.state = state;
                cost
            }
            Err(problem) => {
                self.state = State::Done(Outcome::Refused(problem));
                1
            }
        }
    }

    fn step(&mut self, state: State) -> Result<(State, usize), Diagnostic> {
        let mode = self.program.rule.strategy.mode;
        Ok(match state {
            State::Find(mut matching) => {
                let ready = mode != Mode::All || matching.search.end.is_some();
                if ready && matching.search.end == Some(SearchEnd::Truncated) {
                    return Ok((State::Done(Outcome::MatchLimit), 1));
                }
                if ready && matching.next < matching.search.found.len() {
                    if !self.shadow.advance(&self.front, &self.log, self.log.steps.len())? {
                        return Ok((State::Find(matching), 1));
                    }
                    let found = matching.search.found[matching.next].clone();
                    matching.next += 1;
                    if matching.application.overlaps(&found) {
                        return Ok((State::Find(matching), 1));
                    }
                    matching.application.begin(found);
                    (State::Apply(matching), 1)
                } else if matching.search.end.is_none() {
                    matching.search.tick(&self.program, &self.front);
                    (State::Find(matching), 1)
                } else if matching.search.found.is_empty() && matching.search.is_seeded() {
                    (State::Done(invalid_selection()), 1)
                } else if matching.application.effects.is_empty() {
                    (State::Done(Outcome::Converged), 1)
                } else {
                    (self.commit(matching.application), 1)
                }
            }
            State::Apply(mut matching) => match matching.application.tick(&self.program, &self.front, &mut self.shadow.graph, &mut self.counter)? {
                Some(cost) => (State::Apply(matching), cost),
                None => {
                    let changed = matching.application.finish();
                    for index in std::mem::take(&mut matching.application.ignored) {
                        if self.warned.insert(index) {
                            let element = Some(self.program.rule.assignments[index].var.clone());
                            self.warnings.push(Diagnostic { code: DiagnosticCode::InvalidFieldValue, element, severity: Severity::Warning });
                        }
                    }
                    let next = if changed && mode != Mode::All { self.commit(matching.application) } else { State::Find(matching) };
                    (next, 1)
                }
            },
            State::Rewind(mut earlier) => {
                let Some(&start) = earlier.last() else { return Ok((find(&self.program), 1)) };
                if self.shadow.rewind(&self.log, start)? {
                    earlier.pop();
                    (State::Verify(Box::new(Verification { start, earlier, step: start, effect: 0, isomorphism: None, identical: true })), 1)
                } else {
                    (State::Rewind(earlier), 1)
                }
            }
            State::Verify(mut verification) => {
                let (next, cost) = self.verify(&mut verification);
                (next.unwrap_or(State::Verify(verification)), cost)
            }
            State::Done(outcome) => (State::Done(outcome), 1),
        })
    }

    fn commit(&mut self, application: Application) -> State {
        let strategy = self.program.rule.strategy;
        let limit = strategy.limits.elements as usize;
        if strategy.mode == Mode::Exhaustive && self.log.steps.len() >= strategy.limits.steps as usize {
            return State::Done(Outcome::StepLimit);
        }
        if self.shadow.graph.len() > limit && self.shadow.graph.len() > self.front.len() {
            return State::Done(Outcome::SizeLimit);
        }
        std::mem::swap(&mut self.front, &mut self.shadow.graph);
        self.shadow.at = Position { step: self.log.steps.len(), effect: 0 };
        self.log.steps.push(Step { matches: application.matches, effects: application.effects });
        self.log.inverses.push(application.inverses);
        if strategy.mode != Mode::Exhaustive {
            return State::Done(Outcome::Converged);
        }
        if strategy.times.is_some_and(|times| self.log.steps.len() >= times as usize) {
            return State::Done(Outcome::Completed);
        }
        let alike = self.seen.entry(key(&self.front, self.program.counted)).or_default();
        let earlier = alike[alike.len().saturating_sub(ALIKE)..].to_vec();
        alike.push(self.log.steps.len());
        State::Rewind(earlier)
    }

    fn verify(&mut self, verification: &mut Verification) -> (Option<State>, usize) {
        let end = self.log.steps.len();
        let counted = self.program.counted;
        let cycle = Outcome::Cycle { start: verification.start as u32, period: (end - verification.start) as u32 };
        if let Some(isomorphism) = &mut verification.isomorphism {
            let (answer, cost) = isomorphism.tick(&self.front, &self.shadow.graph);
            let next = answer.map(|same| if same { State::Done(cycle) } else { State::Rewind(std::mem::take(&mut verification.earlier)) });
            return (next, cost);
        }
        if verification.step == end {
            if verification.identical {
                return (Some(State::Done(cycle)), 1);
            }
            let size = self.front.len() as u32;
            let bound = self.isomorphism_bound.unwrap_or_else(|| size.saturating_mul(32).saturating_add(4096));
            verification.isomorphism = Some(Isomorphism::new(bound, counted));
            return (None, 1);
        }
        match self.log.steps[verification.step].effects.get(verification.effect) {
            Some(effect) => {
                let (front, back) = (&self.front, &self.shadow.graph);
                let node = |id: &str| match (front.node(id), back.node(id)) {
                    (Some(left), Some(right)) => same_node(left, right, counted),
                    (left, right) => left.is_none() && right.is_none(),
                };
                let same = match effect {
                    Effect::CreateNode(Node { id, .. }) | Effect::DeleteNode(id) => node(id),
                    Effect::CreateEdge(Edge { id, .. }) | Effect::DeleteEdge(id) | Effect::SetProperty { target: Target::Edge(id), .. } => front.edge(id) == back.edge(id),
                    Effect::SetProperty { target: Target::Node(id), .. }
                    | Effect::Rename { node: id, .. }
                    | Effect::Move { node: id, .. }
                    | Effect::Resize { node: id, .. }
                    | Effect::SetKind { node: id, .. }
                    | Effect::SetPorts { node: id, .. } => node(id),
                };
                verification.identical &= same;
                verification.effect += 1;
                if !same {
                    verification.step = end;
                }
            }
            None => {
                verification.step += 1;
                verification.effect = 0;
            }
        }
        (None, 1)
    }
}

fn key(graph: &PortGraph, counted: u8) -> (u64, usize, usize) {
    (graph.structural_hash(counted), graph.node_count(), graph.edge_count())
}

/// 🌅️ The search that opens a step; rules that may leave a match unchanged need every match, not just the first.
fn find(program: &Program) -> State {
    let strategy = program.rule.strategy;
    let search = match strategy.mode {
        Mode::All => Search::all(program, strategy.limits.matches as usize),
        _ if program.may_be_idle => Search::all(program, usize::MAX),
        _ => Search::first(program),
    };
    State::Find(Box::new(Matching { search, next: 0, application: Application::new() }))
}

fn invalid_selection() -> Outcome {
    Outcome::Refused(Diagnostic::error(DiagnosticCode::SelectedMatchInvalid, None))
}
