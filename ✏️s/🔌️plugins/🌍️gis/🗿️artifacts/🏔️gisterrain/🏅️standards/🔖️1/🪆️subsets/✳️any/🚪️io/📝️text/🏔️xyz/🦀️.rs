//! 🔤️ XYZ elevation text: one `x y z` point per line, separated by spaces, tabs, commas or semicolons, on a regular grid in
//! any order. Lines that start with a letter or `#` are headings. Read twice in bounded steps: once for the lattice, once for
//! the heights.

use crate::standards::v1::subsets::any::io::elevation_raster::{Declared, Error, Georeference, Payload, RowReader, millimetres, source_dimensions};
use std::collections::BTreeSet;

const CHUNK: usize = 4096;
const MAXIMUM_LINE: usize = 512;
const MAXIMUM_AXIS: usize = 20_000;
const MAXIMUM_CELLS: usize = 4_000_000;
/// 🔬️ Coordinates closer than this are one column or row: about a centimetre in degrees.
const RESOLUTION: f64 = 1e-7;
const VOID: i32 = i32::MIN;

#[derive(Clone, Copy)]
struct Axis {
    low: f64,
    step: f64,
    count: usize,
}

impl Axis {
    fn of(values: &BTreeSet<i64>) -> Result<Self, Error> {
        let (Some(&first), Some(&last)) = (values.first(), values.last()) else { return Err(Error::Samples) };
        let mut gaps: Vec<i64> = values.iter().zip(values.iter().skip(1)).map(|(a, b)| b - a).collect();
        if gaps.is_empty() {
            return Err(Error::Dimensions);
        }
        let middle = gaps.len() / 2;
        let typical = *gaps.select_nth_unstable(middle).1;
        let count = ((last - first) as f64 / typical as f64).round() as usize + 1;
        if count > MAXIMUM_AXIS {
            return Err(Error::Header);
        }
        let step = (last - first) as f64 / (count - 1) as f64;
        if values.iter().any(|&value| {
            let steps = (value - first) as f64 / step;
            (steps - steps.round()).abs() > 0.02
        }) {
            return Err(Error::Header);
        }
        Ok(Self { low: first as f64 * RESOLUTION, step: step * RESOLUTION, count })
    }

    fn index(self, value: f64) -> usize {
        ((value - self.low) / self.step).round().clamp(0.0, (self.count - 1) as f64) as usize
    }

    fn high(self) -> f64 {
        self.low + self.step * (self.count - 1) as f64
    }
}

enum Pass {
    Lattice,
    Heights([Axis; 2]),
}

/// 🔍️ The two passes over one file.
pub struct XyzScan {
    pass: Pass,
    offset: usize,
    done: bool,
    share: usize,
    xs: BTreeSet<i64>,
    ys: BTreeSet<i64>,
    heights: Vec<i32>,
    points: usize,
}

impl Default for XyzScan {
    fn default() -> Self {
        Self { pass: Pass::Lattice, offset: 0, done: false, share: 0, xs: BTreeSet::new(), ys: BTreeSet::new(), heights: Vec::new(), points: 0 }
    }
}

fn point(line: &[u8]) -> Result<Option<[f64; 3]>, Error> {
    let text = std::str::from_utf8(line).map_err(|_| Error::Samples)?.trim_start_matches('\u{feff}').trim();
    if text.is_empty() || text.starts_with(|first: char| first.is_alphabetic() || matches!(first, '#' | '"' | '/')) {
        return Ok(None);
    }
    let mut fields = text.split(|separator: char| separator.is_whitespace() || matches!(separator, ',' | ';')).filter(|field| !field.is_empty());
    let mut point = [0.0; 3];
    for value in &mut point {
        *value = fields.next().and_then(|field| field.parse::<f64>().ok()).filter(|value| value.is_finite() && value.abs() < 1e9).ok_or(Error::Samples)?;
    }
    Ok(Some(point))
}

impl XyzScan {
    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn percent(&self) -> usize {
        self.share
    }

    fn take(&mut self, line: &[u8]) -> Result<(), Error> {
        let Some([x, y, z]) = point(line)? else { return Ok(()) };
        match self.pass {
            Pass::Lattice => {
                self.points += 1;
                self.xs.insert((x / RESOLUTION).round() as i64);
                self.ys.insert((y / RESOLUTION).round() as i64);
                if self.xs.len() > MAXIMUM_AXIS || self.ys.len() > MAXIMUM_AXIS {
                    return Err(Error::Header);
                }
            }
            Pass::Heights([columns, rows]) => {
                self.heights[rows.index(y) * columns.count + columns.index(x)] = millimetres(z)?.filter(|&height| height != VOID).ok_or(Error::Samples)?;
            }
        }
        Ok(())
    }

    /// ⏭️ Reads the whole lines of one chunk and returns the bytes handled.
    pub fn step(&mut self, data: &Payload<'_>) -> Result<usize, Error> {
        let mut chunk = [0; CHUNK + MAXIMUM_LINE];
        let count = data.read(self.offset, &mut chunk)?;
        let last = self.offset + count == data.len();
        let mut start = 0;
        while start < count.min(CHUNK) {
            let end = chunk[start..count].iter().position(|&byte| byte == b'\n' || byte == b'\r').map(|at| start + at);
            let end = match end {
                Some(end) => end,
                None if last => count,
                None => return Err(Error::Header),
            };
            if end - start > MAXIMUM_LINE {
                return Err(Error::Header);
            }
            self.take(&chunk[start..end])?;
            start = end + 1;
        }
        let handled = start.min(count);
        self.offset += handled;
        self.share = 30 * self.offset / data.len() + if matches!(self.pass, Pass::Heights(_)) { 30 } else { 0 };
        if self.offset == data.len() {
            match self.pass {
                Pass::Lattice => {
                    let [columns, rows] = [Axis::of(&self.xs)?, Axis::of(&self.ys)?];
                    let cells = columns.count.checked_mul(rows.count).filter(|&cells| cells <= MAXIMUM_CELLS).ok_or(Error::Dimensions)?;
                    if cells > self.points.saturating_mul(4) {
                        return Err(Error::Header);
                    }
                    source_dimensions(columns.count, rows.count)?;
                    self.heights = vec![VOID; cells];
                    self.pass = Pass::Heights([columns, rows]);
                    self.offset = 0;
                    self.xs.clear();
                    self.ys.clear();
                }
                Pass::Heights(_) => self.done = true,
            }
        }
        Ok(handled)
    }

    /// 🏁️ The rows of the completed lattice.
    pub fn finish(self) -> Result<(XyzReader, Georeference), Error> {
        let (true, Pass::Heights([columns, rows])) = (self.done, self.pass) else { return Err(Error::Samples) };
        let georeference = Georeference::Extent { extent: [columns.low, rows.low, columns.high(), rows.high()], system: Declared::Nothing };
        Ok((XyzReader { dimensions: [columns.count, rows.count], heights: self.heights, rows_read: 0 }, georeference))
    }
}

/// 🧵️ The completed lattice, north row first.
pub struct XyzReader {
    dimensions: [usize; 2],
    heights: Vec<i32>,
    rows_read: usize,
}

impl RowReader for XyzReader {
    fn dimensions(&self) -> [usize; 2] {
        self.dimensions
    }

    fn rows_read(&self) -> usize {
        self.rows_read
    }

    fn percent(&self) -> usize {
        60 + 40 * self.rows_read / self.dimensions[1]
    }

    fn next(&mut self, _: &Payload<'_>, columns: &[usize]) -> Result<(usize, Option<Vec<Option<i32>>>), Error> {
        let [width, height] = self.dimensions;
        let start = (height - 1 - self.rows_read) * width;
        self.rows_read += 1;
        Ok((columns.len(), Some(columns.iter().map(|&column| Some(self.heights[start + column]).filter(|&height| height != VOID)).collect())))
    }
}
