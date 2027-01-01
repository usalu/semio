//! 📏 Fixed-width, independently readable coverage rows.

pub const COVERAGE_ROW_HEADER_SIZE: usize = 32;
pub const COVERAGE_CELL_SIZE: usize = 25;
pub const COVERAGE_ROW_SIZE: usize = 832;
pub const COVERAGE_MAX_COLUMNS: usize = 32;
const MAGIC: &[u8; 8] = b"ASCVROW1";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoverageRowHeader {
    pub row: u8,
    pub rows: u8,
    pub columns: u8,
    pub source_ordinal: u8,
    pub listening_height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CoverageCell {
    pub direct_level: Option<f64>,
    pub direct_to_reverberant: Option<f64>,
    pub clarity50: Option<f64>,
}

impl From<&crate::CoveragePoint> for CoverageCell {
    fn from(point: &crate::CoveragePoint) -> Self {
        Self { direct_level: point.relative_direct_level, direct_to_reverberant: point.direct_to_reverberant, clarity50: point.clarity50 }
    }
}

/// 📐 Validates and serializes the 32-byte row header.
pub fn encode_header(header: CoverageRowHeader) -> Result<[u8; COVERAGE_ROW_HEADER_SIZE], &'static str> {
    if !(1..=32).contains(&header.rows) || header.row >= header.rows || !(1..=32).contains(&header.columns)
        || header.source_ordinal >= 8 || !header.listening_height.is_finite() || !(0.0..=100.0).contains(&header.listening_height) {
        return Err("invalid coverage row header");
    }
    let mut bytes = [0; COVERAGE_ROW_HEADER_SIZE];
    bytes[..8].copy_from_slice(MAGIC);
    bytes[8..12].copy_from_slice(&[header.row, header.rows, header.columns, header.source_ordinal]);
    bytes[16..24].copy_from_slice(&header.listening_height.to_le_bytes());
    Ok(bytes)
}

/// 🔍 Decodes one exact header span and rejects noncanonical reserved bytes.
pub fn decode_header(bytes: &[u8]) -> Result<CoverageRowHeader, &'static str> {
    if bytes.len() != COVERAGE_ROW_HEADER_SIZE || &bytes[..8] != MAGIC || bytes[12..16].iter().chain(&bytes[24..32]).any(|&b| b != 0) {
        return Err("invalid coverage row header");
    }
    let header = CoverageRowHeader { row: bytes[8], rows: bytes[9], columns: bytes[10], source_ordinal: bytes[11], listening_height: f64::from_le_bytes(bytes[16..24].try_into().unwrap()) };
    encode_header(header)?;
    Ok(header)
}

/// 🎚️ Serializes a cell, preserving absent metrics as zero bytes.
pub fn encode_cell(cell: CoverageCell) -> Result<[u8; COVERAGE_CELL_SIZE], &'static str> {
    let mut bytes = [0; COVERAGE_CELL_SIZE];
    for (i, value) in [cell.direct_level, cell.direct_to_reverberant, cell.clarity50].into_iter().enumerate() {
        if let Some(value) = value {
            if !value.is_finite() { return Err("nonfinite coverage metric"); }
            bytes[0] |= 1 << i;
            bytes[1 + i * 8..9 + i * 8].copy_from_slice(&value.to_le_bytes());
        }
    }
    Ok(bytes)
}

/// 🔬 Decodes one exact cell span, rejecting invalid masks and absent data.
pub fn decode_cell(bytes: &[u8]) -> Result<CoverageCell, &'static str> {
    if bytes.len() != COVERAGE_CELL_SIZE || bytes[0] & !7 != 0 { return Err("invalid coverage cell"); }
    let mut values = [None; 3];
    for (i, value) in values.iter_mut().enumerate() {
        let slot = &bytes[1 + i * 8..9 + i * 8];
        if bytes[0] & (1 << i) == 0 {
            if slot.iter().any(|&b| b != 0) { return Err("noncanonical absent metric"); }
        } else {
            let decoded = f64::from_le_bytes(slot.try_into().unwrap());
            if !decoded.is_finite() { return Err("nonfinite coverage metric"); }
            *value = Some(decoded);
        }
    }
    Ok(CoverageCell { direct_level: values[0], direct_to_reverberant: values[1], clarity50: values[2] })
}

/// 🧱 Accumulates a canonical row one independently calculated cell at a time.
pub struct CoverageRowBuilder {
    bytes: [u8; COVERAGE_ROW_SIZE],
    columns: usize,
}

impl CoverageRowBuilder {
    /// 🏗️ Creates a row with absent cells and zero padding.
    pub fn new(header: CoverageRowHeader) -> Result<Self, &'static str> {
        let mut bytes = [0; COVERAGE_ROW_SIZE];
        bytes[..COVERAGE_ROW_HEADER_SIZE].copy_from_slice(&encode_header(header)?);
        Ok(Self { bytes, columns: header.columns as usize })
    }

    /// 📍 Sets an in-range column without altering other cells.
    pub fn set_cell(&mut self, column: usize, cell: CoverageCell) -> Result<(), &'static str> {
        if column >= self.columns { return Err("invalid coverage column"); }
        let encoded = encode_cell(cell)?;
        let start = COVERAGE_ROW_HEADER_SIZE + column * COVERAGE_CELL_SIZE;
        self.bytes[start..start + COVERAGE_CELL_SIZE].copy_from_slice(&encoded);
        Ok(())
    }

    /// 📦 Returns the complete fixed-stride row.
    pub fn finish(self) -> [u8; COVERAGE_ROW_SIZE] { self.bytes }
}

/// 🧾 Validates a complete row, including canonical padded columns.
pub fn validate_row(bytes: &[u8]) -> Result<CoverageRowHeader, &'static str> {
    if bytes.len() != COVERAGE_ROW_SIZE { return Err("invalid coverage row length"); }
    let header = decode_header(&bytes[..COVERAGE_ROW_HEADER_SIZE])?;
    for column in 0..COVERAGE_MAX_COLUMNS {
        let start = COVERAGE_ROW_HEADER_SIZE + column * COVERAGE_CELL_SIZE;
        let cell = &bytes[start..start + COVERAGE_CELL_SIZE];
        if column >= header.columns as usize {
            if cell.iter().any(|&b| b != 0) { return Err("noncanonical coverage padding"); }
        } else { decode_cell(cell)?; }
    }
    Ok(header)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_and_incremental_row() {
        let fixture = include_str!("../coverage-row.fixture");
        let expected: Vec<u8> = fixture.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect();
        let header = CoverageRowHeader { row: 1, rows: 3, columns: 2, source_ordinal: 7, listening_height: 1.5 };
        let cell = CoverageCell { direct_level: Some(-12.5), direct_to_reverberant: None, clarity50: Some(3.25) };
        let mut row = CoverageRowBuilder::new(header).unwrap();
        row.set_cell(0, cell).unwrap();
        assert!(row.set_cell(2, cell).is_err());
        let bytes = row.finish();
        assert_eq!(&bytes[..57], &expected);
        assert_eq!(decode_header(&bytes[..32]).unwrap(), header);
        assert_eq!(decode_cell(&bytes[32..57]).unwrap(), cell);
        assert_eq!(validate_row(&bytes).unwrap(), header);
        assert!(bytes[57..].iter().all(|&b| b == 0));
    }

    #[test]
    fn rejects_invalid_and_noncanonical_encodings() {
        let valid = CoverageRowHeader { row: 0, rows: 1, columns: 1, source_ordinal: 0, listening_height: 0.0 };
        for bad in [CoverageRowHeader { rows: 0, ..valid }, CoverageRowHeader { row: 1, ..valid }, CoverageRowHeader { columns: 33, ..valid }, CoverageRowHeader { source_ordinal: 8, ..valid }, CoverageRowHeader { listening_height: f64::NAN, ..valid }, CoverageRowHeader { listening_height: 100.1, ..valid }] { assert!(encode_header(bad).is_err()); }
        let mut row = CoverageRowBuilder::new(valid).unwrap().finish();
        assert!(decode_header(&row[..31]).is_err());
        row[12] = 1; assert!(validate_row(&row).is_err()); row[12] = 0;
        row[32] = 8; assert!(validate_row(&row).is_err()); row[32] = 0;
        row[33] = 1; assert!(validate_row(&row).is_err()); row[33] = 0;
        row[57] = 1; assert!(validate_row(&row).is_err());
        assert!(encode_cell(CoverageCell { direct_level: Some(f64::INFINITY), ..Default::default() }).is_err());
        let mut invalid = [0; COVERAGE_CELL_SIZE]; invalid[0] = 1; invalid[1..9].copy_from_slice(&f64::NAN.to_le_bytes());
        assert!(decode_cell(&invalid).is_err());
        assert!(decode_cell(&invalid[..24]).is_err());
    }
}
