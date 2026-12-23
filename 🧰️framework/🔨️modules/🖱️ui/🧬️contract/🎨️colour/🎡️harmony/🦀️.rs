//! 🎡️ Colour harmonies over a chosen hue model; twin of `🟦️.ts`.

use super::spaces::{from_rgb, to_rgb, ColourModel, GamutColour};

/// 🎡️ How many colours a monochromatic set has.
pub const MONOCHROMATIC_STEPS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harmony {
    Complementary,
    Analogous,
    Triadic,
    SplitComplementary,
    Tetradic,
    Monochromatic,
}

/// 🧭️ The model whose hue is turned: HSL, or the perceptual OKLCH.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HueModel {
    Hsl,
    Oklch,
}

impl Harmony {
    /// 🧭️ The hue offsets in degrees after the base colour.
    pub fn offsets(self) -> &'static [f64] {
        match self {
            Self::Complementary => &[180.0],
            Self::Analogous => &[-30.0, 30.0],
            Self::Triadic => &[120.0, 240.0],
            Self::SplitComplementary => &[150.0, 210.0],
            Self::Tetradic => &[90.0, 180.0, 270.0],
            Self::Monochromatic => &[],
        }
    }
}

/// 🎨️ The base colour first, then the turned hues; a monochromatic set instead steps the lightness by a fifth, wrapping at 1. Colours outside sRGB are clipped and flagged.
pub fn harmony(kind: Harmony, model: HueModel, rgb: [f64; 3]) -> Vec<GamutColour> {
    let (space, hue, lightness, full) = match model {
        HueModel::Hsl => (ColourModel::Hsl, 0, 2, 100.0),
        HueModel::Oklch => (ColourModel::Oklch, 2, 0, 1.0),
    };
    let base = from_rgb(space, rgb, None);
    let turned = |index: usize, value: f64| {
        let mut values = base.clone();
        values[index] = value;
        to_rgb(space, &values)
    };
    let mut colours = vec![GamutColour { rgb: rgb.map(|value| value.clamp(0.0, 1.0)), in_gamut: true }];
    if kind == Harmony::Monochromatic {
        colours.extend((1..MONOCHROMATIC_STEPS).map(|step| turned(lightness, (base[lightness] / full + step as f64 / MONOCHROMATIC_STEPS as f64) % 1.0 * full)));
    } else {
        colours.extend(kind.offsets().iter().map(|offset| turned(hue, base[hue] + offset)));
    }
    colours
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
