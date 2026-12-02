//! 🧮️ Worksheet array-formula ownership derived directly from canonical XML.

use crate::standards::v_ecma_376::subsets::base::schema::vocabulary::{XLSX_MAX_COLUMN, XLSX_MAX_ROW};

/// 📐️ One validated array rectangle and its anchor in a worksheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrayFormulaGroup {
    pub anchor_path: Vec<usize>,
    pub first_row: u32,
    pub first_col: u32,
    pub last_row: u32,
    pub last_col: u32,
}

impl ArrayFormulaGroup {
    /// 📍️ Tests a zero-based column and one-based row against the owned rectangle.
    pub fn contains(&self, row: u32, col: u32) -> bool {
        (self.first_row..=self.last_row).contains(&row) && (self.first_col..=self.last_col).contains(&col)
    }
    /// ☝️ Reports whether a group has just one cell.
    pub fn is_single(&self) -> bool { self.first_row == self.last_row && self.first_col == self.last_col }
}

#[path = "📐️range/🦀️.rs"]
mod range;
pub use range::ArrayRangeCursor;

/// 📐️ Parses a bounded A1 rectangle into one-based rows and zero-based columns.
pub fn array_formula_bounds(reference: &str) -> Option<(u32, u32, u32, u32)> {
    let mut cursor = ArrayRangeCursor::default();
    while !cursor.advance(reference, usize::MAX).1 {}
    cursor.bounds()
}
