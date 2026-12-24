//! 📥️ procedure <- txt: the readable plain text document read back into steps and variables.

use crate::standards::v1::subsets::any::io::exchange::{import_snapshot, text_error, ProcedureFileFormat};
use crate::ProcedureSnapshot;

pub fn register() {}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<ProcedureSnapshot, semio_framework_diagnostic::TextError> {
    import_snapshot(bytes, ProcedureFileFormat::Txt).map(|(snapshot, _)| snapshot).map_err(|error| text_error("procedure<-txt", error))
}
