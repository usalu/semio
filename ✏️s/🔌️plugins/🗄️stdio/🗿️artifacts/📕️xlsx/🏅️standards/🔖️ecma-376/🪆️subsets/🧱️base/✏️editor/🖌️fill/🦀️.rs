//! 🖌️ Lazy value planning for a rectangular worksheet fill.

use super::clipboard::{fill_selection, shift::shift_formula, FillDirection, FillSelection};
use semio_plugin::kernel::ClipboardError;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;

/// 🧮️ One source edge and a cursor over its destination cells.
pub(crate) struct FillValues<'a> {
    selection: FillSelection,
    direction: FillDirection,
    ids: &'a [String],
    source: &'a [XlsxCellValue],
    cursor: u64,
    revision: [u8; 32],
}

/// 🧷️ A checkpoint borrows the same selection and source values until resumed.
pub(crate) struct FillCheckpoint<'a> {
    selection: FillSelection,
    ids: &'a [String],
    source: &'a [XlsxCellValue],
    cursor: u64,
    revision: [u8; 32],
}

impl<'a> FillValues<'a> {
    /// 📐️ Validates the selected rectangle and its ordered source edge.
    pub(crate) fn new(ids: &'a [String], direction: FillDirection, source: &'a [XlsxCellValue], revision: [u8; 32]) -> Result<Option<Self>, ClipboardError> {
        let Some(selection) = fill_selection(ids, direction)? else { return Ok(None) };
        let (_, [top, left, bottom, right], _) = selection.bounds();
        let expected = match direction { FillDirection::Down => right - left + 1, FillDirection::Right => bottom - top + 1 };
        if source.len() != expected as usize { return Err(ClipboardError::ParseFailed("fill source does not match the selection".into())); }
        Ok(Some(Self { selection, direction, ids, source, cursor: 0, revision }))
    }

    /// 🧷️ Returns the selected worksheet relationship ID.
    pub(crate) fn sheet(&self) -> &str { self.selection.sheet(self.ids).expect("validated fill selection") }

    /// 📍️ Captures progress while retaining immutable borrows of its original inputs.
    pub(crate) fn checkpoint(&self) -> FillCheckpoint<'a> {
        FillCheckpoint { selection: self.selection.clone(), ids: self.ids, source: self.source, cursor: self.cursor, revision: self.revision }
    }

    /// ⏭️ Resumes only against the same authoritative workbook revision.
    pub(crate) fn resume(checkpoint: &FillCheckpoint<'a>, revision: [u8; 32]) -> Result<Self, ClipboardError> {
        if revision != checkpoint.revision { return Err(ClipboardError::ParseFailed("fill source revision changed".into())); }
        let (direction, _, _) = checkpoint.selection.bounds();
        Ok(Self { selection: checkpoint.selection.clone(), direction, ids: checkpoint.ids, source: checkpoint.source, cursor: checkpoint.cursor, revision })
    }

    /// 🧮️ Plans one destination only while the original workbook revision remains current.
    pub(crate) fn advance(&mut self, revision: [u8; 32]) -> Result<Option<(u32, u32, XlsxCellValue)>, ClipboardError> {
        if revision != self.revision { return Err(ClipboardError::ParseFailed("fill source revision changed".into())); }
        let (_, [source_row, source_column, _, _], [top, left, bottom, right]) = self.selection.bounds();
        let width = u64::from(right - left + 1);
        let area = u64::from(bottom - top + 1) * width;
        if self.cursor >= area { return Ok(None); }
        let row = top + (self.cursor / width) as u32;
        let column = left + (self.cursor % width) as u32;
        self.cursor += 1;
        let (index, row_offset, column_offset) = match self.direction {
            FillDirection::Down => ((column - source_column) as usize, i64::from(row - source_row), 0),
            FillDirection::Right => ((row - source_row) as usize, 0, i64::from(column - source_column)),
        };
        let value = match &self.source[index] {
            XlsxCellValue::Formula { expr, .. } => XlsxCellValue::Formula { expr: shift_formula(expr, row_offset, column_offset), cached: None },
            value => value.clone(),
        };
        Ok(Some((row, column, value)))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
