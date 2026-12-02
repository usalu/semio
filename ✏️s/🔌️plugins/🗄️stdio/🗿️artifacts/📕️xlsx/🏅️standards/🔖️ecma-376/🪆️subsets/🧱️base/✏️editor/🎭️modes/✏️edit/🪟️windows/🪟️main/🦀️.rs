//! 📊️ Windowed per-worksheet spreadsheet grids with revision-bound occupied and vacant cells.

use crate::editor::xlsx::standards::v_ecma_376::subsets::base::render_xlsx_cell_value;
use crate::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_editor_labels;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_worksheet_address;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XLSX_MAX_COLUMN;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XLSX_MAX_ROW;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::{CELLS_DOMAIN, CELL_GRANULARITY};
use semio_plugin::app::{editable_table_window_row_picking, tree_window_item, tree_window_section, TablePicks, TableWindowKit, WindowKit, WindowedEditableTableCell};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::plugin_app_close_prelude::HasBase;
use semio_plugin::{BuiltNode, PluginAssemblyError, TreeWindows, UiLabel, UiMapBuilder, UiText, UiValue, WindowKindDefinition};
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::BTreeMap;

pub const WINDOW_KIND_ID: &str = TableWindowKit::KIND_ID;
pub const BODY_KEY: &str = TableWindowKit::KIND_ID;
pub const BASE_CONTROLLER_ID: &str = "s.stdio.xlsx@ecma-376/*#editor";

pub fn definition() -> WindowKindDefinition {
    let mut definition = semio_s_artifact_stdio_contract::stable_addressed_table_window_kind();
    let mut array = definition.actions.iter().find(|action| action.id == "set-cell").expect("table window declares set-cell").clone();
    array.id = "set-array-formula".into();
    array.label = LocalizedLabel::native("Edit array formula", "Matrixformel bearbeiten");
    array.keys = None;
    array.args.push(semio_plugin::ActionArgDef::text("range", LocalizedLabel::native("Array range", "Matrixbereich")).required());
    definition.actions.push(array);
    let mut create = semio_plugin::ActionDefinition::bounded_catalog("create-array-formula", LocalizedLabel::native("Create array formula", "Matrixformel erstellen"), semio_plugin::ActionKind::Mutation)
        .with_args([
            semio_plugin::ActionArgDef::text("sheetName", LocalizedLabel::native("Worksheet", "Arbeitsblatt")).required(),
            semio_plugin::ActionArgDef::text("range", LocalizedLabel::native("Array range", "Matrixbereich")).required(),
            semio_plugin::ActionArgDef::text("value", LocalizedLabel::native("Formula beginning with =", "Formel beginnend mit =")).required(),
        ])
        .in_palette(true);
    create.semantics.execution.interactive_job = semio_plugin::InteractiveJobClassification::Migrated;
    definition.actions.push(create);
    WindowKindDefinition { label: LocalizedLabel::native("Workbook", "Arbeitsmappe"), icon_id: "table-2".into(), ..definition }
}

/// 📐️ Vacant rows and columns stay reachable past the used range by a bounded margin, so the grid grows as edits land further out while every turn renders within its budgets.
const GRID_ROW_MARGIN: u32 = 50;
const GRID_COLUMN_MARGIN: u32 = 10;

fn grid_extent(sheet: &XlsxSheet) -> (usize, usize) {
    let max_row = sheet.cells.iter().map(|cell| cell.row).max().unwrap_or(0);
    let max_column = sheet.cells.iter().map(|cell| cell.col).max().unwrap_or(0);
    let rows = max_row.saturating_add(GRID_ROW_MARGIN).min(XLSX_MAX_ROW);
    let columns = max_column.saturating_add(GRID_COLUMN_MARGIN).min(XLSX_MAX_COLUMN) as usize + 1;
    (rows as usize, columns)
}

fn cell_arguments(sheet_name: &str, row: u32, column: u32, revision: &str, locale: Locale, array_range: Option<&str>) -> semio_plugin::UiAssemblyResult<UiValue> {
    let mut arguments = UiMapBuilder::try_new().ok_or_else(|| PluginAssemblyError::new("xlsx.cell-arguments", "cell argument map capacity"))?;
    arguments
        .try_insert("sheetName".into(), UiValue::Text(UiText::try_from_str(sheet_name).ok_or_else(|| PluginAssemblyError::new("xlsx.sheet-name", "worksheet name exceeds the UI text bound"))?))
        .map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "worksheet argument capacity"))?;
    arguments.try_insert("row".into(), UiValue::Number(row as f64)).map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "row argument capacity"))?;
    arguments.try_insert("column".into(), UiValue::Number(column as f64)).map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "column argument capacity"))?;
    arguments
        .try_insert("revision".into(), UiValue::Text(UiText::try_from_str(revision).ok_or_else(|| PluginAssemblyError::new("xlsx.cell-revision", "cell revision exceeds the UI text bound"))?))
        .map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "revision argument capacity"))?;
    arguments
        .try_insert("locale".into(), UiValue::Text(UiText::try_from_str(locale.as_str()).ok_or_else(|| PluginAssemblyError::new("xlsx.cell-locale", "input locale exceeds the UI text bound"))?))
        .map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "locale argument capacity"))?;
    if let Some(range) = array_range {
        arguments.try_insert("range".into(), UiValue::Text(UiText::try_from_str(range).ok_or_else(|| PluginAssemblyError::new("xlsx.array-range", "array range exceeds the UI text bound"))?))
            .map_err(|_| PluginAssemblyError::new("xlsx.cell-arguments", "array range argument capacity"))?;
    }
    Ok(UiValue::Map(arguments.finish()))
}

fn render_sheet_grid(
    document: &XlsxSnapshot,
    sheet: &XlsxSheet,
    shared_strings: &[String],
    sheet_ordinal: usize,
    locale: Locale,
    windows: &TreeWindows<'_>,
    controller_id: &str,
    publication_revision: semio_plugin::UiPublicationRevision,
) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let cells: BTreeMap<(u32, u32), &XlsxCell> = sheet.cells.iter().map(|cell| ((cell.row, cell.col), cell)).collect();
    let worksheet = xlsx_worksheet_address(document, &sheet.name).map_err(|error| PluginAssemblyError::new("xlsx.worksheet-address", error))?;
    let array_anchors: BTreeMap<_, _> = crate::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_array_groups_in_part(document, &worksheet.part_path)
        .map_err(|error| PluginAssemblyError::new("xlsx.array-groups", error))?.into_iter().filter(|group| !group.is_single())
        .map(|group| ((group.first_row, group.first_col), crate::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_array_range(&group))).collect();
    let (row_total, column_total) = grid_extent(sheet);
    let table_id = format!("xlsx-sheet-{sheet_ordinal}-grid");
    let labels = xlsx_editor_labels(locale);
    let picks = TablePicks { controller_id, domain: CELLS_DOMAIN, granularity: CELL_GRANULARITY };
    TableWindowKit::render_indexed_matrix_picking_with_id(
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
            let mut projected = Vec::with_capacity(columns.len());
            let mut cell_ids = Vec::with_capacity(columns.len());
            for column_ordinal in columns.clone() {
                let column = column_ordinal as u32;
                let (value, revision) = match cells.get(&(row, column)) {
                    Some(cell) => {
                        let address = xlsx_cell_address(document, &sheet.name, row, column).map_err(|error| PluginAssemblyError::new("xlsx.cell-address", error))?;
                        (render_xlsx_cell_value(&cell.value, shared_strings, Some(locale)), address.revision)
                    }
                    None => (String::new(), worksheet.revision.clone()),
                };
                let label = format!("{}{}", column_letter(column), row);
                cell_ids.push(format!("{}!{label}", sheet.name));
                let range = array_anchors.get(&(row, column)).map(String::as_str);
                let (action, label) = match range {
                    Some(range) => ("set-array-formula", if locale == Locale::De { format!("{label} Matrixformel {range}") } else { format!("{label} array formula {range}") }),
                    None => ("set-cell", label),
                };
                projected.push(WindowedEditableTableCell::new(value, label, action, cell_arguments(&sheet.name, row, column, &revision, locale, range)?).publication_revision(publication_revision));
            }
            editable_table_window_row_picking(&format!("xlsx-sheet-{sheet_ordinal}-row-{row}"), controller_id, locale, columns.start, projected, Vec::new(), None, &cell_ids)
        },
        Some(&picks),
    )
}

pub fn render_for_controller(
    document: &XlsxSnapshot,
    locale: Locale,
    windows: &TreeWindows<'_>,
    controller_id: &str,
    publication_revision: semio_plugin::UiPublicationRevision,
) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let workbook = document.project_workbook().map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
    let ordinals: Vec<usize> = (0..workbook.sheets.len()).collect();
    tree_window_section(windows, "xlsx-sheets", ui::Label(UiText::clipped(xlsx_editor_labels(locale).sheets.as_str())), true, &ordinals, |ordinal| {
        let sheet = &workbook.sheets[*ordinal];
        let item_id = format!("xlsx-sheet-{ordinal}");
        let item = ui::tree_item_builder(ui::Label(UiText::clipped(&sheet.name))).try_id(&item_id).map_err(|_| PluginAssemblyError::new("xlsx.sheet-item", "worksheet item id exceeds the UI bound"))?;
        tree_window_item(windows, item, &item_id, *ordinal == 0, &[()], |_| render_sheet_grid(document, sheet, &workbook.shared_strings, *ordinal, locale, windows, controller_id, publication_revision))
    })
}

/// 📶️ Adds cancellable mounted operation controls above the active worksheet grid.
pub fn with_operation_progress(node: BuiltNode, operations: &[semio_plugin::ArtifactOperationProgress], controller: &str, locale: Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    use semio_plugin::{Buildable, HasChildren};
    if operations.is_empty() { return Ok(node); }
    let progress = semio_plugin::app::operation_progress::operation_progress_controls(operations, controller, locale)?;
    let failure = || PluginAssemblyError::new("xlsx.operation-progress", "worksheet progress container exceeds the UI bound");
    ui::column().try_id("xlsx-with-progress").map_err(|_| failure())?
        .try_children([progress, node]).map_err(|_| failure())?.try_build().map_err(|_| failure())
}

/// 🎯️ Limits progress updates to the window that renders the cancellation control.
pub fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope {
    semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: vec![BODY_KEY.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
}

pub fn render(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, publication_revision: semio_plugin::UiPublicationRevision) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_for_controller(document, locale, windows, BASE_CONTROLLER_ID, publication_revision)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
