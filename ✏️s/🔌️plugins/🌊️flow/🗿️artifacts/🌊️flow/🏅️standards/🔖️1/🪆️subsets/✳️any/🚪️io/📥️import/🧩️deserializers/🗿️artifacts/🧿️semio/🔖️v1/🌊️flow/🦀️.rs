//! 🚪️ flow <- semio flow — the hub flow becomes the composed content child. A node of a kind flow has no widget for stays
//! as a neuron naming that kind: unresolved until an extension serves the operator, and reported as such.

use crate::{flow_content_child_handle_and_cache, working_from_flow_content_snapshot, FlowSnapshot, FLOW_DOCUMENT_SCHEMA};
use semio_s_artifact_flow_flow_schema::is_annotation_node;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ComposedDeserializer, ComposedMember, ComposedSnapshot, IoRunControl};
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowNode, FlowParam, SemioFlowSnapshot, STDIO_SEMIOFLOW_DOCUMENT_SCHEMA};
use std::collections::BTreeSet;

/// 🧩️ The node kinds flow reads as a widget of their own.
pub const FLOW_WIDGET_KINDS: [&str; 9] = ["neuron", "inputSlider", "inputNote", "inputImage", "variable", "outputPreview", "outputAction", "outputExport", "cluster"];

/// ⚠️ One warning of a conversion, anchored to the whole document.
pub fn flow_warning(code: &'static str, message: String) -> Diagnostic {
    Diagnostic { severity: Severity::Warning, ..Diagnostic::error(code, TextSpan::at(1, 1), message) }
}

/// 🌊️ The hub flow and native flow dialects.
const SEMIO_FLOW_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("flow") };
pub const FLOW_NATIVE_DIALECT: Dialect = Dialect { artifact_kind: "s.flow.flow", standard: StandardId("1"), subset: SubsetId::ANY };

fn refuse(message: String) -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, message)
}

fn resolve_node(node: &FlowNode, diagnostics: &mut Vec<Diagnostic>) -> FlowNode {
    let mut node = node.clone();
    if is_annotation_node(&node) {
        return node;
    }
    if !FLOW_WIDGET_KINDS.contains(&node.kind.as_str()) {
        let operator = std::mem::replace(&mut node.kind, "neuron".into());
        node.params.retain(|param| param.key != "neuronKind");
        node.params.insert(0, FlowParam { key: "neuronKind".into(), value: operator });
    }
    if node.kind == "neuron" {
        let operator = node.params.iter().find(|param| param.key == "neuronKind").map(|param| param.value.as_str()).unwrap_or_default();
        if flow::flow_operator_registry().operator(operator).is_none() {
            diagnostics.push(flow_warning("flow.unresolved-operator", format!("node {} stays unresolved: no operator {operator:?} is served", node.id)));
        }
    }
    node
}

/// 🌊️ The parent document and its content child for `content`.
pub fn flow_from_flow(content: &SemioFlowSnapshot) -> Result<(FlowSnapshot, SemioFlowSnapshot, Vec<Diagnostic>), ValueError> {
    let mut ids = BTreeSet::new();
    if let Some(node) = content.nodes.iter().find(|node| !ids.insert(node.id.as_str())) {
        return Err(refuse(format!("flow.duplicate-node: {}", node.id)));
    }
    let mut edges = BTreeSet::new();
    for edge in &content.edges {
        if !edges.insert(edge.id.as_str()) {
            return Err(refuse(format!("flow.duplicate-edge: {}", edge.id)));
        }
        if let Some(end) = [&edge.from, &edge.to].into_iter().find(|end| !ids.contains(end.node.as_str())) {
            return Err(refuse(format!("flow.dangling-edge: {} names the missing node {}", edge.id, end.node)));
        }
    }
    let mut diagnostics = Vec::new();
    let resolved = SemioFlowSnapshot { nodes: content.nodes.iter().map(|node| resolve_node(node, &mut diagnostics)).collect(), ..content.clone() };
    let (widgets, synapses, layout) = working_from_flow_content_snapshot(&resolved);
    let snapshot = FlowSnapshot { schema: FLOW_DOCUMENT_SCHEMA.into(), content: flow_content_child_handle_and_cache(widgets, synapses, layout) };
    Ok((snapshot, resolved, diagnostics))
}

/// 📦️ The composed import value of a converted flow: the parent and its `content` child.
pub fn composed_flow(parent: FlowSnapshot, content: &SemioFlowSnapshot) -> ComposedSnapshot<FlowSnapshot> {
    let member = ComposedMember { slot: "content".into(), child_id: parent.content.child_id.clone(), reference: parent.content.target.clone(), schema: STDIO_SEMIOFLOW_DOCUMENT_SCHEMA.into(), pack: pack::snapshot::ArtifactPack::encode_pack(content) };
    let parent_id = semio_os_kernel::content_id("flow-document", &pack::snapshot::ArtifactPack::encode_pack(&parent));
    ComposedSnapshot { parent_id, parent, members: vec![member] }
}

/// 📥️ The registered import of a hub flow into a flow.
pub struct SemioFlowIntoFlow;

impl ComposedDeserializer<FlowSnapshot> for SemioFlowIntoFlow {
    const FROM: Dialect = SEMIO_FLOW_DIALECT;
    const INTO: Dialect = FLOW_NATIVE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Semantic;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<ComposedSnapshot<FlowSnapshot>> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let IoPayload::Binary(bytes) = payload else { return Err(IoError::from_value_error(refuse("flow.hub-payload: expected a binary flow pack".into()))) };
        let hub = <SemioFlowSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| IoError::from_value_error(refuse(format!("flow.hub-payload: {error}"))))?;
        let (parent, content, diagnostics) = flow_from_flow(&hub).map_err(IoError::from_value_error)?;
        Ok(IoOutcome { value: composed_flow(parent, &content), diagnostics })
    }
}
