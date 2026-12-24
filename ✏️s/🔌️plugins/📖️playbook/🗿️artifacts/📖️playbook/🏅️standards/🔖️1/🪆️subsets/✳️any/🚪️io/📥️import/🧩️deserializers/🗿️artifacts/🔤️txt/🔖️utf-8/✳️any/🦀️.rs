//! 📥️ A plain text playbook.

use crate::standards::v1::subsets::any::io::exchange::{io_refusal, leaf_snapshot, PlaybookFileFormat};
use crate::PlaybookSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_os_kernel::io::io_mechanism::Deserializer;

pub const TXT_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework::io_schema::CARRIER_TEXT;

//#region 🔖️Deserializer
/// 📥️ Reads a playbook from txt.
pub struct TxtIntoPlaybook;
impl Deserializer<PlaybookSnapshot> for TxtIntoPlaybook {
    const FROM: semio_framework_artifact_reference::Dialect = TXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<PlaybookSnapshot> {
        let IoPayload::Text(text) = payload else {
            return Err(io_refusal("TxtIntoPlaybook", "unexpected payload kind"));
        };
        leaf_snapshot(text.as_bytes(), PlaybookFileFormat::Txt)
    }
}
//#endregion 🔖️Deserializer
