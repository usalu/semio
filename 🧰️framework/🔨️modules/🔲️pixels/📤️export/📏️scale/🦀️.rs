//! 📏️ The size of an export and the banded resize that stands between the compositor and a row encoder. Every destination
//! window is resampled by [`ResizeJob`] from global coordinates, so the banded bytes equal those of one whole-image resize.

#[path = "🧬️schema/🦀️.rs"]
mod schema;

pub use schema::*;
pub use semio_framework_pixels_resample::Filter;
use semio_framework_pixels_resample::{Rect, ResampleError, ResizeJob, MAXIMUM_PIXELS, MAXIMUM_RESIZE_REDUCTION, MAXIMUM_SIDE};

/// ↔️ The other side of an aspect preserving size, rounded to the nearest pixel and never empty.
fn other_side(side: u32, from: u32, to: u32) -> u32 {
    ((u64::from(side) * u64::from(to) + u64::from(from) / 2) / u64::from(from.max(1))).clamp(1, u64::from(u32::MAX)) as u32
}

impl ScaleRequest {
    /// 📐️ The exported size of a `width` x `height` canvas, or `None` when it stays as it is. A side given alone keeps the
    /// aspect ratio; both sides given name a box the image is fitted into.
    pub fn resolve(&self, width: u32, height: u32) -> Result<Option<(u32, u32)>, ScaleError> {
        let size = match (self.percent, self.width, self.height) {
            (None, None, None) => return Ok(None),
            (Some(percent), None, None) => {
                if !(1..=MAXIMUM_PERCENT).contains(&percent) {
                    return Err(ScaleError::Invalid);
                }
                let side = |side: u32| ((u64::from(side) * u64::from(percent) + 50) / 100).max(1).min(u64::from(u32::MAX)) as u32;
                (side(width), side(height))
            }
            (None, wide, tall) => {
                if [wide, tall].iter().flatten().any(|side| !(1..=MAXIMUM_SIDE).contains(side)) {
                    return Err(ScaleError::Invalid);
                }
                match (wide, tall) {
                    (Some(wide), None) => (wide, other_side(wide, width, height)),
                    (None, Some(tall)) => (other_side(tall, height, width), tall),
                    (Some(wide), Some(tall)) if u64::from(wide) * u64::from(height) <= u64::from(tall) * u64::from(width) => (wide, other_side(wide, width, height)),
                    (_, Some(tall)) => (other_side(tall, height, width), tall),
                    (None, None) => return Err(ScaleError::Invalid),
                }
            }
            _ => return Err(ScaleError::Invalid),
        };
        if size.0 > MAXIMUM_SIDE || size.1 > MAXIMUM_SIDE || u64::from(size.0) * u64::from(size.1) > MAXIMUM_PIXELS {
            return Err(ScaleError::TooLarge);
        }
        if u64::from(width) > u64::from(size.0) * u64::from(MAXIMUM_RESIZE_REDUCTION) || u64::from(height) > u64::from(size.1) * u64::from(MAXIMUM_RESIZE_REDUCTION) {
            return Err(ScaleError::TooSmall);
        }
        Ok((size != (width, height)).then_some(size))
    }

    /// 🎚️ The reconstruction filter of this request.
    pub fn filter(&self) -> Filter {
        if self.pixelated {
            Filter::Nearest
        } else {
            Filter::Lanczos3
        }
    }
}

/// 🧵️ What the caller does after offering a source band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feed {
    /// ▶️ The held rows cover the current window: step it.
    Step,
    /// ⏭️ Every row of the offered band was taken or is not needed: offer the next one.
    NextSourceBand,
}

/// 🧱️ One banded resize. The caller owns both row buffers, reserved to [`ScaledBands::held_capacity`] and
/// [`ScaledBands::output_capacity`], so their allocation and release stay in its own custody.
pub struct ScaledBands {
    source: (u32, u32),
    destination: (u32, u32),
    filter: Filter,
    band_rows: u32,
    next_row: u32,
    held_first: u32,
    job: Option<ResizeJob>,
    cropped: Vec<u8>,
}

impl ScaledBands {
    /// 🧱️ Most destination rows one window holds.
    pub const MAXIMUM_BAND_ROWS: u32 = 256;

    pub fn new(source: (u32, u32), destination: (u32, u32), filter: Filter) -> Result<Self, ResampleError> {
        if source.0 == 0 || source.1 == 0 || destination.0 == 0 || destination.1 == 0 {
            return Err(ResampleError::Extent);
        }
        let rows = u64::from(Self::MAXIMUM_BAND_ROWS) * u64::from(destination.1) / u64::from(source.1);
        let band_rows = rows.clamp(8, u64::from(Self::MAXIMUM_BAND_ROWS)) as u32;
        Ok(Self { source, destination, filter, band_rows, next_row: 0, held_first: 0, job: None, cropped: Vec::new() })
    }

    pub fn destination(&self) -> (u32, u32) {
        self.destination
    }

    /// 🏛️ Upper bound of the bytes of source rows held at once.
    pub fn held_capacity(&self) -> usize {
        let (tall, out) = (u64::from(self.source.1), u64::from(self.destination.1));
        let rows = (u64::from(self.band_rows) * tall).div_ceil(out) + 6 * tall.div_ceil(out).max(1) + 4;
        rows.min(tall) as usize * self.source.0 as usize * 4
    }

    /// 🏛️ Bytes of one destination window.
    pub fn output_capacity(&self) -> usize {
        self.band_rows.min(self.destination.1) as usize * self.destination.0 as usize * 4
    }

    /// 📊️ Destination rows finished and in total.
    pub fn rows(&self) -> (u32, u32) {
        (self.next_row, self.destination.1)
    }

    pub fn done(&self) -> bool {
        self.next_row == self.destination.1
    }

    fn window_rows(&self) -> u32 {
        self.band_rows.min(self.destination.1 - self.next_row)
    }

    fn source_rect(&mut self) -> Result<Rect, ResampleError> {
        if self.job.is_none() {
            let window = Rect { x: 0, y: self.next_row as i32, width: self.destination.0, height: self.window_rows() };
            self.job = Some(ResizeJob::new(self.source, self.destination, self.filter, window)?);
        }
        self.job.as_ref().map(ResizeJob::source_rect).ok_or(ResampleError::Window)
    }

    /// 🚰️ Takes from `band`, the packed source rows starting at `first_row`, what the current window still needs.
    pub fn feed(&mut self, first_row: u32, band: &[u8], held: &mut Vec<u8>) -> Result<Feed, ResampleError> {
        if self.done() {
            return Err(ResampleError::Window);
        }
        let rect = self.source_rect()?;
        let (top, end) = (rect.y as u32, rect.y as u32 + rect.height);
        let stride = self.source.0 as usize * 4;
        if top > self.held_first {
            let dropped = ((top - self.held_first) as usize * stride).min(held.len());
            held.drain(..dropped);
            self.held_first = top;
        }
        let have = self.held_first + (held.len() / stride) as u32;
        if have >= end {
            return Ok(Feed::Step);
        }
        let band_end = first_row + (band.len() / stride) as u32;
        if have >= band_end {
            return Ok(Feed::NextSourceBand);
        }
        if have < first_row {
            return Err(ResampleError::Samples);
        }
        let taken = end.min(band_end);
        held.extend_from_slice(&band[(have - first_row) as usize * stride..(taken - first_row) as usize * stride]);
        Ok(if taken == end { Feed::Step } else { Feed::NextSourceBand })
    }

    /// 👣️ Spends about `units` pixels on the current window; `true` once `output` holds it.
    pub fn step(&mut self, held: &[u8], output: &mut Vec<u8>, units: usize) -> Result<bool, ResampleError> {
        let rect = self.source_rect()?;
        let stride = self.source.0 as usize * 4;
        let bytes = rect.height as usize * stride;
        let rows = held.get(..bytes).ok_or(ResampleError::Samples)?;
        output.resize(self.window_rows() as usize * self.destination.0 as usize * 4, 0);
        let job = self.job.as_mut().ok_or(ResampleError::Window)?;
        if rect.width == self.source.0 {
            return Ok(job.step(rows, output, units)?.done);
        }
        if self.cropped.is_empty() {
            let (left, width) = (rect.x as usize * 4, rect.width as usize * 4);
            self.cropped = rows.chunks_exact(stride).flat_map(|row| &row[left..left + width]).copied().collect();
        }
        Ok(job.step(&self.cropped, output, units)?.done)
    }

    /// ⏭️ Releases the finished window and returns the row the next one starts at.
    pub fn next_band(&mut self) -> u32 {
        self.next_row += self.window_rows();
        self.job = None;
        self.cropped = Vec::new();
        self.next_row
    }

    pub fn cancel(&mut self) {
        if let Some(job) = self.job.as_mut() {
            job.cancel();
        }
        self.job = None;
        self.cropped = Vec::new();
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
