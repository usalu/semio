//! 🧰️ Shared mutation-law cell address helpers.

use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSnapshot, XlsxWorkbook};

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
pub(super) fn address(snapshot: &XlsxSnapshot, sheet: &str, row: u32, col: u32) -> cell_address::XlsxCellAddress {
    cell_address::xlsx_cell_address(snapshot, sheet, row, col).unwrap_or_else(|error| panic!("{sheet}!({row},{col}) has an address: {error}"))
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
pub(super) fn set_cell_at(snapshot: &XlsxSnapshot, sheet: &str, row: u32, col: u32, value: XlsxCellValue) -> XlsxMutation {
    XlsxMutation::SetCell(set_cell::SetCell { address: address(snapshot, sheet, row, col), value, node: None })
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
pub(super) fn remove_cell_at(snapshot: &XlsxSnapshot, sheet: &str, row: u32, col: u32) -> XlsxMutation {
    XlsxMutation::RemoveCell(remove_cell::RemoveCell { address: address(snapshot, sheet, row, col), keep_row: false })
}


pub(super) fn workbook(snapshot: &XlsxSnapshot) -> XlsxWorkbook {
    snapshot.project_workbook().expect("the canonical XML parts project a workbook")
}

pub(super) fn formula_cells(snapshot: &XlsxSnapshot) -> std::collections::BTreeMap<String, (String, Option<XlsxCellValue>)> {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;
    let mut cells = std::collections::BTreeMap::new();
    for sheet in workbook(snapshot).sheets {
        for cell in sheet.cells {
            if let XlsxCellValue::Formula { expr, cached } = cell.value {
                cells.insert(format!("{}!{}{}", sheet.name, column_letter(cell.col), cell.row), (expr, cached.map(|cached| *cached)));
            }
        }
    }
    cells
}

