//! ✍️ A budgeted rule run that never exposes half a step.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::diagnose::{Diagnostic, DiagnosticCode, Severity};
use crate::expression::Expression;
use crate::graph::PortGraph;
use crate::isomorphism::{same_node, Isomorphism};
use crate::model::{Domain, Edge, Effect, Match, Mode, Node, Port, PortDirection, Properties, Rule, Target, Value};
use crate::search::{ignores, edge_property, Binding, Link, Program, Reuse, Search, SearchEnd};

/// 🔂️ One committed step: the applied matches and their effects in order.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::RetireOwned)]
pub struct Step {
    pub matches: Vec<Match>,
    pub effects: Vec<Effect>,
}

/// 🔗️ One preview-owned step shared without exposing its raw Arc.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedStep(Arc<Step>);

impl SharedStep {
    pub fn new(step: Step) -> Self { Self(Arc::new(step)) }
}

impl std::ops::Deref for SharedStep {
    type Target = Step;
    fn deref(&self) -> &Step { &self.0 }
}

impl semio_framework_value::retirement::RetireOwned for SharedStep {
    type RetirementCursor = semio_framework_value::retirement::arc_custody::ArcLeaseRetirement<Step>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::arc_custody::ArcLeaseRetirement::lease(self.0) }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self::RetirementCursor>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { <Step as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
}

/// 🏆️ Why a run ended.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value_derive::RetireOwned)]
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
    Evaluate,
    DeleteEdges(usize),
    Dangling(usize),
    Ports { entry: usize, port: usize },
    DeleteNodes(usize),
    Preserve(usize),
    Reuse { index: usize, search: Option<Box<Reuse>> },
    Nodes(usize),
    Edges(usize),
    Assign(usize),
    Resolve,
    Revert,
    Done,
}

/// 🤼️ What the kept matches of a step use and change, so a later one can be told apart from them.
#[derive(Default)]
struct Claims {
    used: BTreeSet<(bool, String)>,
    changed: BTreeSet<(bool, String)>,
    ports: BTreeSet<(String, String)>,
    free: BTreeSet<(String, String)>,
    attached: BTreeSet<(String, String)>,
}

impl Claims {
    fn images(found: &Match) -> impl Iterator<Item = (bool, String)> + '_ {
        found.nodes.values().map(|id| (true, id.clone())).chain(found.edges.values().map(|id| (false, id.clone())))
    }

    /// 🔌️ The ports the left side of a match names, and those it needs free.
    fn declared(program: &Program, found: &Match) -> (Vec<(String, String)>, Vec<(String, String)>) {
        let (mut ports, mut free) = (Vec::new(), Vec::new());
        for pattern in &program.left.nodes {
            let Some(node) = found.nodes.get(&pattern.var) else { continue };
            for port in &pattern.ports {
                let entry = (node.clone(), Program::port(&found.ports, &pattern.var, &port.id).to_string());
                if port.free {
                    free.push(entry.clone());
                }
                ports.push(entry);
            }
        }
        (ports, free)
    }

    fn written(effect: &Effect) -> Option<(bool, &String)> {
        match effect {
            Effect::CreateNode(_) | Effect::CreateEdge(_) => None,
            Effect::DeleteEdge(id) | Effect::SetProperty { target: Target::Edge(id), .. } => Some((false, id)),
            Effect::DeleteNode(id)
            | Effect::SetProperty { target: Target::Node(id), .. }
            | Effect::Rename { node: id, .. }
            | Effect::Move { node: id, .. }
            | Effect::Resize { node: id, .. }
            | Effect::SetKind { node: id, .. }
            | Effect::SetPorts { node: id, .. } => Some((true, id)),
        }
    }

    fn attaches(effects: &[Effect]) -> impl Iterator<Item = (String, String)> + '_ {
        effects
            .iter()
            .filter_map(|effect| match effect {
                Effect::CreateEdge(edge) => Some(edge),
                _ => None,
            })
            .flat_map(|edge| [&edge.source, &edge.target])
            .filter_map(|end| Some((end.node.clone(), end.port.clone()?)))
    }

    /// 🚦️ Whether a match cannot even be tried next to the kept ones.
    fn blocks(&self, program: &Program, found: &Match) -> bool {
        let exclusive = program.domain.as_ref().is_some_and(|domain| domain.exclusive_ports);
        let (ports, free) = Self::declared(program, found);
        Self::images(found).any(|image| self.changed.contains(&image)) || (exclusive && ports.iter().any(|port| self.ports.contains(port))) || free.iter().any(|port| self.attached.contains(port))
    }

    /// 💥️ Whether what a match did changes something the kept ones use or takes a port of theirs.
    fn clashes(&self, program: &Program, effects: &[Effect]) -> bool {
        let exclusive = program.domain.as_ref().is_some_and(|domain| domain.exclusive_ports);
        effects.iter().filter_map(Self::written).any(|(node, id)| {
            let element = (node, id.clone());
            self.used.contains(&element) || self.changed.contains(&element)
        }) || Self::attaches(effects).any(|port| self.free.contains(&port) || (exclusive && self.ports.contains(&port)))
    }

    fn keep(&mut self, program: &Program, binding: &Binding, effects: &[Effect]) {
        let (ports, free) = Self::declared(program, &binding.current);
        self.used.extend(Self::images(&binding.current));
        self.used.extend(binding.reused.iter().filter_map(|(node, var)| {
            let ids = if *node { &binding.nodes } else { &binding.edges };
            Some((*node, ids.get(var)?.clone()))
        }));
        self.ports.extend(ports);
        self.free.extend(free);
        for effect in effects {
            match effect {
                Effect::CreateNode(node) => self.changed.insert((true, node.id.clone())),
                Effect::CreateEdge(edge) => self.changed.insert((false, edge.id.clone())),
                effect => Self::written(effect).is_some_and(|(node, id)| self.changed.insert((node, id.clone()))),
            };
        }
        for port in Self::attaches(effects) {
            self.ports.insert(port.clone());
            self.attached.insert(port);
        }
    }
}

/// 🧱️ One step being built: the applied matches, their effects and the state of the match at hand.
struct Application {
    matches: Vec<Match>,
    claims: Claims,
    effects: Vec<Effect>,
    inverses: Vec<Effect>,
    ignored: BTreeSet<usize>,
    binding: Binding,
    before: usize,
    counter: u64,
    stage: Stage,
}

impl Application {
    fn new() -> Self {
        Self { matches: Vec::new(), claims: Claims::default(), effects: Vec::new(), inverses: Vec::new(), ignored: BTreeSet::new(), binding: Binding::default(), before: 0, counter: 0, stage: Stage::Done }
    }

    fn begin(&mut self, found: Match, counter: u64) {
        self.binding = Binding::new(found);
        self.before = self.effects.len();
        self.counter = counter;
        self.stage = Stage::Evaluate;
    }

    /// 🏷️ Records the finished match when it changed something.
    fn finish(&mut self, program: &Program) -> bool {
        let changed = self.effects.len() > self.before;
        if changed {
            if program.rule.strategy.mode == Mode::All {
                self.claims.keep(program, &self.binding, &self.effects[self.before..]);
            }
            self.matches.push(std::mem::take(&mut self.binding.current));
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
            Stage::Evaluate => self.stage = if self.binding.evaluate(program, front) { Stage::Evaluate } else { Stage::DeleteEdges(0) },
            Stage::DeleteEdges(index) => match program.deleted_edges.get(index) {
                Some(&edge) => {
                    self.drop_edge(shadow, &image(&self.binding.edges, &left.edges[edge].var))?;
                    self.stage = Stage::DeleteEdges(index + 1);
                }
                None => self.stage = Stage::Dangling(0),
            },
            Stage::Dangling(index) => match program.deleted_nodes.get(index) {
                Some(&node) => {
                    let id = image(&self.binding.nodes, &left.nodes[node].var);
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
                        let var = &left.nodes[*node].var;
                        let id = image(&self.binding.nodes, var);
                        let name = Program::port(&self.binding.current.ports, var, name);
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
                    let id = image(&self.binding.nodes, &left.nodes[node].var);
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
                        let id = image(&self.binding.nodes, &after.var);
                        let node = shadow.node(&id).cloned().ok_or_else(|| Diagnostic::error(DiagnosticCode::UnknownElement, Some(id.clone())))?;
                        if let Some(kind) = after.kind.as_ref().filter(|kind| **kind != node.kind) {
                            cost += shadow.degree(&id);
                            self.emit(shadow, Effect::SetKind { node: id.clone(), kind: kind.clone() })?;
                        }
                        let bound = |name: &str| Program::port(&self.binding.current.ports, &after.var, name).to_string();
                        let kept: Vec<String> = after.ports.iter().map(|port| bound(&port.id)).collect();
                        let matched: Vec<String> = left.nodes[before].ports.iter().map(|port| bound(&port.id)).collect();
                        let mut ports = node.ports.clone();
                        ports.retain(|port| kept.contains(&port.id) || !matched.contains(&port.id));
                        for (wanted, id) in after.ports.iter().zip(&kept) {
                            match ports.iter_mut().find(|port| &port.id == id) {
                                Some(port) => {
                                    wanted.kind.iter().for_each(|kind| port.kind.clone_from(kind));
                                    wanted.direction.iter().for_each(|&direction| port.direction = direction);
                                }
                                None => ports.push(new_port(id, wanted.kind.as_deref(), wanted.direction)),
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
                Some(component) => {
                    let search = self.binding.reuse(program, shadow, component, search);
                    self.stage = Stage::Reuse { index: index + usize::from(search.is_none()), search };
                }
                None => self.stage = Stage::Nodes(0),
            },
            Stage::Nodes(index) => match right.nodes.get(index) {
                Some(after) => {
                    if left.node(&after.var).is_none() && !self.binding.nodes.contains_key(&after.var) {
                        self.create_node(program, front, shadow, counter, index)?;
                    }
                    self.stage = Stage::Nodes(index + 1);
                }
                None => self.stage = Stage::Edges(0),
            },
            Stage::Edges(index) => match right.edges.get(index) {
                Some(link) => {
                    if !self.binding.reused.contains(&(false, link.var.clone())) {
                        self.edge(program, front, shadow, counter, link)?;
                    }
                    self.stage = Stage::Edges(index + 1);
                }
                None => self.stage = Stage::Assign(0),
            },
            Stage::Assign(index) => match program.rule.assignments.get(index) {
                Some(assignment) => {
                    let var = &assignment.var;
                    let value = self.binding.values[index].clone();
                    if left.node(var).is_some() {
                        let id = image(&self.binding.nodes, var);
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
                        let id = image(&self.binding.edges, var);
                        let value = (value != Value::Null).then_some(value);
                        if shadow.edge(&id).is_some() && edge_property(shadow, &id, &assignment.property) != value {
                            self.emit(shadow, Effect::SetProperty { target: Target::Edge(id), property: assignment.property.clone(), value })?;
                        }
                    }
                    self.stage = Stage::Assign(index + 1);
                }
                None => self.stage = Stage::Resolve,
            },
            Stage::Resolve => {
                let effects = &self.effects[self.before..];
                if program.rule.strategy.mode != Mode::All || !self.claims.clashes(program, effects) {
                    return Ok(None);
                }
                cost += effects.len();
                self.stage = Stage::Revert;
            }
            Stage::Revert => {
                if self.effects.len() == self.before {
                    *counter = self.counter;
                    self.ignored.clear();
                    return Ok(None);
                }
                self.effects.pop();
                if let Some(inverse) = self.inverses.pop() {
                    if let Effect::SetProperty { target: Target::Node(id), .. } | Effect::Rename { node: id, .. } | Effect::Move { node: id, .. } | Effect::Resize { node: id, .. } | Effect::SetKind { node: id, .. } | Effect::SetPorts { node: id, .. } = &inverse {
                        cost += shadow.degree(id);
                    }
                    shadow.apply(&inverse)?;
                }
                self.stage = Stage::Revert;
                return Ok(Some(cost));
            }
            Stage::Done => return Ok(None),
        }
        Ok(Some(cost + self.effects.len().saturating_sub(done)))
    }

    fn create_node(&mut self, program: &Program, front: &PortGraph, shadow: &mut PortGraph, counter: &mut u64, index: usize) -> Result<(), Diagnostic> {
        let (left, right) = (&program.left, &program.right);
        let pattern = &right.nodes[index];
        let id = fresh(counter, &pattern.var, |id| shadow.node(id).is_some());
        let position = right.nodes[..index].iter().filter(|node| left.node(&node.var).is_none()).count();
        let original = |var: &str| self.binding.current.nodes.get(var).and_then(|id| front.node(id));
        let kind = pattern.kind.clone().unwrap_or_default();
        let template = program.domain.as_ref().and_then(|domain| domain.nodes.get(&kind));
        let mut ports = template.map(|template| template.ports.clone()).unwrap_or_default();
        for wanted in &pattern.ports {
            match ports.iter_mut().find(|port| port.id == wanted.id) {
                Some(port) => {
                    wanted.kind.iter().for_each(|kind| port.kind.clone_from(kind));
                    wanted.direction.iter().for_each(|&direction| port.direction = direction);
                }
                None => ports.push(new_port(&wanted.id, wanted.kind.as_deref(), wanted.direction)),
            }
        }
        let properties = template.map(|template| template.properties.clone()).unwrap_or_default();
        let mut node = Node { id: id.clone(), kind, ports, properties, ..Node::default() };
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
        if let Some((offset, anchor)) = pattern.offset.as_ref().and_then(|offset| original(&offset.from).map(|anchor| (offset, anchor))) {
            (node.x, node.y) = (anchor.x + offset.x, anchor.y + offset.y);
        }
        if let Some(template) = template {
            (node.width, node.height) = (template.width, template.height);
        }
        if pattern.offset.as_ref().is_some_and(|offset| original(&offset.from).is_some()) {
            node.y = free_height(&node, shadow);
        }
        for (at, (assignment, value)) in program.rule.assignments.iter().zip(&self.binding.values).enumerate().filter(|(_, (assignment, _))| assignment.var == pattern.var) {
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
        self.binding.nodes.insert(pattern.var.clone(), id);
        self.emit(shadow, Effect::CreateNode(node))
    }

    /// 🔀️ Creates a right edge, or re-routes and re-kinds a preserved one.
    fn edge(&mut self, program: &Program, front: &PortGraph, shadow: &mut PortGraph, counter: &mut u64, link: &Link) -> Result<(), Diagnostic> {
        if let Some(before) = program.left.edge(&link.var) {
            let id = self.binding.edges.get(&link.var).cloned().unwrap_or_default();
            let Some(old) = front.edge(&id) else { return Ok(()) };
            let matched = (before, program.oriented(before, old, &self.binding.current));
            let [source, target] = [0, 1].map(|side| program.endpoint(link, side, &self.binding.nodes, &self.binding.current, Some(&matched)));
            let kind = link.kind.clone().unwrap_or_else(|| old.kind.clone());
            let kept = source == old.source && target == old.target;
            let swapped = !link.directed && source == old.target && target == old.source;
            if shadow.edge(&id).is_some() && kind == old.kind && (kept || swapped) {
                return Ok(());
            }
            let (source, target) = if swapped { (target, source) } else { (source, target) };
            let current = shadow.edge(&id).unwrap_or(old);
            let (label, origin, properties) = (current.label.clone(), current.origin.clone(), current.properties.clone());
            self.drop_edge(shadow, &id)?;
            return self.emit(shadow, Effect::CreateEdge(Edge { id, label, origin, kind, source, target, properties }));
        }
        let [source, target] = [0, 1].map(|side| program.endpoint(link, side, &self.binding.nodes, &self.binding.current, None));
        let id = fresh(counter, &link.var, |id| shadow.edge(id).is_some());
        let mut properties = Properties::new();
        for (assignment, value) in program.rule.assignments.iter().zip(&self.binding.values).filter(|(assignment, _)| assignment.var == link.var) {
            if *value == Value::Null {
                properties.remove(&assignment.property);
            } else {
                properties.insert(assignment.property.clone(), value.clone());
            }
        }
        self.binding.edges.insert(link.var.clone(), id.clone());
        self.emit(shadow, Effect::CreateEdge(Edge { id, kind: link.kind.clone().unwrap_or_default(), source, target, properties, ..Edge::default() }))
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

/// 🔭️ One property an expression reads of the elements a variable may stand for.
#[derive(PartialEq)]
struct Read {
    var: String,
    node: bool,
    port: bool,
    kind: Option<String>,
    property: String,
}

/// 📚️ The properties a rule reads that are not built in.
fn reads(rule: &Rule) -> Vec<Read> {
    let mut found: Vec<Read> = Vec::new();
    let plain = rule.condition.iter().chain(rule.assignments.iter().map(|assignment| &assignment.value)).map(|expression| (expression, None));
    let grouped = rule.forbidden.iter().filter_map(|forbidden| Some((forbidden.condition.as_ref()?, Some(&forbidden.pattern))));
    for (expression, own) in plain.chain(grouped) {
        expression.walk(&mut |part| {
            let (var, property, port) = match part {
                Expression::Property { var, property } => (var, property, false),
                Expression::PortProperty { var, property, .. } => (var, property, true),
                _ => return,
            };
            let sides = || std::iter::once(&rule.left).chain(own);
            let node = sides().flat_map(|side| &side.nodes).find(|node| &node.var == var).map(|node| (true, node.kind.clone()));
            let edge = || sides().flat_map(|side| &side.edges).find(|edge| &edge.var == var).map(|edge| (false, edge.kind.clone()));
            let Some((node, kind)) = node.or_else(edge) else { return };
            let built_in: &[&str] = match (port, node) {
                (true, _) => &["id", "kind", "direction"],
                (false, true) => &["id", "kind", "name", "x", "y", "width", "height"],
                (false, false) => &["id", "kind"],
            };
            let read = Read { var: var.clone(), node, port, kind, property: property.clone() };
            if !built_in.contains(&property.as_str()) && !found.contains(&read) {
                found.push(read);
            }
        });
    }
    found
}

/// 🧐️ The budgeted look, before the first step, for properties no element of the right kind has.
struct Survey {
    reads: Vec<Read>,
    at: usize,
    cursor: Option<String>,
    next: State,
}

impl Read {
    fn templated(&self, domain: Option<&Domain>) -> bool {
        self.node
            && domain.is_some_and(|domain| {
                domain.nodes.iter().filter(|(kind, _)| self.kind.as_ref().is_none_or(|wanted| wanted == *kind)).any(|(_, template)| {
                    if self.port { template.ports.iter().any(|port| port.properties.contains_key(&self.property)) } else { template.properties.contains_key(&self.property) }
                })
            })
    }

    /// 👀️ Looks at one element after the cursor: whether it has the property, or `None` past the last.
    fn look(&self, graph: &PortGraph, cursor: &mut Option<String>) -> Option<bool> {
        if self.node {
            let id = graph.next_node(self.kind.as_deref(), cursor.as_deref())?.to_string();
            let node = graph.node(&id)?;
            let has = if self.port { node.ports.iter().any(|port| port.properties.contains_key(&self.property)) } else { node.properties.contains_key(&self.property) };
            *cursor = Some(id);
            Some(has)
        } else {
            let edge = graph.next_edge(cursor.as_deref())?;
            *cursor = Some(edge.id.clone());
            Some(!self.port && self.kind.as_ref().is_none_or(|kind| kind == &edge.kind) && edge.properties.contains_key(&self.property))
        }
    }
}

/// 🔎️ A search whose matches are consumed one by one while a step is built.
struct Matching {
    search: Search,
    next: usize,
    application: Application,
}

enum State {
    Survey(Box<Survey>),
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
        let state = State::Survey(Box::new(Survey { reads: reads(&program.rule), at: 0, cursor: None, next: state }));
        Ok(Self { program, front: graph, shadow, log: Log { steps: Vec::new(), inverses: Vec::new() }, seen, warnings: Vec::new(), warned: BTreeSet::new(), counter: 0, isomorphism_bound: None, state })
    }

    /// 🏛️ Gives created nodes their templates and leaves out matches the domain does not admit; set before the first `advance`.
    #[must_use]
    pub fn with_domain(mut self, domain: Domain) -> Self {
        if let Some(program) = Arc::get_mut(&mut self.program) {
            program.domain = Some(domain);
        }
        self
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
            State::Survey(mut survey) => {
                let Some(read) = survey.reads.get(survey.at) else { return Ok((survey.next, 1)) };
                let found = if read.templated(self.program.domain.as_ref()) { Some(true) } else { read.look(&self.front, &mut survey.cursor) };
                if found != Some(false) {
                    let warning = Diagnostic { code: DiagnosticCode::UnknownProperty, element: Some(read.var.clone()), severity: Severity::Warning };
                    if found.is_none() && !self.warnings.contains(&warning) {
                        self.warnings.push(warning);
                    }
                    (survey.at, survey.cursor) = (survey.at + 1, None);
                }
                (State::Survey(survey), 1)
            }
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
                    if mode == Mode::All && matching.application.claims.blocks(&self.program, &found) {
                        return Ok((State::Find(matching), 1));
                    }
                    matching.application.begin(found, self.counter);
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
                    let changed = matching.application.finish(&self.program);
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

/// 📏️ The box of a node that states no size, and the gap a node leaves below one it gives way to.
const UNSIZED: (f64, f64) = (96.0, 48.0);
const GIVE_WAY_GAP: f64 = 40.0;

/// ⬇️ The y at which `node` covers no node of `graph`: its own where that is free, else the next free one below.
fn free_height(node: &Node, graph: &PortGraph) -> f64 {
    let size = |node: &Node| (if node.width > 0.0 { node.width } else { UNSIZED.0 }, if node.height > 0.0 { node.height } else { UNSIZED.1 });
    let (width, height) = size(node);
    let mut column: Vec<(f64, f64)> = graph.nodes().filter_map(|other| {
        let (other_width, other_height) = size(other);
        ((other.x - node.x).abs() < (width + other_width) / 2.0).then(|| (other.y - other_height / 2.0, other.y + other_height / 2.0))
    }).collect();
    column.sort_unstable_by(|left, right| left.0.total_cmp(&right.0));
    let mut y = node.y;
    for (top, bottom) in column {
        if top < y + height / 2.0 && bottom > y - height / 2.0 {
            y = bottom + GIVE_WAY_GAP + height / 2.0;
        }
    }
    y
}
