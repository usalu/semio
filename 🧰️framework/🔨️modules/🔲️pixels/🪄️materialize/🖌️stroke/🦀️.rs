//! 🖌️ One output tile of a brush stroke, one chunk of [`PAINT_CHUNK_POINTS`] points per unit. Every chunk is painted over
//! the same original pixels and a pixel keeps the painting farthest from them, so a long stroke, and a stroke authored in
//! parts against the image it found, equal one unbroken sweep.
use crate::cache::Cache;
use crate::schema::{MaterializeError, PAINT_CHUNK_POINTS};
use crate::windowed::read_into;
use semio_framework_pixels::compositing::layers::mask_coverage;
use semio_framework_pixels::editing::{stroke_bounds, PixelAlphaBrush, PixelBrush, PixelOperation, PixelRect, StrokeSweep};
use semio_framework_pixels::RasterImage;
use semio_framework_pixels_tiles::{Rect, TileError, TiledImageRef};
use std::borrow::Cow;

/// 🔢️ How many chunks a stroke of `points` points takes; consecutive chunks share one point so no segment is lost.
pub(crate) fn chunks(points: usize) -> usize {
    points.saturating_sub(1).div_ceil(PAINT_CHUNK_POINTS - 1).max(1)
}

/// ✂️ The stroke `operation` reduced to the points of chunk `index`.
pub(crate) fn chunk(operation: &PixelOperation, index: usize) -> Cow<'_, PixelOperation> {
    let Some(points) = operation.stroke_points().filter(|points| points.len() > PAINT_CHUNK_POINTS) else { return Cow::Borrowed(operation) };
    let start = index * (PAINT_CHUNK_POINTS - 1);
    let range = start..points.len().min(start + PAINT_CHUNK_POINTS);
    let points = points[range.clone()].to_vec();
    Cow::Owned(match operation {
        PixelOperation::AlphaStroke(brush) => PixelOperation::AlphaStroke(PixelAlphaBrush { pen: brush.pen.as_ref().map(|pen| pen.slice(range.clone())), points, size: brush.size, opacity: brush.opacity, hardness: brush.hardness, alpha: brush.alpha }),
        PixelOperation::Stroke(brush) => PixelOperation::Stroke(PixelBrush { pen: brush.pen.as_ref().map(|pen| pen.slice(range)), points, size: brush.size, opacity: brush.opacity, hardness: brush.hardness, color: brush.color, erase: brush.erase }),
        other => other.clone(),
    })
}

/// 🥇️ Keeps in `current` whichever of it and `candidate` lies farther from `original`.
fn keep_strongest(original: &[u8], current: &mut [u8], candidate: &[u8]) {
    let distance = |pixel: &[u8]| pixel.iter().zip(original).map(|(channel, before)| u32::from(channel.abs_diff(*before))).sum::<u32>();
    if distance(candidate) > distance(current) {
        current.copy_from_slice(candidate);
    }
}

/// 🧼️ A mask as brushes see it: white, with the coverage in alpha.
pub(crate) fn normalise_mask(pixels: &mut [u8]) {
    for pixel in pixels.chunks_exact_mut(4) {
        let coverage = mask_coverage([pixel[0], pixel[1], pixel[2], pixel[3]]);
        pixel.copy_from_slice(&[255, 255, 255, coverage]);
    }
}

/// 🧵️ One output tile under construction.
pub(crate) struct Strokes {
    at: usize,
    before: Vec<u8>,
    original: Option<Vec<u8>>,
    after: Vec<u8>,
}

impl Strokes {
    /// 🚀️ Starts over the tile's input pixels `before`, measured against `original` or else against themselves.
    pub fn new(cache: &Cache, before: Vec<u8>, original: Option<TiledImageRef>, operation: &PixelOperation, tile: Rect) -> Result<Self, TileError> {
        let original = match original {
            Some(image) => {
                let mut slot = None;
                let mut pixels = read_into(&mut slot, cache, image, tile)?.to_vec();
                if matches!(operation, PixelOperation::AlphaStroke(_)) {
                    normalise_mask(&mut pixels);
                }
                Some(pixels)
            }
            None => None,
        };
        let after = before.clone();
        Ok(Self { at: 0, before, original, after })
    }

    /// 👣️ Paints one chunk. After the last one, the tile's new bytes, or `Some(None)` when it keeps the ones it has.
    pub fn step(&mut self, operation: &PixelOperation, tile: Rect, image: (u32, u32), selected: Option<&[u8]>) -> Result<Option<Option<Vec<u8>>>, MaterializeError> {
        let count = chunks(operation.stroke_points().map_or(0, Vec::len));
        let part = chunk(operation, self.at);
        let (points, size) = match part.as_ref() {
            PixelOperation::Stroke(brush) => (&brush.points, brush.size),
            PixelOperation::AlphaStroke(brush) => (&brush.points, brush.size),
            _ => return Err(MaterializeError::Unsupported),
        };
        let reaches = stroke_bounds(points, size, image.0, image.1).is_some_and(|bounds| bounds.x < tile.x + tile.width && tile.x < bounds.x + bounds.width && bounds.y < tile.y + tile.height && tile.y < bounds.y + bounds.height);
        if reaches {
            let original = self.original.as_deref().unwrap_or(&self.before);
            let mut window = RasterImage { width: tile.width, height: tile.height, pixels: original.to_vec() };
            let mut segments = Vec::with_capacity(points.len());
            let amount = |index: usize| selected.map_or(255, |selected| {
                let (x, y) = (index % image.0 as usize, index / image.0 as usize);
                selected[(y - tile.y as usize) * tile.width as usize + x - tile.x as usize]
            });
            let mut sweep = StrokeSweep::windowed(PixelRect { x: tile.x, y: tile.y, width: tile.width, height: tile.height }, image.0);
            sweep.advance(&mut window, None, &part, &amount, &mut segments, usize::MAX, usize::MAX, &mut || false);
            if sweep.changed() {
                for ((original, current), candidate) in original.chunks_exact(4).zip(self.after.chunks_exact_mut(4)).zip(window.pixels.chunks_exact(4)) {
                    keep_strongest(original, current, candidate);
                }
            }
        }
        self.at += 1;
        Ok((self.at == count).then(|| (self.after != self.before).then(|| std::mem::take(&mut self.after))))
    }
}
