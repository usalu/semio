//! 🕸️ `s.stdio.semio/v1/flow` → `graph`: nodes and links keep their ids, parameters become string properties and port names stay on the edges.

use semio_framework_diagnostic::notice::Noticed;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry};

/// 🌉️ The flow as a graph; nothing of the flow is lost.
pub fn flow_to_graph(flow: &SemioFlowSnapshot) -> Noticed<SemioGraphSnapshot> {
    let port = |name: &str| (!name.is_empty()).then(|| name.to_string());
    let nodes = flow.nodes.iter().map(|node| SemioGraphNode {
        id: GraphNodeId { value: node.id.clone() }, kind: node.kind.clone(), label: node.label.clone(), position: node.position, width: 0.0, height: 0.0, ports: Vec::new(),
        properties: node.params.iter().map(|param| SemioValueEntry { key: param.key.clone(), value: SemioValue::Str { value: param.value.clone() } }).collect(),
    }).collect();
    let edges = flow.edges.iter().map(|edge| SemioGraphEdge {
        id: GraphEdgeId { value: edge.id.clone() }, source: GraphNodeId { value: edge.from.node.clone() }, target: GraphNodeId { value: edge.to.node.clone() },
        kind: edge.kind.clone(), label: String::new(), source_port: port(&edge.from.port), target_port: port(&edge.to.port), properties: Vec::new(),
    }).collect();
    Noticed::plain(SemioGraphSnapshot { schema: STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into(), nodes, edges })
}
