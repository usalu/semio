//! 📏️ Single-pass PSD/PSB row-count extent inspection.
use super::{PsdError, PsdVersion, Reader};

#[derive(Default, semio_framework_value::RetireOwned)]
pub(super) struct RowExtent { sum: u64, invalid_row: bool }

impl RowExtent {
    pub(super) fn read(version: PsdVersion, table: &[u8], rows: usize, row_bytes: usize) -> Result<Self, PsdError> {
        let mut reader = Reader::new(table, "the row lengths");
        let mut extent = Self::default();
        for _ in 0..rows {
            let count = if version == PsdVersion::Psb { u64::from(reader.u32()?) } else { u64::from(reader.u16()?) };
            extent.push(count, row_bytes);
        }
        Ok(extent)
    }

    pub(super) fn push(&mut self, count: u64, row_bytes: usize) { self.invalid_row |= count.saturating_mul(64) < row_bytes as u64; self.sum = self.sum.saturating_add(count); }

    pub(super) fn validate(&self, available: usize, composite: bool) -> Result<usize, PsdError> {
        let length = usize::try_from(self.sum).ok().filter(|length| *length <= available);
        if composite && length.is_none() { return Err(PsdError::Truncated("the composite image")) }
        if self.invalid_row { return Err(PsdError::Malformed("a PackBits row")) }
        length.ok_or(PsdError::Truncated("channel data"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_row_extents_preserve_diagnostic_precedence() {
        for line in include_str!("../../🧪️tests/🧫️fixtures/rle-row-extents.txt").lines() {
            let f: Vec<_> = line.split('|').collect();
            let bytes: Vec<_> = f[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap()).collect();
            let version = if f[1] == "1" { PsdVersion::Psd } else { PsdVersion::Psb };
            let extent = RowExtent::read(version, &bytes, f[3].parse().unwrap(), f[4].parse().unwrap()).unwrap();
            let result = extent.validate(f[5].parse().unwrap(), f[6] == "composite");
            match f[7] {
                "row" => assert!(matches!(result, Err(PsdError::Malformed("a PackBits row"))), "{}", f[0]),
                "extent" => assert!(matches!(result, Err(PsdError::Truncated(_))), "{}", f[0]),
                expected => assert_eq!(result.unwrap(), expected.parse::<usize>().unwrap(), "{}", f[0]),
            }
        }
    }
}
