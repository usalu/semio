//! 🕸️ A port graph with a kind index, a port incidence index and an id-independent structural hash, all updated per change.
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Bound::{Excluded, Included, Unbounded};

use semio_framework_value::{DslValue, FromValue, ToValue, ValueError, ValueRefusalKind};

use crate::diagnose::{Diagnostic, DiagnosticCode};
use crate::expression::finite;
use crate::model::{Edge, Effect, Node, Properties, Target, Value};

#[derive(Clone, Debug, Default)]
struct Slot {
    node: Node,
    links: BTreeSet<(String, String)>,
    ports: BTreeSet<(String, String, String)>,
    content: u64,
    around: u64,
}

impl Slot {
    fn hash(&self) -> u64 {
        mix(&(self.content, self.around))
    }
}

/// 🧿️ The node fields a rule may or may not take into account: name, x, y, width, height.
pub(crate) const FIELDS: usize = 5;

fn field_hashes(node: &Node, content: u64) -> [u64; FIELDS] {
    let mut name = DefaultHasher::new();
    node.name.hash(&mut name);
    let bits = |value: f64| if value == 0.0 { 0 } else { value.to_bits() };
    [name.finish(), bits(node.x), bits(node.y), bits(node.width), bits(node.height)].map(|value| mix(&(content, value)))
}

/// 🌐️ Nodes and edges addressed by id.
#[derive(Clone, Debug, Default)]
pub struct PortGraph {
    nodes: BTreeMap<String, Slot>,
    edges: BTreeMap<String, Edge>,
    kinds: BTreeMap<String, BTreeSet<String>>,
    edge_kinds: BTreeMap<String, usize>,
    hash: u64,
    fields: [u64; FIELDS],
}

impl PartialEq for PortGraph {
    fn eq(&self, other: &Self) -> bool {
        self.nodes.len() == other.nodes.len() && self.edges == other.edges && self.nodes().eq(other.nodes())
    }
}

fn mix(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn number(value: f64, state: &mut DefaultHasher) {
    if value == 0.0 { 0 } else { value.to_bits() }.hash(state);
}

fn value_hash(value: &Value, state: &mut DefaultHasher) {
    std::mem::discriminant(value).hash(state);
    match value {
        Value::Null => {}
        Value::Bool(value) => value.hash(state),
        Value::Number(value) => number(*value, state),
        Value::String(value) | Value::Integer(value) | Value::Ref(value) => value.hash(state),
        Value::Bytes(value) => value.hash(state),
        Value::Array(items) => {
            items.len().hash(state);
            items.iter().for_each(|item| value_hash(item, state));
        }
        Value::Object(members) => bag_hash(members, state),
    }
}

fn bag_hash(bag: &Properties, state: &mut DefaultHasher) {
    bag.len().hash(state);
    for (key, value) in bag {
        key.hash(state);
        value_hash(value, state);
    }
}

fn node_content(node: &Node) -> u64 {
    let mut state = DefaultHasher::new();
    node.kind.hash(&mut state);
    let mut ports = 0_u64;
    for port in &node.ports {
        let mut each = DefaultHasher::new();
        (&port.id, &port.kind, port.direction).hash(&mut each);
        bag_hash(&port.properties, &mut each);
        ports = ports.wrapping_add(each.finish());
    }
    ports.hash(&mut state);
    bag_hash(&node.properties, &mut state);
    state.finish()
}

fn edge_content(edge: &Edge) -> u64 {
    let mut state = DefaultHasher::new();
    (&edge.kind, &edge.source.port, &edge.target.port).hash(&mut state);
    if !edge.label.is_empty() { edge.label.hash(&mut state); }
    bag_hash(&edge.properties, &mut state);
    state.finish()
}

fn node_finite(node: &Node) -> bool {
    [node.x, node.y, node.width, node.height].into_iter().all(f64::is_finite)
        && node.properties.values().all(finite)
        && node.ports.iter().all(|port| port.properties.values().all(finite))
}

impl PortGraph {
    /// 🌱️ An empty graph.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 🏗️ Builds a graph; this is the only call that scales with its size.
    ///
    /// # Errors
    /// Reports every duplicate id, unknown endpoint and non-finite number.
    pub fn from_parts(nodes: Vec<Node>, edges: Vec<Edge>) -> Result<Self, Vec<Diagnostic>> {
        let mut graph = Self::new();
        let mut problems = Vec::new();
        problems.extend(nodes.into_iter().filter_map(|node| graph.insert_node(node).err()));
        problems.extend(edges.into_iter().filter_map(|edge| graph.insert_edge(edge).err()));
        if problems.is_empty() { Ok(graph) } else { Err(problems) }
    }

    /// ➕️ Adds a node.
    ///
    /// # Errors
    /// Refuses a used id, a repeated port id and non-finite numbers.
    pub fn insert_node(&mut self, node: Node) -> Result<(), Diagnostic> {
        let refuse = |code| Err(Diagnostic::error(code, Some(node.id.clone())));
        if self.nodes.contains_key(&node.id) {
            return refuse(DiagnosticCode::DuplicateId);
        }
        if node.ports.iter().enumerate().any(|(index, port)| node.ports[..index].iter().any(|other| other.id == port.id)) {
            return refuse(DiagnosticCode::DuplicatePort);
        }
        if !node_finite(&node) {
            return refuse(DiagnosticCode::NonFiniteNumber);
        }
        self.kinds.entry(node.kind.clone()).or_default().insert(node.id.clone());
        let slot = Slot { content: node_content(&node), node, ..Slot::default() };
        self.hash = self.hash.wrapping_add(slot.hash());
        self.count_fields(&field_hashes(&slot.node, slot.content), true);
        self.nodes.insert(slot.node.id.clone(), slot);
        Ok(())
    }

    /// 🔗️ Adds an edge between existing nodes and ports.
    ///
    /// # Errors
    /// Refuses a used id, unknown endpoints and non-finite numbers.
    pub fn insert_edge(&mut self, edge: Edge) -> Result<(), Diagnostic> {
        let refuse = |code| Err(Diagnostic::error(code, Some(edge.id.clone())));
        if self.edges.contains_key(&edge.id) {
            return refuse(DiagnosticCode::DuplicateId);
        }
        for end in [&edge.source, &edge.target] {
            let Some(slot) = self.nodes.get(&end.node) else { return refuse(DiagnosticCode::UnknownNode) };
            if end.port.as_ref().is_some_and(|port| !slot.node.ports.iter().any(|other| &other.id == port)) {
                return refuse(DiagnosticCode::UnknownPort);
            }
        }
        if !edge.properties.values().all(finite) {
            return refuse(DiagnosticCode::NonFiniteNumber);
        }
        self.index(&edge, true);
        *self.edge_kinds.entry(edge.kind.clone()).or_default() += 1;
        self.edges.insert(edge.id.clone(), edge);
        Ok(())
    }

    fn index(&mut self, edge: &Edge, present: bool) {
        let content = edge_content(edge);
        for (side, end, other) in [(0_u8, &edge.source, &edge.target), (1, &edge.target, &edge.source)] {
            let around = mix(&(content, side, self.nodes.get(&other.node).map_or(0, |slot| slot.content)));
            let Some(slot) = self.nodes.get_mut(&end.node) else { continue };
            let before = slot.hash();
            slot.around = if present { slot.around.wrapping_add(around) } else { slot.around.wrapping_sub(around) };
            self.hash = self.hash.wrapping_sub(before).wrapping_add(slot.hash());
            let link = (other.node.clone(), edge.id.clone());
            if present {
                slot.links.insert(link);
            } else {
                slot.links.remove(&link);
            }
            if let Some(port) = &end.port {
                let entry = (port.clone(), other.node.clone(), edge.id.clone());
                if present {
                    slot.ports.insert(entry);
                } else {
                    slot.ports.remove(&entry);
                }
            }
        }
    }

    fn remove_edge(&mut self, id: &str) -> Option<Edge> {
        let edge = self.edges.remove(id)?;
        self.index(&edge, false);
        if let Some(count) = self.edge_kinds.get_mut(&edge.kind) {
            *count -= 1;
            if *count == 0 {
                self.edge_kinds.remove(&edge.kind);
            }
        }
        Some(edge)
    }

    fn remove_node(&mut self, id: &str) -> Option<Node> {
        if !self.nodes.get(id)?.links.is_empty() {
            return None;
        }
        let slot = self.nodes.remove(id)?;
        self.hash = self.hash.wrapping_sub(slot.hash());
        self.count_fields(&field_hashes(&slot.node, slot.content), false);
        if let Some(ids) = self.kinds.get_mut(&slot.node.kind) {
            ids.remove(id);
            if ids.is_empty() {
                self.kinds.remove(&slot.node.kind);
            }
        }
        Some(slot.node)
    }

    fn edit_node<T>(&mut self, id: &str, edit: impl FnOnce(&mut Node) -> T) -> Option<T> {
        let slot = self.nodes.get_mut(id)?;
        let (before, old, kind) = (slot.hash(), slot.content, slot.node.kind.clone());
        let fields = field_hashes(&slot.node, old);
        let result = edit(&mut slot.node);
        slot.content = node_content(&slot.node);
        let new = slot.content;
        self.hash = self.hash.wrapping_sub(before).wrapping_add(slot.hash());
        let changed = field_hashes(&slot.node, new);
        for (sum, (old, new)) in self.fields.iter_mut().zip(fields.into_iter().zip(changed)) {
            *sum = sum.wrapping_sub(old).wrapping_add(new);
        }
        if kind != slot.node.kind {
            if let Some(ids) = self.kinds.get_mut(&kind) {
                ids.remove(id);
                if ids.is_empty() {
                    self.kinds.remove(&kind);
                }
            }
            self.kinds.entry(slot.node.kind.clone()).or_default().insert(id.to_string());
        }
        if old != new {
            let links: Vec<(String, String)> = slot.links.iter().cloned().collect();
            for (_, edge) in links {
                let Some(edge) = self.edges.get(&edge) else { continue };
                let content = edge_content(edge);
                for (side, end, other) in [(0_u8, &edge.source.node, &edge.target.node), (1, &edge.target.node, &edge.source.node)] {
                    if other != id {
                        continue;
                    }
                    let Some(slot) = self.nodes.get_mut(end) else { continue };
                    let before = slot.hash();
                    slot.around = slot.around.wrapping_sub(mix(&(content, side, old))).wrapping_add(mix(&(content, side, new)));
                    self.hash = self.hash.wrapping_sub(before).wrapping_add(slot.hash());
                }
            }
        }
        Some(result)
    }

    fn count_fields(&mut self, hashes: &[u64; FIELDS], present: bool) {
        for (sum, &hash) in self.fields.iter_mut().zip(hashes) {
            *sum = if present { sum.wrapping_add(hash) } else { sum.wrapping_sub(hash) };
        }
    }

    /// 🔧️ Applies one effect and returns the effect that undoes it.
    ///
    /// # Errors
    /// Refuses an effect whose element is missing or that would break the graph.
    pub fn apply(&mut self, effect: &Effect) -> Result<Effect, Diagnostic> {
        let missing = |id: &str| Diagnostic::error(DiagnosticCode::UnknownElement, Some(id.to_string()));
        self.accepts(effect)?;
        Ok(match effect {
            Effect::CreateNode(node) => {
                self.insert_node(node.clone())?;
                Effect::DeleteNode(node.id.clone())
            }
            Effect::DeleteNode(id) => Effect::CreateNode(self.remove_node(id).ok_or_else(|| missing(id))?),
            Effect::CreateEdge(edge) => {
                self.insert_edge(edge.clone())?;
                Effect::DeleteEdge(edge.id.clone())
            }
            Effect::DeleteEdge(id) => Effect::CreateEdge(self.remove_edge(id).ok_or_else(|| missing(id))?),
            Effect::SetProperty { target: target @ Target::Node(id), property, value } => {
                let old = self
                    .edit_node(id, |node| match value {
                        Some(value) => node.properties.insert(property.clone(), value.clone()),
                        None => node.properties.remove(property),
                    })
                    .ok_or_else(|| missing(id))?;
                Effect::SetProperty { target: target.clone(), property: property.clone(), value: old }
            }
            Effect::SetProperty { target: target @ Target::Edge(id), property, value } => {
                let mut edge = self.remove_edge(id).ok_or_else(|| missing(id))?;
                let old = match value {
                    Some(value) => edge.properties.insert(property.clone(), value.clone()),
                    None => edge.properties.remove(property),
                };
                self.insert_edge(edge)?;
                Effect::SetProperty { target: target.clone(), property: property.clone(), value: old }
            }
            Effect::Rename { node, name } => {
                let name = self.edit_node(node, |found| std::mem::replace(&mut found.name, name.clone())).ok_or_else(|| missing(node))?;
                Effect::Rename { node: node.clone(), name }
            }
            Effect::Move { node, x, y } => {
                let (x, y) = self.edit_node(node, |found| (std::mem::replace(&mut found.x, *x), std::mem::replace(&mut found.y, *y))).ok_or_else(|| missing(node))?;
                Effect::Move { node: node.clone(), x, y }
            }
            Effect::Resize { node, width, height } => {
                let (width, height) = self
                    .edit_node(node, |found| (std::mem::replace(&mut found.width, *width), std::mem::replace(&mut found.height, *height)))
                    .ok_or_else(|| missing(node))?;
                Effect::Resize { node: node.clone(), width, height }
            }
            Effect::SetKind { node, kind } => {
                let kind = self.edit_node(node, |found| std::mem::replace(&mut found.kind, kind.clone())).ok_or_else(|| missing(node))?;
                Effect::SetKind { node: node.clone(), kind }
            }
            Effect::SetPorts { node, ports } => {
                let ports = self.edit_node(node, |found| std::mem::replace(&mut found.ports, ports.clone())).ok_or_else(|| missing(node))?;
                Effect::SetPorts { node: node.clone(), ports }
            }
        })
    }

    fn accepts(&self, effect: &Effect) -> Result<(), Diagnostic> {
        let refuse = |code, id: &str| Err(Diagnostic::error(code, Some(id.to_string())));
        match effect {
            Effect::SetProperty { target: Target::Node(id) | Target::Edge(id), value: Some(value), .. } if !finite(value) => refuse(DiagnosticCode::NonFiniteNumber, id),
            Effect::Move { node, x, y } if !(x.is_finite() && y.is_finite()) => refuse(DiagnosticCode::NonFiniteNumber, node),
            Effect::Resize { node, width, height } if !(width.is_finite() && height.is_finite()) => refuse(DiagnosticCode::NonFiniteNumber, node),
            Effect::SetPorts { node, ports } => {
                let Some(slot) = self.nodes.get(node) else { return Ok(()) };
                let lost = slot.ports.iter().any(|(name, _, _)| !ports.iter().any(|port| &port.id == name));
                if lost { refuse(DiagnosticCode::UnknownPort, node) } else { Ok(()) }
            }
            _ => Ok(()),
        }
    }

    /// 🟦️ The node of an id.
    #[must_use]
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.get(id).map(|slot| &slot.node)
    }

    /// ➰️ The edge of an id.
    #[must_use]
    pub fn edge(&self, id: &str) -> Option<&Edge> {
        self.edges.get(id)
    }

    /// 📚️ Nodes in id order.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values().map(|slot| &slot.node)
    }

    /// 🧶️ Edges in id order.
    pub fn edges(&self) -> impl Iterator<Item = &Edge> {
        self.edges.values()
    }

    /// 🔢️ Number of nodes.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 🧷️ Number of edges.
    #[must_use]
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// 📏️ Nodes plus edges.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len() + self.edges.len()
    }

    /// 🫙️ Whether the graph has no node.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// 🎚️ Number of edge ends at a node, a self loop counting once.
    #[must_use]
    pub fn degree(&self, node: &str) -> usize {
        self.nodes.get(node).map_or(0, |slot| slot.links.len())
    }

    /// 🧮️ An id-independent hash that counts the fields of the `counted` bit mask.
    pub(crate) fn structural_hash(&self, counted: u8) -> u64 {
        self.fields.iter().enumerate().filter(|(field, _)| counted & (1 << field) != 0).fold(self.hash, |hash, (field, &sum)| mix(&(hash, field, sum)))
    }

    pub(crate) fn edge_kind_count(&self, kind: &str) -> usize {
        self.edge_kinds.get(kind).copied().unwrap_or(0)
    }

    pub(crate) fn node_hash(&self, id: &str) -> u64 {
        self.nodes.get(id).map_or(0, Slot::hash)
    }

    pub(crate) fn kind_count(&self, kind: Option<&str>) -> usize {
        kind.map_or(self.nodes.len(), |kind| self.kinds.get(kind).map_or(0, BTreeSet::len))
    }

    pub(crate) fn next_node(&self, kind: Option<&str>, after: Option<&str>) -> Option<&str> {
        let range = (after.map_or(Unbounded, Excluded), Unbounded);
        match kind {
            Some(kind) => self.kinds.get(kind)?.range::<str, _>(range).next().map(String::as_str),
            None => self.nodes.range::<str, _>(range).next().map(|(id, _)| id.as_str()),
        }
    }

    pub(crate) fn next_edge(&self, after: Option<&str>) -> Option<&Edge> {
        self.edges.range::<str, _>((after.map_or(Unbounded, Excluded), Unbounded)).next().map(|(_, edge)| edge)
    }

    pub(crate) fn next_link(&self, node: &str, port: Option<&str>, after: Option<&(String, String)>) -> Option<(&str, &str)> {
        let slot = self.nodes.get(node)?;
        match port {
            None => slot.links.range((after.map_or(Unbounded, |key| Excluded(key.clone())), Unbounded)).next().map(|(other, edge)| (other.as_str(), edge.as_str())),
            Some(port) => {
                let start = match after {
                    Some((other, edge)) => Excluded((port.to_string(), other.clone(), edge.clone())),
                    None => Included((port.to_string(), String::new(), String::new())),
                };
                slot.ports.range((start, Unbounded)).next().filter(|entry| entry.0 == port).map(|(_, other, edge)| (other.as_str(), edge.as_str()))
            }
        }
    }
}

#[derive(ToValue, FromValue)]
struct GraphForm {
    #[value(default)]
    nodes: Vec<Node>,
    #[value(default)]
    edges: Vec<Edge>,
}

impl ToValue for PortGraph {
    fn to_value(&self) -> DslValue {
        GraphForm { nodes: self.nodes().cloned().collect(), edges: self.edges().cloned().collect() }.to_value()
    }
}

impl FromValue for PortGraph {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let form = GraphForm::from_value(value)?;
        Self::from_parts(form.nodes, form.edges).map_err(|problems| ValueError::new(ValueRefusalKind::InvalidValue, format!("invalid port graph: {problems:?}")))
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
