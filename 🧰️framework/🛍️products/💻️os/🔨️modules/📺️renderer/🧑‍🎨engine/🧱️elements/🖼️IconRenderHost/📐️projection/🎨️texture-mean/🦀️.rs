//! 🎨️ The one colour a vector drawing shows for a textured primitive: the mean of the texture in linear light, weighted by
//! the area its triangles cover in texture space and by alpha. Twin of the TypeScript `texture-mean` kernel.
//!
//! <https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#samplers>

/// 🧷️ How texture coordinates outside the unit square read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureWrap {
    Repeat,
    Clamp,
    Mirror,
}

/// 📏️ Larger textures are box filtered to this many cells per side, which keeps their mean.
pub const TEXTURE_CELLS: usize = 256;
/// ✂️ Samples across each texel row a triangle covers.
const SLICES: usize = 4;

fn index(value: i64, size: usize, wrap: TextureWrap) -> usize {
    let size = size as i64;
    (match wrap {
        TextureWrap::Clamp => value.clamp(0, size - 1),
        TextureWrap::Repeat => value.rem_euclid(size),
        TextureWrap::Mirror => {
            let folded = value.rem_euclid(2 * size);
            if folded < size { folded } else { 2 * size - 1 - folded }
        }
    }) as usize
}

/// 🏗️ Takes the straight-alpha sRGB texels of a texture row by row, top row first.
#[derive(Debug)]
pub struct TextureReduction {
    width: usize,
    height: usize,
    taken: usize,
    linear: [f64; 256],
    sums: Vec<f64>,
    counts: Vec<f64>,
    columns: usize,
    rows: usize,
}

impl TextureReduction {
    pub fn new(width: usize, height: usize) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        let (columns, rows) = (width.min(TEXTURE_CELLS), height.min(TEXTURE_CELLS));
        let linear = std::array::from_fn(|byte| {
            let channel = byte as f64 / 255.0;
            if channel <= 0.04045 { channel / 12.92 } else { ((channel + 0.055) / 1.055).powf(2.4) }
        });
        Some(Self { width, height, taken: 0, linear, sums: vec![0.0; 4 * (columns + 1) * rows], counts: vec![0.0; columns * rows], columns, rows })
    }

    /// 🪜️ Adds the next row of `width * 4` bytes; `true` once every row is in.
    pub fn row(&mut self, texels: &[u8]) -> bool {
        if self.taken < self.height {
            let row = self.taken * self.rows / self.height;
            for (x, texel) in texels.chunks_exact(4).take(self.width).enumerate() {
                let column = x * self.columns / self.width;
                let to = row * 4 * (self.columns + 1) + 4 * (column + 1);
                let alpha = f64::from(texel[3]) / 255.0;
                for channel in 0..3 {
                    self.sums[to + channel] += self.linear[usize::from(texel[channel])] * alpha;
                }
                self.sums[to + 3] += alpha;
                self.counts[row * self.columns + column] += 1.0;
            }
            self.taken += 1;
        }
        self.taken == self.height
    }

    /// ➕️ The sampler of the reduced texture; call once every row is in.
    pub fn finish(mut self, wrap_u: TextureWrap, wrap_v: TextureWrap) -> TextureMean {
        for row in 0..self.rows {
            for column in 0..self.columns {
                let at = row * 4 * (self.columns + 1) + 4 * (column + 1);
                let count = self.counts[row * self.columns + column].max(1.0);
                for channel in 0..4 {
                    self.sums[at + channel] = self.sums[at + channel] / count + self.sums[at - 4 + channel];
                }
            }
        }
        TextureMean { columns: self.columns, rows: self.rows, wrap_u, wrap_v, sums: self.sums, covered: [0.0; 4], sampled: [0.0; 4], area: 0.0 }
    }
}

/// 🧮️ Sums a textured primitive triangle by triangle.
#[derive(Debug)]
pub struct TextureMean {
    columns: usize,
    rows: usize,
    wrap_u: TextureWrap,
    wrap_v: TextureWrap,
    /// ➕️ Per row `columns + 1` running sums of premultiplied linear red, green, blue and alpha.
    sums: Vec<f64>,
    covered: [f64; 4],
    sampled: [f64; 4],
    area: f64,
}

impl TextureMean {
    /// ∫️ The integral of one channel over `[0, x]` of a row, under the horizontal wrap.
    fn integral(&self, row: usize, x: f64, channel: usize) -> f64 {
        let base = row * 4 * (self.columns + 1) + channel;
        let columns = self.columns as f64;
        let inside = |at: f64| {
            let column = (at.floor().max(0.0) as usize).min(self.columns - 1);
            let low = self.sums[base + 4 * column];
            low + (at - column as f64) * (self.sums[base + 4 * column + 4] - low)
        };
        let total = self.sums[base + 4 * self.columns];
        match self.wrap_u {
            TextureWrap::Clamp if x < 0.0 => x * self.sums[base + 4],
            TextureWrap::Clamp if x > columns => total + (x - columns) * (total - self.sums[base + 4 * self.columns - 4]),
            TextureWrap::Clamp => inside(x),
            TextureWrap::Repeat => {
                let turns = (x / columns).floor();
                turns * total + inside(x - turns * columns)
            }
            TextureWrap::Mirror => {
                let turns = (x / (2.0 * columns)).floor();
                let rest = x - turns * 2.0 * columns;
                turns * 2.0 * total + if rest <= columns { inside(rest) } else { 2.0 * total - inside(2.0 * columns - rest) }
            }
        }
    }

    /// 🔺️ Adds one triangle given by its three texture coordinates.
    pub fn add(&mut self, corners: [[f64; 2]; 3]) {
        let (columns, rows) = (self.columns as f64, self.rows as f64);
        let mut points = corners.map(|[u, v]| [u * columns, v * rows]);
        if !points.iter().flatten().sum::<f64>().is_finite() {
            return;
        }
        let column = index(((points[0][0] + points[1][0] + points[2][0]) / 3.0).floor() as i64, self.columns, self.wrap_u);
        let line = index(((points[0][1] + points[1][1] + points[2][1]) / 3.0).floor() as i64, self.rows, self.wrap_v);
        let cell = line * 4 * (self.columns + 1) + 4 * column;
        for channel in 0..4 {
            self.sampled[channel] += self.sums[cell + 4 + channel] - self.sums[cell + channel];
        }
        points.sort_by(|a, b| a[1].total_cmp(&b[1]));
        let [[x0, y0], [x1, y1], [x2, y2]] = points;
        if !(y2 > y0) {
            return;
        }
        let even = if y2 - y0 > (SLICES * self.rows) as f64 { SLICES * self.rows } else { 0 };
        let (mut start, mut step) = (y0, 1usize);
        while start < y2 {
            let mut end = if even == 0 { y2.min(start.floor() + 1.0) } else if step >= even { y2 } else { y0 + (y2 - y0) * step as f64 / even as f64 };
            if even == 0 && y1 > start && y1 < end {
                end = y1;
            }
            let height = (end - start) / SLICES as f64;
            for slice in 0..SLICES {
                let y = start + (slice as f64 + 0.5) * height;
                let long = x0 + (x2 - x0) * (y - y0) / (y2 - y0);
                let short = if y < y1 { x0 + (x1 - x0) * (y - y0) / (y1 - y0) } else { x1 + (x2 - x1) * (y - y1) / (y2 - y1) };
                let (left, right) = (long.min(short), long.max(short));
                if !(right > left) {
                    continue;
                }
                let row = index(y.floor() as i64, self.rows, self.wrap_v);
                for channel in 0..4 {
                    self.covered[channel] += (self.integral(row, right, channel) - self.integral(row, left, channel)) * height;
                }
                self.area += (right - left) * height;
            }
            start = end;
            step += 1;
        }
    }

    /// 🎯️ The mean linear colour; triangles without any area in texture space, as of a palette, count their centres.
    /// Nothing when transparent.
    pub fn mean(&self) -> Option<[f64; 3]> {
        let [red, green, blue, alpha] = if self.area > 0.0 { self.covered } else { self.sampled };
        (alpha > 0.0).then(|| [red / alpha, green / alpha, blue / alpha])
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🎨️texture-mean/🦀️.rs"]
mod tests;
