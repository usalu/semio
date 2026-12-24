//! 📕️ The inputs as XLSX: one sheet per list, a `general` sheet for single fields and an `index` naming them.

use crate::formats::{GENERAL_SHEET, INDEX_SHEET, ITEM_COLUMN};
use crate::leaves::{cell_text, flatten, path_text, Kind, Path, Schema, Segment};
use crate::ExchangeError;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};

/// 📤️ `value` as XLSX bytes.
pub fn write(value: &DslValue, schema: &Schema) -> Result<Vec<u8>, ExchangeError> {
    encode_xlsx(&build_minimal_xlsx(workbook(value, schema))).map_err(|error| ExchangeError::new("xlsx", error.to_string()))
}

struct Table {
    template: String,
    columns: Vec<String>,
    rows: Vec<(String, Vec<(usize, Path, DslValue)>)>,
}

fn tables(value: &DslValue) -> Vec<Table> {
    let mut tables = vec![Table { template: String::new(), columns: Vec::new(), rows: Vec::new() }];
    for (path, leaf) in flatten(value) {
        let split = path.iter().rposition(|segment| matches!(segment, Segment::Index(_))).map_or(0, |last| last + 1);
        let mut template = String::new();
        let mut indices = Vec::new();
        for (position, segment) in path[..split].iter().enumerate() {
            match segment {
                Segment::Key(key) => {
                    if position > 0 {
                        template.push('.');
                    }
                    template.push_str(&crate::leaves::escape_key(key));
                }
                Segment::Index(index) => {
                    template.push_str("[]");
                    indices.push(index.to_string());
                }
            }
        }
        let column = if split == path.len() && split > 0 { ITEM_COLUMN.to_string() } else { path_text(&path[split..]) };
        let position = match tables.iter().position(|table| table.template == template) {
            Some(position) => position,
            None => {
                tables.push(Table { template, columns: Vec::new(), rows: Vec::new() });
                tables.len() - 1
            }
        };
        let table = &mut tables[position];
        let row = if table.template.is_empty() { column.clone() } else { indices.join("/") };
        let column_index = match table.columns.iter().position(|name| *name == column) {
            Some(index) => index,
            None => {
                table.columns.push(column);
                table.columns.len() - 1
            }
        };
        match table.rows.iter_mut().find(|(id, _)| *id == row) {
            Some((_, cells)) => cells.push((column_index, path, leaf)),
            None => table.rows.push((row, vec![(column_index, path, leaf)])),
        }
    }
    tables
}

fn sheet_name(template: &str, taken: &[String]) -> String {
    let base: String = template.replace("[]", "").chars().map(|c| if matches!(c, '[' | ']' | ':' | '*' | '?' | '/' | '\\' | '\'') { '_' } else { c }).collect();
    let base = if base.is_empty() { "list".to_string() } else { base };
    let mut name: String = base.chars().take(31).collect();
    let mut number = 2;
    while taken.iter().any(|other| other.eq_ignore_ascii_case(&name)) {
        let suffix = format!("~{number}");
        name = base.chars().take(31 - suffix.len()).chain(suffix.chars()).collect();
        number += 1;
    }
    name
}

fn text_cell(row: usize, col: usize, text: String) -> XlsxCell {
    XlsxCell { row: row as u32 + 1, col: col as u32, value: XlsxCellValue::InlineString(text) }
}

fn value_cell(row: usize, col: usize, leaf: &DslValue, kind: Kind) -> XlsxCell {
    const EXACT: f64 = 9_007_199_254_740_992.0;
    let value = match leaf {
        DslValue::Bool(flag) => XlsxCellValue::Boolean(*flag),
        DslValue::Number(number) if number.as_f64().is_finite() && number.as_f64().abs() < EXACT => XlsxCellValue::Number(number.as_f64()),
        other => XlsxCellValue::InlineString(cell_text(other, kind)),
    };
    XlsxCell { row: row as u32 + 1, col: col as u32, value }
}

fn workbook(value: &DslValue, schema: &Schema) -> XlsxWorkbook {
    let mut taken = vec![INDEX_SHEET.to_string(), GENERAL_SHEET.to_string()];
    let mut index = vec![text_cell(0, 0, "sheet".into()), text_cell(0, 1, "path".into())];
    let mut sheets = Vec::new();
    for (position, table) in tables(value).into_iter().enumerate() {
        let general = table.template.is_empty();
        let name = if general { GENERAL_SHEET.to_string() } else { sheet_name(&table.template, &taken) };
        if !general {
            taken.push(name.clone());
        }
        index.push(text_cell(position + 1, 0, name.clone()));
        index.push(text_cell(position + 1, 1, table.template.clone()));
        let mut cells = Vec::new();
        if general {
            cells.push(text_cell(0, 0, "field".into()));
            cells.push(text_cell(0, 1, "value".into()));
            for (row, (field, entries)) in table.rows.iter().enumerate() {
                cells.push(text_cell(row + 1, 0, field.clone()));
                for (_, path, leaf) in entries {
                    cells.push(value_cell(row + 1, 1, leaf, schema.kind(path)));
                }
            }
        } else {
            cells.push(text_cell(0, 0, "#".into()));
            cells.extend(table.columns.iter().enumerate().map(|(col, column)| text_cell(0, col + 1, column.clone())));
            for (row, (id, entries)) in table.rows.iter().enumerate() {
                cells.push(text_cell(row + 1, 0, id.clone()));
                for (column, path, leaf) in entries {
                    cells.push(value_cell(row + 1, column + 1, leaf, schema.kind(path)));
                }
            }
        }
        sheets.push(XlsxSheet { name, cells });
    }
    sheets.insert(0, XlsxSheet { name: INDEX_SHEET.into(), cells: index });
    XlsxWorkbook { date_1904: false, sheets, shared_strings: Vec::new() }
}
