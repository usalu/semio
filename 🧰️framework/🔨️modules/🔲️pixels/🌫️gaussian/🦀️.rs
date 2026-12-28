//! 🌫️ Separable Gaussian blur and unsharp mask over straight RGBA8, in exact integers on alpha-weighted colour, so wasm32,
//! native and the TypeScript twin `🟦️.ts` agree byte for byte. A turn covers exactly its pixel budget: output rows are
//! produced top to bottom over a ring of horizontally blurred rows; a job is cancelled by dropping it.
//! See <https://en.wikipedia.org/wiki/Gaussian_blur>.
//!
//! Cost per pixel with `r = ceil(3σ)`: 8(r+1) multiplications and 16r additions for the two passes, 3 divisions to leave the
//! alpha weighting; unsharp adds 3 multiplications, 9 additions and 3 divisions. Memory beside source and result:
//! 8 bytes a pixel of `min(height, 2r + 1)` rows and one row of `width + 2r` samples.

use crate::editing::{validate_extent, PixelEditError, PixelProgress};
use crate::RasterImage;

/// 📏️ The largest standard deviation in pixels.
pub const MAXIMUM_SIGMA: f64 = 100.0;
/// 📏️ The largest unsharp amount in percent.
pub const MAXIMUM_AMOUNT: u32 = 500;
/// 🧱️ The most pixels of one row the vertical pass sums together.
const SPAN: usize = 64;
const UNIT: u32 = 1 << 16;

/// 🎚️ What the job makes of the blurred image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sharpening {
    None,
    /// 🔪️ Pushes every colour channel `amount` percent away from the blur where they differ by at least `threshold`.
    Unsharp { amount: u32, threshold: u8 },
}

fn exp_negative(x: f64) -> f64 {
    let mut halvings = 0;
    let mut small = x;
    while small > 0.5 {
        small *= 0.5;
        halvings += 1;
    }
    let mut result = (1..=14_u32).rev().fold(1.0, |sum, term| 1.0 - sum * small / f64::from(term));
    for _ in 0..halvings {
        result *= result;
    }
    result
}

/// ⚖️ The weights of one side of the kernel, centre first, in units of 1/65536 that sum to 65536 over both sides. They are
/// rounded cumulatively from the outermost tap inward, so no rounding error collects at the centre.
pub fn weights(sigma: f64) -> Vec<u32> {
    let radius = (3.0 * sigma).ceil() as usize;
    let values: Vec<f64> = (0..=radius).map(|i| exp_negative((i * i) as f64 / (2.0 * sigma * sigma))).collect();
    let total = values[0] + 2.0 * values[1..].iter().sum::<f64>();
    let mut result = vec![0; radius + 1];
    let (mut sum, mut given) = (0.0, 0_u32);
    for i in (1..=radius).rev() {
        sum += values[i];
        let through = (sum / total * f64::from(UNIT) + 0.5).floor() as u32;
        result[i] = through - given;
        given = through;
    }
    result[0] = UNIT - 2 * given;
    result
}

/// 🧵️ One blur or unsharp mask with an explicit pixel grant per turn.
pub struct GaussianJob {
    source: RasterImage,
    selection: Option<Vec<u8>>,
    weights: Vec<u32>,
    sharpening: Sharpening,
    ring: Vec<[u16; 4]>,
    rows: usize,
    output: Vec<u8>,
    line: Vec<[u32; 4]>,
    blurred: usize,
}

fn ring_rows(height: usize, radius: usize) -> usize {
    height.min(2 * radius + 1)
}

impl GaussianJob {
    pub fn new(source: RasterImage, sigma: f64, sharpening: Sharpening, selection: Option<Vec<u8>>) -> Result<Self, PixelEditError> {
        let pixels = validate_extent(source.width, source.height)?;
        if source.pixels.len() != pixels * 4 || selection.as_ref().is_some_and(|mask| mask.len() != pixels) {
            return Err(PixelEditError::Invalid("Image or selection length does not match the extent"));
        }
        if !(sigma > 0.0 && sigma <= MAXIMUM_SIGMA) {
            return Err(PixelEditError::Invalid("Blur radius out of range"));
        }
        if matches!(sharpening, Sharpening::Unsharp { amount, .. } if amount > MAXIMUM_AMOUNT) {
            return Err(PixelEditError::Invalid("Unsharp amount out of range"));
        }
        let weights = weights(sigma);
        let radius = weights.len() - 1;
        let (width, rows) = (source.width as usize, ring_rows(source.height as usize, radius));
        let (mut ring, mut output, mut line) = (Vec::new(), Vec::new(), Vec::new());
        ring.try_reserve_exact(width * rows).map_err(|_| PixelEditError::Invalid("Blur reservation failed"))?;
        output.try_reserve_exact(pixels * 4).map_err(|_| PixelEditError::Invalid("Blur reservation failed"))?;
        line.try_reserve_exact(width + 2 * radius).map_err(|_| PixelEditError::Invalid("Blur reservation failed"))?;
        ring.resize(width * rows, [0; 4]);
        Ok(Self { weights, source, selection, sharpening, ring, rows, output, line, blurred: 0 })
    }

    /// 📏️ Bytes [`Self::new`] reserves beside the source and selection it is given.
    pub fn capacity_bytes(width: u32, height: u32, sigma: f64) -> usize {
        let (width, height, radius) = (width as usize, height as usize, (3.0 * sigma.clamp(0.0, MAXIMUM_SIGMA)).ceil() as usize);
        width * height * 4 + width * ring_rows(height, radius) * 8 + (width + 2 * radius) * 16 + (radius + 1) * 4
    }

    pub fn progress(&self) -> PixelProgress {
        let total = self.source.width as usize * self.source.height as usize * 2;
        let completed = self.blurred + self.output.len() / 4;
        PixelProgress { completed, total, done: completed == total }
    }

    /// ⏳️ Advances by exactly `budget` pixel passes, or to the end.
    pub fn advance(&mut self, budget: usize) -> Result<PixelProgress, PixelEditError> {
        if budget == 0 {
            return Err(PixelEditError::Invalid("Pixel budget must be positive"));
        }
        let (width, height) = (self.source.width as usize, self.source.height as usize);
        let radius = self.weights.len() - 1;
        let mut left = budget;
        while left > 0 && !self.progress().done {
            let row = self.output.len() / 4 / width;
            let needed = (row + radius + 1).min(height) * width;
            left -= if self.blurred < needed { self.horizontal(left.min(needed - self.blurred)) } else { self.vertical(left) };
        }
        Ok(self.progress())
    }

    pub fn finish(self) -> Result<RasterImage, PixelEditError> {
        if !self.progress().done {
            return Err(PixelEditError::Incomplete);
        }
        Ok(RasterImage { width: self.source.width, height: self.source.height, pixels: self.output })
    }

    fn horizontal(&mut self, budget: usize) -> usize {
        let width = self.source.width as usize;
        let radius = self.weights.len() - 1;
        let (y, start) = (self.blurred / width, self.blurred % width);
        if start == 0 {
            let row = &self.source.pixels[y * width * 4..][..width * 4];
            let weighted = |x: usize| {
                let p = &row[x * 4..x * 4 + 4];
                let alpha = u32::from(p[3]);
                [u32::from(p[0]) * alpha, u32::from(p[1]) * alpha, u32::from(p[2]) * alpha, alpha * 255]
            };
            self.line.clear();
            self.line.extend((0..width + 2 * radius).map(|i| weighted(i.saturating_sub(radius).min(width - 1))));
        }
        let end = width.min(start + budget);
        let target = (y % self.rows) * width;
        for x in start..end {
            let centre = x + radius;
            let mut sum = self.line[centre].map(|value| value * self.weights[0] + UNIT / 2);
            for (i, weight) in self.weights.iter().enumerate().skip(1) {
                let (before, after) = (self.line[centre - i], self.line[centre + i]);
                for c in 0..4 {
                    sum[c] += (before[c] + after[c]) * weight;
                }
            }
            self.ring[target + x] = sum.map(|value| (value >> 16) as u16);
        }
        self.blurred += end - start;
        end - start
    }

    fn vertical(&mut self, budget: usize) -> usize {
        let (width, height, rows) = (self.source.width as usize, self.source.height as usize, self.rows);
        let done = self.output.len() / 4;
        let (y, left) = (done / width, done % width);
        let columns = SPAN.min(width - left).min(budget);
        let ring = &self.ring;
        let at = |row: usize| &ring[(row % rows) * width + left..][..columns];
        let mut sum = [[0_u32; 4]; SPAN];
        for (out, value) in sum.iter_mut().zip(at(y)) {
            *out = value.map(|v| u32::from(v) * self.weights[0] + UNIT / 2);
        }
        for (i, weight) in self.weights.iter().enumerate().skip(1) {
            let (above, below) = (at(y.saturating_sub(i)), at((y + i).min(height - 1)));
            for x in 0..columns {
                for c in 0..4 {
                    sum[x][c] += (u32::from(above[x][c]) + u32::from(below[x][c])) * weight;
                }
            }
        }
        for (x, value) in sum.iter().enumerate().take(columns) {
            let pixel = done + x;
            let coverage = self.selection.as_ref().map_or(255, |mask| mask[pixel]);
            let before: [u8; 4] = std::array::from_fn(|c| self.source.pixels[pixel * 4 + c]);
            let after = resolve(before, value.map(|v| v >> 16), self.sharpening);
            self.output.extend_from_slice(&covered(before, after, coverage));
        }
        columns
    }
}

fn resolve(before: [u8; 4], sum: [u32; 4], sharpening: Sharpening) -> [u8; 4] {
    let alpha = sum[3];
    let blurred: [u8; 4] = if (alpha + 127) / 255 == 0 {
        [0; 4]
    } else {
        std::array::from_fn(|c| if c == 3 { ((alpha + 127) / 255) as u8 } else { ((sum[c] * 255 + alpha / 2) / alpha).min(255) as u8 })
    };
    let Sharpening::Unsharp { amount, threshold } = sharpening else { return blurred };
    if before[3] == 0 || blurred[3] == 0 {
        return before;
    }
    std::array::from_fn(|c| {
        let difference = i32::from(before[c]) - i32::from(blurred[c]);
        if c == 3 || difference.unsigned_abs() < u32::from(threshold) {
            return before[c];
        }
        let push = (difference.unsigned_abs() * amount + 50) / 100;
        (i32::from(before[c]) + difference.signum() * push as i32).clamp(0, 255) as u8
    })
}

/// 🎭️ `after` over `before` by a selection `coverage`, colour weighted by alpha so a transparent pixel lends none.
fn covered(before: [u8; 4], after: [u8; 4], coverage: u8) -> [u8; 4] {
    if coverage == 0 {
        return before;
    }
    if coverage == 255 {
        return after;
    }
    let kept = u32::from(before[3]) * u32::from(255 - coverage);
    let taken = u32::from(after[3]) * u32::from(coverage);
    let weight = kept + taken;
    std::array::from_fn(|c| {
        if c == 3 {
            ((weight + 127) / 255) as u8
        } else if weight == 0 {
            before[c]
        } else {
            ((u32::from(before[c]) * kept + u32::from(after[c]) * taken + weight / 2) / weight) as u8
        }
    })
}
