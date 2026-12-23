//! 📤️ A writer document as CommonMark: markdown stays as written, a code language becomes a fenced block.

use crate::standards::v1::subsets::any::io::exchange::{diagnostics, export_file, io_refusal, WriterFileFormat};
use crate::WriterSnapshot;
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_s_artifact_stdio_md::MdSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};

pub const MD_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.md", standard: semio_framework_artifact_reference::StandardId("commonmark"), subset: semio_framework_artifact_reference::SubsetId("*") };

//#region 🔖️Serializer
pub struct WriterIntoMd;
impl Serializer<WriterSnapshot> for WriterIntoMd {
    const INTO: semio_framework_artifact_reference::Dialect = MD_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &WriterSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let file = export_file(from, WriterFileFormat::Md).map_err(|error| io_refusal("WriterIntoMd", error))?;
        let text = String::from_utf8(file.bytes).map_err(|error| io_refusal("WriterIntoMd", error))?;
        Ok(IoOutcome { value: IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&MdSnapshot::from_text(&text))), diagnostics: diagnostics(&file.notices) })
    }
}
//#endregion 🔖️Serializer
