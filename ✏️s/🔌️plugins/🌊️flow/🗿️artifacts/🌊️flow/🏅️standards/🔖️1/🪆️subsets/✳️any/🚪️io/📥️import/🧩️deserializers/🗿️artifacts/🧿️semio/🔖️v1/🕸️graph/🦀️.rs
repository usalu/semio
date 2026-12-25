//! 🚪️ flow <- graph — a graph node's kind names its operator or widget, its properties are the node's params and an edge's
//! ports are its endpoints. What a flow cannot hold (declared but unwired ports, extents, edge labels and properties) is
//! reported as dropped.

use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::semio::v1::flow::{composed_flow, flow_from_flow, flow_warning, SemioFlowIntoFlow, FLOW_NATIVE_DIALECT};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ComposedDeserializer, ComposedSnapshot, deserializer_entry_composed, IoEntry, IoRunControl};
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use crate::FlowSnapshot;
use semio_framework_diagnostic::Diagnostic;
use semio_framework_value::{ToValue, ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, FlowParam, PortRef, SemioFlowSnapshot, STDIO_SEMIOFLOW_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::SemioGraphSnapshot;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;

/// 🕸️ The hub graph dialect.
const SEMIO_GRAPH_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("graph") };

/// 🕸️ The hub flow a graph reads as, with what it cannot hold.
pub fn flow_content_of_graph(graph: &SemioGraphSnapshot) -> (SemioFlowSnapshot, Vec<Diagnostic>) {
    let mut diagnostics = Vec::new();
    let nodes = graph
        .nodes
        .iter()
        .map(|node| {
            let wired = |port: &str| graph.edges.iter().any(|edge| (edge.source == node.id && edge.source_port.as_deref() == Some(port)) || (edge.target == node.id && edge.target_port.as_deref() == Some(port)));
            if node.ports.iter().any(|port| !wired(&port.name) || !port.category.is_empty() || !port.properties.is_empty()) {
                diagnostics.push(flow_warning("flow.port-declaration-dropped", format!("node {}: a flow keeps only the ports its edges wire", node.id.value)));
            }
            if node.width != 0.0 || node.height != 0.0 {
                diagnostics.push(flow_warning("flow.extent-dropped", format!("node {}: a flow sizes its nodes itself", node.id.value)));
            }
            let params = node
                .properties
                .iter()
                .map(|entry| {
                    let value = match &entry.value {
                        SemioValue::Str { value } => value.clone(),
                        other => {
                            diagnostics.push(flow_warning("flow.param-stringified", format!("node {}: property {} became text", node.id.value, entry.key)));
                            semio_framework_pack_json::to_json_string(&other.to_value())
                        }
                    };
                    FlowParam { key: entry.key.clone(), value }
                })
                .collect();
            FlowNode { id: node.id.value.clone(), kind: node.kind.clone(), label: node.label.clone(), params, position: node.position }
        })
        .collect();
    let edges = graph
        .edges
        .iter()
        .map(|edge| {
            if !edge.label.is_empty() || !edge.properties.is_empty() {
                diagnostics.push(flow_warning("flow.edge-attributes-dropped", format!("edge {}: a flow edge has no label or properties", edge.id.value)));
            }
            let end = |node: &str, port: &Option<String>| PortRef { node: node.to_string(), port: port.clone().unwrap_or_default() };
            FlowEdge { id: edge.id.value.clone(), from: end(&edge.source.value, &edge.source_port), to: end(&edge.target.value, &edge.target_port), kind: edge.kind.clone() }
        })
        .collect();
    (SemioFlowSnapshot { schema: STDIO_SEMIOFLOW_DOCUMENT_SCHEMA.into(), nodes, edges }, diagnostics)
}

/// 🕸️ The parent document and its content child for `graph`.
pub fn flow_from_graph(graph: &SemioGraphSnapshot) -> Result<(FlowSnapshot, SemioFlowSnapshot, Vec<Diagnostic>), ValueError> {
    let (content, mut diagnostics) = flow_content_of_graph(graph);
    let (snapshot, content, unresolved) = flow_from_flow(&content)?;
    diagnostics.extend(unresolved);
    Ok((snapshot, content, diagnostics))
}

/// 📥️ The registered import of a hub graph into a flow.
pub struct GraphIntoFlow;

impl ComposedDeserializer<FlowSnapshot> for GraphIntoFlow {
    const FROM: Dialect = SEMIO_GRAPH_DIALECT;
    const INTO: Dialect = FLOW_NATIVE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<ComposedSnapshot<FlowSnapshot>> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let refused = |message: String| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message));
        let IoPayload::Binary(bytes) = payload else { return Err(refused("flow.graph-payload: expected a binary graph pack".into())) };
        let graph = <SemioGraphSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refused(format!("flow.graph-payload: {error}")))?;
        let (parent, content, diagnostics) = flow_from_graph(&graph).map_err(IoError::from_value_error)?;
        Ok(IoOutcome { value: composed_flow(parent, &content), diagnostics })
    }
}

/// 🛤️ The registered hub imports of a flow.
pub fn flow_hub_io_entries() -> &'static [IoEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<IoEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| vec![deserializer_entry_composed::<FlowSnapshot, SemioFlowIntoFlow>(), deserializer_entry_composed::<FlowSnapshot, GraphIntoFlow>()]).as_slice()
}
