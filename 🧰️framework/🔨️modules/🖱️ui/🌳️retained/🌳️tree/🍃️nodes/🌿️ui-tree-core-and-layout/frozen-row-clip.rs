//! 🧊 Viewport clipping alongside a fixed row band.

/// ✂️ Returns the scrolling span on the appropriate side of the fixed band.
pub(super) fn scrolling_span(top: f32, bottom: f32, band_top: f32, band_bottom: f32, reversed: bool) -> (f32, f32) {
    if reversed { (top, band_top.clamp(top, bottom)) } else { (band_bottom.clamp(top, bottom), bottom) }
}
