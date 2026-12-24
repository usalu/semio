//! 🚪️ procedure -> semio flow: the `flow` child as it is; the seed has no place in a flow graph.

use crate::standards::v1::subsets::any::io::hubs::{member, warning};
use crate::ProcedureSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_flow::schema::mutations::SemioFlowMutation;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::SemioTextSnapshot;
use semio_s_artifact_stdio_semio_text_mutations::schema::mutations::SemioTextMutation;

pub const FLOW_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("flow") };

pub struct ProcedureIntoFlow;

impl Serializer<ProcedureSnapshot> for ProcedureIntoFlow {
    const INTO: Dialect = FLOW_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ProcedureSnapshot, children: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let flow = member::<SemioFlowSnapshot, SemioFlowMutation>(from, children, "flow", &from.flow.child_id).await?;
        let seed = member::<SemioTextSnapshot, SemioTextMutation>(from, children, "text", &from.text.child_id).await?;
        let diagnostics = if seed.runs.iter().all(|run| run.content.is_empty()) { Vec::new() } else { vec![warning("procedure.flow.seed", "the initial variables are not part of a flow graph")] };
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&flow)), diagnostics })
    }
}
