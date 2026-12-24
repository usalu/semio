//! 📑️ program ← tsv — a register sheet (IANA tab-separated values), columns mapped by header name.
use crate::standards::v1::subsets::any::io::tables::{import_register_grid, TableImport};
use crate::standards::v1::subsets::any::schema::kernel::PluginError;
use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
use semio_s_artifact_stdio_tsv as stdio_tsv;

pub fn register() {}

/// 📥️ The composition route: the file imported into an empty program.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<ProgramSnapshot, semio_framework_diagnostic::TextError> {
    import(&ProgramSnapshot::default(), bytes).map(|import| import.snapshot).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("program←tsv: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}

pub fn import(program: &ProgramSnapshot, bytes: &[u8]) -> Result<TableImport, PluginError> {
    let text = std::str::from_utf8(bytes).map_err(|error| PluginError::Csv(error.to_string()))?;
    import_register_grid(program, &stdio_tsv::standards::iana::subsets::any::io::text::snapshot::decode_tsv(text).records)
}
