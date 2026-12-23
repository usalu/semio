//! 🩹️ The healing brush: the texture of the source window in the tone of the destination. Each healed pixel is its source
//! pixel plus the alpha weighted mean of destination minus source over a box around it, from original pixels only.
use crate::fixed::round_div;
use crate::schema::Retouch;
use semio_framework_pixels_tiles::Rect;

/// ⭕️ How far a heal looks for the tone around a pixel: the brush diameter in pixels, from 2 to 64.
pub fn heal_radius(size: u32) -> u32 {
    (size / 16).clamp(2, 64)
}

/// 🔭️ The original pixels a brush job reads to change `rect`: `rect` itself, for a heal grown by [`heal_radius`] inside
/// the `width` by `height` image.
pub fn brush_reach(retouch: Retouch, size: u32, (width, height): (u32, u32), rect: Rect) -> Rect {
    if !matches!(retouch, Retouch::Heal { .. }) {
        return rect;
    }
    let radius = heal_radius(size);
    let (x, y) = (rect.x.saturating_sub(radius), rect.y.saturating_sub(radius));
    let right = rect.x.saturating_add(rect.width).saturating_add(radius).min(width);
    let bottom = rect.y.saturating_add(rect.height).saturating_add(radius).min(height);
    Rect { x, y, width: right.saturating_sub(x), height: bottom.saturating_sub(y) }
}

pub(crate) fn cut(pixels: &[u8], reach: Rect, rect: Rect) -> Vec<u8> {
    let (stride, length) = (reach.width as usize, rect.width as usize * 4);
    (0..rect.height).flat_map(|row| {
        let from = (((rect.y - reach.y + row) as usize) * stride + (rect.x - reach.x) as usize) * 4;
        pixels[from..from + length].iter().copied()
    })
    .collect()
}

/// 🌡️ Running column sums of the weights and weighted differences over the rows of the box, and their prefix sum for
/// the current row.
pub(crate) struct Tone {
    offset: [i64; 2],
    radius: u32,
    reach: Rect,
    context: Vec<u8>,
    width: i64,
    height: i64,
    columns: Vec<[i64; 4]>,
    prefix: Vec<[i64; 4]>,
    top: u32,
    bottom: u32,
    row: Option<u32>,
}

impl Tone {
    pub(crate) fn new(offset: [i32; 2], radius: u32, reach: Rect, context: Vec<u8>, (width, height): (u32, u32)) -> Self {
        let columns = vec![[0; 4]; reach.width as usize];
        let prefix = vec![[0; 4]; reach.width as usize + 1];
        Self { offset: offset.map(i64::from), radius, reach, context, width: width.into(), height: height.into(), columns, prefix, top: reach.y, bottom: reach.y, row: None }
    }

    fn paired(&self, x: u32, y: u32) -> bool {
        let (sx, sy) = (i64::from(x) + self.offset[0], i64::from(y) + self.offset[1]);
        sx >= 0 && sy >= 0 && sx < self.width && sy < self.height
    }

    fn add(&mut self, source: &[u8], y: u32, sign: i64) {
        for column in 0..self.reach.width {
            if !self.paired(self.reach.x + column, y) {
                continue;
            }
            let at = ((y - self.reach.y) as usize * self.reach.width as usize + column as usize) * 4;
            let weight = sign * i64::from(self.context[at + 3]) * i64::from(source[at + 3]);
            let sums = &mut self.columns[column as usize];
            sums[0] += weight;
            for c in 0..3 {
                sums[1 + c] += weight * (i64::from(self.context[at + c]) - i64::from(source[at + c]));
            }
        }
    }

    fn slide(&mut self, source: &[u8], y: u32) {
        let from = y.saturating_sub(self.radius).max(self.reach.y);
        let to = (y + self.radius + 1).min(self.reach.y + self.reach.height);
        if from >= self.bottom {
            self.columns.fill([0; 4]);
            (self.top, self.bottom) = (from, from);
        }
        while self.bottom < to {
            self.add(source, self.bottom, 1);
            self.bottom += 1;
        }
        while self.top < from {
            self.add(source, self.top, -1);
            self.top += 1;
        }
        for column in 0..self.columns.len() {
            self.prefix[column + 1] = std::array::from_fn(|c| self.prefix[column][c] + self.columns[column][c]);
        }
        self.row = Some(y);
    }

    /// 🎨️ The source pixel for `(x, y)` moved to the destination's tone, `None` where the source lies outside the image.
    pub(crate) fn heal(&mut self, source: &[u8], x: u32, y: u32) -> Option<[u8; 4]> {
        if !self.paired(x, y) {
            return None;
        }
        if self.row != Some(y) {
            self.slide(source, y);
        }
        let column = x - self.reach.x;
        let left = column.saturating_sub(self.radius) as usize;
        let right = (column + self.radius + 1).min(self.reach.width) as usize;
        let sums: [i64; 4] = std::array::from_fn(|c| self.prefix[right][c] - self.prefix[left][c]);
        let at = ((y - self.reach.y) as usize * self.reach.width as usize + column as usize) * 4;
        let mut healed = [source[at], source[at + 1], source[at + 2], source[at + 3]];
        if sums[0] > 0 {
            for c in 0..3 {
                healed[c] = (i64::from(healed[c]) + round_div(sums[1 + c], sums[0])).clamp(0, 255) as u8;
            }
        }
        Some(healed)
    }
}
