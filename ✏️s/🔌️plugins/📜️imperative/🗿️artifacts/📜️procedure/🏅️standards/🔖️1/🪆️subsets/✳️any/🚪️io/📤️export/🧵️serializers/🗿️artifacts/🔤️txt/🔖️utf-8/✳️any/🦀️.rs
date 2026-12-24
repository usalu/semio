//! 📤️ procedure -> txt: the steps and variables as a readable plain text document.

use crate::standards::v1::subsets::any::io::exchange::{export_snapshot, text_error, ProcedureFileFormat};
use crate::ProcedureSnapshot;

pub fn register() {}

pub fn serialize_bytes(snapshot: &ProcedureSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    export_snapshot(snapshot, ProcedureFileFormat::Txt).map(|file| file.bytes).map_err(|error| text_error("procedure->txt", error))
}
