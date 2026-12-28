//! 🧊 Scrolling rows cannot paint or receive hits across the fixed band.

pub(super) fn scrolling_span(top: f32, bottom: f32, fixed_top: f32, fixed_bottom: f32, reversed: bool) -> (f32, f32) {
    let bottom = bottom.max(top);
    if reversed { (top, fixed_top.clamp(top, bottom)) } else { (fixed_bottom.clamp(top, bottom), bottom) }
}
