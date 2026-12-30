//! 📏️ Ticket-only byte-budgeted validation of one PSD/PSB RLE row-count span.
use semio_s_artifact_stdio_psd::{PsdError, PsdVersion};

/// 📊️ Admitted table bytes and fully validated rows from one caller-funded turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowCountProgress { pub work: usize, pub validated_rows: usize, pub total_rows: usize, pub done: bool }

/// 🧾️ Reports consumed work even when a row is refused.
pub struct RowCountTurn { pub progress: RowCountProgress, pub result: Result<(), PsdError> }

/// 🧮️ Borrows the exact immutable table; its caller retains the original input across turns.
pub struct PsdRowCounts<'a> {
    table: &'a [u8], width: usize, rows: usize, row_bytes: u64, available: u64,
    at: usize, row: usize, count: u64, sum: u64, overflow: bool, failure: Option<PsdError>,
}
impl<'a> PsdRowCounts<'a> {
    /// 🎟️ Admits an exact table span without scanning or allocating its rows.
    pub fn new(version: PsdVersion, table: &'a [u8], rows: usize, row_bytes: usize, available: usize) -> Result<Self, PsdError> {
        let width = match version { PsdVersion::Psd => 2, PsdVersion::Psb => 4 };
        let needed = rows.checked_mul(width).ok_or(PsdError::Malformed("the row lengths"))?;
        if table.len() < needed { return Err(PsdError::Truncated("the row lengths")) }
        if table.len() != needed { return Err(PsdError::Malformed("the row lengths")) }
        let row_bytes = u64::try_from(row_bytes).map_err(|_| PsdError::Malformed("a PackBits row"))?;
        let available = u64::try_from(available).map_err(|_| PsdError::Truncated("channel data"))?;
        Ok(Self { table, width, rows, row_bytes, available, at: 0, row: 0, count: 0, sum: 0, overflow: false, failure: None })
    }
    /// ⏭️ Examines at most `budget` count-table bytes; zero leaves the owner unchanged.
    pub fn step(&mut self, budget: usize) -> RowCountTurn {
        if let Some(error) = &self.failure { return self.turn(0, Err(error.clone())) }
        let mut work = 0;
        while work < budget && self.at < self.table.len() {
            self.count = (self.count << 8) | u64::from(self.table[self.at]); self.at += 1; work += 1;
            if self.at % self.width == 0 {
                if self.count * 64 < self.row_bytes { let error = PsdError::Malformed("a PackBits row"); self.failure = Some(error.clone()); return self.turn(work, Err(error)) }
                match self.sum.checked_add(self.count) { Some(sum) => self.sum = sum, None => self.overflow = true }
                self.count = 0; self.row += 1;
            }
        }
        if self.at == self.table.len() && (self.overflow || self.sum > self.available) { let error = PsdError::Truncated("channel data"); self.failure = Some(error.clone()); return self.turn(work, Err(error)) }
        self.turn(work, Ok(()))
    }
    fn turn(&self, work: usize, result: Result<(), PsdError>) -> RowCountTurn { RowCountTurn { progress: RowCountProgress { work, validated_rows: self.row, total_rows: self.rows, done: self.failure.is_none() && self.at == self.table.len() }, result } }
    /// 🎁️ Yields a compressed data extent only after every row and the channel bound are valid.
    pub fn total(&self) -> Option<u64> { (self.failure.is_none() && self.at == self.table.len() && !self.overflow && self.sum <= self.available).then_some(self.sum) }
}
