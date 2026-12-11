//! 📐 Bounded admission and lookup of retained XLSX range values.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxCellValue, vocabulary::{XLSX_MAX_COLUMN, XLSX_MAX_ROW}};

/// 🧭 Inclusive worksheet bounds; rows are one-based and columns zero-based.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range { pub first_row: u32, pub first_col: u32, pub last_row: u32, pub last_col: u32 }

/// 🧮 Distinguishes general retained cells from legal array-formula results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheKind { Stored, ArrayFormula }

/// 🚫 Admission errors leave the input unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheError { InvalidRange, WrongLength, InvalidArrayValue }

/// ⏳ A bounded admission step may be resumed after cancellation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admission { Pending, Cancelled, Ready, Absent, Invalid(CacheError) }

/// 📚 A borrowed cache whose admission can be performed incrementally.
pub struct RangeCache<'a> { range: Range, values: Option<&'a [XlsxCellValue]>, kind: CacheKind, checked: usize, state: Admission }

impl<'a> RangeCache<'a> {
    /// 🏁 Starts admission without allocating or inspecting the values.
    pub fn new(range: Range, values: Option<&'a [XlsxCellValue]>, kind: CacheKind) -> Result<Self, CacheError> {
        if range.first_row == 0 || range.first_row > range.last_row || range.first_col > range.last_col || range.last_row > XLSX_MAX_ROW || range.last_col > XLSX_MAX_COLUMN { return Err(CacheError::InvalidRange); }
        let count = u64::from(range.last_row - range.first_row + 1) * u64::from(range.last_col - range.first_col + 1);
        if values.is_some_and(|v| v.len() as u64 != count) { return Err(CacheError::WrongLength); }
        let state = if values.is_some() { Admission::Pending } else { Admission::Absent };
        Ok(Self { range, values, kind, checked: 0, state })
    }

    /// ⏱️ Examines at most `budget` entries, checking cancellation before each.
    pub fn advance(&mut self, budget: usize, mut cancelled: impl FnMut() -> bool) -> Admission {
        if !matches!(self.state, Admission::Pending | Admission::Cancelled) { return self.state; }
        let values = self.values.expect("pending cache has values");
        for _ in 0..budget {
            if cancelled() { self.state = Admission::Cancelled; return self.state; }
            if self.kind == CacheKind::ArrayFormula && !matches!(values[self.checked], XlsxCellValue::Number(_) | XlsxCellValue::Boolean(_) | XlsxCellValue::InlineString(_) | XlsxCellValue::Error(_)) {
                self.state = Admission::Invalid(CacheError::InvalidArrayValue);
                return self.state;
            }
            self.checked += 1;
            if self.checked == values.len() { self.state = Admission::Ready; return self.state; }
        }
        self.state = Admission::Pending;
        self.state
    }

    /// 📊 Returns the number of admitted entries and total entries.
    pub fn progress(&self) -> (usize, usize) { (self.checked, self.values.map_or(0, |v| v.len())) }

    /// 🔎 Looks up an admitted coordinate without collapsing any value variant.
    pub fn get(&self, row: u32, col: u32) -> Option<&'a XlsxCellValue> {
        if self.state != Admission::Ready || row < self.range.first_row || row > self.range.last_row || col < self.range.first_col || col > self.range.last_col { return None; }
        let width = u64::from(self.range.last_col - self.range.first_col + 1);
        let index = u64::from(row - self.range.first_row) * width + u64::from(col - self.range.first_col);
        self.values?.get(usize::try_from(index).ok()?)
    }
}
