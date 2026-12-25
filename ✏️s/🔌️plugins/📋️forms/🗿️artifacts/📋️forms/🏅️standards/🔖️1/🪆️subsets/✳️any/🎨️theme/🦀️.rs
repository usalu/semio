//! 🎨️ Whether the chosen accent colour stays readable: the Rust twin of the renderer's theme scope, so authoring can say
//! that the shown colour differs from the chosen one.
//! @see https://www.w3.org/TR/WCAG22/#dfn-contrast-ratio

/// ⬜️ The light and dark page backgrounds of the palette.
pub const BACKGROUNDS: [&str; 2] = ["#f7f3e3", "#001117"];
pub const ACCENT_CONTRAST: f64 = 3.0;

fn luminance(hex: &str) -> Option<f64> {
    let channel = |at: usize| {
        let value = f64::from(u8::from_str_radix(hex.get(at..at + 2)?, 16).ok()?) / 255.0;
        Some(if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) })
    };
    Some(0.2126 * channel(1)? + 0.7152 * channel(3)? + 0.0722 * channel(5)?)
}

/// ➗️ The WCAG contrast ratio of two `#rrggbb` colours.
pub fn contrast(left: &str, right: &str) -> Option<f64> {
    let (left, right) = (luminance(left)?, luminance(right)?);
    Some((left.max(right) + 0.05) / (left.min(right) + 0.05))
}

/// 🔎️ Whether a renderer changes `accent` on `background` to reach 3:1.
pub fn adjusted(accent: &str, background: &str) -> bool {
    contrast(accent, background).is_some_and(|ratio| ratio < ACCENT_CONTRAST)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
