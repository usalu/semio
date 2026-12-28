//! 🧊 Viewport geometry for fixed and scrolling table columns.

/// ↔️ Returns a fixed column's absolute text origin and the clip for its band.
pub fn column_frame(left: f32, width: f32, index: usize, fixed: usize, track: f32, inset: f32, rtl: bool) -> (Option<f32>, [f32; 2]) {
    let right = left + width.max(0.0);
    let fixed_width = (fixed as f32 * track).clamp(0.0, width.max(0.0));
    let in_fixed = index < fixed;
    let position = in_fixed.then(|| if rtl { right - (index + 1) as f32 * track + inset } else { left + index as f32 * track + inset });
    let clip = match (in_fixed, rtl) {
        (true, false) => [left, left + fixed_width],
        (false, false) => [left + fixed_width, right],
        (true, true) => [right - fixed_width, right],
        (false, true) => [left, right - fixed_width],
    };
    (position, clip)
}
