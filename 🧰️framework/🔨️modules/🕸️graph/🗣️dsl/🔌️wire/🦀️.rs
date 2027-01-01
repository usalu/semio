//! 🔌️ Wire-literal compiled DAG text notation — delegates all lexing/parsing/printing to
//! `dsl_schema`'s unified `Shape::Wire` grammar (`->`/`<-`/`--`, `{k=v}` double-quoted
//! properties), keeping only this module's own public row types (`WireNode`/`WireEdge`) and
//! its domain-specific rule that an edge's ports are mandatory on both ends — a validation
//! layer on top of the shared parse, not a syntax difference. ~8 downstream crates depend on
//! these exact type/function signatures, unchanged by this unification.

// #region wire

use crate::GraphDslError;
use semio_framework_graph_manifest::{PropertyBag, PropertyValue};

// #region 🔖️WireTypes
/// 🧩️ Neutral node row for wire-literal emission.
#[derive(Clone, Debug, PartialEq)]
pub struct WireNode {
    pub id: String,
    pub kind: String,
    pub port: Option<String>,
    pub properties: PropertyBag,
}

/// 🪢️ Neutral edge row for wire-literal emission.
#[derive(Clone, Debug, PartialEq)]
pub struct WireEdge {
    pub from: String,
    pub from_port: String,
    pub to: String,
    pub to_port: String,
    pub directed: bool,
    pub properties: PropertyBag,
}
// #endregion 🔖️WireTypes

// #region 🔖️PropertyBridge
/// 🌉️ Converts containers iteratively and delegates scalar encoding to the value owner.
fn dsl_value_from_property_value(value: &PropertyValue) -> semio_framework_value::DslValue {
    use semio_framework_value::{DslValue, ToValue};
    enum Task<'a> { Value(&'a PropertyValue), Array(usize), Object(Vec<String>) }
    let mut tasks = vec![Task::Value(value)];
    let mut values = Vec::new();
    while let Some(task) = tasks.pop() {
        match task {
            Task::Value(PropertyValue::Array(items)) => {
                tasks.push(Task::Array(items.len()));
                tasks.extend(items.iter().rev().map(Task::Value));
            }
            Task::Value(PropertyValue::Object(items)) => {
                tasks.push(Task::Object(items.keys().cloned().collect()));
                tasks.extend(items.values().rev().map(Task::Value));
            }
            Task::Value(scalar) => values.push(scalar.to_value()),
            Task::Array(len) => {
                let children = values.split_off(values.len() - len);
                values.push(DslValue::Array(children));
            }
            Task::Object(keys) => {
                let children = values.split_off(values.len() - keys.len());
                values.push(DslValue::Object(keys.into_iter().zip(children).collect()));
            }
        }
    }
    values.pop().expect("property conversion root")
}

fn property_value_from_dsl_value(value: &semio_framework_value::DslValue) -> Result<PropertyValue, GraphDslError> {
    use semio_framework_value::{DslValue, FromValue};
    enum Task<'a> { Value(&'a DslValue), Array(usize), Object(Vec<String>) }
    let mut tasks = vec![Task::Value(value)];
    let mut values = Vec::new();
    while let Some(task) = tasks.pop() {
        match task {
            Task::Value(DslValue::Array(items)) => {
                tasks.push(Task::Array(items.len()));
                tasks.extend(items.iter().rev().map(Task::Value));
            }
            Task::Value(DslValue::Object(items)) => {
                tasks.push(Task::Object(items.iter().map(|(key, _)| key.clone()).collect()));
                tasks.extend(items.iter().rev().map(|(_, value)| Task::Value(value)));
            }
            Task::Value(scalar) => values.push(PropertyValue::from_value(scalar.clone()).map_err(|error| GraphDslError::UnexpectedToken { expected: "valid property value".into(), found: error.to_string() })?),
            Task::Array(len) => {
                let children = values.split_off(values.len() - len);
                values.push(PropertyValue::Array(children));
            }
            Task::Object(keys) => {
                let children = values.split_off(values.len() - keys.len());
                values.push(PropertyValue::Object(keys.into_iter().zip(children).collect()));
            }
        }
    }
    Ok(values.pop().expect("property conversion root"))
}

fn properties_to_dsl_object(properties: &PropertyBag) -> semio_framework_value::DslValue {
    let mut out = Vec::with_capacity(properties.len());
    for (k, v) in properties {
        out.push((k.clone(), dsl_value_from_property_value(v)));
    }
    semio_framework_value::DslValue::Object(out)
}

fn properties_from_dsl_value(value: &semio_framework_value::DslValue) -> Result<PropertyBag, GraphDslError> {
    match value {
        semio_framework_value::DslValue::Object(entries) => {
            let mut out = PropertyBag::new();
            for (k, v) in entries {
                out.insert(k.clone(), property_value_from_dsl_value(v)?);
            }
            Ok(out)
        }
        _ => Ok(PropertyBag::new()),
    }
}
// #endregion 🔖️PropertyBridge

// #region 🔖️WireLiteral
fn render_wire_line(value: semio_framework_dsl_record::WireValue) -> String {
    let mut writer = semio_framework_dsl_record::Writer::new();
    semio_framework_dsl_record::print_shape(&semio_framework_dsl_record::FieldValue::Wire(value), &semio_framework_dsl_record::Shape::Wire, &mut writer);
    writer.render(semio_framework_dsl_record::JoinMode::Inline)
}

/// 📝️ Render wire-literal text from neutral node/edge rows, one unified `dsl_core::Wire`
/// statement per line.
pub fn wire_literal_from_dag(nodes: &[WireNode], edges: &[WireEdge]) -> String {
    let mut lines = Vec::new();
    for node in nodes {
        let value = semio_framework_dsl_record::WireValue {
            from: semio_framework_dsl_record::WireNode { id: node.id.clone(), kind: Some(node.kind.clone()), port: node.port.clone() },
            edge: None,
            edge_label: semio_framework_dsl_record::WireEdgeLabel::default(),
            properties: properties_to_dsl_object(&node.properties),
        };
        lines.push(render_wire_line(value));
    }
    for edge in edges {
        let from_kind = nodes.iter().find(|n| n.id == edge.from).map_or("node", |n| n.kind.as_str());
        let to_kind = nodes.iter().find(|n| n.id == edge.to).map_or("node", |n| n.kind.as_str());
        let value = semio_framework_dsl_record::WireValue {
            from: semio_framework_dsl_record::WireNode { id: edge.from.clone(), kind: Some(from_kind.to_string()), port: Some(edge.from_port.clone()) },
            edge: Some((edge.directed, semio_framework_dsl_record::WireNode { id: edge.to.clone(), kind: Some(to_kind.to_string()), port: Some(edge.to_port.clone()) })),
            edge_label: semio_framework_dsl_record::WireEdgeLabel::default(),
            properties: properties_to_dsl_object(&edge.properties),
        };
        lines.push(render_wire_line(value));
    }
    lines.join("\n")
}

/// 🔍️ Parse wire-literal text into neutral node/edge rows. Delegates lexing+parsing to
/// `dsl_core::parse_wire_text` (the one unified wire grammar — `->`/`<-` sugar/`--`,
/// `{k=v}` double-quoted properties) one statement (line) at a time, then enforces this
/// module's own DAG domain rule on top: an edge's ports are mandatory on BOTH ends (the
/// shared grammar itself leaves ports optional on every endpoint — that's the engine's
/// business, not a syntax difference this module should encode into the lexer/parser).
pub fn dag_from_wire_literal(text: &str) -> Result<(Vec<WireNode>, Vec<WireEdge>), GraphDslError> {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let value = semio_framework_dsl_record::parse_wire_text(line)?;
        match value.edge {
            None => nodes.push(WireNode { id: value.from.id, kind: value.from.kind.unwrap_or_else(|| "node".to_string()), port: value.from.port, properties: properties_from_dsl_value(&value.properties)? }),
            Some((directed, to)) => {
                let from_port = value.from.port.ok_or(GraphDslError::EdgeTargetMissingPort)?;
                let to_port = to.port.ok_or(GraphDslError::EdgeTargetMissingPort)?;
                edges.push(WireEdge { from: value.from.id, from_port, to: to.id, to_port, directed, properties: properties_from_dsl_value(&value.properties)? });
            }
        }
    }
    Ok((nodes, edges))
}
// #endregion 🔖️WireLiteral

// #region 🔖️Tests
#[cfg(test)]
include!("../🧪️tests/🔬️wire-unit/🦀️.rs");
// #endregion 🔖️Tests
// #endregion wire
