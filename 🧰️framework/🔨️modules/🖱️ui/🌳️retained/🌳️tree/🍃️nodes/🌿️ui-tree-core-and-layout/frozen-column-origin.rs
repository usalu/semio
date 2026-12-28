//! 🧊 Editable cells retain the same inset as their heading while the row scrolls.

pub(super) fn fixed_child_shift(left: f32, width: f32, row_width: f32, origin: f32, rtl: bool) -> f32 {
    left - origin + if rtl { width - row_width } else { 0. }
}
