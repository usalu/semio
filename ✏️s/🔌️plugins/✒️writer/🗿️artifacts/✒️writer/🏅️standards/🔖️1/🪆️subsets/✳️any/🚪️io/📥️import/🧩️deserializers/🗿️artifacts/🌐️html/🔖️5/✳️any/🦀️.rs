//! 📥️ An HTML page as a writer document: headings, lists, tables and formatting become markdown.

use crate::standards::v1::subsets::any::io::exchange::{io_refusal, leaf_snapshot, WriterFileFormat};
use crate::WriterSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::schema::snapshot::HtmlSnapshot;
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::io::text::snapshot::write_html_document;
use semio_os_kernel::io::io_mechanism::Deserializer;

pub const HTML_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.html", standard: semio_framework_artifact_reference::StandardId("5"), subset: semio_framework_artifact_reference::SubsetId("*") };

//#region 🔖️Deserializer
pub struct HtmlIntoWriter;
impl Deserializer<WriterSnapshot> for HtmlIntoWriter {
    const FROM: semio_framework_artifact_reference::Dialect = HTML_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<WriterSnapshot> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(io_refusal("HtmlIntoWriter", "unexpected payload kind"));
        };
        let html = <HtmlSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| io_refusal("HtmlIntoWriter", error))?;
        leaf_snapshot(write_html_document(&html).as_bytes(), WriterFileFormat::Html)
    }
}
//#endregion 🔖️Deserializer
