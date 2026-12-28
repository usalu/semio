//! 🌐️ GeoTIFF height rasters: one band of int16, uint16, int32 or float32, in strips or tiles, stored, PackBits, LZW or
//! Deflate, with predictor 1, 2 or 3, in both byte orders, georeferenced by pixel scale and tiepoint or by an axis-aligned
//! transformation, with GeoTIFF keys and GDAL's nodata value. Writing gives an uncompressed float32 WGS84 raster.
//! <https://docs.ogc.org/is/19-008r4/19-008r4.html>

use crate::schema::snapshot::ElevationSource;
use crate::standards::v1::subsets::any::io::elevation_raster::stream::{Packing, Stream};
use crate::standards::v1::subsets::any::io::elevation_raster::{Declared, Error, Georeference, Payload, RowReader, millimetres, source_dimensions};
use semio_framework_surface::terrain::geodetic_projection::CoordinateSystem;

const MAXIMUM_ENTRIES: usize = 512;
const MAXIMUM_SIDE: usize = 40_000;
const MAXIMUM_BLOCKS: usize = 65_536;
const MAXIMUM_BLOCKS_ACROSS: usize = 256;
/// 🧱️ The widest decoded row of one band of tiles.
const MAXIMUM_ROW_BYTES: usize = 256 * 1024;

#[derive(Clone, Copy)]
struct Order(bool);

impl Order {
    fn u16(self, bytes: &[u8]) -> u16 {
        let bytes = [bytes[0], bytes[1]];
        if self.0 { u16::from_le_bytes(bytes) } else { u16::from_be_bytes(bytes) }
    }

    fn u32(self, bytes: &[u8]) -> u32 {
        let bytes = [bytes[0], bytes[1], bytes[2], bytes[3]];
        if self.0 { u32::from_le_bytes(bytes) } else { u32::from_be_bytes(bytes) }
    }

    fn f64(self, bytes: &[u8]) -> f64 {
        let mut eight = [0; 8];
        eight.copy_from_slice(&bytes[..8]);
        if self.0 { f64::from_le_bytes(eight) } else { f64::from_be_bytes(eight) }
    }
}

#[derive(Clone, Copy)]
struct Entry {
    tag: u16,
    kind: u16,
    count: usize,
    at: usize,
}

struct Directory<'a, 'b> {
    data: &'a Payload<'b>,
    order: Order,
    entries: Vec<Entry>,
}

impl Directory<'_, '_> {
    fn find(&self, tag: u16) -> Option<Entry> {
        self.entries.iter().copied().find(|entry| entry.tag == tag)
    }

    fn bytes(&self, entry: Entry, size: usize, maximum: usize) -> Result<Vec<u8>, Error> {
        let length = entry.count.checked_mul(size).filter(|_| entry.count <= maximum).ok_or(Error::Header)?;
        if entry.at.checked_add(length).is_none_or(|end| end > self.data.len()) {
            return Err(Error::Truncated);
        }
        let mut bytes = vec![0; length];
        self.data.exact(entry.at, &mut bytes)?;
        Ok(bytes)
    }

    fn integers(&self, tag: u16, maximum: usize) -> Result<Option<Vec<usize>>, Error> {
        let Some(entry) = self.find(tag) else { return Ok(None) };
        let size = match entry.kind {
            1 => 1,
            3 => 2,
            4 => 4,
            _ => return Err(Error::Header),
        };
        let bytes = self.bytes(entry, size, maximum)?;
        Ok(Some(bytes.chunks_exact(size).map(|value| match size {
            1 => usize::from(value[0]),
            2 => usize::from(self.order.u16(value)),
            _ => self.order.u32(value) as usize,
        }).collect()))
    }

    fn integer(&self, tag: u16, default: usize) -> Result<usize, Error> {
        Ok(self.integers(tag, 16)?.and_then(|values| values.first().copied()).unwrap_or(default))
    }

    fn doubles(&self, tag: u16) -> Result<Option<Vec<f64>>, Error> {
        let Some(entry) = self.find(tag) else { return Ok(None) };
        if entry.kind != 12 {
            return Err(Error::Header);
        }
        Ok(Some(self.bytes(entry, 8, 4096)?.chunks_exact(8).map(|value| self.order.f64(value)).collect()))
    }
}

/// 📖️ The first image file directory of a classic TIFF.
fn directory<'a, 'b>(data: &'a Payload<'b>) -> Result<Directory<'a, 'b>, Error> {
    let mut header = [0; 8];
    data.exact(0, &mut header)?;
    let order = match &header[..2] {
        b"II" => Order(true),
        b"MM" => Order(false),
        _ => return Err(Error::Header),
    };
    match order.u16(&header[2..]) {
        42 => {}
        43 => return Err(Error::Unsupported),
        _ => return Err(Error::Header),
    }
    let start = order.u32(&header[4..]) as usize;
    let mut count = [0; 2];
    data.exact(start, &mut count)?;
    let count = usize::from(order.u16(&count));
    if count == 0 || count > MAXIMUM_ENTRIES {
        return Err(Error::Header);
    }
    let mut table = vec![0; count * 12];
    data.exact(start + 2, &mut table)?;
    let entries = table.chunks_exact(12).enumerate().map(|(index, entry)| {
        let (kind, count) = (order.u16(&entry[2..]), order.u32(&entry[4..]) as usize);
        let size = match kind {
            3 | 8 => 2,
            4 | 9 | 11 => 4,
            5 | 10 | 12 => 8,
            _ => 1,
        };
        let inline = count.checked_mul(size).is_some_and(|length| length <= 4);
        let at = if inline { start + 2 + index * 12 + 8 } else { order.u32(&entry[8..]) as usize };
        Entry { tag: order.u16(entry), kind, count, at }
    }).collect();
    Ok(Directory { data, order, entries })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sample { Int16, Uint16, Int32, Float32 }

impl Sample {
    fn size(self) -> usize {
        match self {
            Self::Int16 | Self::Uint16 => 2,
            Self::Int32 | Self::Float32 => 4,
        }
    }
}

/// 🧵️ The rows of one raster, over the strips or tiles that cross them.
pub struct TiffReader {
    dimensions: [usize; 2],
    order: Order,
    sample: Sample,
    packing: Packing,
    predictor: usize,
    no_data: Option<f64>,
    unit: f64,
    block: [usize; 2],
    across: usize,
    ranges: Vec<[usize; 2]>,
    streams: Vec<Stream>,
    rows_read: usize,
}

/// 🗝️ The value of one GeoTIFF key held in the key directory itself.
fn key(keys: &[usize], wanted: usize) -> Option<usize> {
    keys.get(4..)?.chunks_exact(4).find(|entry| entry[0] == wanted && entry[1] == 0).map(|entry| entry[3])
}

/// 🌍️ The extent of the sample centres and the reference system the keys name.
fn georeference(directory: &Directory<'_, '_>, [columns, rows]: [usize; 2]) -> Result<(Georeference, f64), Error> {
    let keys = directory.integers(34_735, 4096)?.unwrap_or_default();
    let unit = match key(&keys, 4099) {
        None | Some(9001) => 1.0,
        Some(9002) => 0.3048,
        Some(9003) => 1200.0 / 3937.0,
        Some(_) => return Err(Error::Unsupported),
    };
    let (origin, step) = if let Some(matrix) = directory.doubles(34_264)? {
        if matrix.len() < 16 || matrix[1] != 0.0 || matrix[4] != 0.0 {
            return Err(Error::Georeference);
        }
        ([matrix[3], matrix[7]], [matrix[0], -matrix[5]])
    } else {
        let scale = directory.doubles(33_550)?.filter(|scale| scale.len() >= 2).ok_or(Error::Georeference)?;
        let tie = directory.doubles(33_922)?.filter(|tie| tie.len() == 6).ok_or(Error::Georeference)?;
        ([tie[3] - tie[0] * scale[0], tie[4] + tie[1] * scale[1]], [scale[0], scale[1]])
    };
    if !(step[0] > 0.0 && step[1] > 0.0) {
        return Err(Error::Georeference);
    }
    let centre = if key(&keys, 1025) == Some(2) { 0.0 } else { 0.5 };
    let west = origin[0] + centre * step[0];
    let north = origin[1] - centre * step[1];
    let linear_metres = matches!(key(&keys, 3076), None | Some(9001));
    let known = |code: Option<usize>| code.and_then(|code| CoordinateSystem::from_epsg(code as u32)).map_or(Declared::Unsupported, Declared::System);
    let system = match key(&keys, 1024) {
        Some(1) => match known(key(&keys, 3072)) {
            Declared::System(CoordinateSystem::Geographic) => Declared::Unsupported,
            declared if linear_metres => declared,
            _ => Declared::Unsupported,
        },
        Some(2) => match known(key(&keys, 2048)) {
            declared @ Declared::System(CoordinateSystem::Geographic) => declared,
            _ => Declared::Unsupported,
        },
        Some(_) => Declared::Unsupported,
        None => Declared::Nothing,
    };
    let extent = [west, north - (rows - 1) as f64 * step[1], west + (columns - 1) as f64 * step[0], north];
    Ok((Georeference::Extent { extent, system }, unit))
}

/// 📋️ Reads the directory and locates the strips or tiles.
pub fn open(data: &Payload<'_>) -> Result<(TiffReader, Georeference), Error> {
    let directory = directory(data)?;
    let columns = directory.integer(256, 0)?;
    let rows = directory.integer(257, 0)?;
    if columns > MAXIMUM_SIDE || rows > MAXIMUM_SIDE {
        return Err(Error::Dimensions);
    }
    let dimensions = source_dimensions(columns, rows)?;
    if directory.integer(277, 1)? != 1 {
        return Err(Error::Unsupported);
    }
    let sample = match (directory.integer(339, 1)?, directory.integer(258, 1)?) {
        (1, 16) => Sample::Uint16,
        (2, 16) => Sample::Int16,
        (2, 32) => Sample::Int32,
        (3, 32) => Sample::Float32,
        _ => return Err(Error::Unsupported),
    };
    let packing = match directory.integer(259, 1)? {
        1 => Packing::Stored,
        5 => Packing::Lzw,
        8 | 32_946 => Packing::Zlib,
        32_773 => Packing::PackBits,
        _ => return Err(Error::Unsupported),
    };
    let predictor = directory.integer(317, 1)?;
    if !(predictor == 1 || predictor == 2 || predictor == 3 && sample == Sample::Float32) {
        return Err(Error::Unsupported);
    }
    let tiled = directory.find(322).is_some();
    let block = if tiled {
        [directory.integer(322, 0)?, directory.integer(323, 0)?]
    } else {
        [columns, directory.integer(278, rows)?.min(rows)]
    };
    if block[0] == 0 || block[1] == 0 || block[0] > MAXIMUM_SIDE || block[1] > MAXIMUM_SIDE {
        return Err(Error::Header);
    }
    let across = columns.div_ceil(block[0]);
    let blocks = across.checked_mul(rows.div_ceil(block[1])).filter(|&blocks| blocks <= MAXIMUM_BLOCKS).ok_or(Error::Dimensions)?;
    if across > MAXIMUM_BLOCKS_ACROSS || across * block[0] * sample.size() > MAXIMUM_ROW_BYTES {
        return Err(Error::Dimensions);
    }
    let (offset_tag, count_tag) = if tiled { (324, 325) } else { (273, 279) };
    let offsets = directory.integers(offset_tag, MAXIMUM_BLOCKS)?.ok_or(Error::Header)?;
    let counts = directory.integers(count_tag, MAXIMUM_BLOCKS)?.ok_or(Error::Header)?;
    if offsets.len() != blocks || counts.len() != blocks {
        return Err(Error::Header);
    }
    let ranges: Vec<[usize; 2]> = offsets.into_iter().zip(counts).map(|(offset, count)| [offset, count]).collect();
    if ranges.iter().any(|&[offset, count]| offset.checked_add(count).is_none_or(|end| end > data.len())) {
        return Err(Error::Truncated);
    }
    let no_data = match directory.find(42_113) {
        Some(entry) => {
            let text = directory.bytes(entry, 1, 64)?;
            let text = std::str::from_utf8(&text).map_err(|_| Error::Header)?.trim_end_matches('\0').trim();
            Some(text.parse::<f64>().map_err(|_| Error::Header)?)
        }
        None => None,
    };
    let (georeference, unit) = georeference(&directory, dimensions)?;
    let reader = TiffReader { dimensions, order: directory.order, sample, packing, predictor, no_data, unit, block, across, ranges, streams: Vec::new(), rows_read: 0 };
    Ok((reader, georeference))
}

impl TiffReader {
    /// ↩️ Turns one stored row of a block back into sample values.
    fn values(&self, row: &mut [u8], out: &mut Vec<f64>, width: usize) {
        let size = self.sample.size();
        let samples = row.len() / size;
        let order = self.order;
        if self.predictor == 3 {
            for index in 1..row.len() {
                row[index] = row[index].wrapping_add(row[index - 1]);
            }
        }
        let mut previous = 0_u32;
        for index in 0..width {
            let bits = if self.predictor == 3 {
                u32::from_be_bytes([row[index], row[index + samples], row[index + 2 * samples], row[index + 3 * samples]])
            } else {
                let stored = &row[index * size..(index + 1) * size];
                let stored = if size == 2 { u32::from(order.u16(stored)) } else { order.u32(stored) };
                if self.predictor == 2 {
                    previous = previous.wrapping_add(stored);
                    previous
                } else {
                    stored
                }
            };
            out.push(match self.sample {
                Sample::Uint16 => f64::from(bits as u16),
                Sample::Int16 => f64::from(bits as u16 as i16),
                Sample::Int32 => f64::from(bits as i32),
                Sample::Float32 => f64::from(f32::from_bits(bits)),
            });
        }
    }

    fn void(&self, value: f64) -> bool {
        !value.is_finite() || self.no_data.is_some_and(|missing| value == missing || self.sample == Sample::Float32 && value as f32 == missing as f32)
    }
}

impl RowReader for TiffReader {
    fn dimensions(&self) -> [usize; 2] {
        self.dimensions
    }

    fn rows_read(&self) -> usize {
        self.rows_read
    }

    fn next(&mut self, data: &Payload<'_>, columns: &[usize]) -> Result<(usize, Option<Vec<Option<i32>>>), Error> {
        let [width, _] = self.dimensions;
        if self.rows_read.is_multiple_of(self.block[1]) {
            let first = self.rows_read / self.block[1] * self.across;
            self.streams.clear();
            for &range in &self.ranges[first..first + self.across] {
                self.streams.push(Stream::new(self.packing, vec![range])?);
            }
        }
        let mut stored = vec![0; self.block[0] * self.sample.size()];
        let mut values = Vec::with_capacity(width);
        let mut streams = std::mem::take(&mut self.streams);
        for stream in &mut streams {
            stream.fill(data, &mut stored)?;
            let kept = self.block[0].min(width - values.len());
            self.values(&mut stored, &mut values, kept);
        }
        self.streams = streams;
        self.rows_read += 1;
        let samples = columns.iter().map(|&column| {
            let value = values[column];
            if self.void(value) { Ok(None) } else { millimetres(value * self.unit) }
        }).collect::<Result<Vec<_>, _>>()?;
        Ok((width, Some(samples)))
    }
}

const NO_DATA: f32 = -9999.0;

/// 📤️ An uncompressed little-endian float32 GeoTIFF in WGS84, samples at points, north row first.
pub fn encode(source: &ElevationSource) -> Result<Vec<u8>, Error> {
    let (columns, rows) = source.dimensions().ok_or(Error::Dimensions)?;
    if !source.is_valid() {
        return Err(Error::Bounds);
    }
    let [west, south, east, north] = source.bounds;
    let scale = [(east - west) / (columns - 1) as f64, (north - south) / (rows - 1) as f64, 0.0];
    let tie = [0.0, 0.0, 0.0, west, north, 0.0];
    let keys: [u16; 16] = [1, 1, 0, 3, 1024, 0, 1, 2, 1025, 0, 1, 2, 2048, 0, 1, 4326];
    const ENTRIES: usize = 14;
    let tables = 8 + 2 + ENTRIES * 12 + 4;
    let scale_at = tables;
    let tie_at = scale_at + 24;
    let keys_at = tie_at + 48;
    let text_at = keys_at + 32;
    let pixels_at = text_at + 6;
    let pixel_bytes = columns * rows * 4;
    let mut out = Vec::with_capacity(pixels_at + pixel_bytes);
    out.extend_from_slice(b"II*\0");
    out.extend_from_slice(&8_u32.to_le_bytes());
    out.extend_from_slice(&(ENTRIES as u16).to_le_bytes());
    let entries: [(u16, u16, usize, usize); ENTRIES] = [
        (256, 4, 1, columns), (257, 4, 1, rows), (258, 3, 1, 32), (259, 3, 1, 1), (262, 3, 1, 1), (273, 4, 1, pixels_at), (277, 3, 1, 1),
        (278, 4, 1, rows), (279, 4, 1, pixel_bytes), (339, 3, 1, 3), (33_550, 12, 3, scale_at), (33_922, 12, 6, tie_at), (34_735, 3, 16, keys_at), (42_113, 2, 6, text_at),
    ];
    for (tag, kind, count, value) in entries {
        out.extend_from_slice(&tag.to_le_bytes());
        out.extend_from_slice(&kind.to_le_bytes());
        out.extend_from_slice(&(count as u32).to_le_bytes());
        out.extend_from_slice(&(value as u32).to_le_bytes());
    }
    out.extend_from_slice(&0_u32.to_le_bytes());
    scale.iter().chain(&tie).for_each(|value| out.extend_from_slice(&value.to_le_bytes()));
    keys.iter().for_each(|value| out.extend_from_slice(&value.to_le_bytes()));
    out.extend_from_slice(b"-9999\0");
    for row in (0..rows).rev() {
        for (column, &height) in source.rows_millimetres[row].iter().enumerate() {
            let missing = semio_framework_surface::terrain::missing_samples::is_missing(source.missing_samples.as_deref(), row * columns + column);
            let value = if missing { NO_DATA } else { (f64::from(height) / 1000.0) as f32 };
            out.extend_from_slice(&value.to_le_bytes());
        }
    }
    Ok(out)
}
