//! ↩️ Staged exact inverse rows for one retained array creation.
use super::{ReplaceArrayCells, SetCalculationProperties, XlsxMutation, XlsxSnapshot, XlsxWorksheetAuthority, XmlNode};
use std::sync::Arc;

/// 📦 Owns the pre-admitted inverse result, exact original XML and proof from the private post.
pub struct ArrayCreationInverseParts {
    pub calculation: Option<SetCalculationProperties>,
    pub worksheet: Option<XlsxWorksheetAuthority>,
    pub original_sheet_data: Option<XmlNode>,
    pub bounds: (u32, u32, u32, u32),
    pub rows: Vec<XlsxMutation>,
}

/// 🧮 Orders calculation restoration before restoring the original worksheet data.
pub struct ArrayCreationInverseCursor {
    parts: ArrayCreationInverseParts,
}

impl ArrayCreationInverseCursor {
    /// 🔐 Requires a post-workbook proof and sufficient pre-admitted row storage.
    pub fn new(post: &Arc<XlsxSnapshot>, parts: ArrayCreationInverseParts) -> Result<Self, ArrayCreationInverseParts> {
        let needed = 1 + usize::from(parts.calculation.is_some());
        if parts.rows.capacity() < needed || !parts.rows.is_empty()
            || !parts.worksheet.as_ref().is_some_and(|worksheet| worksheet.matches_snapshot(post))
            || parts.original_sheet_data.is_none() {
            return Err(parts);
        }
        Ok(Self { parts })
    }

    /// ⏭ Performs one inverse row transfer without copying either XML owner.
    pub fn advance(&mut self, post: &Arc<XlsxSnapshot>, fuel: usize) -> Result<bool, &'static str> {
        let Some(worksheet) = self.parts.worksheet.as_ref() else { return Ok(true) };
        if !worksheet.matches_snapshot(post) { return Err("array inverse post owner changed"); }
        if fuel == 0 { return Ok(false); }
        if let Some(calculation) = self.parts.calculation.take() {
            self.parts.rows.push(XlsxMutation::SetCalculationProperties(calculation));
            return Ok(false);
        }
        let (worksheet, _) = self.parts.worksheet.take().expect("checked post worksheet")
            .into_parts(post).expect("checked post owner");
        let (first_row, first_col, last_row, last_col) = self.parts.bounds;
        let restore = self.parts.original_sheet_data.take();
        self.parts.rows.push(XlsxMutation::ReplaceArrayCells(ReplaceArrayCells {
            worksheet, first_row, first_col, last_row, last_col, cells: Vec::new(), restore,
        }));
        Ok(true)
    }

    /// ♻ Returns all produced and still-pending owners for admitted retirement.
    pub fn cancel(self) -> ArrayCreationInverseParts { self.parts }

    /// 🧾 Transfers the complete pre-admitted row vector.
    pub fn finish(self) -> Result<Vec<XlsxMutation>, Self> {
        if self.parts.worksheet.is_some() { return Err(self); }
        Ok(self.parts.rows)
    }
}
