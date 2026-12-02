//! 📐 Incremental parsing of bounded A1 array ranges.

use super::{XLSX_MAX_COLUMN, XLSX_MAX_ROW};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Start,
    ColumnStart,
    Column,
    RowStart,
    Row,
    Done,
}

/// 🧭 Retains parsing progress between byte-granted calls.
#[derive(Clone, Debug, Default)]
pub struct ArrayRangeCursor {
    offset: usize,
    phase: Phase,
    column: u32,
    row: u32,
    first: Option<(u32, u32)>,
    bounds: Option<(u32, u32, u32, u32)>,
}

impl ArrayRangeCursor {
    /// ⏭️ Consumes at most `maximum_work` bytes and reports work and completion.
    pub fn advance(&mut self, reference: &str, maximum_work: usize) -> (usize, bool) {
        let bytes = reference.as_bytes();
        let mut work = 0;
        while self.phase != Phase::Done {
            if self.offset >= bytes.len() {
                self.finish();
                break;
            }
            if work == maximum_work { break; }
            let byte = bytes[self.offset];
            self.offset += 1;
            work += 1;
            match self.phase {
                Phase::Start if byte == b'$' => self.phase = Phase::ColumnStart,
                Phase::Start | Phase::ColumnStart | Phase::Column if byte.is_ascii_alphabetic() => {
                    self.column = self.column * 26 + u32::from(byte.to_ascii_uppercase() - b'A' + 1);
                    self.phase = if self.column <= XLSX_MAX_COLUMN + 1 { Phase::Column } else { Phase::Done };
                }
                Phase::Column if byte == b'$' => self.phase = Phase::RowStart,
                Phase::Column | Phase::RowStart | Phase::Row if byte.is_ascii_digit() => {
                    self.row = self.row * 10 + u32::from(byte - b'0');
                    self.phase = if self.row <= XLSX_MAX_ROW { Phase::Row } else { Phase::Done };
                }
                Phase::Row if byte == b':' && self.row > 0 && self.first.is_none() => {
                    self.first = Some((self.row, self.column - 1));
                    self.row = 0;
                    self.column = 0;
                    self.phase = Phase::Start;
                }
                _ => self.phase = Phase::Done,
            }
        }
        (work, self.phase == Phase::Done)
    }

    fn finish(&mut self) {
        if self.phase == Phase::Row && self.row > 0 {
            let last = (self.row, self.column - 1);
            let first = self.first.unwrap_or(last);
            if first.0 <= last.0 && first.1 <= last.1 {
                self.bounds = Some((first.0, first.1, last.0, last.1));
            }
        }
        self.phase = Phase::Done;
    }

    /// 📏 Returns the completed valid rectangle in row and zero-based column order.
    pub fn bounds(&self) -> Option<(u32, u32, u32, u32)> { self.bounds }
}

#[cfg(test)]
mod tests {
    use super::ArrayRangeCursor;

    #[test]
    fn byte_grants_preserve_bounds_and_reject_invalid_ranges() {
        for (reference, expected) in [
            ("$a$0001:XfD1048576", Some((1, 0, 1_048_576, 16_383))),
            ("B002", Some((2, 1, 2, 1))),
            ("B2:A3", None), ("A3:B2", None), ("XFE1", None),
            ("A1048577", None), ("A0", None), ("A1:", None),
            ("A1:B2:C3", None), ("A$$1", None), ("A1é", None),
            ("", None),
        ] {
            for grant in [1, 2, usize::MAX] {
                let mut cursor = ArrayRangeCursor::default();
                assert_eq!(cursor.advance(reference, 0), (0, reference.is_empty()));
                loop {
                    let (work, done) = cursor.advance(reference, grant);
                    assert!(work <= grant);
                    if done { break; }
                    assert_eq!(cursor.bounds(), None);
                }
                assert_eq!(cursor.bounds(), expected, "{reference}");
                assert_eq!(cursor.advance(reference, grant), (0, true));
            }
        }
    }
}
