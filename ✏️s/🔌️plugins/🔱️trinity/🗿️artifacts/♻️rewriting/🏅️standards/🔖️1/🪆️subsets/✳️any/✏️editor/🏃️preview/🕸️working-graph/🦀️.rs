//! 🕸️ The working graph's elements as the rewriting engine reads them.

use semio_s_artifact_stdio_semio_base::schema::geometry::read_binary64_lexeme;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{SemioGraphEdge, SemioGraphNode, SemioGraphPortKind};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry};
use semio_s_trinity_port_graph_rewriting as engine;
use semio_s_trinity_port_graph_rewriting::{Properties, PropertyValue};

/// 💎️ A stored graph value projected for matching and assignment.
pub fn property_value(value: &SemioValue) -> PropertyValue {
    match value {
        SemioValue::Null => PropertyValue::Null,
        SemioValue::Bool { value } => PropertyValue::Bool(*value),
        SemioValue::Float { lexeme } => read_binary64_lexeme(lexeme).map_or(PropertyValue::Null, PropertyValue::Number),
        SemioValue::Int { lexeme } => PropertyValue::Integer(lexeme.clone()),
        SemioValue::Str { value } => PropertyValue::String(value.clone()),
        SemioValue::List { items } => PropertyValue::Array(items.iter().map(property_value).collect()),
        SemioValue::Map { entries } => PropertyValue::Object(properties(entries)),
        SemioValue::Bytes { value } => PropertyValue::Bytes(value.clone()),
        SemioValue::Ref { id } => PropertyValue::Ref(id.value.clone()),
    }
}

fn properties(entries: &[SemioValueEntry]) -> Properties {
    entries.iter().map(|entry| (entry.key.clone(), property_value(&entry.value))).collect()
}

/// 🟦️ One working graph node for the engine.
pub fn engine_node(node: &SemioGraphNode) -> engine::Node {
    let ports = node.ports.iter().map(|port| engine::Port {
        id: port.name.clone(),
        kind: port.category.clone(),
        direction: match port.kind {
            SemioGraphPortKind::In => engine::PortDirection::In,
            SemioGraphPortKind::Out => engine::PortDirection::Out,
            SemioGraphPortKind::InOut => engine::PortDirection::Undirected,
        },
        properties: properties(&port.properties),
    });
    engine::Node { id: node.id.value.clone(), kind: node.kind.clone(), name: node.label.clone(), x: node.position.x, y: node.position.y, width: node.width, height: node.height, ports: ports.collect(), properties: properties(&node.properties) }
}

/// ➰️ One working graph edge for the engine.
pub fn engine_edge(edge: &SemioGraphEdge) -> engine::Edge {
    engine::Edge {
        id: edge.id.value.clone(),
        label: edge.label.clone(),
        origin: Some(edge.id.value.clone()),
        kind: edge.kind.clone(),
        source: engine::Endpoint { node: edge.source.value.clone(), port: edge.source_port.clone() },
        target: engine::Endpoint { node: edge.target.value.clone(), port: edge.target_port.clone() },
        properties: properties(&edge.properties),
    }
}
