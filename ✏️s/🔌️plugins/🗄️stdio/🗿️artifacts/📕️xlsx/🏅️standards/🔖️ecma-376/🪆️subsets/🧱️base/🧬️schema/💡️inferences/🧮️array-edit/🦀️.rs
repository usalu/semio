//! 🧮️ Pure array ownership and outside-rectangle XML comparison.

use super::cell_address::{array_groups::array_formula_groups, XlsxCellAddress};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{inferences::{array_formula::ArrayFormulaGroup, workbook::worksheet_cell_refs}, snapshot::XlsxSnapshot};

/// 📍️ Finds the array group owning a worksheet coordinate.
pub fn array_group_at(snapshot: &XlsxSnapshot, part_path: &str, row: u32, col: u32) -> Result<Option<ArrayFormulaGroup>, String> {
    let root = snapshot.xml_part(part_path).and_then(|part| part.document.root.as_ref()).ok_or_else(|| format!("missing XML part {part_path}"))?;
    Ok(array_formula_groups(root)?.into_iter().find(|group| group.contains(row, col)))
}

/// 📍️ Finds the array group owning a revision-addressed existing cell.
pub fn array_group_for_cell(snapshot: &XlsxSnapshot, address: &XlsxCellAddress) -> Result<Option<ArrayFormulaGroup>, String> {
    let root = snapshot.xml_part(&address.part_path).and_then(|part| part.document.root.as_ref()).ok_or_else(|| format!("missing XML part {}", address.part_path))?;
    let cells = worksheet_cell_refs(root)?;
    let cell = cells.iter().find(|cell| cell.path == address.node_path).ok_or_else(|| "XLSX cell address is stale".to_string())?;
    array_group_at(snapshot, &address.part_path, cell.row, cell.col)
}

/// 🛡️ Refuses individual edits within a multi-cell array group.
pub fn refuse_partial_array(snapshot: &XlsxSnapshot, part_path: &str, row: u32, col: u32) -> Result<(), String> {
    if array_group_at(snapshot, part_path, row, col)?.is_some_and(|group| !group.is_single()) { return Err("a multi-cell array formula must be edited as a whole range".into()); }
    Ok(())
}
