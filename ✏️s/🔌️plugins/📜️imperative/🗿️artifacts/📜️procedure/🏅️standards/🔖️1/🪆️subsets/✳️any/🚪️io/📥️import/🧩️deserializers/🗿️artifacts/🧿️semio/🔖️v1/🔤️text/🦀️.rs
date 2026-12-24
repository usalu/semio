//! 🚪️ procedure <- semio text: the concatenated runs are the program's JSON record; other prose is refused.

use crate::standards::v1::subsets::any::io::hubs::{composed, refused, warning, ProcedureProgram};
use crate::ProcedureSnapshot;
use semio_os_kernel::io::io_mechanism::{ComposedDeserializer, ComposedSnapshot};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::SemioTextSnapshot;

pub const TEXT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("text") };

pub struct TextIntoProcedure;

impl ComposedDeserializer<ProcedureSnapshot> for TextIntoProcedure {
    const FROM: Dialect = TEXT_DIALECT;
    const INTO: Dialect = crate::PROCEDURE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Semantic;
    async fn deserialize(payload: &IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<ComposedSnapshot<ProcedureSnapshot>> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(refused("expected a binary semio text payload"));
        };
        let text = <SemioTextSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(refused)?;
        let content: String = text.runs.iter().map(|run| run.content.as_str()).collect();
        let program: ProcedureProgram = semio_framework_pack_json::from_json_str(&content, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refused(format!("the text is not a program record: {error}")))?;
        let diagnostics = if text.runs.iter().all(|run| run.marks.is_empty()) { Vec::new() } else { vec![warning("procedure.text.marks", "text marks are not part of a program")] };
        Ok(IoOutcome { value: composed(&program, control)?, diagnostics })
    }
}
