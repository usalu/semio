//! 🧶️ Pattern fill: the pattern repeats over the whole image from `offset`, each of its pixels `scale` pixels wide, and is
//! laid over what is selected. The phase follows image coordinates, so a pixel reads only itself and the pattern: the
//! neighbourhood is zero, tiles are independent and meet without seams.

use semio_framework_pixels::editing::source_over;
use semio_framework_pixels::RasterImage;
use semio_framework_pixels_tiles::Rect;

/// ↔️ The longest pattern side.
pub const MAXIMUM_PATTERN_SIDE: u32 = 512;
/// 🔍️ The largest whole-number magnification.
pub const MAXIMUM_SCALE: u32 = 16;

/// 🎯️ What the fill paints: the layer's own pixels, or the coverage of its mask, where the grey of the pattern is the
/// coverage laid down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Pixels,
    Mask,
}

/// ⛔️ Why a pattern cannot be filled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternError {
    /// 🖼️ A pattern side outside 1 to 512, or pixels that do not match its extent.
    Pattern,
    /// 🎚️ A scale outside 1 to 16 or an opacity outside 0 to 1.
    Setting,
    /// 🧮️ A window or its selection does not match its rectangle.
    Samples,
}

/// 🧵️ A pattern placed on an image.
pub struct PatternFill {
    pattern: RasterImage,
    scale: u32,
    offset: [i32; 2],
    opacity: f64,
    target: Target,
}

impl PatternFill {
    pub fn new(pattern: RasterImage, scale: u32, offset: [i32; 2], opacity: f64, target: Target) -> Result<Self, PatternError> {
        let side = 1..=MAXIMUM_PATTERN_SIDE;
        if !side.contains(&pattern.width) || !side.contains(&pattern.height) || pattern.pixels.len() != pattern.width as usize * pattern.height as usize * 4 {
            return Err(PatternError::Pattern);
        }
        if !(1..=MAXIMUM_SCALE).contains(&scale) || !(0.0..=1.0).contains(&opacity) {
            return Err(PatternError::Setting);
        }
        Ok(Self { pattern, scale, offset, opacity, target })
    }

    /// 📍️ The pattern pixel over the image pixel `x, y`.
    pub fn sample(&self, x: u32, y: u32) -> [u8; 4] {
        let along = |at: u32, origin: i32, side: u32| (i64::from(at) - i64::from(origin)).div_euclid(i64::from(self.scale)).rem_euclid(i64::from(side)) as usize;
        let at = (along(y, self.offset[1], self.pattern.height) * self.pattern.width as usize + along(x, self.offset[0], self.pattern.width)) * 4;
        [self.pattern.pixels[at], self.pattern.pixels[at + 1], self.pattern.pixels[at + 2], self.pattern.pixels[at + 3]]
    }

    /// 🧭️ The tiles the fill can change: those of the selection's bounds, or of the whole image without a selection.
    pub fn touched_tiles(bounds: Option<Rect>, width: u32, height: u32) -> Vec<Rect> {
        semio_framework_pixels_tile_cover::tiles([bounds.unwrap_or(Rect { x: 0, y: 0, width, height })], width, height)
    }

    /// 🎨️ Fills `window`, the RGBA8 pixels of `rect`, limited by the selection coverage of the same rectangle; answers
    /// whether a byte changed.
    pub fn paint(&self, window: &mut [u8], rect: Rect, selection: Option<&[u8]>) -> Result<bool, PatternError> {
        let pixels = rect.width as usize * rect.height as usize;
        if window.len() != pixels * 4 || selection.is_some_and(|selection| selection.len() != pixels) {
            return Err(PatternError::Samples);
        }
        let mut changed = false;
        for (at, pixel) in window.chunks_exact_mut(4).enumerate() {
            let source = self.sample(rect.x + at as u32 % rect.width, rect.y + at as u32 / rect.width);
            let amount = f64::from(selection.map_or(255, |selection| selection[at])) / 255.0 * self.opacity;
            if amount <= 0.0 || source[3] == 0 {
                continue;
            }
            let before = [pixel[0], pixel[1], pixel[2], pixel[3]];
            let after = match self.target {
                Target::Pixels => source_over(before, source, amount),
                Target::Mask => {
                    let grey = (2126 * u32::from(source[0]) + 7152 * u32::from(source[1]) + 722 * u32::from(source[2]) + 5000) / 10_000;
                    let weight = f64::from(source[3]) / 255.0 * amount;
                    let alpha = (f64::from(before[3]) + (f64::from(grey) - f64::from(before[3])) * weight).clamp(0.0, 255.0).round() as u8;
                    [before[0], before[1], before[2], alpha]
                }
            };
            changed |= after != before;
            pixel.copy_from_slice(&after);
        }
        Ok(changed)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
