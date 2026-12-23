//! 📏️ Separable resize of one destination window. Filtered source rows live in a ring as tall as the vertical filter.
use crate::filter::{resolve, support, weight};
use crate::geometry::extent;
use crate::schema::{Filter, Progress, Rect, ResampleError, MAXIMUM_RESIZE_REDUCTION};

struct Taps {
    first: u32,
    weights: Vec<f64>,
}

fn nearest(at: u32, source: u32, destination: u32) -> u32 {
    ((2 * u64::from(at) + 1) * u64::from(source) / (2 * u64::from(destination))) as u32
}

fn taps(at: u32, source: u32, destination: u32, filter: Filter) -> Taps {
    if filter == Filter::Nearest {
        return Taps { first: nearest(at, source, destination), weights: vec![1.0] };
    }
    let centre = ((2 * u64::from(at) + 1) * u64::from(source)) as f64 / (2 * u64::from(destination)) as f64;
    let stretch = (f64::from(source) / f64::from(destination)).max(1.0);
    let radius = support(filter) * stretch;
    let first = (centre - radius + 0.5).floor().max(0.0) as u32;
    let end = (centre + radius + 0.5).floor().min(f64::from(source)) as u32;
    let mut weights: Vec<f64> = (first..end).map(|i| weight(filter, (f64::from(i) - centre + 0.5) / stretch)).collect();
    let total: f64 = weights.iter().fold(0.0, |sum, w| sum + w);
    weights.iter_mut().for_each(|w| *w /= total);
    Taps { first, weights }
}

/// ⏱️ A resumable resize of `window` out of the destination image; drop or cancel it to stop.
pub struct ResizeJob {
    source: (u32, u32),
    destination: (u32, u32),
    filter: Filter,
    window: Rect,
    rect: Rect,
    columns: Vec<Taps>,
    ring: Vec<[f64; 4]>,
    depth: u32,
    row: Option<Taps>,
    next: u32,
    written: usize,
    cancelled: bool,
}

impl ResizeJob {
    pub fn new(source: (u32, u32), destination: (u32, u32), filter: Filter, window: Rect) -> Result<Self, ResampleError> {
        extent(source.0, source.1)?;
        extent(destination.0, destination.1)?;
        if u64::from(source.0) > u64::from(destination.0) * u64::from(MAXIMUM_RESIZE_REDUCTION) || u64::from(source.1) > u64::from(destination.1) * u64::from(MAXIMUM_RESIZE_REDUCTION) {
            return Err(ResampleError::Extent);
        }
        if window.x < 0 || window.y < 0 || window.width == 0 || window.height == 0 || u64::from(window.x as u32) + u64::from(window.width) > u64::from(destination.0) || u64::from(window.y as u32) + u64::from(window.height) > u64::from(destination.1) {
            return Err(ResampleError::Window);
        }
        let filter = if source == destination { Filter::Nearest } else { filter };
        let columns: Vec<Taps> = (0..window.width).map(|x| taps(window.x as u32 + x, source.0, destination.0, filter)).collect();
        let top = taps(window.y as u32, source.1, destination.1, filter);
        let bottom = taps(window.y as u32 + window.height - 1, source.1, destination.1, filter);
        let left = columns[0].first;
        let right = columns.last().map_or(left, |t| t.first + t.weights.len() as u32);
        let rect = Rect { x: left as i32, y: top.first as i32, width: right - left, height: bottom.first + bottom.weights.len() as u32 - top.first };
        let depth = if filter == Filter::Nearest { 0 } else { (2.0 * support(filter) * (f64::from(source.1) / f64::from(destination.1)).max(1.0)).ceil() as u32 + 2 };
        Ok(Self { source, destination, filter, window, rect, columns, ring: vec![[0.0; 4]; depth as usize * window.width as usize], depth, row: None, next: rect.y as u32, written: 0, cancelled: false })
    }

    /// 🔲️ The part of the source every step reads.
    pub fn source_rect(&self) -> Rect {
        self.rect
    }

    pub fn progress(&self) -> Progress {
        let width = self.window.width as usize;
        let done = self.written == width * self.window.height as usize;
        let rows = if self.filter == Filter::Nearest { 0 } else { self.rect.height as usize };
        let filtered = if self.filter == Filter::Nearest { 0 } else { (self.next - self.rect.y as u32) as usize };
        Progress { completed: filtered * width + self.written, total: (rows + self.window.height as usize) * width, done }
    }

    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.ring = Vec::new();
    }

    /// 👣️ Spends about `units` pixels of work; a filtered source row costs the window width and is not split.
    /// `source` holds `source_rect`, `output` the window; both must be the same on every step.
    pub fn step(&mut self, source: &[u8], output: &mut [u8], units: usize) -> Result<Progress, ResampleError> {
        if self.cancelled {
            return Err(ResampleError::Cancelled);
        }
        let width = self.window.width as usize;
        if source.len() != self.rect.width as usize * self.rect.height as usize * 4 || output.len() != width * self.window.height as usize * 4 {
            return Err(ResampleError::Samples);
        }
        let mut spent = 0;
        while spent < units && !self.progress().done {
            let (x, y) = (self.written % width, self.window.y as u32 + (self.written / width) as u32);
            if self.filter == Filter::Nearest {
                let sx = self.columns[x].first as usize - self.rect.x as usize;
                let sy = nearest(y, self.source.1, self.destination.1) as usize - self.rect.y as usize;
                let at = (sy * self.rect.width as usize + sx) * 4;
                output[self.written * 4..self.written * 4 + 4].copy_from_slice(&source[at..at + 4]);
                self.written += 1;
                spent += 1;
                continue;
            }
            let row = self.row.get_or_insert_with(|| taps(y, self.source.1, self.destination.1, self.filter));
            let (first, count) = (row.first, row.weights.len() as u32);
            if self.next < first + count {
                self.filter_row(source);
                spent += width;
                continue;
            }
            let mut sum = [0.0; 4];
            for (i, w) in row.weights.iter().enumerate() {
                let held = self.ring[((first + i as u32) % self.depth) as usize * width + x];
                for c in 0..4 {
                    sum[c] += held[c] * w;
                }
            }
            output[self.written * 4..self.written * 4 + 4].copy_from_slice(&resolve(sum, 1.0));
            self.written += 1;
            spent += 1;
            if self.written % width == 0 {
                self.row = None;
            }
        }
        Ok(self.progress())
    }

    fn filter_row(&mut self, source: &[u8]) {
        let width = self.window.width as usize;
        let base = (self.next - self.rect.y as u32) as usize * self.rect.width as usize;
        let slot = (self.next % self.depth) as usize * width;
        for (x, column) in self.columns.iter().enumerate() {
            let start = (base + (column.first - self.rect.x as u32) as usize) * 4;
            let mut sum = [0.0; 4];
            for (pixel, w) in source[start..start + column.weights.len() * 4].chunks_exact(4).zip(&column.weights) {
                let alpha = f64::from(pixel[3]) * w;
                for c in 0..3 {
                    sum[c] += f64::from(pixel[c]) * alpha;
                }
                sum[3] += alpha;
            }
            self.ring[slot + x] = sum;
        }
        self.next += 1;
    }
}
