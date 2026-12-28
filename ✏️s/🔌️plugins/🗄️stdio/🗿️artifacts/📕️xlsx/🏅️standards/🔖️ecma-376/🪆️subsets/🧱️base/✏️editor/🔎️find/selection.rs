//! 🎯 Selects a found worksheet cell and resumes searches after the current cell.

use crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::{cell_id, parse_id, CELLS_DOMAIN, CELL_GRANULARITY};
use semio_plugin::InteractionWrite;

/// 📍 Returns the active cell only when it belongs to the searched worksheet.
pub fn start_candidate(interaction: &protocol::InteractionState, sheet_id: &str, window: Option<&str>) -> Option<(u32, u32, Option<(u32,u32)>)> {
    let selected = interaction.selection(CELLS_DOMAIN);
    let id = selected.anchor_id.as_ref().or_else(|| selected.ids.first())?;
    let pick = semio_plugin::app::TableCellPick::parse(id);
    if pick.is_some_and(|pick| pick.table != crate::worksheet_pin::windows::editor_grid_key(sheet_id) || Some(pick.window) != window) { return None; }
    let (sheet, row, column) = parse_id(pick.map_or(id.as_str(), |pick| pick.scope))?;
    (sheet == sheet_id).then_some((row, column, pick.map(|pick|(pick.row,pick.column))))
}

/// 🎯 Selects a cell with a reveal address scoped to the originating worksheet window.
pub fn write(operation: u64, window: &str, sheet_id: &str, row: u32, column: u32, visible_row: u32, visible_column: u32) -> InteractionWrite {
    let table = crate::worksheet_pin::windows::editor_grid_key(sheet_id);
    let scope = cell_id(sheet_id, row, column);
    let pick = semio_plugin::app::TableCellPick { operation, row: visible_row, column: visible_column, window, table: &table, scope: &scope }.id();
    InteractionWrite::replace(CELLS_DOMAIN, CELL_GRANULARITY, [scope, pick])
}


/// 🧭 Resolves a single A1 reference on the current worksheet.
pub fn destination(input: &str) -> Option<(u32, u32)> {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::array_formula::array_formula_bounds;
    let reference = input.trim();
    if reference.len() > 32 || reference.contains(':') { return None; }
    let (row, column, _, _) = array_formula_bounds(reference)?;
    Some((row, column))
}
