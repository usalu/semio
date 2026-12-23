//! ♿️ WCAG 2.2 contrast: <https://www.w3.org/TR/WCAG22/#dfn-contrast-ratio>; twin of `🟦️.ts`.

use super::spaces::{from_rgb, linear_channel, to_rgb, ColourModel};

const LIGHTNESS_STEPS: u32 = 1000;

/// 💡️ Relative luminance of an opaque sRGB colour.
pub fn relative_luminance(rgb: [f64; 3]) -> f64 {
    let [r, g, b] = rgb.map(|value| linear_channel(value.clamp(0.0, 1.0)));
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// 🪟️ `over` (straight alpha) painted on the opaque `under`, blended in encoded sRGB as browsers do.
pub fn composite_colour(over: [f64; 4], under: [f64; 3]) -> [f64; 3] {
    let alpha = over[3].clamp(0.0, 1.0);
    [0, 1, 2].map(|index: usize| over[index] * alpha + under[index] * (1.0 - alpha))
}

/// ⚖️ The ratio 1 to 21 of a possibly translucent foreground on an opaque background.
pub fn contrast_ratio(foreground: [f64; 4], background: [f64; 3]) -> f64 {
    let first = relative_luminance(composite_colour(foreground, background));
    let second = relative_luminance(background);
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

/// ✅️ Success criteria 1.4.3, 1.4.6 and 1.4.11; WCAG has no AAA level for graphics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContrastVerdicts {
    pub aa_normal: bool,
    pub aa_large: bool,
    pub aa_graphics: bool,
    pub aaa_normal: bool,
    pub aaa_large: bool,
}

/// ✅️ The verdicts of an unrounded ratio.
pub fn contrast_verdicts(ratio: f64) -> ContrastVerdicts {
    ContrastVerdicts { aa_normal: ratio >= 4.5, aa_large: ratio >= 3.0, aa_graphics: ratio >= 3.0, aaa_normal: ratio >= 7.0, aaa_large: ratio >= 4.5 }
}

/// 🔦️ A foreground that reaches a wanted ratio: its sRGB, OKLCH lightness and the ratio it has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightnessFix {
    pub rgb: [f64; 3],
    pub lightness: f64,
    pub ratio: f64,
}

/// 🎯️ The 8-bit colour at an OKLCH lightness: hue kept, chroma kept as far as sRGB holds it there.
fn at_lightness(lightness: f64, chroma: f64, hue: f64) -> [f64; 3] {
    let mut fit = to_rgb(ColourModel::Oklch, &[lightness, chroma, hue]);
    if !fit.in_gamut {
        let (mut low, mut high) = (0.0, chroma);
        for _ in 0..20 {
            let middle = (low + high) / 2.0;
            if to_rgb(ColourModel::Oklch, &[lightness, middle, hue]).in_gamut { low = middle } else { high = middle }
        }
        fit = to_rgb(ColourModel::Oklch, &[lightness, low, hue]);
    }
    fit.rgb.map(|value| (value * 255.0).round() / 255.0)
}

/// 🎯️ The foreground with the smallest OKLCH lightness change that reaches `ratio` (the unchanged colour when it already does), as an 8-bit colour so the answer still passes as hex; `None` when no lightness does or the ratio is outside 1 to 21.
pub fn nearest_lightness(foreground: [f64; 4], background: [f64; 3], ratio: f64) -> Option<LightnessFix> {
    if !(1.0..=21.0).contains(&ratio) {
        return None;
    }
    let rgb = [foreground[0], foreground[1], foreground[2]];
    let [start, chroma, hue]: [f64; 3] = from_rgb(ColourModel::Oklch, rgb, None).try_into().ok()?;
    let current = contrast_ratio(foreground, background);
    if current >= ratio {
        return Some(LightnessFix { rgb, lightness: start, ratio: current });
    }
    let fix = |lightness: f64| {
        let rgb = at_lightness(lightness, chroma, hue);
        let found = contrast_ratio([rgb[0], rgb[1], rgb[2], foreground[3]], background);
        (found >= ratio).then(|| LightnessFix { rgb, lightness: from_rgb(ColourModel::Oklch, rgb, None)[0], ratio: found })
    };
    for step in 1..=LIGHTNESS_STEPS {
        let distance = f64::from(step) / f64::from(LIGHTNESS_STEPS);
        let previous = f64::from(step - 1) / f64::from(LIGHTNESS_STEPS);
        let found = [-1.0, 1.0].into_iter().filter_map(|side: f64| {
            let inner = (start + side * previous).clamp(0.0, 1.0);
            let outer = (start + side * distance).clamp(0.0, 1.0);
            if inner == outer {
                return None;
            }
            let mut best = fix(outer)?;
            let (mut fails, mut passes) = (inner, outer);
            for _ in 0..20 {
                let middle = (fails + passes) / 2.0;
                match fix(middle) {
                    Some(closer) => (best, passes) = (closer, middle),
                    None => fails = middle,
                }
            }
            Some(best)
        });
        let nearest = found.min_by(|a, b| (a.lightness - start).abs().total_cmp(&(b.lightness - start).abs()).then(b.ratio.total_cmp(&a.ratio)));
        if nearest.is_some() {
            return nearest;
        }
    }
    None
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
