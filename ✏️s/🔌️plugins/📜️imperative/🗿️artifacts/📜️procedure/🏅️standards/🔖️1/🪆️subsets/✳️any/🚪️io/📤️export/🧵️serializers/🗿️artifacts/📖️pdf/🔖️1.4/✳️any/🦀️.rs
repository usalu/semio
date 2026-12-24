//! 📤️ procedure -> pdf: the steps and variables as a readable document.

use crate::standards::v1::subsets::any::io::exchange::{export_snapshot, text_error, ProcedureFileFormat};
use crate::ProcedureSnapshot;

pub fn register() {}

pub fn serialize_bytes(snapshot: &ProcedureSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    export_snapshot(snapshot, ProcedureFileFormat::Pdf).map(|file| file.bytes).map_err(|error| text_error("procedure->pdf", error))
}
