//! 📤️ A writer document as an HTML page.

use crate::standards::v1::subsets::any::io::exchange::{diagnostics, export_file, io_refusal, WriterFileFormat};
use crate::WriterSnapshot;
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::schema::snapshot::HtmlSnapshot;
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::io::text::snapshot::parse_html_document;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};

pub const HTML_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.html", standard: semio_framework_artifact_reference::StandardId("5"), subset: semio_framework_artifact_reference::SubsetId("*") };

//#region 🔖️Serializer
pub struct WriterIntoHtml;
impl Serializer<WriterSnapshot> for WriterIntoHtml {
    const INTO: semio_framework_artifact_reference::Dialect = HTML_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &WriterSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let file = export_file(from, WriterFileFormat::Html).map_err(|error| io_refusal("WriterIntoHtml", error))?;
        let text = String::from_utf8(file.bytes).map_err(|error| io_refusal("WriterIntoHtml", error))?;
        let html = parse_html_document(&text).map_err(|error| io_refusal("WriterIntoHtml", error))?;
        Ok(IoOutcome { value: IoPayload::Binary(<HtmlSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&html)), diagnostics: diagnostics(&file.notices) })
    }
}
//#endregion 🔖️Serializer
