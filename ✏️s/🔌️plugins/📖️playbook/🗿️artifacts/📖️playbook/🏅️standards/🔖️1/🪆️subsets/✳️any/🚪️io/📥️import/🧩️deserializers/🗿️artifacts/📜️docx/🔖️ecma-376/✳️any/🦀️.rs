//! 📥️ A Word playbook document.

use crate::standards::v1::subsets::any::io::exchange::{io_refusal, leaf_snapshot, PlaybookFileFormat};
use crate::PlaybookSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_s_artifact_stdio_docx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_docx;
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::DocxSnapshot;

pub const DOCX_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.docx", standard: semio_framework_artifact_reference::StandardId("ecma-376"), subset: semio_framework_artifact_reference::SubsetId("*") };

//#region 🔖️Deserializer
/// 📥️ Reads a playbook from docx.
pub struct DocxIntoPlaybook;
impl Deserializer<PlaybookSnapshot> for DocxIntoPlaybook {
    const FROM: semio_framework_artifact_reference::Dialect = DOCX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<PlaybookSnapshot> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(io_refusal("DocxIntoPlaybook", "unexpected payload kind"));
        };
        let docx = <DocxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| io_refusal("DocxIntoPlaybook", error))?;
        let file = encode_docx(&docx).map_err(|error| io_refusal("DocxIntoPlaybook", error))?;
        leaf_snapshot(&file, PlaybookFileFormat::Docx)
    }
}
//#endregion 🔖️Deserializer
