//! 📊️ Sparse, windowed, read-only worksheet grids for the XLSX viewer.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::PreparedWorksheet;
use crate::viewer::xlsx::standards::v_ecma_376::subsets::base::render_xlsx_cell_value;
use crate::viewer::xlsx::standards::v_ecma_376::subsets::base::xlsx_viewer_labels;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{xlsx_worksheet_address, XlsxVisibleCellCollector};
use semio_s_artifact_stdio_xlsx_base_number_format as number_format;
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

fn render_sheet_grid(document: &XlsxSnapshot, sheet: &PreparedWorksheet<'_>, sheet_ordinal: usize, locale: Locale, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let worksheet = xlsx_worksheet_address(document, &sheet.name).map_err(|error| PluginAssemblyError::new("xlsx.worksheet-address", error))?;
    let collector = XlsxVisibleCellCollector::new(document, &worksheet, sheet).map_err(|error| PluginAssemblyError::new("xlsx.worksheet-address", error))?;
    let (row_total, column_total) = sheet.extent();
    let table_id = format!("xlsx-viewer-sheet-{sheet_ordinal}-grid");
    let labels = xlsx_viewer_labels(locale);
    TableWindowKit::render_indexed_matrix_picking_prepared_with_id(
        windows,
        &table_id,
        &sheet.name,
        labels.row.as_str(),
        labels.column.as_str(),
        column_total,
        |column| UiLabel::try_from(column_letter(column as u32)).map_err(|_| PluginAssemblyError::new("xlsx.column-label", "column label exceeds the UI label bound")),
        None,
        row_total,
        |rows, columns| {
            let mut cells = BTreeMap::new();
            let mut address_error = None;
            sheet.visit_window(rows, columns, |cell, path| {
                if address_error.is_none() { match collector.cell(path) {
                    Ok(address) => { cells.insert((cell.row, cell.col), (cell, address)); }
                    Err(error) => address_error = Some(error),
                }}
            }).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
            if let Some(error) = address_error { return Err(PluginAssemblyError::new("xlsx.cell-address", error)); }
            let formats = (!cells.is_empty()).then(|| number_format::prepare_number_formats(document).ok()).flatten();
            Ok((cells, formats))
        },
        |row_ordinal, columns, (cells, formats)| {
            let row = row_ordinal as u32 + 1;
            let column_offset = columns.start;
            let projected = columns.map(|column_ordinal| {
                let column = column_ordinal as u32;
                let label = format!("{}{}", column_letter(column), row);
                let value = cells.get(&(row, column)).map_or_else(String::new, |(cell, address)| {
                    let format = formats.as_ref().zip(address.style_index.as_ref().ok()).and_then(|(formats, index)| formats.get(*index).ok());
                    render_xlsx_cell_value(&cell.value, &sheet.shared_strings, format, locale)
                });
                let value = if value.len() > UiText::default().capacity() { UiText::clipped(&value).as_str().to_owned() } else { value };
                WindowedEditableTableCell::read_only(value, label)
            });
            editable_table_window_row_at(&format!("xlsx-viewer-sheet-{sheet_ordinal}-row-{row}"), VIEWER_CONTROLLER_ID, locale, column_offset, projected, Vec::new(), None)
        },
        None,
    )
}

pub fn render_indexed(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, index: &[(String, String)], selected: Option<usize>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::prepare_selected_worksheet;
    let ordinal = selected.filter(|ordinal| *ordinal < index.len()).unwrap_or(0);
    match index.get(ordinal) {
        Some((id, _)) => {
            let sheet = prepare_selected_worksheet(document, id).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
            render_sheet_grid(document, &sheet, ordinal, locale, windows)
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
