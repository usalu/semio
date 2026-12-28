//! 🏔️ The one route every elevation file takes into the grid: a format reader yields north-first rows, which are sampled into
//! a lattice of at most [`ELEVATION_MAX_SIDE`] per axis, two source rows at a time, and projected grids are then resampled into
//! longitude and latitude. Every step is small and bounded.

use crate::schema::snapshot::{ELEVATION_MAX_SIDE, ELEVATION_MIN_SIDE, ElevationSource, GisTerrainSnapshot};
use crate::standards::v1::subsets::any::io::exchange::{self, ExchangeError, Notice};
use semio_framework_surface::terrain::geodetic_projection::CoordinateSystem;
use semio_framework_surface::terrain::missing_samples::MissingSamples;

#[path = "🗜️stream/🦀️.rs"]
pub mod stream;

/// 📏️ The largest ASCII Grid, XYZ, GeoTIFF or PNG file one import takes.
pub const MAX_FILE_BYTES: usize = 16 * 1024 * 1024;
/// 📏️ The largest SRTM tile: 3601 × 3601 samples of one arc second.
pub const MAX_HGT_BYTES: usize = 3601 * 3601 * 2;
/// 📡️ The largest picked payload: the largest file as a base64 data URL.
pub const MAX_PAYLOAD_BYTES: usize = MAX_HGT_BYTES.div_ceil(3) * 4 + 256;
/// 🧱️ The most samples a source raster may declare.
pub const MAX_SOURCE_SAMPLES: usize = 36_000_000;
/// 🧱️ Samples per axis of the lattice a projected grid is held in before it is turned into longitude and latitude.
const PROJECTED_SIDE: usize = 513;

/// 🚫️ Why an elevation file is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { FileSize, Header, Bounds, Dimensions, Samples, Missing, Format, Truncated, Encoding, Unsupported, Georeference, CoordinateSystem, TileName, HeightRange }

/// 🚨️ Why a file was not imported: the file itself, or placing its surface.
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

const BASE64: [u8; 256] = {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut table = [255; 256];
    let mut index = 0;
    while index < 64 {
        table[alphabet[index] as usize] = index as u8;
        index += 1;
    }
    table
};

/// 📦️ The bytes of a picked file: text as it is, or a base64 data URL read in place.
#[derive(Clone, Copy, Debug)]
pub enum Payload<'a> {
    Text(&'a [u8]),
    Base64 { body: &'a [u8], length: usize },
}

impl<'a> Payload<'a> {
    /// 🔍️ Reads the frame of a payload without decoding its body.
    pub fn of(payload: &'a str) -> Result<Self, Error> {
        let Some(url) = payload.strip_prefix("data:") else { return Ok(Self::Text(payload.as_bytes())) };
        let (head, body) = url.split_once(',').ok_or(Error::Encoding)?;
        if !head.ends_with(";base64") || !body.len().is_multiple_of(4) {
            return Err(Error::Encoding);
        }
        let padding = body.bytes().rev().take(2).take_while(|&byte| byte == b'=').count();
        Ok(Self::Base64 { body: body.as_bytes(), length: body.len() / 4 * 3 - padding })
    }

    pub fn len(&self) -> usize {
        match self {
            Self::Text(bytes) => bytes.len(),
            Self::Base64 { length, .. } => *length,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 📖️ Fills `out` from byte `at` on and returns how many bytes there were: fewer at the end of the file.
    pub fn read(&self, at: usize, out: &mut [u8]) -> Result<usize, Error> {
        let count = out.len().min(self.len().saturating_sub(at));
        match self {
            Self::Text(bytes) => out[..count].copy_from_slice(bytes.get(at..at + count).unwrap_or_default()),
            Self::Base64 { body, .. } => {
                let mut written = 0;
                while written < count {
                    let position = at + written;
                    let quad = &body[position / 3 * 4..position / 3 * 4 + 4];
                    let mut bits = 0_u32;
                    for &symbol in quad {
                        let value = if symbol == b'=' { 0 } else { BASE64[usize::from(symbol)] };
                        if value == 255 {
                            return Err(Error::Encoding);
                        }
                        bits = bits << 6 | u32::from(value);
                    }
                    let decoded = bits.to_be_bytes();
                    let skip = position % 3;
                    let take = (3 - skip).min(count - written);
                    out[written..written + take].copy_from_slice(&decoded[1 + skip..1 + skip + take]);
                    written += take;
                }
            }
        }
        Ok(count)
    }

    /// 📖️ Fills all of `out`, or reports a file that ends too early.
    pub fn exact(&self, at: usize, out: &mut [u8]) -> Result<(), Error> {
        (self.read(at, out)? == out.len()).then_some(()).ok_or(Error::Truncated)
    }
}

/// 🧭️ What a file says about the reference system of its extent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Declared {
    Nothing,
    System(CoordinateSystem),
    Unsupported,
}

/// 🌍️ Where the samples of a source raster lie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Georeference {
    /// 📐️ West, south, east and north of the outer sample centres, in the units of the declared system.
    Extent { extent: [f64; 4], system: Declared },
    /// 🖼️ A picture without coordinates, placed around the current terrain.
    Picture,
}

/// 🎚️ The reference system the person chose, or the file's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SystemChoice {
    #[default]
    Auto,
    Local,
    System(CoordinateSystem),
}

impl SystemChoice {
    pub const IDS: [&'static str; 8] = ["auto", "local", "geographic", "web-mercator", "utm-north", "utm-south", "lv95", "lv03"];

    pub fn parse(id: &str, zone: u32) -> Option<Self> {
        let utm = |south| (1..=60).contains(&zone).then_some(Self::System(CoordinateSystem::Utm { zone: zone as u8, south }));
        match id {
            "auto" => Some(Self::Auto),
            "local" => Some(Self::Local),
            "geographic" => Some(Self::System(CoordinateSystem::Geographic)),
            "web-mercator" => Some(Self::System(CoordinateSystem::WebMercator)),
            "utm-north" => utm(false),
            "utm-south" => utm(true),
            "lv95" => Some(Self::System(CoordinateSystem::Lv95)),
            "lv03" => Some(Self::System(CoordinateSystem::Lv03)),
            _ => None,
        }
    }
}

/// 🧵️ A source raster read north-first, one row of the wanted columns at a time.
pub trait RowReader: Send {
    /// 📐️ Columns and rows of the source.
    fn dimensions(&self) -> [usize; 2];
    fn rows_read(&self) -> usize;
    /// ⏭️ Reads a bounded piece; returns the work handled and the finished row of `columns` in millimetres.
    fn next(&mut self, data: &Payload<'_>, columns: &[usize]) -> Result<(usize, Option<Vec<Option<i32>>>), Error>;
    /// 📊️ The share read, from 0 to 100.
    fn percent(&self) -> usize {
        100 * self.rows_read() / self.dimensions()[1].max(1)
    }
}

/// 🔢️ The nearest millimetre of a height in metres; a value that is not a number is a void.
pub fn millimetres(metres: f64) -> Result<Option<i32>, Error> {
    if metres.is_nan() {
        return Ok(None);
    }
    let value = (metres * 1000.0).round();
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&value) {
        return Err(Error::Samples);
    }
    Ok(Some(value as i32))
}

/// 📐️ The dimensions of a source raster inside the limits of one import.
pub fn source_dimensions(columns: usize, rows: usize) -> Result<[usize; 2], Error> {
    if columns < ELEVATION_MIN_SIDE || rows < ELEVATION_MIN_SIDE || columns.checked_mul(rows).is_none_or(|samples| samples > MAX_SOURCE_SAMPLES) {
        return Err(Error::Dimensions);
    }
    Ok([columns, rows])
}

/// 🧮️ The weighted mean of the present corners around a position, `None` where the nearest corner is missing.
fn blend(corners: [(f64, Option<i32>); 4]) -> Option<i32> {
    corners.iter().fold(corners[0], |nearest, &corner| if corner.0 > nearest.0 { corner } else { nearest }).1?;
    let (weight, sum) = corners.iter().filter_map(|&(share, height)| height.map(|height| (share, share * f64::from(height)))).fold((0.0, 0.0), |(weight, sum), (share, part)| (weight + share, sum + part));
    Some((sum / weight).round() as i32)
}

fn corners(north: [Option<i32>; 2], south: [Option<i32>; 2], east_share: f64, south_share: f64) -> [(f64, Option<i32>); 4] {
    [
        ((1.0 - east_share) * (1.0 - south_share), north[0]),
        (east_share * (1.0 - south_share), north[1]),
        ((1.0 - east_share) * south_share, south[0]),
        (east_share * south_share, south[1]),
    ]
}

enum Target {
    Keep([f64; 4]),
    Reproject { system: CoordinateSystem, extent: [f64; 4], bounds: [f64; 4], sides: [usize; 2], heights: Vec<Option<i32>>, row: usize },
}

/// 🧵️ Samples a source raster row by row into the elevation grid.
pub struct Resampler {
    reader: Box<dyn RowReader>,
    target: Target,
    notices: Vec<Notice>,
    sides: [usize; 2],
    columns: Vec<usize>,
    previous: Vec<Option<i32>>,
    current: Option<Vec<Option<i32>>>,
    lattice: Vec<Option<i32>>,
    rows_done: usize,
}

/// 🧭️ The longitude and latitude rectangle inside the four corners of a projected extent.
fn inscribed(system: CoordinateSystem, [west, south, east, north]: [f64; 4]) -> Result<[f64; 4], Error> {
    let [south_west, south_east, north_west, north_east] = [[west, south], [east, south], [west, north], [east, north]].map(|corner| system.to_geographic(corner));
    let bounds = [south_west[0].max(north_west[0]), south_west[1].max(south_east[1]), south_east[0].min(north_east[0]), north_west[1].min(north_east[1])];
    check_geographic(bounds)?;
    Ok(bounds)
}

fn check_geographic([west, south, east, north]: [f64; 4]) -> Result<(), Error> {
    ((-180.0..east).contains(&west) && east <= 180.0 && (-90.0..north).contains(&south) && north <= 90.0).then_some(()).ok_or(Error::Bounds)
}

/// 📐️ `long` samples on the longer side of `extent`, the shorter one in proportion.
fn proportional(long: usize, extent: [f64; 2]) -> [usize; 2] {
    let longest = extent[0].max(extent[1]);
    extent.map(|side| (((long - 1) as f64 * side / longest).round() as usize + 1).clamp(ELEVATION_MIN_SIDE, long))
}

/// 🧭️ A picture's bounds: the longest side of the current grid, or one metre per pixel, around the current centre.
fn picture_bounds([columns, rows]: [usize; 2], current: &GisTerrainSnapshot, notices: &mut Vec<Notice>) -> Result<[f64; 4], ImportError> {
    let spacing = current.elevation_source.as_ref().map_or(1.0, |source| {
        let [west, south, east, north] = source.bounds;
        let width = (east - west) * 111_320.0 * south.midpoint(north).to_radians().cos();
        width.max((north - south) * 111_320.0) / (columns.max(rows) - 1) as f64
    });
    let half = [(columns - 1) as f64 * spacing / 2.0, (rows - 1) as f64 * spacing / 2.0];
    Ok(exchange::place_on_current([-half[0], -half[1]], half, current, notices)?)
}

impl Resampler {
    /// 📋️ Places the extent and chooses the sample lattice.
    pub fn new(reader: Box<dyn RowReader>, georeference: Georeference, choice: SystemChoice, current: &GisTerrainSnapshot) -> Result<Self, ImportError> {
        let dimensions = reader.dimensions();
        let mut notices = Vec::new();
        let extent = match &georeference {
            Georeference::Picture => dimensions.map(|count| count.saturating_sub(1) as f64),
            Georeference::Extent { extent: [west, south, east, north], .. } => [east - west, north - south],
        };
        let (bounds, system) = match georeference {
            Georeference::Picture => (picture_bounds(dimensions, current, &mut notices)?, CoordinateSystem::Geographic),
            Georeference::Extent { extent, system: declared } => {
                let [west, south, east, north] = extent;
                if !(extent.iter().all(|value| value.is_finite()) && west < east && south < north) {
                    return Err(Error::Bounds.into());
                }
                let system = match choice {
                    SystemChoice::System(system) => Some(system),
                    SystemChoice::Local => None,
                    SystemChoice::Auto => match declared {
                        Declared::System(system) => Some(system),
                        Declared::Unsupported => return Err(Error::CoordinateSystem.into()),
                        Declared::Nothing => check_geographic(extent).is_ok().then_some(CoordinateSystem::Geographic),
                    },
                };
                match system {
                    Some(CoordinateSystem::Geographic) => {
                        check_geographic(extent)?;
                        (extent, CoordinateSystem::Geographic)
                    }
                    Some(system) => (extent, system),
                    None => {
                        let shift = exchange::recentre([west, south], [east, north], &mut notices);
                        let placed = exchange::place_on_current([west - shift[0], south - shift[1]], [east - shift[0], north - shift[1]], current, &mut notices)?;
                        (placed, CoordinateSystem::Geographic)
                    }
                }
            }
        };
        let mut sides = dimensions;
        let longest = dimensions[0].max(dimensions[1]);
        let target = if system == CoordinateSystem::Geographic {
            if longest > ELEVATION_MAX_SIDE {
                sides = exchange::lattice_sides(ELEVATION_MAX_SIDE, extent);
                notices.push(Notice::Resampled { columns: sides[0], rows: sides[1] });
            }
            Target::Keep(bounds)
        } else {
            let geographic = inscribed(system, bounds)?;
            if longest > PROJECTED_SIDE {
                sides = proportional(PROJECTED_SIDE, extent);
            }
            let mut wanted = dimensions;
            if longest > ELEVATION_MAX_SIDE {
                let [west, south, east, north] = geographic;
                wanted = proportional(ELEVATION_MAX_SIDE, [(east - west) * south.midpoint(north).to_radians().cos(), north - south]);
                notices.push(Notice::Resampled { columns: wanted[0], rows: wanted[1] });
            }
            notices.push(Notice::Reprojected { system: system.name() });
            Target::Reproject { system, extent: bounds, bounds: geographic, sides: wanted, heights: Vec::with_capacity(wanted[0] * wanted[1]), row: 0 }
        };
        let mut columns: Vec<usize> = (0..sides[0]).flat_map(|column| {
            let west = (column as u128 * (dimensions[0] - 1) as u128 / (sides[0] - 1) as u128) as usize;
            [west, (west + 1).min(dimensions[0] - 1)]
        }).collect();
        columns.sort_unstable();
        columns.dedup();
        Ok(Self { reader, target, notices, sides, columns, previous: Vec::new(), current: None, lattice: vec![None; sides[0] * sides[1]], rows_done: 0 })
    }

    fn sampled(&self) -> bool {
        self.reader.rows_read() == self.reader.dimensions()[1] && self.current.is_none()
    }

    /// ✅️ Whether every row is read and placed.
    pub fn is_done(&self) -> bool {
        self.sampled() && match &self.target {
            Target::Keep(_) => true,
            Target::Reproject { sides, row, .. } => *row == sides[1],
        }
    }

    /// 📊️ The share done, from 0 to 100.
    pub fn percent(&self) -> usize {
        match &self.target {
            Target::Keep(_) => self.reader.percent(),
            Target::Reproject { sides, row, .. } => self.reader.percent() * 9 / 10 + 10 * row / sides[1],
        }
    }

    /// ⏭️ Reads a bounded piece, produces one lattice row or one reprojected row, and returns the work handled.
    pub fn step(&mut self, data: &Payload<'_>) -> Result<usize, ImportError> {
        if self.sampled() {
            return Ok(self.reproject());
        }
        if self.current.is_none() {
            let (handled, row) = self.reader.next(data, &self.columns)?;
            self.current = row;
            return Ok(handled.max(1));
        }
        let [columns, source_rows] = self.reader.dimensions();
        let [width, height] = self.sides;
        let read = self.reader.rows_read() - 1;
        let (position, spacings) = (self.rows_done as u128 * (source_rows - 1) as u128, (height - 1) as u128);
        if self.rows_done >= height || position.div_ceil(spacings) > read as u128 {
            self.previous = self.current.take().ok_or(Error::Samples)?;
            return Ok(1);
        }
        let current = self.current.as_ref().ok_or(Error::Samples)?;
        let south_share = (position % spacings) as f64 / spacings as f64;
        let north = if south_share > 0.0 { &self.previous } else { current };
        let start = (height - 1 - self.rows_done) * width;
        for column in 0..width {
            let (position, spacings) = (column as u128 * (columns - 1) as u128, (width - 1) as u128);
            let source_west = (position / spacings) as usize;
            let west = self.columns.binary_search(&source_west).map_err(|_| Error::Samples)?;
            let east = self.columns.binary_search(&(source_west + 1).min(columns - 1)).map_err(|_| Error::Samples)?;
            let east_share = (position % spacings) as f64 / spacings as f64;
            self.lattice[start + column] = blend(corners([north[west], north[east]], [current[west], current[east]], east_share, south_share));
        }
        self.rows_done += 1;
        Ok(width)
    }

    fn reproject(&mut self) -> usize {
        let [source_width, source_height] = self.sides;
        let Target::Reproject { system, extent, bounds, sides, heights, row } = &mut self.target else { return 1 };
        if *row == sides[1] {
            return 1;
        }
        let latitude = bounds[1] + (bounds[3] - bounds[1]) * *row as f64 / (sides[1] - 1) as f64;
        for column in 0..sides[0] {
            let longitude = bounds[0] + (bounds[2] - bounds[0]) * column as f64 / (sides[0] - 1) as f64;
            let [east, north] = system.from_geographic([longitude, latitude]);
            let place = |value: f64, low: f64, high: f64, side: usize| {
                let position = (value - low) / (high - low) * (side - 1) as f64;
                (-0.5..=side as f64 - 0.5).contains(&position).then(|| position.clamp(0.0, (side - 1) as f64))
            };
            let height = match (place(east, extent[0], extent[2], source_width), place(north, extent[1], extent[3], source_height)) {
                (Some(x), Some(y)) => {
                    let [west, south] = [x as usize, y as usize];
                    let [next_east, next_north] = [(west + 1).min(source_width - 1), (south + 1).min(source_height - 1)];
                    let at = |column: usize, row: usize| self.lattice[row * source_width + column];
                    blend(corners([at(west, south), at(next_east, south)], [at(west, next_north), at(next_east, next_north)], x - west as f64, y - south as f64))
                }
                _ => None,
            };
            heights.push(height);
        }
        *row += 1;
        sides[0]
    }

    /// 🏁️ The south-first elevation source and what the import had to decide.
    pub fn finish(mut self) -> Result<(ElevationSource, Vec<Notice>), ImportError> {
        if !self.is_done() {
            return Err(Error::Samples.into());
        }
        let resampled = self.sides != self.reader.dimensions() || matches!(self.target, Target::Reproject { .. });
        let (samples, [width, height], bounds) = match self.target {
            Target::Keep(bounds) => (self.lattice, self.sides, bounds),
            Target::Reproject { bounds, sides, heights, .. } => (heights, sides, bounds),
        };
        let mut missing = MissingSamples::new(width * height).ok_or(Error::Dimensions)?;
        let mut gaps = 0;
        for (ordinal, sample) in samples.iter().enumerate() {
            if sample.is_none() {
                missing.mark_missing(ordinal);
                gaps += 1;
            }
        }
        if resampled && gaps > 0 {
            self.notices.push(Notice::Gaps(gaps));
        }
        let rows_millimetres = samples.chunks(width).map(|row| row.iter().map(|sample| sample.unwrap_or(0)).collect()).collect();
        Ok((ElevationSource { rows_millimetres, bounds, missing_samples: missing.encode() }, self.notices))
    }

    /// 📣️ Adds a notice the format decided on.
    pub fn note(&mut self, notice: Notice) {
        self.notices.push(notice);
    }
}

/// 🎛️ What the person chose for one file.
#[derive(Clone, Copy, Debug)]
pub struct ImportOptions<'a> {
    pub name: &'a str,
    pub system: SystemChoice,
    pub lowest: f64,
    pub highest: f64,
}

impl Default for ImportOptions<'_> {
    fn default() -> Self {
        Self { name: "", system: SystemChoice::Auto, lowest: 0.0, highest: 1000.0 }
    }
}

/// 🏷️ The formats one elevation import reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format { AsciiGrid, Xyz, Hgt, GeoTiff, Png }

/// 📎️ The extensions a picker or a drop hands to the elevation import.
pub const EXTENSIONS: [&str; 6] = [".asc", ".xyz", ".hgt", ".tif", ".tiff", ".png"];

impl Format {
    /// 🔎️ By signature, then by extension, then by whether the text starts with a grid header.
    pub fn of(name: &str, data: &Payload<'_>) -> Result<Self, Error> {
        let mut head = [0; 64];
        let count = data.read(0, &mut head)?;
        let head = &head[..count];
        if head.starts_with(b"II*\0") || head.starts_with(b"MM\0*") || head.starts_with(b"II+\0") || head.starts_with(b"MM\0+") {
            return Ok(Self::GeoTiff);
        }
        if head.starts_with(b"\x89PNG") {
            return Ok(Self::Png);
        }
        Ok(match exchange::extension_of(name).as_str() {
            "asc" => Self::AsciiGrid,
            "xyz" | "txt" | "csv" => Self::Xyz,
            "hgt" => Self::Hgt,
            "tif" | "tiff" => Self::GeoTiff,
            "png" => Self::Png,
            "" => {
                let text = head.strip_prefix(b"\xef\xbb\xbf").unwrap_or(head).trim_ascii_start();
                if text.first().is_some_and(u8::is_ascii_alphabetic) && !text.starts_with(b"x") && !text.starts_with(b"X") { Self::AsciiGrid } else { Self::Xyz }
            }
            _ => return Err(Error::Format),
        })
    }

    fn maximum_bytes(self) -> usize {
        if self == Self::Hgt { MAX_HGT_BYTES } else { MAX_FILE_BYTES }
    }
}

enum Stage {
    Scanning(Box<crate::standards::v1::subsets::any::io::text::xyz::XyzScan>),
    Sampling(Box<Resampler>),
}

/// 📥️ One elevation file becoming the elevation grid in bounded steps.
pub struct ElevationImport {
    stage: Option<Stage>,
    choice: SystemChoice,
    current: GisTerrainSnapshot,
}

impl ElevationImport {
    /// 📋️ Admits the file, reads its header and places it where the header already tells where.
    pub fn new(payload: &str, options: ImportOptions<'_>, current: &GisTerrainSnapshot) -> Result<Self, ImportError> {
        use crate::standards::v1::subsets::any::io::{binary, text};
        let data = Payload::of(payload)?;
        let format = Format::of(options.name, &data)?;
        if data.is_empty() || data.len() > format.maximum_bytes() {
            return Err(Error::FileSize.into());
        }
        let choice = options.system;
        let placed = GisTerrainSnapshot { elevation_source: current.elevation_source.as_ref().map(|source| ElevationSource { rows_millimetres: Vec::new(), bounds: source.bounds, missing_samples: None }), ..Default::default() };
        let sampling = |reader: Box<dyn RowReader>, georeference| Resampler::new(reader, georeference, choice, &placed);
        let stage = match format {
            Format::AsciiGrid => {
                let reader = text::ascii_grid::GridReader::new(&data, MAX_FILE_BYTES)?;
                let georeference = Georeference::Extent { extent: reader.bounds, system: Declared::Nothing };
                Stage::Sampling(Box::new(sampling(Box::new(reader), georeference)?))
            }
            Format::Xyz => Stage::Scanning(Box::default()),
            Format::Hgt => {
                let (reader, georeference) = binary::srtm_hgt::open(options.name, data.len())?;
                Stage::Sampling(Box::new(sampling(Box::new(reader), georeference)?))
            }
            Format::GeoTiff => {
                let (reader, georeference) = binary::geotiff::open(&data)?;
                Stage::Sampling(Box::new(sampling(Box::new(reader), georeference)?))
            }
            Format::Png => {
                let reader = binary::png_heightmap::open(&data, options.lowest, options.highest)?;
                let georeference = reader.bounds.map_or(Georeference::Picture, |extent| Georeference::Extent { extent, system: Declared::System(CoordinateSystem::Geographic) });
                let mut resampler = sampling(Box::new(reader), georeference)?;
                resampler.note(Notice::HeightRange { lowest: options.lowest, highest: options.highest });
                Stage::Sampling(Box::new(resampler))
            }
        };
        Ok(Self { stage: Some(stage), choice, current: placed })
    }

    /// ✅️ Whether the grid is complete.
    pub fn is_done(&self) -> bool {
        matches!(&self.stage, Some(Stage::Sampling(resampler)) if resampler.is_done())
    }

    /// 📊️ The share done, from 0 to 100.
    pub fn percent(&self) -> usize {
        match &self.stage {
            Some(Stage::Scanning(scan)) => scan.percent(),
            Some(Stage::Sampling(resampler)) => resampler.percent().min(100),
            None => 100,
        }
    }

    /// ⏭️ One bounded step over the same payload; returns the work handled.
    pub fn step(&mut self, payload: &str) -> Result<usize, ImportError> {
        let data = Payload::of(payload)?;
        match self.stage.as_mut().ok_or(Error::Samples)? {
            Stage::Sampling(resampler) => resampler.step(&data),
            Stage::Scanning(scan) => {
                let handled = scan.step(&data)?;
                if scan.is_done() {
                    let Some(Stage::Scanning(scan)) = self.stage.take() else { return Err(Error::Samples.into()) };
                    let (reader, georeference) = scan.finish()?;
                    self.stage = Some(Stage::Sampling(Box::new(Resampler::new(Box::new(reader), georeference, self.choice, &self.current)?)));
                }
                Ok(handled.max(1))
            }
        }
    }

    /// 🏁️ The elevation source and its notices.
    pub fn finish(self) -> Result<(ElevationSource, Vec<Notice>), ImportError> {
        match self.stage {
            Some(Stage::Sampling(resampler)) => resampler.finish(),
            _ => Err(Error::Samples.into()),
        }
    }
}

/// 📥️ The whole file at once, for hosts without steps and for tests.
pub fn import(payload: &str, options: ImportOptions<'_>, current: &GisTerrainSnapshot) -> Result<(ElevationSource, Vec<Notice>), ImportError> {
    let mut import = ElevationImport::new(payload, options, current)?;
    while !import.is_done() {
        import.step(payload)?;
    }
    import.finish()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
