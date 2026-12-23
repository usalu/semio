//! 📥️ A UTF-8 text file, verbatim, as a plain-text writer document.

use crate::standards::v1::subsets::any::io::exchange::{io_refusal, leaf_snapshot, WriterFileFormat};
use crate::WriterSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_os_kernel::io::io_mechanism::Deserializer;

pub const TXT_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework::io_schema::CARRIER_TEXT;

//#region 🔖️Deserializer
pub struct TxtIntoWriter;
impl Deserializer<WriterSnapshot> for TxtIntoWriter {
    const FROM: semio_framework_artifact_reference::Dialect = TXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<WriterSnapshot> {
        let IoPayload::Text(text) = payload else {
            return Err(io_refusal("TxtIntoWriter", "unexpected payload kind"));
        };
        leaf_snapshot(text.as_bytes(), WriterFileFormat::Txt)
    }
}
//#endregion 🔖️Deserializer
