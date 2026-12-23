//! 📐️ Graphs, rules, matches and effects.
use std::collections::BTreeMap;

pub use semio_framework_graph_manifest::{PropertyBag, PropertyValue};
use semio_framework_value_derive::{FromValue, ToValue};

use crate::expression::Expression;

/// 💎️ A property value.
pub type Value = PropertyValue;
/// 🎒️ Named property values.
pub type Properties = PropertyBag;

/// 🧭️ Which way a port faces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum PortDirection {
    In,
    Out,
    #[default]
    Undirected,
}

/// 🔌️ A named connector of a node.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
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
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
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
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue)]
pub struct Endpoint {
    pub node: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<String>,
}

/// ➰️ A graph edge.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct Edge {
    pub id: String,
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
}

fn directed_by_default() -> bool {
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
    #[value(default = "directed_by_default")]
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

/// 📜️ A two-sided rewriting rule.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct Rule {
    #[value(default)]
    pub left: PatternGraph,
    #[value(default)]
    pub forbidden: Vec<PatternGraph>,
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

/// 🚧️ Bounds of a run; `elements` counts nodes plus edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(default)]
pub struct Limits {
    pub steps: u32,
    pub elements: u32,
    pub matches: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Self { steps: 1_000, elements: 100_000, matches: 10_000 }
    }
}

/// ♟️ Application strategy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(default)]
pub struct Strategy {
    pub mode: Mode,
    pub dangling: Dangling,
    pub injective: bool,
    pub limits: Limits,
}

impl Default for Strategy {
    fn default() -> Self {
        Self { mode: Mode::Once, dangling: Dangling::Delete, injective: true, limits: Limits::default() }
    }
}

/// 🎯️ Images of the left side variables.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue)]
pub struct Match {
    #[value(default)]
    pub nodes: BTreeMap<String, String>,
    #[value(default)]
    pub edges: BTreeMap<String, String>,
}

/// 🏷️ The element a property belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Node(String),
    Edge(String),
}

/// ⚡️ One change of a graph.
#[derive(Clone, Debug, PartialEq)]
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
