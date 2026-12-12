//! 📊️ Sparse, windowed, read-only worksheet grids for the XLSX viewer.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XLSX_MAX_COLUMN;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XLSX_MAX_ROW;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
use crate::viewer::xlsx::standards::v_ecma_376::subsets::base::render_xlsx_cell_value;
use crate::viewer::xlsx::standards::v_ecma_376::subsets::base::xlsx_viewer_labels;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_plugin::app::{editable_table_window_row_at, TableWindowKit, WindowKit, WindowedEditableTableCell};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::plugin_app_close_prelude::HasBase;
use semio_plugin::{BuiltNode, PluginAssemblyError, TreeWindows, UiLabel, UiText, WindowKindDefinition};
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::BTreeMap;

pub const WINDOW_KIND_ID: &str = TableWindowKit::KIND_ID;
pub const BODY_KEY: &str = TableWindowKit::KIND_ID;
const VIEWER_CONTROLLER_ID: &str = "s.stdio.xlsx@ecma-376/*#viewer";

pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition { label: LocalizedLabel::native("Worksheet", "Arbeitsblatt"), icon_id: "table-2".into(), ..TableWindowKit::window_kind() }
}

fn grid_extent(sheet: &XlsxSheet) -> (usize, usize) {
    let max_row = sheet.cells.iter().map(|cell| cell.row).max().unwrap_or(0);
    let max_column = sheet.cells.iter().map(|cell| cell.col).max();
    let rows = match max_row {
        0 => 1,
        XLSX_MAX_ROW => XLSX_MAX_ROW as usize,
        row => row as usize + 1,
    };
    let columns = match max_column {
        None => 1,
        Some(XLSX_MAX_COLUMN) => XLSX_MAX_COLUMN as usize + 1,
        Some(column) => column as usize + 2,
    };
    (rows, columns)
}

fn render_sheet_grid(sheet: &XlsxSheet, shared_strings: &[String], sheet_ordinal: usize, locale: Locale, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let cells: BTreeMap<(u32, u32), &XlsxCell> = sheet.cells.iter().map(|cell| ((cell.row, cell.col), cell)).collect();
    let (row_total, column_total) = grid_extent(sheet);
    let table_id = format!("xlsx-viewer-sheet-{sheet_ordinal}-grid");
    let labels = xlsx_viewer_labels(locale);
    TableWindowKit::render_indexed_matrix_with_id(
        windows,
        &table_id,
        &sheet.name,
        labels.row.as_str(),
        labels.column.as_str(),
        column_total,
        |column| UiLabel::try_from(column_letter(column as u32)).map_err(|_| PluginAssemblyError::new("xlsx.column-label", "column label exceeds the UI label bound")),
        None,
        row_total,
        |row_ordinal, columns| {
            let row = row_ordinal as u32 + 1;
            let column_offset = columns.start;
            let projected = columns.map(|column_ordinal| {
                let column = column_ordinal as u32;
                let label = format!("{}{}", column_letter(column), row);
                let value = cells.get(&(row, column)).map_or_else(String::new, |cell| render_xlsx_cell_value(&cell.value, shared_strings, locale));
                WindowedEditableTableCell::read_only(value, label)
            });
            editable_table_window_row_at(&format!("xlsx-viewer-sheet-{sheet_ordinal}-row-{row}"), VIEWER_CONTROLLER_ID, locale, column_offset, projected, Vec::new(), None)
        },
    )
}

pub fn render_indexed(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, index: &[(String, String)], selected: Option<usize>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_selected_worksheet;
    let ordinal = selected.filter(|ordinal| *ordinal < index.len()).unwrap_or(0);
    match index.get(ordinal) {
        Some((id, _)) => {
            let (sheet, strings) = project_selected_worksheet(document, id).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
            render_sheet_grid(&sheet, &strings, ordinal, locale, windows)
        }
        None => semio_plugin::built_text_node(semio_ui_locale::Label::data(xlsx_viewer_labels(locale).sheets.as_str())).map_err(|_| PluginAssemblyError::new("xlsx.empty", "empty worksheet label exceeds the UI bound")),
    }
}

pub fn render_selected(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, selected: Option<&str>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let index = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(document).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
    let ordinal = selected.and_then(|name| index.iter().position(|(_, sheet_name)| sheet_name == name));
    render_indexed(document, locale, windows, &index, ordinal)
}

pub fn render(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_selected(document, locale, windows, None)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
