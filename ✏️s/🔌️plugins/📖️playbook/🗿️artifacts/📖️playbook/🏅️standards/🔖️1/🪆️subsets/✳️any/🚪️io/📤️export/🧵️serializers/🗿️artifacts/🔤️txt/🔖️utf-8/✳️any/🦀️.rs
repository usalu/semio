//! 📤️ A playbook as plain text: the readable document, one line per heading, attribute and paragraph.

use crate::standards::v1::subsets::any::io::exchange::{diagnostics, io_refusal, leaf_file, PlaybookFileFormat};
use crate::PlaybookSnapshot;
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};

pub const TXT_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework::io_schema::CARRIER_TEXT;

//#region 🔖️Serializer
/// 📤️ Writes a playbook as txt.
pub struct PlaybookIntoTxt;
impl Serializer<PlaybookSnapshot> for PlaybookIntoTxt {
    const INTO: semio_framework_artifact_reference::Dialect = TXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &PlaybookSnapshot, children: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let file = leaf_file(from, children, PlaybookFileFormat::Txt).map_err(|error| io_refusal("PlaybookIntoTxt", error))?;
        let text = String::from_utf8(file.bytes).map_err(|error| io_refusal("PlaybookIntoTxt", error))?;
        Ok(IoOutcome { value: IoPayload::Text(text), diagnostics: diagnostics(&file.notices) })
    }
}
//#endregion 🔖️Serializer
