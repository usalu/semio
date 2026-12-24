//! 📤️ The whole composed playbook, steps and blocks included, as JSON.

use crate::standards::v1::subsets::any::io::exchange::{diagnostics, io_refusal, leaf_file, PlaybookFileFormat};
use crate::PlaybookSnapshot;
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_s_artifact_stdio_json::JsonSnapshot;

pub const JSON_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.json", standard: semio_framework_artifact_reference::StandardId("rfc8259"), subset: semio_framework_artifact_reference::SubsetId("*") };

//#region 🔖️Serializer
/// 📤️ Writes a playbook as json.
pub struct PlaybookIntoJson;
impl Serializer<PlaybookSnapshot> for PlaybookIntoJson {
    const INTO: semio_framework_artifact_reference::Dialect = JSON_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &PlaybookSnapshot, children: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let file = leaf_file(from, children, PlaybookFileFormat::Json).map_err(|error| io_refusal("PlaybookIntoJson", error))?;
        let text = String::from_utf8(file.bytes).map_err(|error| io_refusal("PlaybookIntoJson", error))?;
        let json = JsonSnapshot::from_value(semio_framework_pack_json::from_dsl_value(&semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| io_refusal("PlaybookIntoJson", error))?));
        Ok(IoOutcome { value: IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&json)), diagnostics: diagnostics(&file.notices) })
    }
}
//#endregion 🔖️Serializer
