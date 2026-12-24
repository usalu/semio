//! 📤️ procedure -> html: the steps and variables as a readable HTML document.

use crate::standards::v1::subsets::any::io::exchange::{export_snapshot, text_error, ProcedureFileFormat};
use crate::ProcedureSnapshot;

pub fn register() {}

pub fn serialize_bytes(snapshot: &ProcedureSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    export_snapshot(snapshot, ProcedureFileFormat::Html).map(|file| file.bytes).map_err(|error| text_error("procedure->html", error))
}
