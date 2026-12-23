//! 🎭️ Quick mask: the selection is edited by painting on it. The selection is a coverage plane, one byte per pixel; a
//! stroke pulls the coverage under it toward its `value` (255 selects, 0 deselects) by the alpha law of
//! `PixelOperation::AlphaStroke`, so a tiled selection mask and this plane paint alike. A pixel reads only its own
//! coverage: the neighbourhood is zero and the tiles of the stroke are independent.

use semio_framework_pixels::editing::{stroke_bounds, stroke_segment_coverage, PixelAlphaBrush};
use semio_framework_pixels_tiles::Rect;

/// 📚️ The most points of one stroke.
pub const MAXIMUM_POINTS: usize = 131_072;

/// 📏️ A run of `length` pixels from the row-major index `start`, selected with `coverage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: u32,
    pub length: u32,
    pub coverage: u8,
}

/// ⛔️ Why a quick mask stroke cannot be painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickMaskError {
    /// 🖌️ The stroke has no point, too many, a point that is no number, or a brush setting outside its range.
    Stroke,
    /// 🧮️ A window does not hold one byte per pixel of its rectangle.
    Samples,
}

fn check(brush: &PixelAlphaBrush) -> Result<(), QuickMaskError> {
    let fits = (0.1..=4096.0).contains(&brush.size) && (0.0..=1.0).contains(&brush.opacity) && (0.0..=1.0).contains(&brush.hardness);
    let points = !brush.points.is_empty() && brush.points.len() <= MAXIMUM_POINTS && brush.points.iter().flatten().all(|value| value.is_finite());
    (fits && points).then_some(()).ok_or(QuickMaskError::Stroke)
}

fn segment(points: &[[f64; 2]], index: usize, size: f64, width: u32, height: u32) -> Option<Rect> {
    stroke_bounds(&points[index.saturating_sub(1)..=index], size, width, height).map(|bounds| Rect { x: bounds.x, y: bounds.y, width: bounds.width, height: bounds.height })
}

fn meets(left: Rect, right: Rect) -> bool {
    left.x < right.x + right.width && right.x < left.x + left.width && left.y < right.y + right.height && right.y < left.y + left.height
}

/// 🧭️ The tiles the stroke can change, row major: those a segment's box reaches.
pub fn touched_tiles(brush: &PixelAlphaBrush, width: u32, height: u32) -> Result<Vec<Rect>, QuickMaskError> {
    check(brush)?;
    Ok(semio_framework_pixels_tile_cover::tiles((0..brush.points.len()).filter_map(|index| segment(&brush.points, index, brush.size, width, height)), width, height))
}

/// 🖌️ Paints the stroke into `window`, the coverage of `rect` of a `width × height` image; answers whether a byte changed.
pub fn paint(window: &mut [u8], rect: Rect, (width, height): (u32, u32), brush: &PixelAlphaBrush) -> Result<bool, QuickMaskError> {
    check(brush)?;
    if window.len() != rect.width as usize * rect.height as usize {
        return Err(QuickMaskError::Samples);
    }
    let near: Vec<usize> = (0..brush.points.len()).filter(|index| segment(&brush.points, *index, brush.size, width, height).is_some_and(|bounds| meets(bounds, rect))).collect();
    let mut changed = false;
    for (at, byte) in window.iter_mut().enumerate() {
        let (x, y) = (rect.x + at as u32 % rect.width, rect.y + at as u32 / rect.width);
        let amount = near.iter().map(|index| stroke_segment_coverage(&brush.points, brush.size, brush.hardness, x, y, *index)).fold(0.0, f64::max) * brush.opacity;
        if amount > 0.0 {
            let next = (f64::from(*byte) + (f64::from(brush.alpha) - f64::from(*byte)) * amount).clamp(0.0, 255.0).round() as u8;
            changed |= next != *byte;
            *byte = next;
        }
    }
    Ok(changed)
}

/// 🎯️ The coverage of `rect` of an image `width` pixels wide; without a selection every pixel is selected.
pub fn plane(selection: Option<&[Span]>, width: u32, rect: Rect) -> Vec<u8> {
    let Some(spans) = selection else { return vec![255; rect.width as usize * rect.height as usize] };
    let mut coverage = vec![0; rect.width as usize * rect.height as usize];
    for row in 0..rect.height {
        let low = u64::from(rect.y + row) * u64::from(width) + u64::from(rect.x);
        let high = low + u64::from(rect.width);
        let first = spans.partition_point(|span| u64::from(span.start) + u64::from(span.length) <= low);
        for span in spans[first..].iter().take_while(|span| u64::from(span.start) < high) {
            let (from, to) = (u64::from(span.start).max(low), (u64::from(span.start) + u64::from(span.length)).min(high));
            if to > from {
                let line = u64::from(row) * u64::from(rect.width);
                coverage[(line + from - low) as usize..(line + to - low) as usize].fill(span.coverage);
            }
        }
    }
    coverage
}

/// 🧵️ The selection a whole coverage plane states: its runs of equal non-zero coverage, `None` when every pixel is fully
/// selected.
pub fn selection(plane: &[u8]) -> Option<Vec<Span>> {
    if plane.iter().all(|coverage| *coverage == 255) {
        return None;
    }
    let mut spans: Vec<Span> = Vec::new();
    for (at, coverage) in plane.iter().copied().enumerate().filter(|(_, coverage)| *coverage > 0) {
        match spans.last_mut().filter(|span| span.coverage == coverage && (span.start + span.length) as usize == at) {
            Some(span) => span.length += 1,
            None => spans.push(Span { start: at as u32, length: 1, coverage }),
        }
    }
    Some(spans)
}

/// 🌗️ The RGBA8 overlay of a coverage window: `tint` where nothing is selected, fading out as the coverage grows.
pub fn overlay(window: &[u8], tint: [u8; 4]) -> Vec<u8> {
    window.iter().flat_map(|coverage| [tint[0], tint[1], tint[2], ((u32::from(tint[3]) * (255 - u32::from(*coverage)) + 127) / 255) as u8]).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
