//! 🧱️ Pattern paint: one repeating image quad under a scanline clip of the painted outline. See [`super`].

use super::*;
use crate::canvas2d_paint::{Affine, Trapezoid};

/// 🧱️ Repeats the texture `key` over `covered` (screen trapezoids) inside `inner`: images of `paint.width` ×
/// `paint.height` placed by `paint.transform` in node space, `map` taking node space to the screen.
pub(super) fn push_canvas_pattern(draw: &mut semio_ui_draw_contract::DrawList, key: &str, covered: &[Trapezoid], inner: Rect, paint: &CanvasFillJson, map: &Affine, opacity: f32) {
    let (width, height) = (paint.width, paint.height);
    let tile_map = Affine::node(paint.transform.as_deref()).then(*map);
    let Some(inverse) = tile_map.inverse() else { return };
    if !(width > 0.0 && height > 0.0 && width.is_finite() && height.is_finite()) {
        return;
    }
    let bounds = [f64::from(inner.x), f64::from(inner.y), f64::from(inner.x + inner.w), f64::from(inner.y + inner.h)];
    let bands = super::polygon_clipping::path_clip_bands(&[], &[covered], bounds);
    let Some(&[first_x, first_y, ..]) = bands.first() else { return };
    let (mut left, mut right, mut top, mut bottom) = (first_x, first_x, first_y, first_y);
    for &[x, y, across, down] in &bands {
        (left, right, top, bottom) = (left.min(x), right.max(x + across), top.min(y), bottom.max(y + down));
    }
    if !draw.begin_scanline_clip(&bands) {
        return;
    }
    let corners = [[left, top], [right, top], [right, bottom], [left, bottom]].map(|[x, y]| inverse.apply([f64::from(x), f64::from(y)]));
    let span = |axis: usize, size: f64| {
        let (low, high) = corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), corner| (low.min(corner[axis]), high.max(corner[axis])));
        ((low / size).floor() as i64, (high / size).ceil() as i64)
    };
    let ((from_x, to_x), (from_y, to_y)) = (span(0, width), span(1, height));
    let (across, down) = ((to_x - from_x) as f64, (to_y - from_y) as f64);
    let rect = [(from_x as f64 * width) as f32, (from_y as f64 * height) as f32, (across * width) as f32, (down * height) as f32];
    draw.push_raster_pattern_affine(key, rect, [0.0, 0.0, across as f32, down as f32], opacity * paint.opacity.unwrap_or(1.0) as f32, tile_map.0.map(|value| value as f32));
    draw.end_clip();
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
