//! 📤️ A playbook as CommonMark: a heading per playbook, step and block with its attribute list.

use crate::standards::v1::subsets::any::io::exchange::{diagnostics, io_refusal, leaf_file, PlaybookFileFormat};
use crate::PlaybookSnapshot;
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_s_artifact_stdio_md::MdSnapshot;

pub const MD_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.md", standard: semio_framework_artifact_reference::StandardId("commonmark"), subset: semio_framework_artifact_reference::SubsetId("*") };

//#region 🔖️Serializer
/// 📤️ Writes a playbook as md.
pub struct PlaybookIntoMd;
impl Serializer<PlaybookSnapshot> for PlaybookIntoMd {
    const INTO: semio_framework_artifact_reference::Dialect = MD_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &PlaybookSnapshot, children: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let file = leaf_file(from, children, PlaybookFileFormat::Md).map_err(|error| io_refusal("PlaybookIntoMd", error))?;
        let text = String::from_utf8(file.bytes).map_err(|error| io_refusal("PlaybookIntoMd", error))?;
        Ok(IoOutcome { value: IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&MdSnapshot::from_text(&text))), diagnostics: diagnostics(&file.notices) })
    }
}
//#endregion 🔖️Serializer
