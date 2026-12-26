//! 🗺️ Exchanges a rectangular Esri ASCII Grid in signed millimetres, heights rounded to the nearest one. An extent inside
//! the degree range is WGS84; any other one is read as metres of an unknown reference system and placed like a mesh. A
//! grid above the elevation grid limit is sampled bilinearly, two source rows at a time.

use crate::schema::snapshot::{ELEVATION_MAX_SIDE, ELEVATION_MIN_SIDE, ElevationSource, GisTerrainSnapshot};
use crate::standards::v1::subsets::any::io::exchange::{self, ExchangeError, Notice};
use semio_framework_surface::terrain::missing_samples::MissingSamples;
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { FileSize, Header, Bounds, Dimensions, Samples, Missing }

const HEADERS: [&str; 10] = [
    "ncols", "nrows", "xllcorner", "yllcorner", "xllcenter", "yllcenter", "cellsize", "dx", "dy", "nodata_value",
];

/// 🙈️ Optional keys of common writers that describe storage or statistics, never geometry or samples.
const IGNORED_HEADERS: [&str; 8] = ["byteorder", "datatype", "layout", "max_value", "min_value", "nbands", "nbits", "pixeltype"];

#[derive(Clone, Copy)]
struct Tokens<'a>(&'a str);

impl<'a> Tokens<'a> {
    fn take(&mut self) -> Option<&'a str> {
        let remainder = self.0.trim_ascii_start();
        self.0 = remainder;
        if remainder.is_empty() {
            return None;
        }
        let end = remainder.find(|ch: char| ch.is_ascii_whitespace()).unwrap_or(remainder.len());
        let (token, rest) = remainder.split_at(end);
        self.0 = rest;
        Some(token)
    }
}

/// 🧭️ Holds the sample-centre extent, in degrees or else `projected` metres, and the position of the next north-first row.
pub struct GridReader {
    pub bounds: [f64; 4],
    pub projected: bool,
    pub dimensions: [usize; 2],
    no_data: Decimal,
    offset: usize,
    text_len: usize,
    remaining_rows: usize,
    column: usize,
    row: Vec<Option<i32>>,
}

impl GridReader {
    /// 📋️ Admits the bounded text and reads its complete Esri header.
    pub fn new(text: &str, maximum_bytes: usize) -> Result<Self, Error> {
        if text.is_empty() || text.len() > maximum_bytes {
            return Err(Error::FileSize);
        }
        let body = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut end = body.len().min(MAX_HEADER_BYTES);
        while !body.is_char_boundary(end) { end -= 1; }
        let mut tokens = Tokens(&body[..end]);
        let (bounds, dimensions, no_data) = read_header(&mut tokens)?;
        let offset = text.len() - body.len() + end - tokens.0.len();
        if tokens.0.is_empty() && end < body.len() && !body.as_bytes()[end].is_ascii_whitespace() {
            return Err(Error::Header);
        }
        if dimensions[0].checked_mul(dimensions[1]).is_none_or(|samples| samples > text.len() / 2 + 1) {
            return Err(Error::Samples);
        }
        let [west, south, east, north] = bounds;
        let projected = !((-180.0..east).contains(&west) && east <= 180.0 && (-90.0..north).contains(&south) && north <= 90.0);
        if !(bounds.iter().all(|value| value.is_finite()) && west < east && south < north) {
            return Err(Error::Bounds);
        }
        Ok(Self { bounds, projected, dimensions, no_data, offset, text_len: text.len(), remaining_rows: dimensions[1], column: 0, row: Vec::new() })
    }

    /// 📍️ Reports the byte extent already consumed from the original source.
    pub fn offset(&self) -> usize { self.offset }

    /// 🔢️ Rows read so far.
    pub fn rows_read(&self) -> usize { self.dimensions[1] - self.remaining_rows }

    /// 🧱️ Reads a bounded chunk and keeps only the columns required by the output lattice.
    fn next_chunk(&mut self, text: &str, columns: &[usize]) -> Result<(usize, Option<Vec<Option<i32>>>), Error> {
        if self.remaining_rows == 0 {
            return Ok((0, None));
        }
        let bytes = text.as_bytes();
        let start = self.offset;
        let end = start.saturating_add(1024).min(bytes.len());
        while self.column < self.dimensions[0] {
            while self.offset < end && bytes[self.offset].is_ascii_whitespace() { self.offset += 1; }
            if self.offset == end {
                if end == bytes.len() { return Err(Error::Samples); }
                return Ok((self.offset - start, None));
            }
            let token_start = self.offset;
            while self.offset < end && !bytes[self.offset].is_ascii_whitespace() {
                self.offset += 1;
                if self.offset - token_start > 64 { return Err(Error::Samples); }
            }
            if self.offset == end && end < bytes.len() && !bytes[end].is_ascii_whitespace() {
                self.offset = token_start;
                return Ok((self.offset - start, None));
            }
            let token = text.get(token_start..self.offset).ok_or(Error::Samples)?;
            let decimal = Decimal::parse(token).ok_or(Error::Samples)?;
            let sample = if decimal == self.no_data { None } else { Some(decimal.millimetres().ok_or(Error::Samples)?) };
            while columns.get(self.row.len()) == Some(&self.column) { self.row.push(sample); }
            self.column += 1;
        }
        if self.remaining_rows == 1 {
            while self.offset < end && bytes[self.offset].is_ascii_whitespace() { self.offset += 1; }
            if self.offset < end { return Err(Error::Samples); }
            if self.offset < bytes.len() { return Ok((self.offset - start, None)); }
        }
        self.column = 0;
        self.remaining_rows -= 1;
        Ok((self.offset - start, Some(std::mem::take(&mut self.row))))

    }
}

/// 🚨️ Why a grid was not imported: the file itself, or placing and sampling its surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportError {
    Grid(Error),
    Surface(ExchangeError),
}

impl From<Error> for ImportError {
    fn from(error: Error) -> Self { Self::Grid(error) }
}

impl From<ExchangeError> for ImportError {
    fn from(error: ExchangeError) -> Self { Self::Surface(error) }
}

/// 🧮️ The height at `position / spacings` along two neighbouring rows, `south_share` of the way from the north one: the
/// weighted mean of the present samples around it, `None` where the nearest of them is missing.
fn bilinear(north: &[Option<i32>], south: &[Option<i32>], columns: &[usize], position: u128, spacings: u128, south_share: f64) -> Option<i32> {
    let source_west = (position / spacings) as usize;
    let source_east = source_west.saturating_add(1).min(*columns.last()?);
    let west = columns.binary_search(&source_west).ok()?;
    let east = columns.binary_search(&source_east).ok()?;
    let east_share = (position % spacings) as f64 / spacings as f64;
    let corners = [
        ((1.0 - east_share) * (1.0 - south_share), north[west]),
        (east_share * (1.0 - south_share), north[east]),
        ((1.0 - east_share) * south_share, south[west]),
        (east_share * south_share, south[east]),
    ];
    corners.iter().fold(corners[0], |nearest, &corner| if corner.0 > nearest.0 { corner } else { nearest }).1?;
    let (weight, sum) = corners.iter().filter_map(|&(share, height)| height.map(|height| (share, share * f64::from(height)))).fold((0.0, 0.0), |(weight, sum), (share, part)| (weight + share, sum + part));
    Some((sum / weight).round() as i32)
}

/// 🧵️ One grid file becoming an elevation source row by row. Each elevation row is sampled as soon as the two source rows
/// around it are read, so only those two are held; a grid within the limit keeps every sample.
pub struct GridImport {
    reader: GridReader,
    bounds: [f64; 4],
    notices: Vec<Notice>,
    sides: [usize; 2],
    previous: Vec<Option<i32>>,
    current: Option<Vec<Option<i32>>>,
    columns: Vec<usize>,
    rows: Vec<Vec<i32>>,
    missing: MissingSamples,
    gaps: usize,
}

impl GridImport {
    /// 📋️ Reads the header, places a projected extent around the current grid centre and chooses the sample lattice.
    pub fn new(text: &str, maximum_bytes: usize, current: &GisTerrainSnapshot) -> Result<Self, ImportError> {
        let reader = GridReader::new(text, maximum_bytes)?;
        let [west, south, east, north] = reader.bounds;
        let (mut bounds, mut notices) = (reader.bounds, Vec::new());
        if reader.projected {
            let shift = exchange::recentre([west, south], [east, north], &mut notices);
            bounds = exchange::place_on_current([west - shift[0], south - shift[1]], [east - shift[0], north - shift[1]], current, &mut notices)?;
        }
        let mut sides = reader.dimensions;
        if sides[0].max(sides[1]) > ELEVATION_MAX_SIDE {
            sides = exchange::lattice_sides(ELEVATION_MAX_SIDE, [east - west, north - south]);
            notices.push(Notice::Resampled { columns: sides[0], rows: sides[1] });
        }
        let missing = MissingSamples::new(sides[0] * sides[1]).ok_or(Error::Dimensions)?;
        let mut columns: Vec<usize> = (0..sides[0]).flat_map(|column| {
            let west = (column as u128 * (reader.dimensions[0] - 1) as u128 / (sides[0] - 1) as u128) as usize;
            [west, (west + 1).min(reader.dimensions[0] - 1)]
        }).collect();
        columns.sort_unstable();
        columns.dedup();
        Ok(Self { reader, bounds, notices, sides, previous: Vec::new(), current: None, columns, rows: Vec::with_capacity(sides[1]), missing, gaps: 0 })
    }

    /// ✅️ Whether every source row is read.
    pub fn is_done(&self) -> bool {
        self.reader.rows_read() == self.reader.dimensions[1] && self.current.is_none()
    }

    /// 📊️ The share done, from 0 to 100.
    pub fn percent(&self) -> usize {
        (100 * self.reader.offset() as u128 / self.reader.text_len as u128) as usize
    }

    /// ⏭️ Reads a bounded sample chunk or produces one elevation row, returning the work handled.
    pub fn step(&mut self, text: &str) -> Result<usize, ImportError> {
        if self.current.is_none() {
            let (handled, row) = self.reader.next_chunk(text, &self.columns)?;
            self.current = row;
            return Ok(handled);
        }
        let [columns, source_rows] = self.reader.dimensions;
        let [width, height] = self.sides;
        let read = self.reader.rows_read() - 1;
        let (position, spacings) = (self.rows.len() as u128 * (source_rows - 1) as u128, (height - 1) as u128);
        if self.rows.len() >= height || position.div_ceil(spacings) > read as u128 {
            self.reader.row = std::mem::replace(&mut self.previous, self.current.take().ok_or(Error::Samples)?);
            self.reader.row.clear();
            return Ok(1);
        }
        let current = self.current.as_ref().ok_or(Error::Samples)?;
        let south_share = (position % spacings) as f64 / spacings as f64;
        let north = if south_share > 0.0 { &self.previous } else { current };
        let start = (height - 1 - self.rows.len()) * width;
        let row = (0..width)
            .map(|column| {
                bilinear(north, current, &self.columns, column as u128 * (columns - 1) as u128, (width - 1) as u128, south_share).unwrap_or_else(|| {
                    self.missing.mark_missing(start + column);
                    self.gaps += 1;
                    0
                })
            })
            .collect();
        self.rows.push(row);
        Ok(width)
    }

    /// 🏁️ The south-first elevation source and what the import had to decide.
    pub fn finish(mut self) -> Result<(ElevationSource, Vec<Notice>), ImportError> {
        if !self.is_done() {
            return Err(Error::Samples.into());
        }
        if self.sides != self.reader.dimensions && self.gaps > 0 {
            self.notices.push(Notice::Gaps(self.gaps));
        }
        self.rows.reverse();
        Ok((ElevationSource { rows_millimetres: self.rows, bounds: self.bounds, missing_samples: self.missing.encode() }, self.notices))
    }
}

fn finite(token: &str) -> Option<f64> {
    token.parse::<f64>().ok().filter(|value| value.is_finite())
}

fn read_header(tokens: &mut Tokens<'_>) -> Result<([f64; 4], [usize; 2], Decimal), Error> {
    let mut header = [None; HEADERS.len()];
    loop {
        let mut probe = *tokens;
        let Some(token) = probe.take() else { break };
        if IGNORED_HEADERS.iter().any(|key| token.eq_ignore_ascii_case(key)) {
            probe.take().ok_or(Error::Header)?;
            *tokens = probe;
            continue;
        }
        let token = if token.eq_ignore_ascii_case("nodata") { "nodata_value" } else { token };
        let Some(key) = HEADERS.iter().position(|key| token.eq_ignore_ascii_case(key)) else { break };
        if header[key].is_some() {
            return Err(Error::Header);
        }
        header[key] = Some(probe.take().ok_or(Error::Header)?);
        *tokens = probe;
    }
    let [columns, rows, west, south, west_centre, south_centre, size, dx, dy, no_data] = header;
    let dimension = |token: Option<&str>| {
        let value = token.and_then(|value| value.parse::<usize>().ok()).ok_or(Error::Header)?;
        (value >= ELEVATION_MIN_SIDE).then_some(value).ok_or(Error::Dimensions)
    };
    let (columns, rows) = (dimension(columns)?, dimension(rows)?);
    let spacing = |token: &str| finite(token).filter(|&value| value > 0.0).ok_or(Error::Header);
    let (column_spacing, row_spacing) = match (size, dx, dy) {
        (Some(size), None, None) => (spacing(size)?, spacing(size)?),
        (None, Some(dx), Some(dy)) => (spacing(dx)?, spacing(dy)?),
        _ => return Err(Error::Header),
    };
    let (x, y, centre_offset) = match (west, south, west_centre, south_centre) {
        (Some(x), Some(y), None, None) => (x, y, 0.5),
        (None, None, Some(x), Some(y)) => (x, y, 0.0),
        _ => return Err(Error::Header),
    };
    let west = finite(x).ok_or(Error::Header)? + centre_offset * column_spacing;
    let south = finite(y).ok_or(Error::Header)? + centre_offset * row_spacing;
    let east = west + (columns - 1) as f64 * column_spacing;
    let north = south + (rows - 1) as f64 * row_spacing;
    let no_data = Decimal::parse(no_data.unwrap_or("-9999")).ok_or(Error::Header)?;
    Ok(([west, south, east, north], [columns, rows], no_data))
}

/// 📥️ The whole grid as one elevation source and its notices, placed around the current grid where it is projected.
pub fn import(text: &str, maximum_bytes: usize, current: &GisTerrainSnapshot) -> Result<(ElevationSource, Vec<Notice>), ImportError> {
    let mut grid = GridImport::new(text, maximum_bytes, current)?;
    while !grid.is_done() {
        grid.step(text)?;
    }
    grid.finish()
}

/// 📏️ [`import`] into an empty terrain, without the notices.
pub fn decode(text: &str, maximum_bytes: usize) -> Result<ElevationSource, ImportError> {
    import(text, maximum_bytes, &GisTerrainSnapshot::default()).map(|(source, _)| source)
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Decimal {
    digits: [u8; 64],
    length: usize,
    exponent: i64,
    negative: bool,
}

impl Decimal {
    fn parse(token: &str) -> Option<Self> {
        if token.len() > 64 { return None; }
        let negative = token.starts_with('-');
        let unsigned = token.strip_prefix(['-', '+']).unwrap_or(token);
        let (mantissa, exponent) = match unsigned.split_once(['e', 'E']) {
            Some((mantissa, exponent)) => (mantissa, exponent.parse::<i32>().ok()?),
            None => (unsigned, 0),
        };
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        if whole.is_empty() && fraction.is_empty() { return None; }
        let mut digits = [0; 64];
        let mut length = 0;
        for digit in whole.bytes().chain(fraction.bytes()) {
            if !digit.is_ascii_digit() { return None; }
            if digit == b'0' && length == 0 { continue; }
            digits[length] = digit - b'0';
            length += 1;
        }
        if length == 0 { return Some(Self { digits, length, exponent: 0, negative: false }); }
        let mut exponent = i64::from(exponent) - fraction.len() as i64;
        while digits[length - 1] == 0 {
            length -= 1;
            exponent += 1;
        }
        Some(Self { digits, length, exponent, negative })
    }

    /// 🔢️ The nearest millimetre, halves away from zero; `None` outside the height range.
    fn millimetres(self) -> Option<i32> {
        if self.length == 0 { return Some(0); }
        let scale = self.exponent + 3;
        let kept = self.length as i64 + scale;
        if kept > 10 { return None; }
        let whole = |digits: &[u8]| digits.iter().fold(0_i64, |value, &digit| value * 10 + i64::from(digit));
        let magnitude = if scale >= 0 {
            whole(&self.digits[..self.length]) * 10_i64.pow(scale as u32)
        } else if kept < 0 {
            0
        } else {
            whole(&self.digits[..kept as usize]) + i64::from(self.digits[kept as usize] >= 5)
        };
        i32::try_from(if self.negative { -magnitude } else { magnitude }).ok()
    }
}

#[cfg(test)]
fn parse_millimetres(token: &str) -> Option<i32> {
    Decimal::parse(token)?.millimetres()
}

fn write_metres(output: &mut String, millimetres: i32) {
    let magnitude = millimetres.unsigned_abs();
    let whole = magnitude / 1000;
    let fraction = magnitude % 1000;
    if millimetres < 0 {
        output.push('-');
    }
    if fraction == 0 {
        write!(output, "{whole}").expect("ASCII Grid cell string");
    } else {
        write!(output, "{whole}.{fraction:03}").expect("ASCII Grid cell string");
    }
}

const EXPORTED_NODATA: &str = "-9999999";

pub const MAX_HEADER_BYTES: usize = 1152;
pub const MAX_CELL_BYTES: usize = 13;

/// 🧾️ Validates the grid extent and writes `CELLSIZE` for square cells, `DX` and `DY` otherwise, as GDAL does.
pub fn encode_header(source: &ElevationSource) -> Result<String, Error> {
    let (columns, rows) = source.dimensions().ok_or(Error::Dimensions)?;
    if !source.is_valid() {
        return Err(Error::Bounds);
    }
    let [west, south, east, north] = source.bounds;
    let longitude_step = (east - west) / (columns - 1) as f64;
    let latitude_step = (north - south) / (rows - 1) as f64;
    let square = (longitude_step - latitude_step).abs() <= longitude_step.max(latitude_step) * 1e-9
        && south + longitude_step * (rows - 1) as f64 <= 90.0;
    let spacing = if square { format!("CELLSIZE {longitude_step}") } else { format!("DX {longitude_step}\nDY {latitude_step}") };

    let mut grid = String::with_capacity(MAX_HEADER_BYTES);
    write!(&mut grid, "NCOLS {columns}\nNROWS {rows}\nXLLCENTER {west}\nYLLCENTER {south}\n{spacing}\nNODATA_VALUE {EXPORTED_NODATA}\n").expect("ASCII Grid header string");
    Ok(grid)
}

/// 🧮️ Appends a validated row of exact signed millimetre samples in west-first order.
pub fn write_row(output: &mut String, source: &ElevationSource, south_first: usize) {
    let row = &source.rows_millimetres[south_first];
    for (column, &cell) in row.iter().enumerate() {
        if column != 0 {
            output.push(' ');
        }
        if semio_framework_surface::terrain::missing_samples::is_missing(source.missing_samples.as_deref(), south_first * row.len() + column) {
            output.push_str(EXPORTED_NODATA);
        } else {
            write_metres(output, cell);
        }
    }
    output.push('\n');
}

/// 🧭️ Exports exact millimetre heights in Esri north-first row order.
pub fn encode(source: &ElevationSource) -> Result<String, Error> {
    let mut grid = encode_header(source)?;
    let (columns, rows) = source.dimensions().expect("validated ASCII Grid dimensions");
    grid.reserve(columns * rows * MAX_CELL_BYTES);
    for row in (0..rows).rev() {
        write_row(&mut grid, source, row);
    }
    Ok(grid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_test_fixtures::fixture_text;

    const CAP: usize = 256 * 1024;

    #[test]
    fn wide_rows_are_read_in_bounded_steps() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️wide.json")).unwrap();
        let columns = fixture["columns"].as_u64().unwrap() as usize;
        let rows = fixture["rows"].as_u64().unwrap() as usize;
        let row = format!("{}\n", (0..columns).map(|column| column.to_string()).collect::<Vec<_>>().join(" "));
        let text = format!("ncols {columns} nrows {rows} xllcorner 0 yllcorner 0 cellsize 0.00001\n{}", row.repeat(rows));
        let mut grid = GridImport::new(&text, CAP, &GisTerrainSnapshot::default()).unwrap();
        let limit = fixture["maxSamplesPerStep"].as_u64().unwrap() as usize;
        let mut steps = 0;
        while !grid.is_done() {
            assert!(grid.step(&text).unwrap() <= limit + ELEVATION_MAX_SIDE);
            steps += 1;
        }
        assert!(steps > rows);
        let (source, _) = grid.finish().unwrap();
        let expected: Vec<i32> = serde_json::from_value(fixture["expectedMillimetres"].clone()).unwrap();
        assert!(source.rows_millimetres.iter().all(|row| row == &expected));
    }

    #[test]
    fn wide_row_chunks_validate_unselected_samples_and_preserve_missing_values() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️wide.json")).unwrap();
        let columns = fixture["columns"].as_u64().unwrap() as usize;
        let mut row = vec!["1"; columns];
        row[1024] = "-9999";
        row[5000] = "invalid";
        let text = format!("ncols {columns} nrows 2 xllcorner 0 yllcorner 0 cellsize 0.00001\n{}\n{}", row.join(" "), row.join(" "));
        let mut reader = GridReader::new(&text, CAP).unwrap();
        let selected = [0, 1024, columns - 1];
        loop {
            match reader.next_chunk(&text, &selected) {
                Ok((handled, None)) => assert!(handled <= 1024),
                Err(Error::Samples) => break,
                other => panic!("unexpected chunk: {other:?}"),
            }
        }
        row[5000] = "1";
        let text = format!("ncols {columns} nrows 2 xllcorner 0 yllcorner 0 cellsize 0.00001\n{}\n{}", row.join(" "), row.join(" "));
        let mut reader = GridReader::new(&text, CAP).unwrap();
        let selected_row = loop {
            let (_, result) = reader.next_chunk(&text, &selected).unwrap();
            if let Some(result) = result { break result; }
        };
        assert_eq!(selected_row, vec![Some(1000), None, Some(1000)]);
    }

    #[test]
    fn resampling_keeps_linear_surfaces_for_narrow_and_tall_inputs() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️wide.json")).unwrap();
        for case in fixture["aspectCases"].as_array().unwrap() {
            let [columns, rows]: [usize; 2] = serde_json::from_value(case.clone()).unwrap();
            let samples = (0..rows).map(|row| (0..columns).map(|column| (column + 2 * row).to_string()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n");
            let text = format!("ncols {columns} nrows {rows} xllcorner 0 yllcorner 0 cellsize 0.00001\n{samples}");
            let source = decode(&text, CAP).unwrap();
            let (width, height) = source.dimensions().unwrap();
            for (row, samples) in source.rows_millimetres.iter().enumerate() {
                for (column, actual) in samples.iter().enumerate() {
                    let x = column as f64 * (columns - 1) as f64 / (width - 1) as f64;
                    let y = (height - 1 - row) as f64 * (rows - 1) as f64 / (height - 1) as f64;
                    let expected = ((x + 2.0 * y) * 1000.0).round() as i32;
                    assert!((actual - expected).abs() <= 1, "{columns}x{rows} [{column},{row}]");
                }
            }
        }
    }

    #[test]
    fn sample_whitespace_and_oversized_tokens_are_bounded() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️wide.json")).unwrap();
        let whitespace = " ".repeat(fixture["whitespaceBytes"].as_u64().unwrap() as usize);
        let text = format!("ncols 2 nrows 2 xllcorner 0 yllcorner 0 cellsize 1\n1{whitespace}2 3 4");
        let mut reader = GridReader::new(&text, CAP).unwrap();
        let mut chunks = 0;
        while reader.rows_read() < 2 {
            let (handled, _) = reader.next_chunk(&text, &[0, 1]).unwrap();
            assert!(handled <= 1024);
            chunks += 1;
        }
        assert!(chunks > 4);
        let text = format!("ncols 2 nrows 2 xllcorner 0 yllcorner 0 cellsize 1\n1 {} 3 4", "1".repeat(65));
        let mut reader = GridReader::new(&text, CAP).unwrap();
        assert_eq!(reader.next_chunk(&text, &[0, 1]), Err(Error::Samples));
    }

    #[test]
    fn header_scan_is_bounded_and_leaves_sample_whitespace_to_the_reader() {
        let header = "ncols 2 nrows 2 xllcorner 0 yllcorner 0 cellsize 1";
        let text = format!("{header}{}1 2 3 4", " ".repeat(5000));
        let mut reader = GridReader::new(&text, CAP).unwrap();
        assert_eq!(reader.offset(), header.len());
        let mut chunks = 0;
        while reader.rows_read() < 2 {
            let (handled, _) = reader.next_chunk(&text, &[0, 1]).unwrap();
            assert!(handled <= 1024);
            chunks += 1;
        }
        assert!(chunks > 4);
        let text = format!("{}ncols 2 nrows 2 xllcorner 0 yllcorner 0 cellsize 1 1 2 3 4", " ".repeat(MAX_HEADER_BYTES));
        assert!(matches!(GridReader::new(&text, CAP), Err(Error::Header)));
        let text = format!("ncols 2 nrows 2 xllcorner 0 yllcorner 0 cellsize {}1 1 2 3 4", "1".repeat(MAX_HEADER_BYTES));
        assert!(matches!(GridReader::new(&text, CAP), Err(Error::Header)));
    }

    #[test]
    fn rectangular_fractional_samples_and_esri_row_order_round_trip() {
        let fixture = fixture_text!("../../../../✏️editor/🎮️commands/📥️import-elevation/🧪️tests/🧫️fixtures/📏️fractional.json");
        let fixture: serde_json::Value = serde_json::from_str(fixture).unwrap();
        let raster = fixture["asciiGrid"].as_str().unwrap();
        let source = decode(raster, CAP).unwrap();
        let expected: Vec<Vec<i32>> = serde_json::from_value(fixture["elevation"]["millimetres"].clone()).unwrap();
        let bounds: [f64; 4] = serde_json::from_value(fixture["elevation"]["bounds"].clone()).unwrap();
        assert_eq!(source.rows_millimetres, expected);
        assert!(source.bounds.into_iter().zip(bounds).all(|(actual, expected)| (actual - expected).abs() < 1e-12));
        assert_eq!(source.dimensions(), Some((4, 3)));
        assert_eq!(decode(&encode(&source).unwrap(), CAP), Ok(source));
    }

    #[test]
    fn nodata_preserves_exact_ordinal_topology_and_signed_samples() {
        let fixture = fixture_text!("../../../../✏️editor/🎮️commands/📥️import-elevation/🧪️tests/🧫️fixtures/🕳️nodata.json");
        let fixture: serde_json::Value = serde_json::from_str(fixture).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let source = decode(case["asciiGrid"].as_str().unwrap(), CAP).unwrap();
            let expected: ElevationSource = semio_framework_pack_json::from_json_str(
                &case["source"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject,
            ).unwrap();
            assert_eq!(source, expected, "{}", case["name"]);
            assert_eq!(decode(&encode(&source).unwrap(), CAP), Ok(source));
        }
    }

    #[test]
    fn unequal_spacing_and_optional_writer_keys_import_and_export_again() {
        let fixture = fixture_text!("../../../../✏️editor/🎮️commands/📥️import-elevation/🧪️tests/🧫️fixtures/🧭️headers.json");
        let fixture: serde_json::Value = serde_json::from_str(fixture).unwrap();
        for case in fixture["accepted"].as_array().unwrap() {
            let source = decode(case["asciiGrid"].as_str().unwrap(), CAP).unwrap_or_else(|error| panic!("{}: {error:?}", case["name"]));
            assert_eq!(source.bounds, serde_json::from_value::<[f64; 4]>(case["bounds"].clone()).unwrap(), "{}", case["name"]);
            assert_eq!(source.rows_millimetres, serde_json::from_value::<Vec<Vec<i32>>>(case["millimetres"].clone()).unwrap(), "{}", case["name"]);
            let output = encode(&source).unwrap();
            assert!(output.contains(case["exportedSpacing"].as_str().unwrap()), "{}: {output}", case["name"]);
            assert_eq!(decode(&output, CAP), Ok(source), "{}", case["name"]);
        }
        for case in fixture["refused"].as_array().unwrap() {
            assert!(decode(case["asciiGrid"].as_str().unwrap(), CAP).is_err(), "{}", case["name"]);
        }
    }

    #[test]
    fn exact_signed_millimetres_and_bounded_text() {
        for (decimal, expected) in [
            ("2147483.647", Some(i32::MAX)), ("-2147483.648", Some(i32::MIN)),
            ("1.25e-1", Some(125)), ("0.00100", Some(1)), (".020", Some(20)),
            ("-0.0000", Some(0)), ("+3E-3", Some(3)),
            ("412.356719970703", Some(412_357)), ("0.0009", Some(1)), ("0.0005", Some(1)), ("-0.0005", Some(-1)), ("0.000499", Some(0)),
            ("1.12500000000000001", Some(1125)), ("2.0e-400", Some(0)), ("2147483.6474", Some(i32::MAX)),
            ("2147483.648", None), ("2147483.6475", None), ("1e300", None), ("NaN", None), ("inf", None), ("e0", None), ("1.2.3", None),
        ] {
            assert_eq!(parse_millimetres(decimal), expected, "{decimal}");
        }
        let row = format!("{}\n", " -2147483.648".repeat(ELEVATION_MAX_SIDE));
        let ascii = format!("ncols 129 nrows 129 xllcorner 0 yllcorner 0 cellsize 0.125 nodata_value -2147483.649\n{}", row.repeat(ELEVATION_MAX_SIDE));
        let source = decode(&ascii, CAP).unwrap();
        assert_eq!(source.dimensions(), Some((129, 129)));
        assert_eq!(source.rows_millimetres[64][64], i32::MIN);
        assert!(encode(&source).unwrap().len() < CAP);
        assert_eq!(decode(&ascii.replace("ncols 129", "ncols 130"), CAP), Err(Error::Samples.into()));
        assert_eq!(decode(&ascii.replace("ncols 129", "ncols 1"), CAP), Err(Error::Dimensions.into()));
        let missing = decode(&ascii.replace("nodata_value -2147483.649", "nodata_value -2147483.648"), CAP).unwrap();
        assert!(missing.rows_millimetres.iter().flatten().all(|&height| height == 0));
        let mask = missing.missing_samples.as_deref().unwrap();
        assert_eq!(mask.len(), 4162);
        assert!(mask.starts_with("ffffffff") && mask.ends_with("ff01"));
        assert_eq!(decode(&encode(&missing).unwrap(), CAP), Ok(missing));
    }

    #[test]
    fn a_resampled_ramp_is_interpolated_between_its_samples() {
        let fixture = fixture_text!("../../../../✏️editor/🎮️commands/📥️import-elevation/🧪️tests/🧫️fixtures/🗺️placement.json");
        let ramp = serde_json::from_str::<serde_json::Value>(fixture).unwrap()["ramp"].take();
        let [columns, rows]: [usize; 2] = serde_json::from_value(ramp["dimensions"].clone()).unwrap();
        let row = (0..columns).map(|column| column.to_string()).collect::<Vec<_>>().join(" ");
        let text = format!("ncols {columns}\nnrows {rows}\nxllcorner 6\nyllcorner 46\ncellsize 0.001\n{}", format!("{row}\n").repeat(rows));
        let source = decode(&text, CAP).unwrap();
        for (node, millimetres) in serde_json::from_value::<Vec<(usize, i32)>>(ramp["millimetres"].clone()).unwrap() {
            assert!(source.rows_millimetres.iter().all(|row| row[node] == millimetres), "node {node}: {:?}", source.rows_millimetres);
        }
    }

    #[test]
    fn large_and_projected_grids_follow_the_neutral_fixture() {
        let fixture = fixture_text!("../../../../✏️editor/🎮️commands/📥️import-elevation/🧪️tests/🧫️fixtures/🗺️placement.json");
        let fixture: serde_json::Value = serde_json::from_str(fixture).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let header = case["header"].as_str().unwrap();
            let [columns, rows]: [usize; 2] = serde_json::from_value(case["dimensions"].clone()).unwrap();
            let [left, top, width, height]: [usize; 4] = serde_json::from_value(case["missingBlock"].clone()).unwrap();
            let newline = case["newline"].as_str().unwrap();
            let mut text = header.replace('\n', newline);
            for row in 0..rows {
                let cells: Vec<&str> = (0..columns)
                    .map(|column| if (left..left + width).contains(&column) && (top..top + height).contains(&row) { "-9999" } else { case["height"].as_str().unwrap() })
                    .collect();
                text.push_str(&cells.join(" "));
                text.push_str(newline);
            }
            let (source, notices) = import(&text, CAP, &GisTerrainSnapshot::default()).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            assert_eq!(source.dimensions(), serde_json::from_value::<Option<(usize, usize)>>(case["grid"].clone()).unwrap(), "{name}");
            for (actual, expected) in source.bounds.into_iter().zip(serde_json::from_value::<[f64; 4]>(case["bounds"].clone()).unwrap()) {
                assert!((actual - expected).abs() < 1e-6, "{name}: {:?}", source.bounds);
            }
            let mask = source.missing_samples.as_deref().is_some();
            assert_eq!(mask, case["gaps"].as_bool().unwrap(), "{name}");
            let millimetres = case["millimetres"].as_i64().unwrap() as i32;
            assert!(source.rows_millimetres.iter().flatten().all(|&height| height == millimetres || mask && height == 0), "{name}");
            let kinds: Vec<&str> = notices
                .iter()
                .map(|notice| match notice {
                    Notice::Recentred => "recentred",
                    Notice::PlacedAtZero => "placed-at-zero",
                    Notice::Resampled { .. } => "resampled",
                    Notice::Gaps(_) => "gaps",
                    other => panic!("{name}: {other:?}"),
                })
                .collect();
            assert_eq!(kinds, serde_json::from_value::<Vec<String>>(case["notices"].clone()).unwrap(), "{name}");
        }
    }
}
