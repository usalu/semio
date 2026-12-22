//! 🖋️ Rust twin of `🖋️ink/🟦️.ts`: keeps a semantic canvas ink legible on the canvas surface. Both replay the shared corpus
//! `🧫️fixtures/🖋️ink` (`🧪️tests/🖋️ink`).

/// 📖️ WCAG 2.2 level AA text contrast ([1.4.3](https://www.w3.org/TR/WCAG22/#contrast-minimum)).
pub const CONTRAST_FLOOR: f64 = 4.5;
const MIX_STEPS: u32 = 16;

fn luminance(color: [u8; 3]) -> f64 {
    let [r, g, b] = color.map(|channel| {
        let value = f64::from(channel) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// ➗️ The WCAG 2.2 [contrast ratio](https://www.w3.org/TR/WCAG22/#dfn-contrast-ratio) of two sRGB colours.
pub fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (first, second) = (luminance(a), luminance(b));
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

/// 🔦️ `ink` while it reaches [`CONTRAST_FLOOR`] on `surface`, else the first of sixteen mixes toward black or white (whichever
/// contrasts the surface more) that does.
pub fn legible_ink(ink: [u8; 3], surface: [u8; 3]) -> [u8; 3] {
    let pole = if contrast_ratio([0; 3], surface) >= contrast_ratio([255; 3], surface) { [0; 3] } else { [255; 3] };
    (0..MIX_STEPS)
        .map(|step| std::array::from_fn(|channel| (f64::from(ink[channel]) + (f64::from(pole[channel]) - f64::from(ink[channel])) * f64::from(step) / f64::from(MIX_STEPS)).round() as u8))
        .find(|candidate| contrast_ratio(*candidate, surface) >= CONTRAST_FLOOR)
        .unwrap_or(pole)
}

#[cfg(test)]
#[path = "../🧪️tests/🖋️ink/🦀️.rs"]
mod tests;
