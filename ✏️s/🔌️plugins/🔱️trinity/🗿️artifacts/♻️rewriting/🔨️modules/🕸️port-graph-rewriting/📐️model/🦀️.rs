//! 📐️ Graphs, rules, matches and effects.
use std::collections::BTreeMap;

pub use semio_framework_graph_manifest::{PropertyBag, PropertyValue};
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError};

use crate::expression::Expression;

/// 💎️ A property value.
pub type Value = PropertyValue;
/// 🎒️ Named property values.
pub type Properties = PropertyBag;

/// 🧭️ Which way a port faces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, ToValue, FromValue, semio_framework_value_derive::RetireOwned)]
#[value(rename_all = "camelCase")]
pub enum PortDirection {
    In,
    Out,
    #[default]
    Undirected,
}

/// 🔌️ A named connector of a node.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value_derive::RetireOwned)]
pub struct Port {
    pub id: String,
    #[value(default)]
    pub kind: String,
    #[value(default)]
    pub direction: PortDirection,
    #[value(default)]
    pub properties: Properties,
}

/// 🟦️ A graph node.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value_derive::RetireOwned)]
pub struct Node {
    pub id: String,
    #[value(default)]
    pub kind: String,
    #[value(default)]
    pub name: String,
    #[value(default)]
    pub x: f64,
    #[value(default)]
    pub y: f64,
    #[value(default)]
    pub width: f64,
    #[value(default)]
    pub height: f64,
    #[value(default)]
    pub ports: Vec<Port>,
    #[value(default)]
    pub properties: Properties,
}

/// 📍️ One end of an edge; in a pattern `node` is the node variable.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value_derive::RetireOwned)]
pub struct Endpoint {
    pub node: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<String>,
}

/// ➰️ A graph edge.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value_derive::RetireOwned)]
pub struct Edge {
    pub id: String,
    /// 🏷️ Authored caption carried through a preserved edge.
    #[value(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// 🪪️ Input identity for restoring retained domain metadata; excluded from graph isomorphism.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[value(default)]
    pub kind: String,
    pub source: Endpoint,
    pub target: Endpoint,
    #[value(default)]
    pub properties: Properties,
}

/// 🪝️ A port constraint of a pattern node.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct PatternPort {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<PortDirection>,
    /// 🃏️ `id` is a name bound to any port of this kind and direction.
    #[value(default)]
    pub any: bool,
    /// 🕊️ No edge may use the matched port.
    #[value(default)]
    pub free: bool,
}

/// 📍️ Where a created node lands: this far from the match of a left node.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct Offset {
    pub from: String,
    pub x: f64,
    pub y: f64,
}

/// 🔲️ A node variable.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct PatternNode {
    pub var: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[value(default)]
    pub ports: Vec<PatternPort>,
    #[value(default)]
    pub ensure: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<Offset>,
}

fn yes() -> bool {
    true
}

/// 🪢️ An edge variable.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct PatternEdge {
    pub var: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub source: Endpoint,
    pub target: Endpoint,
    #[value(default = "yes")]
    pub directed: bool,
    #[value(default)]
    pub ensure: bool,
}

/// 🧩️ One side of a rule.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct PatternGraph {
    #[value(default)]
    pub nodes: Vec<PatternNode>,
    #[value(default)]
    pub edges: Vec<PatternEdge>,
}

/// 🖊️ A value written to a preserved or created element.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
pub struct Assignment {
    pub var: String,
    pub property: String,
    pub value: Expression,
}

/// 🚫️ A named extension of the left side that must not exist, optionally only while a condition holds.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct ForbiddenPattern {
    #[value(default)]
    pub group: String,
    #[value(default)]
    pub pattern: PatternGraph,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Expression>,
}

/// 📜️ A two-sided rewriting rule.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct Rule {
    #[value(default)]
    pub left: PatternGraph,
    #[value(default)]
    pub forbidden: Vec<ForbiddenPattern>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Expression>,
    #[value(default)]
    pub right: PatternGraph,
    #[value(default)]
    pub assignments: Vec<Assignment>,
    #[value(default)]
    pub strategy: Strategy,
}

/// 🔁️ How often a rule is applied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum Mode {
    #[default]
    Once,
    All,
    Exhaustive,
}

/// 🧵️ What happens to edges a deletion would leave hanging.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum Dangling {
    #[default]
    Delete,
    Refuse,
}

fn default_steps() -> u32 {
    Limits::default().steps
}

fn default_elements() -> u32 {
    Limits::default().elements
}

fn default_matches() -> u32 {
    Limits::default().matches
}

/// 🚧️ Bounds of a run; `elements` counts nodes plus edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
pub struct Limits {
    #[value(default = "default_steps")]
    pub steps: u32,
    #[value(default = "default_elements")]
    pub elements: u32,
    #[value(default = "default_matches")]
    pub matches: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Self { steps: 1_000, elements: 16_384, matches: 4_096 }
    }
}

/// ♟️ Application strategy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
pub struct Strategy {
    #[value(default)]
    pub mode: Mode,
    #[value(default)]
    pub dangling: Dangling,
    #[value(default = "yes")]
    pub injective: bool,
    #[value(default)]
    pub limits: Limits,
    /// 🔟️ In `exhaustive`, stop successfully after this many steps.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub times: Option<u32>,
}

impl Default for Strategy {
    fn default() -> Self {
        Self { mode: Mode::Once, dangling: Dangling::Delete, injective: true, limits: Limits::default(), times: None }
    }
}

/// 🗂️ Sorted node or edge bindings with an owned, priceable contiguous backing.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value_derive::RetireOwned)]
pub struct ElementBindings { entries: Vec<(String, String)> }

impl ElementBindings {
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    pub fn capacity(&self) -> usize { self.entries.capacity() }
    pub fn get(&self, key: &str) -> Option<&String> {
        self.entries.binary_search_by(|(candidate, _)| candidate.as_str().cmp(key)).ok().map(|index| &self.entries[index].1)
    }
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&String, &String)> + ExactSizeIterator {
        self.entries.iter().map(|(key, value)| (key, value))
    }
    pub fn values(&self) -> impl DoubleEndedIterator<Item = &String> + ExactSizeIterator {
        self.entries.iter().map(|(_, value)| value)
    }
}

fn element_binding_refs(entry: &(String, String)) -> (&String, &String) { (&entry.0, &entry.1) }

impl<'a> IntoIterator for &'a ElementBindings {
    type Item = (&'a String, &'a String);
    type IntoIter = std::iter::Map<std::slice::Iter<'a, (String, String)>, fn(&'a (String, String)) -> (&'a String, &'a String)>;
    fn into_iter(self) -> Self::IntoIter { self.entries.iter().map(element_binding_refs as fn(&'a (String, String)) -> (&'a String, &'a String)) }
}

impl std::ops::Index<&str> for ElementBindings {
    type Output = String;
    fn index(&self, key: &str) -> &Self::Output { self.get(key).expect("element binding is absent") }
}

impl FromIterator<(String, String)> for ElementBindings {
    fn from_iter<T: IntoIterator<Item = (String, String)>>(values: T) -> Self {
        let mut entries: Vec<_> = values.into_iter().collect();
        entries.sort_by(|left, right| left.0.cmp(&right.0));
        entries.dedup_by(|current, previous| {
            if current.0 != previous.0 { return false; }
            std::mem::swap(&mut current.1, &mut previous.1);
            true
        });
        Self { entries }
    }
}

/// 🗂️ Sorted port bindings with an owned, priceable contiguous backing.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value_derive::RetireOwned)]
pub struct PortBindings { entries: Vec<((String, String), String)> }

impl PortBindings {
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    pub fn capacity(&self) -> usize { self.entries.capacity() }
    pub fn get(&self, key: &(String, String)) -> Option<&String> {
        self.entries.binary_search_by(|(candidate, _)| candidate.cmp(key)).ok().map(|index| &self.entries[index].1)
    }
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&(String, String), &String)> + ExactSizeIterator {
        self.entries.iter().map(|(key, value)| (key, value))
    }
}

impl FromIterator<((String, String), String)> for PortBindings {
    fn from_iter<T: IntoIterator<Item = ((String, String), String)>>(values: T) -> Self {
        let mut entries: Vec<_> = values.into_iter().collect();
        entries.sort_by(|left, right| left.0.cmp(&right.0));
        entries.dedup_by(|current, previous| {
            if current.0 != previous.0 { return false; }
            std::mem::swap(&mut current.1, &mut previous.1);
            true
        });
        Self { entries }
    }
}

/// 🎯️ Images of the left side variables, and the port ids bound to `any` ports by node variable and port name.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value_derive::RetireOwned)]
pub struct Match {
    pub nodes: ElementBindings,
    pub edges: ElementBindings,
    pub ports: PortBindings,
}

#[derive(ToValue, FromValue)]
struct PortBinding {
    var: String,
    port: String,
    id: String,
}

#[derive(ToValue, FromValue)]
struct MatchForm {
    #[value(default)]
    nodes: BTreeMap<String, String>,
    #[value(default)]
    edges: BTreeMap<String, String>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    ports: Vec<PortBinding>,
}

impl ToValue for Match {
    fn to_value(&self) -> DslValue {
        let ports = self.ports.iter().map(|((var, port), id)| PortBinding { var: var.clone(), port: port.clone(), id: id.clone() }).collect();
        MatchForm { nodes: self.nodes.iter().map(|(key, value)| (key.clone(), value.clone())).collect(), edges: self.edges.iter().map(|(key, value)| (key.clone(), value.clone())).collect(), ports }.to_value()
    }
}

impl FromValue for Match {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let form = MatchForm::from_value(value)?;
        Ok(Self { nodes: form.nodes.into_iter().collect(), edges: form.edges.into_iter().collect(), ports: form.ports.into_iter().map(|binding| ((binding.var, binding.port), binding.id)).collect() })
    }
}

/// 🧬️ What a new node of a kind starts with.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct NodeTemplate {
    #[value(default)]
    pub ports: Vec<Port>,
    #[value(default)]
    pub properties: Properties,
    #[value(default)]
    pub width: f64,
    #[value(default)]
    pub height: f64,
}

/// 🤝️ An allowed edge from a port kind to a port kind.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue)]
pub struct PortLink {
    pub source: String,
    pub target: String,
}

/// 🏛️ Optional knowledge of the graph's domain: templates by node kind, allowed connections and one edge per port.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Domain {
    #[value(default)]
    pub nodes: BTreeMap<String, NodeTemplate>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<PortLink>>,
    #[value(default)]
    pub exclusive_ports: bool,
}

/// 🏷️ The element a property belongs to.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value_derive::RetireOwned)]
pub enum Target {
    Node(String),
    Edge(String),
}

/// ⚡️ One change of a graph.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::RetireOwned)]
pub enum Effect {
    CreateNode(Node),
    DeleteNode(String),
    CreateEdge(Edge),
    DeleteEdge(String),
    SetProperty { target: Target, property: String, value: Option<Value> },
    Rename { node: String, name: String },
    Move { node: String, x: f64, y: f64 },
    Resize { node: String, width: f64, height: f64 },
    SetKind { node: String, kind: String },
    SetPorts { node: String, ports: Vec<Port> },
}
