//! 🧼️ Colour decontamination of a soft selection edge: a partly selected pixel takes, as far as it is unselected, the
//! alpha-weighted mean colour of the fully selected pixels within `radius`. Alpha is kept. A turn covers exactly its pixel
//! budget; a job is cancelled by dropping it. Twin of `🟦️.ts`.
//!
//! Cost per pixel at any radius: 16 additions for the sliding window; an edge pixel adds 9 multiplications and 6 divisions.
//! Memory: 16 bytes a column beside the result.

use crate::editing::{validate_extent, PixelEditError, PixelProgress};
use crate::RasterImage;

/// 📏️ The farthest a foreground colour is taken from.
pub const MAXIMUM_RADIUS: u32 = 16;

/// 🧵️ One decontamination with an explicit pixel grant per turn.
pub struct DecontaminateJob {
    source: RasterImage,
    coverage: Vec<u8>,
    radius: usize,
    columns: Vec<[u32; 4]>,
    output: Vec<u8>,
    at: usize,
    window: [u32; 4],
}

impl DecontaminateJob {
    pub fn new(source: RasterImage, coverage: Vec<u8>, radius: u32) -> Result<Self, PixelEditError> {
        let pixels = validate_extent(source.width, source.height)?;
        if source.pixels.len() != pixels * 4 || coverage.len() != pixels {
            return Err(PixelEditError::Invalid("Image or selection length does not match the extent"));
        }
        if !(1..=MAXIMUM_RADIUS).contains(&radius) {
            return Err(PixelEditError::Invalid("Decontamination radius out of range"));
        }
        let output = source.pixels.clone();
        let columns = vec![[0; 4]; source.width as usize];
        let mut job = Self { source, coverage, radius: radius as usize, columns, output, at: 0, window: [0; 4] };
        for row in 0..job.radius.min(job.source.height as usize) {
            job.weigh(row, true);
        }
        Ok(job)
    }

    /// 📏️ Bytes [`Self::new`] reserves beside the source and coverage it is given.
    pub fn capacity_bytes(width: u32, height: u32) -> usize {
        width as usize * height as usize * 4 + width as usize * 16
    }

    pub fn progress(&self) -> PixelProgress {
        let total = self.source.height as usize * self.source.width as usize;
        PixelProgress { completed: self.at, total, done: self.at == total }
    }

    /// ⏳️ Advances by exactly `budget` pixels, or to the end.
    pub fn advance(&mut self, budget: usize) -> Result<PixelProgress, PixelEditError> {
        if budget == 0 {
            return Err(PixelEditError::Invalid("Pixel budget must be positive"));
        }
        let mut left = budget;
        while left > 0 && !self.progress().done {
            left -= self.step(left);
        }
        Ok(self.progress())
    }

    pub fn finish(self) -> Result<RasterImage, PixelEditError> {
        if !self.progress().done {
            return Err(PixelEditError::Incomplete);
        }
        Ok(RasterImage { width: self.source.width, height: self.source.height, pixels: self.output })
    }

    fn weigh(&mut self, row: usize, enters: bool) {
        let width = self.source.width as usize;
        for x in 0..width {
            let at = row * width + x;
            if self.coverage[at] != 255 {
                continue;
            }
            let pixel = &self.source.pixels[at * 4..at * 4 + 4];
            let alpha = u32::from(pixel[3]);
            let value = [u32::from(pixel[0]) * alpha, u32::from(pixel[1]) * alpha, u32::from(pixel[2]) * alpha, alpha];
            for (sum, value) in self.columns[x].iter_mut().zip(value) {
                if enters {
                    *sum += value;
                } else {
                    *sum -= value;
                }
            }
        }
    }

    fn step(&mut self, budget: usize) -> usize {
        let (width, height, radius) = (self.source.width as usize, self.source.height as usize, self.radius);
        let (y, start) = (self.at / width, self.at % width);
        if start == 0 {
            if y + radius < height {
                self.weigh(y + radius, true);
            }
            if y > radius {
                self.weigh(y - radius - 1, false);
            }
            self.window = [0; 4];
            for column in self.columns.iter().take(radius) {
                self.window = std::array::from_fn(|c| self.window[c] + column[c]);
            }
        }
        let end = width.min(start + budget);
        let mut window = self.window;
        for x in start..end {
            if let Some(column) = self.columns.get(x + radius) {
                window = std::array::from_fn(|c| window[c] + column[c]);
            }
            if x > radius {
                let column = self.columns[x - radius - 1];
                window = std::array::from_fn(|c| window[c] - column[c]);
            }
            let at = y * width + x;
            let coverage = u32::from(self.coverage[at]);
            let weight = window[3];
            if coverage == 0 || coverage == 255 || weight == 0 {
                continue;
            }
            for c in 0..3 {
                let foreground = (window[c] + weight / 2) / weight;
                let own = u32::from(self.output[at * 4 + c]);
                self.output[at * 4 + c] = ((own * coverage + foreground * (255 - coverage) + 127) / 255) as u8;
            }
        }
        self.window = window;
        self.at += end - start;
        end - start
    }
}
