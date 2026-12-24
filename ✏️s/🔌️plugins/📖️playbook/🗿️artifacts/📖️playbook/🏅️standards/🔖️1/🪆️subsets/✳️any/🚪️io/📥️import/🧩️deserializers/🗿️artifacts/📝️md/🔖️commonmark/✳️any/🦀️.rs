//! 📥️ A CommonMark playbook document.

use crate::standards::v1::subsets::any::io::exchange::{io_refusal, leaf_snapshot, PlaybookFileFormat};
use crate::PlaybookSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_s_artifact_stdio_md::MdSnapshot;

pub const MD_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.md", standard: semio_framework_artifact_reference::StandardId("commonmark"), subset: semio_framework_artifact_reference::SubsetId("*") };

//#region 🔖️Deserializer
/// 📥️ Reads a playbook from md.
pub struct MdIntoPlaybook;
impl Deserializer<PlaybookSnapshot> for MdIntoPlaybook {
    const FROM: semio_framework_artifact_reference::Dialect = MD_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<PlaybookSnapshot> {
        let IoPayload::Text(text) = payload else {
            return Err(io_refusal("MdIntoPlaybook", "unexpected payload kind"));
        };
        let md = <MdSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| io_refusal("MdIntoPlaybook", error))?;
        leaf_snapshot(md.to_text().as_bytes(), PlaybookFileFormat::Md)
    }
}
//#endregion 🔖️Deserializer
