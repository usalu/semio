//! 📤️ A writer document as a Word document with its headings, lists, tables and formatting.

use crate::standards::v1::subsets::any::io::exchange::{diagnostics, export_file, io_refusal, WriterFileFormat};
use crate::WriterSnapshot;
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_s_artifact_stdio_docx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_docx;
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::DocxSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};

pub const DOCX_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.docx", standard: semio_framework_artifact_reference::StandardId("ecma-376"), subset: semio_framework_artifact_reference::SubsetId("*") };

//#region 🔖️Serializer
pub struct WriterIntoDocx;
impl Serializer<WriterSnapshot> for WriterIntoDocx {
    const INTO: semio_framework_artifact_reference::Dialect = DOCX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &WriterSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let file = export_file(from, WriterFileFormat::Docx).map_err(|error| io_refusal("WriterIntoDocx", error))?;
        let docx = decode_docx(&file.bytes).map_err(|error| io_refusal("WriterIntoDocx", error))?;
        Ok(IoOutcome { value: IoPayload::Binary(<DocxSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&docx)), diagnostics: diagnostics(&file.notices) })
    }
}
//#endregion 🔖️Serializer
