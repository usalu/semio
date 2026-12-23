//! 🧵️ `s.bim.model@1/*` → `s.stdio.xlsx@ecma-376/*`: the tables of the CSV leaf (one sheet per schedule, then the diagnostics) as a workbook of typed cells written by the stdio XLSX codec.
//! 🔖 `IoFidelity::Lossy`: cells keep values only, not units, formulas or styling.

use crate::standards::v1::subsets::any::io::export::csv::diagnostics_records;
use crate::standards::v1::subsets::any::io::with_inferred;
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::{RowKind, ScheduleCell, ScheduleTable};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, Schedule};
use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};

/// 🪪️ The ECMA-376 dialect this leaf writes.
pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

/// 🏷️ A sheet name that Excel accepts and that no earlier sheet uses: at most 31 characters, without `[]:*?/\`.
pub fn sheet_name(wanted: &str, used: &[String]) -> String {
    let clean: String = wanted.chars().map(|c| if "[]:*?/\\".contains(c) { ' ' } else { c }).collect();
    let clean = if clean.trim().is_empty() { "Sheet" } else { clean.trim() };
    (1..)
        .map(|n| {
            let suffix = if n == 1 { String::new() } else { format!(" {n}") };
            format!("{}{suffix}", clean.chars().take(31 - suffix.len()).collect::<String>())
        })
        .find(|name| !used.iter().any(|other| other.eq_ignore_ascii_case(name)))
        .expect("an unused name exists")
}

fn sheet(name: String, rows: Vec<Vec<XlsxCellValue>>) -> XlsxSheet {
    let cells = rows
        .into_iter()
        .enumerate()
        .flat_map(|(row, values)| values.into_iter().enumerate().filter(|(_, value)| !matches!(value, XlsxCellValue::Empty)).map(move |(col, value)| XlsxCell { row: row as u32 + 1, col: col as u32, value }))
        .collect();
    XlsxSheet { name, cells }
}

fn schedule_rows(schedule: &Schedule, table: &ScheduleTable) -> Vec<Vec<XlsxCellValue>> {
    let mut rows = vec![schedule.columns.iter().map(|column| XlsxCellValue::InlineString(column.heading.clone().unwrap_or_else(|| column.key.token()))).collect::<Vec<_>>()];
    for row in &table.rows {
        let mut cells: Vec<XlsxCellValue> = row
            .cells
            .iter()
            .map(|cell| match cell {
                ScheduleCell::Empty => XlsxCellValue::Empty,
                ScheduleCell::Text { value } => XlsxCellValue::InlineString(value.clone()),
                ScheduleCell::Number { value } => XlsxCellValue::Number(*value),
            })
            .collect();
        if row.kind == RowKind::Total {
            if let Some(first) = cells.iter_mut().find(|cell| matches!(cell, XlsxCellValue::Empty)) {
                *first = XlsxCellValue::InlineString("total".to_string());
            }
        }
        rows.push(cells);
    }
    rows
}

/// 📘️ The workbook of a model: the schedules in id order, then the diagnostics.
pub fn xlsx_workbook(model: &ModelSnapshot, inferred: &ModelInference) -> XlsxWorkbook {
    let mut used: Vec<String> = Vec::new();
    let mut sheets = Vec::new();
    for (id, schedule) in &model.schedules {
        let name = sheet_name(&schedule.name, &used);
        used.push(name.clone());
        sheets.push(sheet(name, schedule_rows(schedule, inferred.schedules.get(id).unwrap_or(&ScheduleTable::default()))));
    }
    let diagnostics = diagnostics_records(&inferred.diagnostics).into_iter().map(|record| record.into_iter().map(XlsxCellValue::InlineString).collect()).collect();
    sheets.push(sheet(sheet_name("Diagnostics", &used), diagnostics));
    XlsxWorkbook { date_1904: false, sheets, shared_strings: Vec::new() }
}

/// ✍️ The XLSX bytes of the schedules of a model.
pub fn export_xlsx(model: &ModelSnapshot, inferred: &ModelInference) -> Result<Vec<u8>, String> {
    encode_xlsx(&build_minimal_xlsx(xlsx_workbook(model, inferred))).map_err(|error| format!("{error:?}"))
}

/// ⚠️ What a workbook does not keep of the model.
pub fn notes() -> Vec<String> {
    vec!["only the schedules and the diagnostics are written, as values without units, formulas or styling".to_string()]
}

/// 📕️ The XLSX serializer of the BIM model.
pub struct ModelIntoXlsx;

impl Serializer<ModelSnapshot> for ModelIntoXlsx {
    const INTO: Dialect = XLSX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, _: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let bytes = with_inferred("ModelIntoXlsx", from, |inferred| export_xlsx(from, inferred))?.map_err(|message| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("ModelIntoXlsx: {message}"))))?;
        let notes = notes();
        let diagnostics = notes.into_iter().map(|message| semio_framework_diagnostic::Diagnostic { code: semio_framework_diagnostic::FaultCode::new("bim.xlsx.export.lossy"), severity: semio_framework_diagnostic::Severity::Warning, span: Default::default(), message, expected: None, scope: Default::default() }).collect();
        Ok(IoOutcome { value: IoPayload::Binary(bytes), diagnostics })
    }
}
