//! 🎚️ The six image adjustment sliders as an ordered list of the integer effects, so the canvas and every export derive the
//! same pixels. Twin of `🟦️.ts`.

use crate::{Channel, Effect};

/// 🧾️ The stored record; all zero and not inverted is neutral.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageAdjustments {
    pub brightness: i32,
    pub contrast: i32,
    pub saturation: i32,
    pub hue: i32,
    pub warmth: i32,
    pub invert: bool,
}

/// 🚫️ The first slider outside its range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdjustmentRefusal(pub &'static str);

/// ✅️ `brightness`, `contrast`, `saturation` and `warmth` lie in −100..100, `hue` in −180..180.
pub fn check_adjustments(adjust: &ImageAdjustments) -> Result<(), AdjustmentRefusal> {
    let fields = [("brightness", adjust.brightness, 100_i32), ("contrast", adjust.contrast, 100), ("saturation", adjust.saturation, 100), ("hue", adjust.hue, 180), ("warmth", adjust.warmth, 100)];
    fields.into_iter().find(|(_, value, limit)| !(-limit..=*limit).contains(value)).map_or(Ok(()), |(name, ..)| Err(AdjustmentRefusal(name)))
}

fn curve(points: [[u8; 2]; 2]) -> Effect {
    Effect::Curves { channel: Channel::Rgb, points: points.to_vec() }
}

/// 🪜️ The effects in application order: brightness, contrast, hue and saturation, warmth, inversion. A neutral slider adds
/// nothing. Brightness shifts by whole levels; contrast stretches or compresses the range about its middle.
pub fn adjustment_effects(adjust: &ImageAdjustments) -> Result<Vec<Effect>, AdjustmentRefusal> {
    check_adjustments(adjust)?;
    let mut effects = Vec::new();
    let shift = adjust.brightness.unsigned_abs() as u8;
    if adjust.brightness > 0 {
        effects.push(curve([[0, shift], [255 - shift, 255]]));
    } else if adjust.brightness < 0 {
        effects.push(curve([[shift, 0], [255, 255 - shift]]));
    }
    let edge = ((adjust.contrast.unsigned_abs() * 127 + 50) / 100) as u8;
    if adjust.contrast > 0 {
        effects.push(curve([[edge, 0], [255 - edge, 255]]));
    } else if adjust.contrast < 0 {
        effects.push(curve([[0, edge], [255, 255 - edge]]));
    }
    if adjust.hue != 0 || adjust.saturation != 0 {
        effects.push(Effect::HueSaturation { hue: adjust.hue, saturation: adjust.saturation, lightness: 0 });
    }
    if adjust.warmth != 0 {
        let amount = adjust.warmth.signum() * ((adjust.warmth.abs() + 1) / 2);
        effects.push(Effect::ColorBalance { shadows: [0; 3], midtones: [amount, 0, -amount], highlights: [0; 3], preserve_luminosity: true });
    }
    if adjust.invert {
        effects.push(curve([[0, 255], [255, 0]]));
    }
    Ok(effects)
}

/// 🔑️ The part of a derived-pixel cache key that names the adjustments, empty for neutral ones. The version changes with the
/// mapping above.
pub fn adjustment_cache_key(adjust: &ImageAdjustments) -> String {
    if *adjust == ImageAdjustments::default() {
        return String::new();
    }
    let ImageAdjustments { brightness, contrast, saturation, hue, warmth, invert } = *adjust;
    format!("adjust1:{brightness},{contrast},{saturation},{hue},{warmth},{}", u8::from(invert))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
