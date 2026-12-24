//! 🚪️ procedure -> semio text: the program and its seed as one `json` run.

use crate::standards::v1::subsets::any::io::hubs::{member, warning, ProcedureProgram};
use crate::ProcedureSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_imperative_procedure_snapshot::{flow_content_snapshot_from_path, path_from_flow_content_snapshot, seed_from_text_content_snapshot};
use semio_s_artifact_stdio_semio_flow::schema::mutations::SemioFlowMutation;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::{SemioTextRun, SemioTextSnapshot, STDIO_SEMIOTEXT_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_text_mutations::schema::mutations::SemioTextMutation;

pub const TEXT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("text") };

pub struct ProcedureIntoText;

impl Serializer<ProcedureSnapshot> for ProcedureIntoText {
    const INTO: Dialect = TEXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Semantic;
    async fn serialize(from: &ProcedureSnapshot, children: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let flow = member::<SemioFlowSnapshot, SemioFlowMutation>(from, children, "flow", &from.flow.child_id).await?;
        let seed = member::<SemioTextSnapshot, SemioTextMutation>(from, children, "text", &from.text.child_id).await?;
        let program = ProcedureProgram { path: path_from_flow_content_snapshot(&flow), seed: seed_from_text_content_snapshot(&seed) };
        let diagnostics = if flow_content_snapshot_from_path(&program.path) == flow { Vec::new() } else { vec![warning("procedure.text.layout", "flow layout, labels and nodes the program does not reach are not part of the program text")] };
        let content = semio_framework_pack_json::to_json_string(&program);
        let text = SemioTextSnapshot { schema: STDIO_SEMIOTEXT_DOCUMENT_SCHEMA.into(), runs: vec![SemioTextRun { language: "json".into(), content, marks: Vec::new() }] };
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&text)), diagnostics })
    }
}
