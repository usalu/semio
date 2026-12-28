//! 🗃️ Style planes kept from one composite to the next. A layer whose inputs did not change is not rendered at all; a changed
//! one is repainted only where its content differs, grown by the reach of its effects, in tiles that each read no more of
//! the content than that reach.

use super::*;

const TILE: usize = 128;

/// 🔖️ Everything the rendering of one styled layer reads: the grid, the layer alone and the very pixels it references.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct Stamp {
    pub anchor: Option<[f64; 2]>,
    pub layers: Vec<RasterStackLayer>,
    pub images: Vec<(String, RasterSourceLease)>,
}

fn same_transform(a: &RasterStackTransform, b: &RasterStackTransform) -> bool {
    [a.x, a.y, a.a, a.b, a.c, a.d] == [b.x, b.y, b.a, b.b, b.c, b.d]
}

fn same_tree(a: &[RasterStackLayer], b: &[RasterStackLayer]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            let mask = match (&a.mask, &b.mask) {
                (None, None) => true,
                (Some(a), Some(b)) => a.enabled == b.enabled && a.linked == b.linked && a.invert == b.invert && a.width == b.width && a.height == b.height && a.image_key == b.image_key && same_transform(&a.transform, &b.transform),
                _ => false,
            };
            let content = match (&a.content, &b.content) {
                (RasterStackContent::Pixel { width: w0, height: h0, image_key: k0 }, RasterStackContent::Pixel { width: w1, height: h1, image_key: k1 }) => w0 == w1 && h0 == h1 && k0 == k1,
                (RasterStackContent::Group(a), RasterStackContent::Group(b)) => same_tree(a, b),
                (RasterStackContent::Effect(a), RasterStackContent::Effect(b)) => a == b,
                (RasterStackContent::BrightnessContrast { brightness: b0, contrast: c0 }, RasterStackContent::BrightnessContrast { brightness: b1, contrast: c1 }) => b0 == b1 && c0 == c1,
                _ => false,
            };
            mask && content && a.id == b.id && a.visible == b.visible && a.clipping == b.clipping && a.opacity == b.opacity && a.blend_mode == b.blend_mode && same_transform(&a.transform, &b.transform)
        })
}

impl Stamp {
    pub(super) fn same(&self, other: &Self) -> bool {
        self.anchor == other.anchor && same_tree(&self.layers, &other.layers) && self.images.len() == other.images.len() && self.images.iter().zip(&other.images).all(|(a, b)| a.0 == b.0 && a.1.same_owner(&b.1))
    }
}

/// 🧊️ One rendered styled layer: what it was rendered from, its content and its planes.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct Cached {
    pub stamp: Stamp,
    pub style: LayerStyle,
    pub origin: [f64; 2],
    pub content: RasterLease,
    pub under: RasterLease,
    pub over: Option<RasterLease>,
    pub pad: u32,
}

/// 🗃️ The rendered styled layers of one surface, keyed by layer id.
#[derive(Default, semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct StyleCache {
    pub(super) entries: BTreeMap<String, Cached>,
}

impl StyleCache {
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// 🔍️ Compares the cached content with the new one a row at a time and keeps the box of the pixels that differ.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct Compare {
    row: usize,
    dirty: Option<[usize; 4]>,
}

impl Compare {
    pub(super) fn new() -> Self {
        Self { row: 0, dirty: None }
    }

    /// ⏳️ Compares one row; `None` while rows remain, then the differing box `[left, top, right, bottom]`, if any.
    pub(super) fn step(&mut self, old: &RasterImage, new: &RasterImage) -> Option<Option<[usize; 4]>> {
        let width = new.width as usize;
        if self.row < new.height as usize {
            let span = self.row * width * 4..(self.row + 1) * width * 4;
            let (before, after) = (&old.pixels[span.clone()], &new.pixels[span]);
            if before != after {
                let differs = |x: &usize| before[x * 4..x * 4 + 4] != after[x * 4..x * 4 + 4];
                let left = (0..width).find(differs).unwrap_or(0);
                let right = (0..width).rev().find(differs).unwrap_or(width - 1) + 1;
                let [x0, y0, x1, _] = self.dirty.unwrap_or([left, self.row, right, self.row]);
                self.dirty = Some([x0.min(left), y0, x1.max(right), self.row + 1]);
            }
            self.row += 1;
        }
        (self.row >= new.height as usize).then_some(self.dirty)
    }

    pub(super) fn rows(&self) -> usize {
        self.row
    }
}

/// 🧱️ Paints the planes of one layer tile by tile inside a dirty rectangle; outside it the old planes are copied a row at a time.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct Paint {
    pub content: RasterImage,
    pub pad: usize,
    width: usize,
    height: usize,
    under: Vec<u8>,
    over: Vec<u8>,
    atop: bool,
    old: Option<(RasterLease, Option<RasterLease>)>,
    copied: usize,
    dirty: [usize; 4],
    tile: usize,
    at: [usize; 2],
    window: [usize; 2],
    job: Option<Box<StyleRenderJob>>,
    pub painted: usize,
}

impl Paint {
    /// 📥️ `changed` is the box of the content that differs from what `old` was painted from; without `old` everything is painted.
    pub(super) fn new(content: RasterImage, style: &LayerStyle, old: Option<(RasterLease, Option<RasterLease>)>, changed: [usize; 4]) -> Result<Self, PixelEditError> {
        let probe = StyleRenderJob::new(RasterImage { width: 1, height: 1, pixels: vec![0; 4] }, style)?;
        let (pad, atop) = (probe.pad, probe.atop());
        let (width, height) = (content.width as usize + 2 * pad, content.height as usize + 2 * pad);
        validate_extent(width as u32, height as u32)?;
        let dirty = match old {
            Some(_) => [changed[0], changed[1], (changed[2] + 2 * pad).min(width), (changed[3] + 2 * pad).min(height)],
            None => [0, 0, width, height],
        };
        Ok(Self { content, pad, width, height, under: Vec::new(), over: Vec::new(), atop, old, copied: 0, dirty, tile: TILE.max(2 * pad), at: [dirty[0], dirty[1]], window: [0, 0], job: None, painted: 0 })
    }

    pub(super) fn done(&self) -> bool {
        self.job.is_none() && self.at[1] >= self.dirty[3] && !self.under.is_empty()
    }

    /// 📊️ Tiles painted and tiles to paint.
    pub(super) fn tiles(&self) -> (usize, usize) {
        let across = (self.dirty[2] - self.dirty[0]).div_ceil(self.tile);
        (self.painted, across * (self.dirty[3] - self.dirty[1]).div_ceil(self.tile))
    }

    fn rect(&self) -> [usize; 4] {
        [self.at[0], self.at[1], self.tile.min(self.dirty[2] - self.at[0]), self.tile.min(self.dirty[3] - self.at[1])]
    }

    /// ⏳️ Copies one row, opens one tile or advances it by about `budget` pixels.
    pub(super) fn step(&mut self, style: &LayerStyle, budget: usize) -> Result<usize, PixelEditError> {
        let (width, height, pad) = (self.width, self.height, self.pad);
        if self.under.is_empty() {
            self.under = vec![0; width * height * 4];
            if self.atop {
                self.over = vec![0; width * height * 4];
            }
            return Ok(width);
        }
        if let Some((under, over)) = &self.old {
            if self.copied < height {
                let span = self.copied * width * 4..(self.copied + 1) * width * 4;
                self.under[span.clone()].copy_from_slice(&under.pixels[span.clone()]);
                if let Some(over) = over.as_ref().filter(|_| self.atop) {
                    self.over[span.clone()].copy_from_slice(&over.pixels[span]);
                }
                self.copied += 1;
                return Ok(width);
            }
        }
        if self.at[1] >= self.dirty[3] {
            return Ok(0);
        }
        let [left, top, across, down] = self.rect();
        let Some(job) = self.job.as_mut() else {
            let (inner, rows) = (self.content.width as usize, self.content.height as usize);
            let reach = 2 * pad + 1;
            let (x0, y0) = (left.saturating_sub(reach).min(inner - 1), top.saturating_sub(reach).min(rows - 1));
            let (x1, y1) = ((left + across + 1).clamp(x0 + 1, inner), (top + down + 1).clamp(y0 + 1, rows));
            let mut pixels = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
            for row in y0..y1 {
                pixels.extend_from_slice(&self.content.pixels[(row * inner + x0) * 4..(row * inner + x1) * 4]);
            }
            let window = RasterImage { width: (x1 - x0) as u32, height: (y1 - y0) as u32, pixels };
            self.window = [x0, y0];
            self.job = Some(Box::new(StyleRenderJob::windowed(window, style, [-(x0 as f64), -(y0 as f64), inner as f64, rows as f64])?));
            return Ok((x1 - x0) * (y1 - y0));
        };
        let covered = job.advance(budget)?;
        if !job.done() {
            return Ok(covered);
        }
        let job = self.job.take().ok_or(PixelEditError::Invalid("Style tile is missing"))?;
        let (_, planes) = (*job).finish()?;
        let [x0, y0] = self.window;
        let put = |target: &mut Vec<u8>, source: &RasterImage| {
            for line in 0..down {
                let at = ((top + line) * width + left) * 4;
                target[at..at + across * 4].fill(0);
                let (from_x, from_y) = (left - x0, top - y0 + line);
                if from_y >= source.height as usize || from_x >= source.width as usize {
                    continue;
                }
                let count = across.min(source.width as usize - from_x);
                let start = (from_y * source.width as usize + from_x) * 4;
                target[at..at + count * 4].copy_from_slice(&source.pixels[start..start + count * 4]);
            }
        };
        put(&mut self.under, &planes.under);
        if let Some(over) = &planes.over {
            put(&mut self.over, over);
        }
        self.painted += 1;
        self.at[0] += self.tile;
        if self.at[0] >= self.dirty[2] {
            self.at = [self.dirty[0], self.at[1] + self.tile];
        }
        Ok(covered)
    }

    /// 🏁️ The content and the finished planes.
    pub(super) fn finish(self) -> (RasterImage, RasterImage, Option<RasterImage>) {
        let (width, height) = (self.width as u32, self.height as u32);
        let over = self.atop.then(|| RasterImage { width, height, pixels: self.over });
        (self.content, RasterImage { width, height, pixels: self.under }, over)
    }
}
