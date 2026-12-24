//! 📕️ program ← xlsx — one sheet per program table with every field, or a single register sheet.
use crate::standards::v1::subsets::any::io::tables::{import_sheets, TableImport, TextTable};
use crate::standards::v1::subsets::any::schema::kernel::PluginError;
use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx_source;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::text_sheets;

pub fn register() {}

/// 📥️ The composition route: the file imported into an empty program.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<ProgramSnapshot, semio_framework_diagnostic::TextError> {
    import(&ProgramSnapshot::default(), bytes).map(|import| import.snapshot).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("program←xlsx: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}

pub fn import(program: &ProgramSnapshot, bytes: &[u8]) -> Result<TableImport, PluginError> {
    let workbook = decode_xlsx_source(bytes).map_err(|error| PluginError::Csv(error.to_string()))?.project_workbook().map_err(|error| PluginError::Csv(error.to_string()))?;
    import_sheets(program, &text_sheets(&workbook).into_iter().map(|sheet| TextTable { name: sheet.name, rows: sheet.rows }).collect::<Vec<_>>())
}
