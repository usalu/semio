//! 🌊️ sequence <- `s.stdio.semio@v1/flow`: one step per node, one edge per connection; ports, edge kinds and labels have no slot.

use super::sequence_into_semio_flow::{loss, SEMIO_FLOW_DIALECT};
use crate::{working_from_sequence_content_snapshot, SequenceHostSnapshot, SequenceSnapshot, StepParams, SEQUENCE_DOCUMENT_SCHEMA};
use semio_framework_diagnostic::Diagnostic;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use semio_framework_artifact_reference::Dialect;

/// 🌱️ The composed content child lives beside the snapshot, so a graph hop that packs the parent alone does not carry it.
pub fn child_content_loss() -> Diagnostic {
    loss("sequence.import.child-content", "the steps live in the composed flow child; only an in-process consumer of this snapshot keeps them")
}

pub struct SemioFlowIntoSequence;

impl Deserializer<SequenceSnapshot> for SemioFlowIntoSequence {
    const FROM: Dialect = SEMIO_FLOW_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut IoRunControl<'_, '_>) -> IoResult<SequenceSnapshot> {
        let invalid = |message: String| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message));
        let IoPayload::Binary(bytes) = payload else { return Err(invalid("sequence import expects a binary flow snapshot".into())) };
        let hub = <SemioFlowSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| invalid(format!("sequence import: {error}")))?;
        let mut diagnostics = vec![child_content_loss()];
        if hub.edges.iter().any(|edge| !edge.from.port.is_empty() || !edge.to.port.is_empty()) {
            diagnostics.push(loss("sequence.import.ports", "edge ports are dropped"));
        }
        if hub.edges.iter().any(|edge| edge.kind != "sequence") {
            diagnostics.push(loss("sequence.import.edge-kind", "edge kinds are dropped"));
        }
        if hub.nodes.iter().any(|node| node.label != node.kind) {
            diagnostics.push(loss("sequence.import.label", "node labels are dropped"));
        }
        let (mut steps, edges) = working_from_sequence_content_snapshot(&hub);
        for (step, node) in steps.iter_mut().zip(&hub.nodes) {
            if node.params.iter().all(|param| param.key != "params") {
                for param in node.params.iter().filter(|param| !matches!(param.key.as_str(), "slot" | "collapsed")) {
                    step.params = std::mem::take(&mut step.params).insert(param.key.clone(), neural_engine::Value::Atom(neural_engine::Atom::String(param.value.clone())));
                }
            }
        }
        let value = SequenceSnapshot::from_host_snapshot(SequenceHostSnapshot { schema: SEQUENCE_DOCUMENT_SCHEMA.into(), steps, edges });
        Ok(IoOutcome { value, diagnostics })
    }
}
