//! 🧊 Viewport-relative origins for fixed editable table cells.

/// ↔️ Returns the horizontal correction that anchors one fixed child to the viewport.
pub(super) fn fixed_child_shift(frame_left: f32, frame_width: f32, row_width: f32, child_x: f32, child_origin: f32, index: usize, track: f32, rtl: bool) -> f32 {
    let logical = if rtl { row_width - (index + 1) as f32 * track } else { index as f32 * track };
    let inset = child_x - logical;
    let target = if rtl { frame_left + frame_width - (index + 1) as f32 * track + inset } else { frame_left + index as f32 * track + inset };
    target - (child_origin + child_x)
}
