//! 🚪️ flow -> graph — a node's operator (or widget kind) is the graph node kind, its params are properties and an edge's
//! endpoints are node ids with port names. Everything a flow holds has a place in the graph.

use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::semio::v1::flow::FLOW_WIDGET_KINDS;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{PortRef, SemioFlowSnapshot};
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry};

/// 🕸️ The graph a hub flow reads as.
pub fn graph_of_flow_content(content: &SemioFlowSnapshot) -> SemioGraphSnapshot {
    let nodes = content
        .nodes
        .iter()
        .map(|node| {
            let operator = (node.kind == "neuron").then(|| node.params.iter().find(|param| param.key == "neuronKind")).flatten().filter(|param| !param.value.is_empty() && !FLOW_WIDGET_KINDS.contains(&param.value.as_str()));
            SemioGraphNode {
                id: GraphNodeId::new(node.id.clone()),
                kind: operator.map_or_else(|| node.kind.clone(), |param| param.value.clone()),
                label: node.label.clone(),
                position: node.position,
                width: 0.0,
                height: 0.0,
                ports: Vec::new(),
                properties: node.params.iter().filter(|param| operator.is_none() || param.key != "neuronKind").map(|param| SemioValueEntry { key: param.key.clone(), value: SemioValue::Str { value: param.value.clone() } }).collect(),
            }
        })
        .collect();
    let port = |end: &PortRef| (!end.port.is_empty()).then(|| end.port.clone());
    let edges = content
        .edges
        .iter()
        .map(|edge| SemioGraphEdge {
            id: GraphEdgeId::new(edge.id.clone()),
            source: GraphNodeId::new(edge.from.node.clone()),
            target: GraphNodeId::new(edge.to.node.clone()),
            kind: edge.kind.clone(),
            label: String::new(),
            source_port: port(&edge.from),
            target_port: port(&edge.to),
            properties: Vec::new(),
        })
        .collect();
    SemioGraphSnapshot { schema: STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into(), nodes, edges }
}
