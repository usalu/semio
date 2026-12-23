//! 📤️ The readable text of a writer document: markdown is rendered, everything else is written verbatim.

use crate::standards::v1::subsets::any::io::exchange::{diagnostics, export_file, io_refusal, WriterFileFormat};
use crate::WriterSnapshot;
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};

pub const TXT_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework::io_schema::CARRIER_TEXT;

//#region 🔖️Serializer
pub struct WriterIntoTxt;
impl Serializer<WriterSnapshot> for WriterIntoTxt {
    const INTO: semio_framework_artifact_reference::Dialect = TXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &WriterSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let file = export_file(from, WriterFileFormat::Txt).map_err(|error| io_refusal("WriterIntoTxt", error))?;
        let text = String::from_utf8(file.bytes).map_err(|error| io_refusal("WriterIntoTxt", error))?;
        Ok(IoOutcome { value: IoPayload::Text(text), diagnostics: diagnostics(&file.notices) })
    }
}
//#endregion 🔖️Serializer
