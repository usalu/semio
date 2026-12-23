//! 🌀️ Inverse-mapped free transform of one destination window, and the drop of a lifted selection onto its layer.
use crate::filter::{byte, resolve, support, weight};
use crate::geometry::{corners, extent, invert, permutes};
use crate::schema::{Filter, Matrix, Progress, Rect, ResampleError, SampleKind, MAXIMUM_TRANSFORM_FOOTPRINT};
use semio_framework_pixels::editing::source_over;

fn stretch(a: f64, c: f64) -> f64 {
    let length = (a * a + c * c).sqrt();
    if length < 1.000000001 { 1.0 } else { length.min(MAXIMUM_TRANSFORM_FOOTPRINT) }
}

/// 🔢️ The most source columns one pixel reads: the widest filter over the widest footprint.
const TAPS: usize = 6 * MAXIMUM_TRANSFORM_FOOTPRINT as usize + 1;

/// ⏱️ A resumable transform of `window` (destination coordinates); pixels outside the source are transparent.
pub struct TransformJob {
    source: (u32, u32),
    inverse: Matrix,
    filter: Filter,
    kind: SampleKind,
    window: Rect,
    rect: Option<Rect>,
    stretch: (f64, f64),
    written: usize,
    cancelled: bool,
}

impl TransformJob {
    pub fn new(source: (u32, u32), matrix: Matrix, filter: Filter, kind: SampleKind, window: Rect) -> Result<Self, ResampleError> {
        extent(source.0, source.1)?;
        extent(window.width, window.height).map_err(|_| ResampleError::Window)?;
        let inverse = invert(matrix)?;
        let exact = permutes(matrix) && matrix[4] == matrix[4].floor() && matrix[5] == matrix[5].floor();
        let filter = if exact { Filter::Nearest } else { filter };
        let stretch = (stretch(inverse[0], inverse[2]), stretch(inverse[1], inverse[3]));
        let (x, y) = (f64::from(window.x), f64::from(window.y));
        let [left, top, right, bottom] = corners(inverse, x + 0.5, y + 0.5, x + f64::from(window.width) - 0.5, y + f64::from(window.height) - 0.5);
        let (rx, ry) = (support(filter) * stretch.0 + 1.0, support(filter) * stretch.1 + 1.0);
        let clip = |v: f64, limit: u32| v.clamp(0.0, f64::from(limit)) as u32;
        let (l, t) = (clip((left - rx).floor(), source.0), clip((top - ry).floor(), source.1));
        let (r, b) = (clip((right + rx).ceil(), source.0), clip((bottom + ry).ceil(), source.1));
        let rect = (r > l && b > t).then(|| Rect { x: l as i32, y: t as i32, width: r - l, height: b - t });
        Ok(Self { source, inverse, filter, kind, window, rect, stretch, written: 0, cancelled: false })
    }

    /// 🔲️ The part of the source every step reads; `None` when the window shows none of it.
    pub fn source_rect(&self) -> Option<Rect> {
        self.rect
    }

    pub fn progress(&self) -> Progress {
        let total = self.window.width as usize * self.window.height as usize;
        Progress { completed: self.written, total, done: self.written == total }
    }

    pub fn cancel(&mut self) {
        self.cancelled = true;
    }

    fn channels(&self) -> usize {
        match self.kind {
            SampleKind::Pixels => 4,
            SampleKind::Mask => 1,
        }
    }

    /// 👣️ Writes at most `units` destination pixels. `source` holds `source_rect`; `mask` is empty, or one selection
    /// byte per `source_rect` pixel that scales the alpha of the lifted pixels. `output` holds the window.
    pub fn step(&mut self, source: &[u8], mask: &[u8], output: &mut [u8], units: usize) -> Result<Progress, ResampleError> {
        if self.cancelled {
            return Err(ResampleError::Cancelled);
        }
        let area = self.rect.map_or(0, |r| r.width as usize * r.height as usize);
        let channels = self.channels();
        let masked = !mask.is_empty();
        if source.len() != area * channels || (masked && (mask.len() != area || self.kind == SampleKind::Mask)) || output.len() != self.progress().total * channels {
            return Err(ResampleError::Samples);
        }
        let end = self.progress().total.min(self.written.saturating_add(units));
        let mut columns = [0.0; TAPS];
        while self.written < end {
            let x = f64::from(self.window.x) + (self.written % self.window.width as usize) as f64 + 0.5;
            let y = f64::from(self.window.y) + (self.written / self.window.width as usize) as f64 + 0.5;
            let pixel = self.sample(source, mask, x, y, &mut columns);
            match self.kind {
                SampleKind::Pixels => output[self.written * 4..self.written * 4 + 4].copy_from_slice(&pixel),
                SampleKind::Mask => output[self.written] = pixel[3],
            }
            self.written += 1;
        }
        Ok(self.progress())
    }

    fn fetch(&self, source: &[u8], mask: &[u8], rect: Rect, x: u32, y: u32) -> ([u8; 4], f64) {
        let at = (y - rect.y as u32) as usize * rect.width as usize + (x - rect.x as u32) as usize;
        match self.kind {
            SampleKind::Mask => ([0, 0, 0, source[at]], f64::from(source[at])),
            SampleKind::Pixels => {
                let pixel = [source[at * 4], source[at * 4 + 1], source[at * 4 + 2], source[at * 4 + 3]];
                let alpha = f64::from(pixel[3]);
                (pixel, if mask.is_empty() { alpha } else { alpha * f64::from(mask[at]) / 255.0 })
            }
        }
    }

    fn sample(&self, source: &[u8], mask: &[u8], x: f64, y: f64, columns: &mut [f64; TAPS]) -> [u8; 4] {
        let Some(rect) = self.rect else { return [0; 4] };
        let m = self.inverse;
        let (u, v) = (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        let (width, height) = (f64::from(self.source.0), f64::from(self.source.1));
        if self.filter == Filter::Nearest {
            let (i, j) = (u.floor(), v.floor());
            if i < 0.0 || j < 0.0 || i >= width || j >= height {
                return [0; 4];
            }
            let (pixel, alpha) = self.fetch(source, mask, rect, i as u32, j as u32);
            if mask.is_empty() {
                return pixel;
            }
            let alpha = byte(alpha);
            return if alpha == 0 { [0; 4] } else { [pixel[0], pixel[1], pixel[2], alpha] };
        }
        let (rx, ry) = (support(self.filter) * self.stretch.0, support(self.filter) * self.stretch.1);
        let (left, right) = ((u - rx + 0.5).floor(), (u + rx + 0.5).floor());
        let (top, bottom) = ((v - ry + 0.5).floor(), (v + ry + 0.5).floor());
        if right <= 0.0 || bottom <= 0.0 || left >= width || top >= height {
            return [0; 4];
        }
        let wy = |j: i64| weight(self.filter, (j as f64 - v + 0.5) / self.stretch.1);
        let (left, right, top, bottom) = (left as i64, right as i64, top as i64, bottom as i64);
        for (weight_at, i) in columns.iter_mut().zip(left..right) {
            *weight_at = weight(self.filter, (i as f64 - u + 0.5) / self.stretch.0);
        }
        let total = columns[..(right - left) as usize].iter().fold(0.0_f64, |sum, w| sum + w) * (top..bottom).fold(0.0_f64, |sum, j| sum + wy(j));
        let mut sum = [0.0; 4];
        for j in top.max(0)..bottom.min(i64::from(self.source.1)) {
            let row = wy(j);
            for i in left.max(0)..right.min(i64::from(self.source.0)) {
                let (pixel, alpha) = self.fetch(source, mask, rect, i as u32, j as u32);
                let weighted = alpha * (columns[(i - left) as usize] * row);
                for c in 0..3 {
                    sum[c] += f64::from(pixel[c]) * weighted;
                }
                sum[3] += weighted;
            }
        }
        resolve(sum, total)
    }
}

/// 🫳️ Composes a transformed selection over its layer: `base` is the layer window before the move, `mask` the selection
/// there, `floating` the transformed pixels, replaced by the result. Bounded by the caller's window.
pub fn drop_floating(base: &[u8], mask: &[u8], floating: &mut [u8]) -> Result<(), ResampleError> {
    if base.len() != floating.len() || mask.len() * 4 != base.len() {
        return Err(ResampleError::Samples);
    }
    for ((under, selected), over) in base.chunks_exact(4).zip(mask).zip(floating.chunks_exact_mut(4)) {
        let mut rest = [under[0], under[1], under[2], under[3]];
        if *selected != 0 {
            rest[3] = byte(f64::from(rest[3]) * f64::from(255 - *selected) / 255.0);
            if rest[3] == 0 {
                rest = [0; 4];
            }
        }
        let top = [over[0], over[1], over[2], over[3]];
        over.copy_from_slice(&if top[3] == 0 { rest } else { source_over(rest, top, 1.0) });
    }
    Ok(())
}
