//! 🚪️ equation <- semio text: the concatenated runs are parsed as the artifact's own DSL text; marks and language tags
//! are reported as dropped.

use crate::standards::v1::subsets::any::io::{invalid_payload, io_warning, pack_decode_refusal};
use crate::EquationSnapshot;
use semio_os_kernel::io::io_mechanism::{deserialize_dsl_txt, Deserializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::SemioTextSnapshot;

pub const TEXT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("text") };

pub struct TextIntoEquation;

impl Deserializer<EquationSnapshot> for TextIntoEquation {
    const FROM: Dialect = TEXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<EquationSnapshot> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(invalid_payload("TextIntoEquation", "expected a binary semio text payload"));
        };
        let text = <SemioTextSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| pack_decode_refusal("TextIntoEquation", error))?;
        let source = IoPayload::Text(text.runs.iter().map(|run| run.content.as_str()).collect());
        let mut outcome = deserialize_dsl_txt::<EquationSnapshot>(&source)?;
        if text.runs.iter().any(|run| !run.marks.is_empty() || !run.language.is_empty()) {
            outcome.diagnostics.push(io_warning("equation.text.marks", "text marks and language tags are not part of an equation"));
        }
        Ok(outcome)
    }
}
