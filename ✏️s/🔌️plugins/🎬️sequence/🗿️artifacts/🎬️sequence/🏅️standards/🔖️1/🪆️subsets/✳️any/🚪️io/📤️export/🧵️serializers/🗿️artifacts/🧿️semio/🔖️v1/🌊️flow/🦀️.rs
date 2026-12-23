//! 🌊️ sequence -> `s.stdio.semio@v1/flow`: the composed content graph, one node per step and one edge per connection.

use crate::{sequence_content_snapshot_from_working, SequenceHostSnapshot, SequenceSnapshot};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};

pub const SEMIO_FLOW_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("flow") };

/// ⚠️ A typed loss of one kind of information.
pub fn loss(code: &'static str, message: impl Into<String>) -> Diagnostic {
    let mut diagnostic = Diagnostic::error(code, TextSpan::at(1, 1), message);
    diagnostic.severity = Severity::Warning;
    diagnostic
}

/// 🌱️ The steps and edges of the composed content child.
pub fn host_snapshot(from: &SequenceSnapshot) -> Result<SequenceHostSnapshot, IoError> {
    from.try_to_host_snapshot().map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::UnsupportedOwner, format!("sequence export: {error}"))))
}

pub struct SequenceIntoSemioFlow;

impl Serializer<SequenceSnapshot> for SequenceIntoSemioFlow {
    const INTO: Dialect = SEMIO_FLOW_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &SequenceSnapshot, _: &ArchiveChildren, _control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let host = neural_engine::ColdOwner::new(host_snapshot(from)?);
        let hub = sequence_content_snapshot_from_working(&host.steps, &host.edges);
        Ok(IoOutcome::clean(IoPayload::Binary(<SemioFlowSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&hub))))
    }
}
