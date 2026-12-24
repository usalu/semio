//! 📑️ program → tsv — the register sheet as IANA tab-separated values.
use crate::standards::v1::subsets::any::io::tables::{register_grid, TableDiagnostic, TableProblem};
use crate::standards::v1::subsets::any::schema::kernel::PluginError;
use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
use semio_s_artifact_stdio_tsv as stdio_tsv;

pub fn register() {}

pub fn serialize_bytes(snapshot: &ProgramSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    export(snapshot).map(|(text, _)| text.into_bytes()).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("program→tsv: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}

/// 📤️ The register sheet as IANA TSV text; a tab or line break inside a cell becomes a space and is reported.
pub fn export(program: &ProgramSnapshot) -> Result<(String, Vec<TableDiagnostic>), PluginError> {
    let (mut grid, mut diagnostics) = register_grid(program)?;
    for (index, row) in grid.iter_mut().enumerate() {
        for (column, cell) in row.iter_mut().enumerate() {
            if cell.contains(['\t', '\r', '\n']) {
                *cell = cell.replace(['\t', '\r', '\n'], " ");
                diagnostics.push(TableDiagnostic { problem: TableProblem::Unrepresentable, table: String::new(), row: Some(index + 1), detail: crate::standards::v1::subsets::any::io::tables::REGISTER_ROW_COLUMNS[column].to_string() });
            }
        }
    }
    let sheet = stdio_tsv::TsvSnapshot { schema: stdio_tsv::STDIO_TSV_DOCUMENT_SCHEMA.into(), records: grid, trailing_newline: true, line_ending: stdio_tsv::standards::iana::subsets::any::schema::snapshot::LineEnding::Lf };
    Ok((stdio_tsv::standards::iana::subsets::any::io::text::snapshot::encode_tsv(&sheet), diagnostics))
}
