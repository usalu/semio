//! 🎚️ Straight alpha from the premultiplied pixels of a rasterizer.

/// ➗️ Divides every colour channel by its alpha in place.
pub fn unpremultiply_rgba(pixels: &mut [u8]) {
    for rgba in pixels.chunks_exact_mut(4) {
        let alpha = u32::from(rgba[3]);
        for channel in &mut rgba[..3] {
            *channel = if alpha == 0 { 0 } else { ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8 };
        }
    }
}
