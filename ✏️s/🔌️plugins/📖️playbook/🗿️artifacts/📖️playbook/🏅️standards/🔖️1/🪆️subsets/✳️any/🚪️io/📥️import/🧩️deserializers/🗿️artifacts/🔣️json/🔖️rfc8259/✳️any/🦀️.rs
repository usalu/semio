//! 📥️ A whole composed playbook as JSON.

use crate::standards::v1::subsets::any::io::exchange::{io_refusal, leaf_snapshot, PlaybookFileFormat};
use crate::PlaybookSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_s_artifact_stdio_json::JsonSnapshot;

pub const JSON_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.json", standard: semio_framework_artifact_reference::StandardId("rfc8259"), subset: semio_framework_artifact_reference::SubsetId("*") };

//#region 🔖️Deserializer
/// 📥️ Reads a playbook from json.
pub struct JsonIntoPlaybook;
impl Deserializer<PlaybookSnapshot> for JsonIntoPlaybook {
    const FROM: semio_framework_artifact_reference::Dialect = JSON_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<PlaybookSnapshot> {
        let IoPayload::Text(text) = payload else {
            return Err(io_refusal("JsonIntoPlaybook", "unexpected payload kind"));
        };
        let json = <JsonSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| io_refusal("JsonIntoPlaybook", error))?;
        leaf_snapshot(semio_framework_pack_json::to_string(&json.to_pack_value()).as_bytes(), PlaybookFileFormat::Json)
    }
}
//#endregion 🔖️Deserializer
