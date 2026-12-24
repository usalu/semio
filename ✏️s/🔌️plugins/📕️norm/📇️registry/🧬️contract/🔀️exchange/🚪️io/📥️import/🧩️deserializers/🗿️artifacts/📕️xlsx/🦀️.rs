//! 📕️ The inputs from XLSX.

use crate::formats::{INDEX_SHEET, ITEM_COLUMN};
use crate::leaves::{parse_cell, parse_path, unflatten, Path, Schema};
use crate::ExchangeError;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::text_sheets;

fn row_path(template: &str, id: &str, column: &str, place: &str) -> Result<Path, ExchangeError> {
    let parts: Vec<&str> = template.split("[]").collect();
    let indices: Vec<&str> = id.split('/').collect();
    if indices.len() + 1 != parts.len() {
        return Err(ExchangeError::new(place, format!("'#' must hold {} number(s) joined by '/'", parts.len() - 1)));
    }
    let mut text = String::new();
    for (part, index) in parts.iter().zip(&indices) {
        text.push_str(part);
        text.push('[');
        text.push_str(index.trim());
        text.push(']');
    }
    text.push_str(parts[parts.len() - 1]);
    if column != ITEM_COLUMN {
        text.push('.');
        text.push_str(column);
    }
    parse_path(&text)
}

/// 📥️ The value tree of a workbook as the export lays it out.
pub fn read(bytes: &[u8], schema: &Schema) -> Result<DslValue, ExchangeError> {
    let snapshot = decode_xlsx(bytes).map_err(|error| ExchangeError::new("xlsx", error.to_string()))?;
    let sheets = text_sheets(&snapshot.project_workbook().map_err(|error| ExchangeError::new("xlsx", error.to_string()))?);
    let sheet = |name: &str| sheets.iter().find(|sheet| sheet.name == name).ok_or_else(|| ExchangeError::new(name, "the sheet is missing"));
    let cell = |row: &[String], col: usize| row.get(col).map(String::as_str).unwrap_or_default().to_string();
    let mut leaves = Vec::new();
    let mut known = vec![INDEX_SHEET.to_string()];
    for entry in sheet(INDEX_SHEET)?.rows.iter().skip(1) {
        let (name, template) = (cell(entry, 0), cell(entry, 1));
        if name.is_empty() {
            continue;
        }
        known.push(name.clone());
        let table = sheet(&name)?;
        let header = table.rows.first().cloned().unwrap_or_default();
        for (row, values) in table.rows.iter().enumerate().skip(1) {
            if values.iter().all(String::is_empty) {
                continue;
            }
            let place = format!("{name} row {}", row + 1);
            if template.is_empty() {
                let path = parse_path(&cell(values, 0))?;
                if let Some(value) = parse_cell(&cell(values, 1), schema.kind(&path), &place)? {
                    leaves.push((path, value));
                }
                continue;
            }
            for (col, text) in values.iter().enumerate().skip(1).filter(|(_, text)| !text.is_empty()) {
                let column = cell(&header, col);
                if column.is_empty() {
                    return Err(ExchangeError::new(place, format!("column {} has no name", col + 1)));
                }
                let path = row_path(&template, &cell(values, 0), &column, &place)?;
                if let Some(value) = parse_cell(text, schema.kind(&path), &place)? {
                    leaves.push((path, value));
                }
            }
        }
    }
    if let Some(extra) = sheets.iter().find(|sheet| !known.contains(&sheet.name) && sheet.rows.iter().flatten().any(|text| !text.is_empty())) {
        return Err(ExchangeError::new(extra.name.clone(), "the sheet is not listed on 'index', its content would be lost"));
    }
    unflatten(leaves)
}
