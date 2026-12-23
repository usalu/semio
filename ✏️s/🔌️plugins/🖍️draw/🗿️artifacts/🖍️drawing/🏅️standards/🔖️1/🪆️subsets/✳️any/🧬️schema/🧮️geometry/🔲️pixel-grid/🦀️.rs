//! 🔲️ The pixel grid of high zoom and the raster size of pixel preview: one pixel per document unit; twin of `🟦️.ts`.

/// 🔍️ Screen pixels per document unit from which single pixels are worth drawing.
pub const PIXEL_GRID_ZOOM: f64 = 8.0;
pub const PIXEL_GRID_CAPACITY: i64 = 2048;

/// 📏️ The whole document coordinates between `low` and `high`, none below the grid zoom.
pub fn pixel_grid_lines(low: f64, high: f64, zoom: f64) -> Vec<f64> {
    if !(zoom >= PIXEL_GRID_ZOOM) || !(high >= low) || !(high - low).is_finite() {
        return Vec::new();
    }
    let first = low.ceil();
    let count = ((high.floor() - first) as i64 + 1).clamp(0, PIXEL_GRID_CAPACITY);
    (0..count).map(|at| first + at as f64).collect()
}

/// 🖼️ `[left, top, width, height]` of the pixels covering a box of `[left, top, right, bottom]`; `None` above `maximum_pixels`.
pub fn pixel_preview_frame([left, top, right, bottom]: [f64; 4], maximum_pixels: f64) -> Option<[f64; 4]> {
    let (x, y) = (left.floor(), top.floor());
    let (width, height) = ((right.ceil() - x).max(1.0), (bottom.ceil() - y).max(1.0));
    (width * height <= maximum_pixels).then_some([x, y, width, height])
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
