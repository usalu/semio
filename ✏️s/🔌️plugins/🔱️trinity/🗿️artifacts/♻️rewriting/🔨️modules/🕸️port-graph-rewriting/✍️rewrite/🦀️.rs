//! ✍️ A budgeted rule run that never exposes half a step.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::diagnose::{Diagnostic, DiagnosticCode};
use crate::graph::PortGraph;
use crate::isomorphism::Isomorphism;
use crate::model::{Edge, Effect, Endpoint, Match, Mode, Node, Port, PortDirection, Properties, Rule, Target, Value};
use crate::search::{admits, edge_property, node_property, Link, Program, Search, SearchEnd};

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
    Nodes { index: usize, cursor: Option<String> },
    Edges { index: usize, cursor: Option<String> },
    Assign(usize),
    Done,
}

struct Application {
    matches: Vec<Match>,
    index: usize,
    stage: Stage,
    nodes: BTreeMap<String, String>,
    edges: BTreeMap<String, String>,
    bound: BTreeSet<(bool, String)>,
    values: Vec<Value>,
    effects: Vec<Effect>,
    inverses: Vec<Effect>,
}

impl Application {
    fn new(matches: Vec<Match>) -> Self {
        let mut application =
            Self { matches, index: 0, stage: Stage::Done, nodes: BTreeMap::new(), edges: BTreeMap::new(), bound: BTreeSet::new(), values: Vec::new(), effects: Vec::new(), inverses: Vec::new() };
        application.begin();
        application
    }

    fn begin(&mut self) {
        let Some(found) = self.matches.get(self.index) else { return };
        self.nodes.clone_from(&found.nodes);
        self.edges.clone_from(&found.edges);
        self.bound = self.nodes.values().map(|id| (true, id.clone())).chain(self.edges.values().map(|id| (false, id.clone()))).collect();
        self.values.clear();
        self.stage = Stage::Evaluate(0);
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

    /// ⏱️ Does one unit of work and returns its cost; `None` once every match is applied.
    fn tick(&mut self, program: &Program, front: &PortGraph, shadow: &mut PortGraph, counter: &mut u64) -> Result<Option<usize>, Diagnostic> {
        let (left, right) = (&program.left, &program.right);
        let image = |ids: &BTreeMap<String, String>, var: &str| ids.get(var).cloned().unwrap_or_default();
        let done = self.effects.len();
        let mut cost = 1;
        match std::mem::replace(&mut self.stage, Stage::Done) {
            Stage::Evaluate(index) => match program.rule.assignments.get(index) {
                Some(assignment) => {
                    let lookup = |var: &str, property: &str| match left.node(var) {
                        Some(_) => node_property(front.node(&image(&self.nodes, var))?, property),
                        None => edge_property(front, &image(&self.edges, var), property),
                    };
                    let value = assignment.value.evaluate(&program.bindings, &lookup);
                    let value = value.and_then(|value| {
                        let fits = right.node(&assignment.var).is_none()
                            || match assignment.property.as_str() {
                                "name" => matches!(value, Value::String(_)),
                                "x" | "y" | "width" | "height" => matches!(value, Value::Number(_)),
                                _ => true,
                            };
                        if fits { Ok(value) } else { Err(DiagnosticCode::TypeMismatch) }
                    });
                    self.values.push(value.map_err(|code| Diagnostic::error(code, Some(assignment.var.clone())))?);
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
                None => self.stage = Stage::Nodes { index: 0, cursor: None },
            },
            Stage::Nodes { index, cursor } => match right.nodes.get(index) {
                Some(after) if left.node(&after.var).is_some() => self.stage = Stage::Nodes { index: index + 1, cursor: None },
                Some(after) if after.ensure => match shadow.next_node(after.kind.as_deref(), cursor.as_deref()).map(str::to_string) {
                    Some(id) => {
                        let taken = program.rule.strategy.injective && self.bound.contains(&(true, id.clone()));
                        let equal = !taken
                            && shadow.node(&id).is_some_and(|node| admits(after, node) && self.holds(program, &after.var, |property| node_property(node, property)));
                        if equal {
                            self.bound.insert((true, id.clone()));
                            self.nodes.insert(after.var.clone(), id);
                            self.stage = Stage::Nodes { index: index + 1, cursor: None };
                        } else {
                            self.stage = Stage::Nodes { index, cursor: Some(id) };
                        }
                    }
                    None => {
                        self.create_node(program, front, shadow, counter, index)?;
                        self.stage = Stage::Nodes { index: index + 1, cursor: None };
                    }
                },
                Some(_) => {
                    self.create_node(program, front, shadow, counter, index)?;
                    self.stage = Stage::Nodes { index: index + 1, cursor: None };
                }
                None => self.stage = Stage::Edges { index: 0, cursor: None },
            },
            Stage::Edges { index, cursor } => match right.edges.get(index) {
                Some(link) => self.stage = self.edge(program, front, shadow, counter, index, link, cursor)?,
                None => self.stage = Stage::Assign(0),
            },
            Stage::Assign(index) => match program.rule.assignments.get(index) {
                Some(assignment) => {
                    let var = &assignment.var;
                    if left.node(var).is_some() {
                        let id = image(&self.nodes, var);
                        if let Some(node) = shadow.node(&id) {
                            if node_property(node, &assignment.property).as_ref() != Some(&self.values[index]) {
                                let effect = node_effect(node, &assignment.property, self.values[index].clone());
                                cost += shadow.degree(&id);
                                self.emit(shadow, effect)?;
                            }
                        }
                    } else if left.edge(var).is_some() {
                        let id = image(&self.edges, var);
                        if edge_property(shadow, &id, &assignment.property).as_ref() != Some(&self.values[index]) {
                            let value = Some(self.values[index].clone());
                            self.emit(shadow, Effect::SetProperty { target: Target::Edge(id), property: assignment.property.clone(), value })?;
                        }
                    }
                    self.stage = Stage::Assign(index + 1);
                }
                None => {
                    self.index += 1;
                    self.begin();
                    if self.index >= self.matches.len() {
                        return Ok(None);
                    }
                }
            },
            Stage::Done => return Ok(None),
        }
        Ok(Some(cost + self.effects.len() - done))
    }

    fn holds(&self, program: &Program, var: &str, read: impl Fn(&str) -> Option<Value>) -> bool {
        program.rule.assignments.iter().zip(&self.values).filter(|(assignment, _)| assignment.var == var).all(|(assignment, value)| read(&assignment.property).as_ref() == Some(value))
    }

    fn create_node(&mut self, program: &Program, front: &PortGraph, shadow: &mut PortGraph, counter: &mut u64, index: usize) -> Result<(), Diagnostic> {
        let (left, right) = (&program.left, &program.right);
        let pattern = &right.nodes[index];
        let id = fresh(counter, &pattern.var, |id| shadow.node(id).is_some());
        let position = right.nodes[..index].iter().filter(|node| left.node(&node.var).is_none()).count();
        let matched = &self.matches[self.index];
        let original = |var: &str| matched.nodes.get(var).and_then(|id| front.node(id));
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
        for (assignment, value) in program.rule.assignments.iter().zip(&self.values).filter(|(assignment, _)| assignment.var == pattern.var) {
            match (assignment.property.as_str(), value) {
                ("name", Value::String(name)) => node.name.clone_from(name),
                ("x", Value::Number(number)) => node.x = *number,
                ("y", Value::Number(number)) => node.y = *number,
                ("width", Value::Number(number)) => node.width = *number,
                ("height", Value::Number(number)) => node.height = *number,
                (property, value) => {
                    node.properties.insert(property.to_string(), value.clone());
                }
            }
        }
        self.bound.insert((true, id.clone()));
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

    #[allow(clippy::too_many_arguments)]
    fn edge(&mut self, program: &Program, front: &PortGraph, shadow: &mut PortGraph, counter: &mut u64, index: usize, link: &Link, cursor: Option<String>) -> Result<Stage, Diagnostic> {
        let next = Stage::Edges { index: index + 1, cursor: None };
        if let Some(before) = program.left.edge(&link.var) {
            let id = self.edges.get(&link.var).cloned().unwrap_or_default();
            let Some(old) = front.edge(&id) else { return Ok(next) };
            let pattern = &program.left.edges[before];
            let original = &self.matches[self.index];
            let fits = [&old.source, &old.target].into_iter().enumerate().all(|(side, end)| {
                original.nodes.get(&program.left.nodes[pattern.ends[side]].var) == Some(&end.node) && pattern.ports[side].as_ref().is_none_or(|port| Some(port) == end.port.as_ref())
            });
            let ends = if fits { [old.source.clone(), old.target.clone()] } else { [old.target.clone(), old.source.clone()] };
            let matched = (before, ends);
            let (source, target) = (self.endpoint(program, link, 0, Some(&matched)), self.endpoint(program, link, 1, Some(&matched)));
            let kind = link.kind.clone().unwrap_or_else(|| old.kind.clone());
            let kept = source == old.source && target == old.target;
            let swapped = !link.directed && source == old.target && target == old.source;
            if shadow.edge(&id).is_some() && kind == old.kind && (kept || swapped) {
                return Ok(next);
            }
            let (source, target) = if swapped { (target, source) } else { (source, target) };
            let properties = old.properties.clone();
            self.drop_edge(shadow, &id)?;
            self.emit(shadow, Effect::CreateEdge(Edge { id, kind, source, target, properties }))?;
            return Ok(next);
        }
        let (source, target) = (self.endpoint(program, link, 0, None), self.endpoint(program, link, 1, None));
        if link.ensure {
            let mut pairs = vec![(&source, &target, 0, 1)];
            if !link.directed {
                pairs.push((&target, &source, 1, 0));
            }
            let after = cursor.as_ref().map(|edge| (target.node.clone(), edge.clone())).unwrap_or_else(|| (target.node.clone(), String::new()));
            let candidate = shadow.next_link(&source.node, None, Some(&after)).filter(|(other, _)| *other == target.node).map(|(_, edge)| edge.to_string());
            if let Some(id) = candidate {
                let taken = program.rule.strategy.injective && self.bound.contains(&(false, id.clone()));
                let equal = !taken
                    && shadow.edge(&id).is_some_and(|edge| {
                        link.kind.as_ref().is_none_or(|kind| kind == &edge.kind)
                            && pairs.iter().any(|&(from, to, first, second)| {
                                edge.source.node == from.node
                                    && edge.target.node == to.node
                                    && link.ports[first].as_ref().is_none_or(|port| Some(port) == edge.source.port.as_ref())
                                    && link.ports[second].as_ref().is_none_or(|port| Some(port) == edge.target.port.as_ref())
                            })
                    })
                    && self.holds(program, &link.var, |property| edge_property(shadow, &id, property));
                if equal {
                    self.bound.insert((false, id.clone()));
                    self.edges.insert(link.var.clone(), id);
                    return Ok(next);
                }
                return Ok(Stage::Edges { index, cursor: Some(id) });
            }
        }
        let id = fresh(counter, &link.var, |id| shadow.edge(id).is_some());
        let mut properties = Properties::new();
        for (assignment, value) in program.rule.assignments.iter().zip(&self.values).filter(|(assignment, _)| assignment.var == link.var) {
            properties.insert(assignment.property.clone(), value.clone());
        }
        self.bound.insert((false, id.clone()));
        self.edges.insert(link.var.clone(), id.clone());
        self.emit(shadow, Effect::CreateEdge(Edge { id, kind: link.kind.clone().unwrap_or_default(), source, target, properties }))?;
        Ok(next)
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

fn node_effect(node: &Node, property: &str, value: Value) -> Effect {
    let id = node.id.clone();
    match (property, value) {
        ("name", Value::String(name)) => Effect::Rename { node: id, name },
        ("x", Value::Number(x)) => Effect::Move { node: id, x, y: node.y },
        ("y", Value::Number(y)) => Effect::Move { node: id, x: node.x, y },
        ("width", Value::Number(width)) => Effect::Resize { node: id, width, height: node.height },
        ("height", Value::Number(height)) => Effect::Resize { node: id, width: node.width, height },
        (property, value) => Effect::SetProperty { target: Target::Node(id), property: property.to_string(), value: Some(value) },
    }
}

struct Selection {
    matches: Vec<Match>,
    next: usize,
    used: BTreeSet<(bool, String)>,
    kept: Vec<Match>,
}

struct Verification {
    start: usize,
    step: usize,
    effect: usize,
    isomorphism: Option<Isomorphism>,
    identical: bool,
}

enum State {
    Find(Box<Search>),
    Select(Selection),
    Prepare(Vec<Match>),
    Apply(Box<Application>),
    Rewind(usize),
    Verify(Box<Verification>),
    Done(Outcome),
}

/// 🔄️ A resumable run of one rule on an owned graph.
pub struct Rewrite {
    program: Arc<Program>,
    front: PortGraph,
    shadow: Shadow,
    log: Log,
    seen: BTreeMap<(u64, usize, usize), usize>,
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
            Some(selected) => Search::seeded(&program, &selected).map_or_else(|| State::Done(invalid_selection()), |search| State::Find(Box::new(search))),
            None if strategy.mode == Mode::All => State::Find(Box::new(Search::all(&program, strategy.limits.matches as usize))),
            None => State::Find(Box::new(Search::first(&program))),
        };
        let seen = BTreeMap::from([((graph.structural_hash(), graph.node_count(), graph.edge_count()), 0)]);
        let shadow = Shadow { graph: PortGraph::new(), copied: false, copy_node: None, copy_edge: None, at: Position::default() };
        Ok(Self { program, front: graph, shadow, log: Log { steps: Vec::new(), inverses: Vec::new() }, seen, counter: 0, isomorphism_bound: None, state })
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
        let limits = self.program.rule.strategy.limits;
        let mode = self.program.rule.strategy.mode;
        Ok(match state {
            State::Find(mut search) => {
                search.tick(&self.program, &self.front);
                let Some(end) = search.end else { return Ok((State::Find(search), 1)) };
                let next = if end == SearchEnd::Truncated {
                    State::Done(Outcome::MatchLimit)
                } else if search.found.is_empty() {
                    State::Done(if search.is_seeded() { invalid_selection() } else { Outcome::Converged })
                } else if mode == Mode::Exhaustive && self.log.steps.len() >= limits.steps as usize {
                    State::Done(Outcome::StepLimit)
                } else if mode == Mode::All {
                    State::Select(Selection { matches: search.found, next: 0, used: BTreeSet::new(), kept: Vec::new() })
                } else {
                    State::Prepare(search.found)
                };
                (next, 1)
            }
            State::Select(mut selection) => {
                let Some(found) = selection.matches.get(selection.next) else { return Ok((State::Prepare(selection.kept), 1)) };
                let images: Vec<_> = found.nodes.values().map(|id| (true, id.clone())).chain(found.edges.values().map(|id| (false, id.clone()))).collect();
                if images.iter().all(|image| !selection.used.contains(image)) {
                    selection.used.extend(images);
                    selection.kept.push(found.clone());
                }
                selection.next += 1;
                (State::Select(selection), 1)
            }
            State::Prepare(matches) => {
                if self.shadow.advance(&self.front, &self.log, self.log.steps.len())? {
                    (State::Apply(Box::new(Application::new(matches))), 1)
                } else {
                    (State::Prepare(matches), 1)
                }
            }
            State::Apply(mut application) => match application.tick(&self.program, &self.front, &mut self.shadow.graph, &mut self.counter)? {
                Some(cost) => (State::Apply(application), cost),
                None => (self.commit(*application), 1),
            },
            State::Rewind(start) => {
                if self.shadow.rewind(&self.log, start)? {
                    (State::Verify(Box::new(Verification { start, step: start, effect: 0, isomorphism: None, identical: true })), 1)
                } else {
                    (State::Rewind(start), 1)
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
        let limit = self.program.rule.strategy.limits.elements as usize;
        if self.shadow.graph.len() > limit && self.shadow.graph.len() > self.front.len() {
            return State::Done(Outcome::SizeLimit);
        }
        std::mem::swap(&mut self.front, &mut self.shadow.graph);
        self.shadow.at = Position { step: self.log.steps.len(), effect: 0 };
        self.log.steps.push(Step { matches: application.matches, effects: application.effects });
        self.log.inverses.push(application.inverses);
        if self.program.rule.strategy.mode != Mode::Exhaustive {
            return State::Done(Outcome::Converged);
        }
        let key = (self.front.structural_hash(), self.front.node_count(), self.front.edge_count());
        match self.seen.insert(key, self.log.steps.len()) {
            Some(start) => State::Rewind(start),
            None => State::Find(Box::new(Search::first(&self.program))),
        }
    }

    fn verify(&mut self, verification: &mut Verification) -> (Option<State>, usize) {
        let end = self.log.steps.len();
        let cycle = Outcome::Cycle { start: verification.start as u32, period: (end - verification.start) as u32 };
        if let Some(isomorphism) = &mut verification.isomorphism {
            let (answer, cost) = isomorphism.tick(&self.front, &self.shadow.graph);
            let next = answer.map(|same| if same { State::Done(cycle) } else { State::Find(Box::new(Search::first(&self.program))) });
            return (next, cost);
        }
        if verification.step == end {
            if verification.identical {
                return (Some(State::Done(cycle)), 1);
            }
            let size = self.front.len() as u32;
            let bound = self.isomorphism_bound.unwrap_or_else(|| size.saturating_mul(32).saturating_add(4096));
            verification.isomorphism = Some(Isomorphism::new(bound));
            return (None, 1);
        }
        match self.log.steps[verification.step].effects.get(verification.effect) {
            Some(effect) => {
                let (front, back) = (&self.front, &self.shadow.graph);
                let same = match effect {
                    Effect::CreateNode(Node { id, .. }) | Effect::DeleteNode(id) => front.node(id) == back.node(id),
                    Effect::CreateEdge(Edge { id, .. }) | Effect::DeleteEdge(id) | Effect::SetProperty { target: Target::Edge(id), .. } => front.edge(id) == back.edge(id),
                    Effect::SetProperty { target: Target::Node(id), .. }
                    | Effect::Rename { node: id, .. }
                    | Effect::Move { node: id, .. }
                    | Effect::Resize { node: id, .. }
                    | Effect::SetKind { node: id, .. }
                    | Effect::SetPorts { node: id, .. } => front.node(id) == back.node(id),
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

fn invalid_selection() -> Outcome {
    Outcome::Refused(Diagnostic::error(DiagnosticCode::SelectedMatchInvalid, None))
}
