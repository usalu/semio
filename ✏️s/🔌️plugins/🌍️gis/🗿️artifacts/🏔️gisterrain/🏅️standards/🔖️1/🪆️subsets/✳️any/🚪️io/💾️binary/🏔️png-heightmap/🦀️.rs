//! 🖼️ Grey PNG heightmaps, 8 or 16 bit: black is the lowest height and white the highest. Reading streams one scanline at a
//! time; writing maps the grid's own range onto 16 bit. <https://www.w3.org/TR/png-3/>

use crate::schema::snapshot::ElevationSource;
use crate::standards::v1::subsets::any::io::elevation_raster::stream::{Packing, Stream};
use crate::standards::v1::subsets::any::io::elevation_raster::{Error, Payload, RowReader, millimetres, source_dimensions};

const MAXIMUM_CHUNKS: usize = 65_536;
const MAXIMUM_SIDE: usize = 20_000;

/// 🧵️ The scanlines of one grey picture.
pub struct PngReader {
    dimensions: [usize; 2],
    bytes: usize,
    lowest: f64,
    highest: f64,
    stream: Stream,
    previous: Vec<u8>,
    rows_read: usize,
    /// 🌍️ West, south, east and north in degrees, where the picture names them.
    pub bounds: Option<[f64; 4]>,
}

/// 🏷️ The text entry that keeps the place of an exported heightmap; other programs skip it.
pub const BOUNDS_KEYWORD: &str = "Geographic Bounds";
const MAXIMUM_BOUNDS_BYTES: usize = 160;

/// 🌍️ West, south, east and north of a `Geographic Bounds` entry; `None` for any other text.
fn named_bounds(entry: &[u8]) -> Option<[f64; 4]> {
    let text = std::str::from_utf8(entry.strip_prefix(BOUNDS_KEYWORD.as_bytes())?.strip_prefix(&[0])?).ok()?;
    let edges: [f64; 4] = text.split(' ').map(str::parse).collect::<Result<Vec<f64>, _>>().ok()?.try_into().ok()?;
    edges.iter().all(|edge| edge.is_finite()).then_some(edges)
}

/// 🏷️ The text of the bounds entry.
pub fn bounds_text(bounds: [f64; 4]) -> String {
    bounds.map(|edge| edge.to_string()).join(" ")
}

/// 📋️ Reads the header and locates the picture data.
pub fn open(data: &Payload<'_>, lowest: f64, highest: f64) -> Result<PngReader, Error> {
    if !(lowest.is_finite() && highest.is_finite() && lowest < highest) {
        return Err(Error::HeightRange);
    }
    millimetres(lowest)?;
    millimetres(highest)?;
    let mut signature = [0; 8];
    data.exact(0, &mut signature)?;
    if signature != *b"\x89PNG\r\n\x1a\n" {
        return Err(Error::Header);
    }
    let (mut at, mut header, mut ranges, mut bounds) = (8, None, Vec::new(), None);
    for _ in 0..MAXIMUM_CHUNKS {
        let mut chunk = [0; 8];
        data.exact(at, &mut chunk)?;
        let length = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as usize;
        if length.checked_add(12).is_none_or(|size| size > data.len() - at) {
            return Err(Error::Truncated);
        }
        match &chunk[4..] {
            b"IHDR" if header.is_none() && length == 13 => {
                let mut fields = [0; 13];
                data.exact(at + 8, &mut fields)?;
                header = Some(fields);
            }
            b"tEXt" if bounds.is_none() && length <= MAXIMUM_BOUNDS_BYTES => {
                let mut entry = vec![0; length];
                data.exact(at + 8, &mut entry)?;
                bounds = named_bounds(&entry);
            }
            b"IDAT" if header.is_some() => ranges.push([at + 8, length]),
            b"IEND" => {
                let fields = header.ok_or(Error::Header)?;
                let side = |index: usize| u32::from_be_bytes([fields[index], fields[index + 1], fields[index + 2], fields[index + 3]]) as usize;
                let [columns, rows] = [side(0), side(4)];
                let [depth, colour, compression, filter, interlace] = [fields[8], fields[9], fields[10], fields[11], fields[12]];
                if colour != 0 || !matches!(depth, 8 | 16) || interlace != 0 {
                    return Err(Error::Unsupported);
                }
                if compression != 0 || filter != 0 || ranges.is_empty() {
                    return Err(Error::Header);
                }
                if columns > MAXIMUM_SIDE || rows > MAXIMUM_SIDE {
                    return Err(Error::Dimensions);
                }
                let dimensions = source_dimensions(columns, rows)?;
                let bytes = usize::from(depth / 8);
                return Ok(PngReader { dimensions, bytes, lowest, highest, stream: Stream::new(Packing::Zlib, ranges)?, previous: vec![0; columns * bytes], rows_read: 0, bounds });
            }
            _ => {}
        }
        at += length + 12;
    }
    Err(Error::Header)
}

fn paeth(left: u8, above: u8, corner: u8) -> u8 {
    let estimate = i16::from(left) + i16::from(above) - i16::from(corner);
    let [a, b, c] = [left, above, corner].map(|value| (estimate - i16::from(value)).abs());
    if a <= b && a <= c { left } else if b <= c { above } else { corner }
}

impl RowReader for PngReader {
    fn dimensions(&self) -> [usize; 2] {
        self.dimensions
    }

    fn rows_read(&self) -> usize {
        self.rows_read
    }

    fn next(&mut self, data: &Payload<'_>, columns: &[usize]) -> Result<(usize, Option<Vec<Option<i32>>>), Error> {
        let mut filter = [0];
        self.stream.fill(data, &mut filter)?;
        let mut row = vec![0; self.previous.len()];
        self.stream.fill(data, &mut row)?;
        for index in 0..row.len() {
            let left = if index >= self.bytes { row[index - self.bytes] } else { 0 };
            let corner = if index >= self.bytes { self.previous[index - self.bytes] } else { 0 };
            let above = self.previous[index];
            let predicted = match filter[0] {
                0 => 0,
                1 => left,
                2 => above,
                3 => ((u16::from(left) + u16::from(above)) / 2) as u8,
                4 => paeth(left, above, corner),
                _ => return Err(Error::Samples),
            };
            row[index] = row[index].wrapping_add(predicted);
        }
        let full = if self.bytes == 1 { 255.0 } else { 65_535.0 };
        let samples = columns.iter().map(|&column| {
            let grey = if self.bytes == 1 { u16::from(row[column]) } else { u16::from_be_bytes([row[2 * column], row[2 * column + 1]]) };
            millimetres(self.lowest + (self.highest - self.lowest) * f64::from(grey) / full)
        }).collect::<Result<Vec<_>, _>>()?;
        self.previous = row;
        self.rows_read += 1;
        Ok((self.dimensions[0], Some(samples)))
    }
}

/// 🎨️ North-first 16-bit greys of the grid with the heights in metres that black and white stand for; a missing sample is black.
pub fn greys(source: &ElevationSource) -> Result<([usize; 2], Vec<u16>, [f64; 2]), Error> {
    let (columns, rows) = source.dimensions().ok_or(Error::Dimensions)?;
    if !source.is_valid() {
        return Err(Error::Bounds);
    }
    let missing = |row: usize, column: usize| semio_framework_surface::terrain::missing_samples::is_missing(source.missing_samples.as_deref(), row * columns + column);
    let present = source.rows_millimetres.iter().enumerate().flat_map(|(row, heights)| heights.iter().enumerate().filter(move |&(column, _)| !missing(row, column)).map(|(_, &height)| height));
    let lowest = present.clone().min().ok_or(Error::Missing)?;
    let highest = present.max().ok_or(Error::Missing)?.max(lowest.saturating_add(1));
    let span = i64::from(highest) - i64::from(lowest);
    let greys = (0..rows).rev().flat_map(|row| (0..columns).map(move |column| (row, column))).map(|(row, column)| {
        if missing(row, column) { 0 } else { (((i64::from(source.rows_millimetres[row][column]) - i64::from(lowest)) * 65_535 + span / 2) / span) as u16 }
    }).collect();
    Ok(([columns, rows], greys, [f64::from(lowest) / 1000.0, f64::from(highest) / 1000.0]))
}
