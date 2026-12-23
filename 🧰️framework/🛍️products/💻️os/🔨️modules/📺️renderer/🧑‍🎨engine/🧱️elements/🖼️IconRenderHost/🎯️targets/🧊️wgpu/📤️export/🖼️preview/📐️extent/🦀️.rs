//! 📐️ Preview texture extents under a straight-alpha RGBA byte budget.

const MAX_RASTER_EXTENT: f64 = 4096.0;
const RGBA_BYTES_PER_PIXEL: usize = 4;
const ROUNDING_SLACK: f64 = 1.0e-3;

/// 📏️ Texture pixels of a drawing fitted into a pane's device pixels, with the one scale both axes use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreviewExtent {
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

pub fn preview_extent(width: f32, height: f32, pane: (u32, u32), byte_budget: usize) -> Option<PreviewExtent> {
    let pixel_budget = byte_budget / RGBA_BYTES_PER_PIXEL;
    if pixel_budget == 0 {
        return None;
    }
    let [width, height] = [width, height].map(f64::from);
    let long_edge = width.max(height);
    let scale = (f64::from(pane.0.max(1)) / width)
        .min(f64::from(pane.1.max(1)) / height)
        .min(MAX_RASTER_EXTENT / long_edge)
        .min((pixel_budget as f64 / (width * height)).sqrt())
        .min(pixel_budget as f64 / long_edge);
    let columns = ((width * scale + ROUNDING_SLACK).floor() as usize).max(1).min(pixel_budget);
    let rows = ((height * scale + ROUNDING_SLACK).floor() as usize).max(1).min(pixel_budget / columns);
    Some(PreviewExtent { width: columns as u32, height: rows as u32, scale })
}
