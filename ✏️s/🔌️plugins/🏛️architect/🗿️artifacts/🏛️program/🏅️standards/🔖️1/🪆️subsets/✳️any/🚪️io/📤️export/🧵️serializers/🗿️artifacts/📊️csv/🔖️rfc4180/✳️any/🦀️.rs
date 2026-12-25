//! 🏛️ program → csv — every register and edge table flattened to one RFC 4180 register sheet.
use crate::standards::v1::subsets::any::io::tables::{register_grid, TableDiagnostic};
use crate::standards::v1::subsets::any::schema::kernel::PluginError;
use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
use semio_s_artifact_stdio_csv as stdio_csv;

pub fn serialize_bytes(snapshot: &ProgramSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    export(snapshot).map(|(text, _)| text.into_bytes()).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("program→csv: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}

/// 📤️ The register sheet as RFC 4180 text, with what it cannot carry.
pub fn export(program: &ProgramSnapshot) -> Result<(String, Vec<TableDiagnostic>), PluginError> {
    let (grid, diagnostics) = register_grid(program)?;
    let records = grid.into_iter().map(|row| stdio_csv::schema::snapshot::CsvRecord { fields: row.into_iter().map(|value| stdio_csv::schema::snapshot::CsvField { value, quoted: false }).collect() }).collect();
    let sheet = stdio_csv::CsvSnapshot { schema: stdio_csv::STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header: true, records };
    Ok((stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::encode_csv(&sheet), diagnostics))
}
