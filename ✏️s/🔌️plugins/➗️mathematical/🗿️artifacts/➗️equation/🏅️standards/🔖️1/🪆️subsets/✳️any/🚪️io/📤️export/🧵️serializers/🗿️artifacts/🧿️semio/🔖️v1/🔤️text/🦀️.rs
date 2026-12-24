//! 🚪️ equation -> semio text: one unmarked run holding the artifact's own DSL text.

use crate::EquationSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::{SemioTextRun, SemioTextSnapshot, STDIO_SEMIOTEXT_DOCUMENT_SCHEMA};

pub const TEXT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("text") };

pub struct EquationIntoText;

impl Serializer<EquationSnapshot> for EquationIntoText {
    const INTO: Dialect = TEXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &EquationSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let content = pack::snapshot::ArtifactDsl::print_dsl(from);
        let text = SemioTextSnapshot { schema: STDIO_SEMIOTEXT_DOCUMENT_SCHEMA.into(), runs: vec![SemioTextRun { language: String::new(), content, marks: Vec::new() }] };
        Ok(IoOutcome::clean(IoPayload::Binary(<SemioTextSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&text))))
    }
}
