//! 📥️ A CommonMark document as a markdown writer document.

use crate::standards::v1::subsets::any::io::exchange::{io_refusal, leaf_snapshot, WriterFileFormat};
use crate::WriterSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_s_artifact_stdio_md::MdSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;

pub const MD_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.md", standard: semio_framework_artifact_reference::StandardId("commonmark"), subset: semio_framework_artifact_reference::SubsetId("*") };

//#region 🔖️Deserializer
pub struct MdIntoWriter;
impl Deserializer<WriterSnapshot> for MdIntoWriter {
    const FROM: semio_framework_artifact_reference::Dialect = MD_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<WriterSnapshot> {
        let IoPayload::Text(text) = payload else {
            return Err(io_refusal("MdIntoWriter", "unexpected payload kind"));
        };
        let md = <MdSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| io_refusal("MdIntoWriter", error))?;
        leaf_snapshot(md.to_text().as_bytes(), WriterFileFormat::Md)
    }
}
//#endregion 🔖️Deserializer
