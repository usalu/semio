//! 🧊 Horizontal clipping shared by table headings and read-only cells.

/// 📐 Returns the fixed text origin and the visible band containing this column.
pub fn column_frame(left: f32, width: f32, position: usize, fixed: usize, pitch: f32, gap: f32, rtl: bool) -> (Option<f32>, [f32; 2]) {
    let right = left + width.max(0.);
    let band = (fixed as f32 * pitch).min(right - left);
    let edge = if rtl { right - band } else { left + band };
    let pinned = position < fixed;
    let x = pinned.then(|| if rtl { right - (position + 1) as f32 * pitch + gap } else { left + position as f32 * pitch + gap });
    (x, if pinned == rtl { [edge, right] } else { [left, edge] })
}
