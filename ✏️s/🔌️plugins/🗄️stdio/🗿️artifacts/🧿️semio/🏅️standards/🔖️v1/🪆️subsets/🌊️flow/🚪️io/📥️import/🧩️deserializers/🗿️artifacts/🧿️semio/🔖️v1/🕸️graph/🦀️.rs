//! 🕸️ `s.stdio.semio/v1/graph` → `flow`: node sizes, declared ports, edge labels and edge properties have no flow field.

use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, FlowParam, PortRef, SemioFlowSnapshot, STDIO_SEMIOFLOW_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::SemioGraphSnapshot;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;

/// 🌉️ The graph as a flow.
pub fn graph_to_flow(graph: &SemioGraphSnapshot) -> Noticed<SemioFlowSnapshot> {
    let mut retyped = 0usize;
    let nodes = graph.nodes.iter().map(|node| FlowNode {
        id: node.id.value.clone(), kind: node.kind.clone(), label: node.label.clone(), position: node.position,
        params: node.properties.iter().map(|property| {
            let value = match &property.value {
                SemioValue::Str { value } => value.clone(),
                other => {
                    retyped += 1;
                    semio_framework_pack_json::to_json_string(other)
                }
            };
            FlowParam { key: property.key.clone(), value }
        }).collect(),
    }).collect();
    let edges = graph.edges.iter().map(|edge| FlowEdge {
        id: edge.id.value.clone(), kind: edge.kind.clone(),
        from: PortRef { node: edge.source.value.clone(), port: edge.source_port.clone().unwrap_or_default() },
        to: PortRef { node: edge.target.value.clone(), port: edge.target_port.clone().unwrap_or_default() },
    }).collect();
    let mut notices = Vec::new();
    if retyped > 0 {
        notices.push(Notice::new("convert.propertiesAsText", &[("count", retyped.to_string())], "properties that are no text are written as JSON text", "Eigenschaften, die kein Text sind, werden als JSON-Text geschrieben"));
    }
    if graph.nodes.iter().any(|node| node.width != 0.0 || node.height != 0.0 || !node.ports.is_empty()) {
        notices.push(Notice::new("convert.nodeDetailDropped", &[], "node sizes and declared ports are left out", "Knotengrößen und deklarierte Anschlüsse werden weggelassen"));
    }
    if graph.edges.iter().any(|edge| !edge.label.is_empty() || !edge.properties.is_empty()) {
        notices.push(Notice::new("convert.edgeDetailDropped", &[], "edge labels and properties are left out", "Kantenbeschriftungen und -eigenschaften werden weggelassen"));
    }
    Noticed { value: SemioFlowSnapshot { schema: STDIO_SEMIOFLOW_DOCUMENT_SCHEMA.into(), nodes, edges }, notices }
}
