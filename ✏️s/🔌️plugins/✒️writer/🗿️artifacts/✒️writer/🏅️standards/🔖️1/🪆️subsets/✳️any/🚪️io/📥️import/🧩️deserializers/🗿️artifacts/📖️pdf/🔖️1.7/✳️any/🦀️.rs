//! 📥️ The text of a PDF as a writer document; only text can be recovered.

use crate::standards::v1::subsets::any::io::exchange::{io_refusal, leaf_snapshot, WriterFileFormat};
use crate::WriterSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::export::encode_pdf;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;

pub const PDF_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.pdf", standard: semio_framework_artifact_reference::StandardId("1.7"), subset: semio_framework_artifact_reference::SubsetId("base") };

//#region 🔖️Deserializer
pub struct PdfIntoWriter;
impl Deserializer<WriterSnapshot> for PdfIntoWriter {
    const FROM: semio_framework_artifact_reference::Dialect = PDF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<WriterSnapshot> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(io_refusal("PdfIntoWriter", "unexpected payload kind"));
        };
        let pdf = <PdfSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| io_refusal("PdfIntoWriter", error))?;
        let file = encode_pdf(&pdf).map_err(|error| io_refusal("PdfIntoWriter", error))?;
        leaf_snapshot(&file, WriterFileFormat::Pdf)
    }
}
//#endregion 🔖️Deserializer
