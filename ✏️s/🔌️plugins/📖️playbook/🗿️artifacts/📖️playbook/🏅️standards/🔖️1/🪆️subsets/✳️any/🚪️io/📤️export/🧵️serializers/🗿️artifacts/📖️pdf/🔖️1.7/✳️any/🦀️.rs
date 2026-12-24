//! 📤️ A playbook as a PDF.

use crate::standards::v1::subsets::any::io::exchange::{diagnostics, io_refusal, leaf_file, PlaybookFileFormat};
use crate::PlaybookSnapshot;
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::decode_pdf;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;

pub const PDF_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.pdf", standard: semio_framework_artifact_reference::StandardId("1.7"), subset: semio_framework_artifact_reference::SubsetId("base") };

//#region 🔖️Serializer
/// 📤️ Writes a playbook as pdf.
pub struct PlaybookIntoPdf;
impl Serializer<PlaybookSnapshot> for PlaybookIntoPdf {
    const INTO: semio_framework_artifact_reference::Dialect = PDF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &PlaybookSnapshot, children: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let file = leaf_file(from, children, PlaybookFileFormat::Pdf).map_err(|error| io_refusal("PlaybookIntoPdf", error))?;
        let pdf = decode_pdf(&file.bytes).map_err(|error| io_refusal("PlaybookIntoPdf", error))?;
        Ok(IoOutcome { value: IoPayload::Binary(<PdfSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&pdf)), diagnostics: diagnostics(&file.notices) })
    }
}
//#endregion 🔖️Serializer
