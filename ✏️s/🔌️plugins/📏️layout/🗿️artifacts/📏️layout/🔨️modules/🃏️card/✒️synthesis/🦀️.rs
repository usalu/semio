//! ✒️ Weight and slant synthesised from one regular face, shared by the text card and the story layout.

/// 🅱️ The offset, in ems, between the contour copies that thicken a regular face.
pub const EMBOLDEN: f64 = 0.03;
/// 📐️ The horizontal shear per unit above the baseline that slants an upright face.
pub const SLANT: f64 = 0.2;

/// 🔁️ Where each copy of a glyph's contours sits, in embolden offsets with y pointing down.
pub fn weight_offsets(bold: bool) -> &'static [[f64; 2]] {
    if bold { &[[0.0, 0.0], [1.0, 0.0], [0.0, -1.0], [1.0, -1.0]] } else { &[[0.0, 0.0]] }
}
