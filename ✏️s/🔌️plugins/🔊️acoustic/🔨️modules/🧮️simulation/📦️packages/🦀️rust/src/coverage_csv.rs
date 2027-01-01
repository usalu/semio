//! 🧾 Bounded, locale-neutral coverage CSV records.

use core::fmt::{self, Write};
use crate::coverage_record::{decode_cell, decode_header, CoverageRowHeader, COVERAGE_CELL_SIZE, COVERAGE_ROW_HEADER_SIZE, COVERAGE_ROW_SIZE};

/// 📋 The Studio coverage CSV header, without a trailing line break.
pub const HEADER: &str = "\"x (m)\",\"y (m)\",\"height (m)\",\"direct level (dB re unit source at 1 m)\",\"DRR (dB)\",\"C50 (dB)\"";

/// 📏 Maximum encoded bytes for one CSV cell record.
pub const MAX_CELL_BYTES: usize = 256;

/// 📑 Advances through the header and records without retaining any generated text.
#[derive(Default)]
pub struct CoverageCsvCursor {
    record: usize,
    offset: usize,
}

struct Record {
    bytes: [u8; MAX_CELL_BYTES],
    len: usize,
}
impl Write for Record {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self.len + text.len();
        self.bytes.get_mut(self.len..end).ok_or(fmt::Error)?.copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}

impl CoverageCsvCursor {
    pub fn complete(&self, cells: usize) -> bool { self.record > cells }

    /// 📥 Fills one fragment within the granted output space and advances only on a successful write.
    pub fn write_next(&mut self, output: &mut [u8], cells: usize, encode: impl FnOnce(usize, &mut dyn Write) -> Result<(), &'static str>) -> Result<usize, &'static str> {
        if output.is_empty() || self.complete(cells) { return Ok(0); }
        let mut record = Record { bytes: [0; MAX_CELL_BYTES], len: 0 };
        let bytes = if self.record == 0 { HEADER.as_bytes() } else {
            encode(self.record - 1, &mut record)?;
            &record.bytes[..record.len]
        };
        let remaining = bytes.get(self.offset..).filter(|bytes| !bytes.is_empty()).ok_or("coverage CSV record changed")?;
        let copied = output.len().min(remaining.len());
        output[..copied].copy_from_slice(&remaining[..copied]);
        if copied == remaining.len() {
            self.record += 1;
            self.offset = 0;
        } else {
            self.offset += copied;
        }
        Ok(copied)
    }
}

fn number(out: &mut (impl Write + ?Sized), value: f64) -> fmt::Result {
    if value == 0.0 { return out.write_char('0'); }
    if (1e-6..1e21).contains(&value.abs()) { return write!(out, "{value}"); }
    struct Exponent<'a, W: ?Sized>(&'a mut W, bool);
    impl<W: Write + ?Sized> Write for Exponent<'_, W> {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            for ch in text.chars() {
                if self.1 { if ch != '-' { self.0.write_char('+')?; } self.1 = false; }
                self.0.write_char(ch)?;
                if ch == 'e' { self.1 = true; }
            }
            Ok(())
        }
    }
    write!(Exponent(out, false), "{value:e}")
}

/// 📍 Writes one CSV record prefixed by CRLF from an exact, identity-checked coverage row.
pub fn write_cell(out: &mut (impl Write + ?Sized), row: &[u8], expected: CoverageRowHeader, column: usize, width: f64, depth: f64) -> Result<(), &'static str> {
    if row.len() != COVERAGE_ROW_SIZE || column >= usize::from(expected.columns) { return Err("invalid coverage CSV input"); }
    let at = COVERAGE_ROW_HEADER_SIZE + column * COVERAGE_CELL_SIZE;
    let cell = row.get(at..at + COVERAGE_CELL_SIZE).ok_or("invalid coverage CSV input")?;
    write_sample(out, &row[..COVERAGE_ROW_HEADER_SIZE], cell, expected, column, width, depth)
}

/// 🧮 Writes one record from a bounded header read and one fixed cell.
pub fn write_sample(out: &mut (impl Write + ?Sized), header: &[u8], cell: &[u8], expected: CoverageRowHeader, column: usize, width: f64, depth: f64) -> Result<(), &'static str> {
    if decode_header(header)? != expected || column >= usize::from(expected.columns)
        || !(0.5..=100.0).contains(&width) || !(0.5..=100.0).contains(&depth) {
        return Err("invalid coverage CSV input");
    }
    let cell = decode_cell(cell)?;
    let values = [Some(width * (column as f64 + 0.5) / f64::from(expected.columns)), Some(depth * (f64::from(expected.row) + 0.5) / f64::from(expected.rows)), Some(expected.listening_height), cell.direct_level, cell.direct_to_reverberant, cell.clarity50];
    out.write_str("\r\n").map_err(|_| "coverage CSV writer failed")?;
    for (index, value) in values.into_iter().enumerate() {
        if index != 0 { out.write_char(',').map_err(|_| "coverage CSV writer failed")?; }
        out.write_char('"').map_err(|_| "coverage CSV writer failed")?;
        if let Some(value) = value { number(out, value).map_err(|_| "coverage CSV writer failed")?; }
        out.write_char('"').map_err(|_| "coverage CSV writer failed")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coverage_record::{CoverageCell, CoverageRowBuilder};

    #[test]
    fn fixture_and_rejections() {
        let cells = [CoverageCell { direct_level: Some(-3.0), clarity50: Some(0.0), ..Default::default() }, CoverageCell { direct_to_reverberant: Some(4.5), ..Default::default() }, CoverageCell { direct_level: Some(-12.5), clarity50: Some(3.25), ..Default::default() }, CoverageCell::default()];
        let mut output = HEADER.to_owned();
        let mut rows = Vec::new();
        for row in 0..2 {
            let header = CoverageRowHeader { row, rows: 2, columns: 2, source_ordinal: 0, listening_height: 1.5 };
            let mut builder = CoverageRowBuilder::new(header).unwrap();
            for column in 0..2 { builder.set_cell(column, cells[row as usize * 2 + column]).unwrap(); }
            let bytes = builder.finish();
            for column in 0..2 { write_cell(&mut output, &bytes, header, column, 4.0, 8.0).unwrap(); }
            assert!(write_cell(&mut String::new(), &bytes, CoverageRowHeader { source_ordinal: 1, ..header }, 0, 4.0, 8.0).is_err());
            assert!(write_cell(&mut String::new(), &bytes, header, 2, 4.0, 8.0).is_err());
            assert!(write_cell(&mut String::new(), &bytes[..831], header, 0, 4.0, 8.0).is_err());
            assert!(write_cell(&mut String::new(), &bytes, header, 0, f64::NAN, 8.0).is_err());
            rows.push((header, bytes));
        }
        assert_eq!(output, include_str!("../coverage-csv.fixture"));
        for credit in [1, 7, MAX_CELL_BYTES] {
            let mut cursor = CoverageCsvCursor::default();
            let mut buffer = [0; MAX_CELL_BYTES];
            let mut bytes = Vec::new();
            assert_eq!(cursor.write_next(&mut [], 4, |_, _| unreachable!()), Ok(0));
            while !cursor.complete(4) {
                let copied = cursor.write_next(&mut buffer[..credit], 4, |index, record| {
                    let (header, row) = &rows[index / 2];
                    write_cell(record, row, *header, index % 2, 4.0, 8.0)
                }).unwrap();
                assert!(copied > 0);
                bytes.extend_from_slice(&buffer[..copied]);
            }
            assert_eq!(bytes, output.as_bytes());
        }
    }

    #[test]
    fn writes_into_a_bounded_stack_buffer() {
        struct Buffer { bytes: [u8; MAX_CELL_BYTES], len: usize }
        impl Write for Buffer {
            fn write_str(&mut self, value: &str) -> fmt::Result {
                let end = self.len.checked_add(value.len()).ok_or(fmt::Error)?;
                self.bytes.get_mut(self.len..end).ok_or(fmt::Error)?.copy_from_slice(value.as_bytes());
                self.len = end;
                Ok(())
            }
        }
        let header = CoverageRowHeader { row: 31, rows: 32, columns: 32, source_ordinal: 7, listening_height: 100.0 };
        let mut row = CoverageRowBuilder::new(header).unwrap();
        row.set_cell(31, CoverageCell { direct_level: Some(f64::MAX), direct_to_reverberant: Some(-f64::MAX), clarity50: Some(f64::from_bits(1)) }).unwrap();
        let mut out = Buffer { bytes: [0; MAX_CELL_BYTES], len: 0 };
        write_cell(&mut out, &row.finish(), header, 31, 100.0, 100.0).unwrap();
        assert!(out.len <= MAX_CELL_BYTES);
    }

    #[test]
    fn scientific_numbers_match_studio() {
        let mut out = String::new();
        number(&mut out, 1e-7).unwrap(); out.push(','); number(&mut out, 1e21).unwrap(); out.push(','); number(&mut out, -0.0).unwrap();
        assert_eq!(out, "1e-7,1e+21,0");
    }
}
