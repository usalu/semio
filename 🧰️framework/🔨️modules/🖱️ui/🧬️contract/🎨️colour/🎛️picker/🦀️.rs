//! 🎛️ One editing session of a colour picker, shared by every renderer: fields per model, hue kept for greys, the saturation and brightness area, the hue strip, typed text and keys; twin of `🟦️.ts`.

use super::spaces::{from_rgb, parse_colour, to_rgb, ColourModel, ColourRefusal};

/// 👣️ One arrow key on the area or the strip, in percent or degrees.
pub const PICKER_STEP: f64 = 1.0;
/// 🏃️ The same arrow with Shift, and Page keys on the area.
pub const PICKER_PAGE_STEP: f64 = 10.0;
/// 🏃️ Page keys on the hue strip, in degrees.
pub const PICKER_HUE_PAGE_STEP: f64 = 30.0;

/// 🎛️ The state of one open picker. Every model keeps its own field values, so what sRGB cannot determine (the hue of a grey, the inks of black) survives model switches.
#[derive(Clone, Debug, PartialEq)]
pub struct PickerSession {
    model: ColourModel,
    rgb: [f64; 3],
    fields: [Vec<f64>; 7],
    in_gamut: bool,
    alpha_dropped: Option<f64>,
}

fn slot(model: ColourModel) -> usize {
    ColourModel::ALL.iter().position(|entry| *entry == model).unwrap_or(0)
}

fn hued(model: ColourModel) -> bool {
    matches!(model, ColourModel::Hsl | ColourModel::Hsb | ColourModel::Hwb)
}

fn byte(channel: f64) -> u8 {
    (channel.clamp(0.0, 1.0) * 255.0).round() as u8
}

impl PickerSession {
    /// 🚪️ Opens on a typed colour (black when it is none) showing `model`.
    pub fn new(value: &str, model: ColourModel) -> Self {
        let mut session = Self { model, rgb: [0.0; 3], fields: ColourModel::ALL.map(|entry| from_rgb(entry, [0.0; 3], None)), in_gamut: true, alpha_dropped: None };
        let _ = session.set_text(value);
        session
    }

    pub fn model(&self) -> ColourModel {
        self.model
    }

    /// 🌈️ The shown sRGB in `0..=1`, clipped.
    pub fn rgb(&self) -> [f64; 3] {
        self.rgb
    }

    /// 🔢️ The stored value: `#rrggbb`, lower case.
    pub fn hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", byte(self.rgb[0]), byte(self.rgb[1]), byte(self.rgb[2]))
    }

    /// 🚧️ Whether the last edit named a colour inside sRGB; the out-of-gamut mark shows otherwise.
    pub fn in_gamut(&self) -> bool {
        self.in_gamut
    }

    /// 🫥️ The alpha below 1 that the last typed text carried: a picker says it was not applied and names the opacity field.
    pub fn alpha_dropped(&self) -> Option<f64> {
        self.alpha_dropped
    }

    /// 🎚️ The field values of the shown model.
    pub fn values(&self) -> &[f64] {
        &self.fields[slot(self.model)]
    }

    /// 🌈️ Hue, saturation and brightness: where the strip and the area draw their marks.
    pub fn hsb(&self) -> [f64; 3] {
        let values = &self.fields[slot(ColourModel::Hsb)];
        [values[0], values[1], values[2]]
    }

    /// 📍️ The area mark as fractions from the left and the top.
    pub fn area_position(&self) -> [f64; 2] {
        let [_, saturation, brightness] = self.hsb();
        [saturation / 100.0, 1.0 - brightness / 100.0]
    }

    pub fn set_model(&mut self, model: ColourModel) {
        self.model = model;
    }

    /// 🔄️ Follows the host's published value; the session's own value changes nothing, so kept hues survive the round trip.
    pub fn follow(&mut self, value: &str) {
        if value != self.hex() {
            let _ = self.set_text(value);
        }
    }

    /// 🎚️ One field of the shown model; `false` for an unknown field or a value that is not finite.
    pub fn set_field(&mut self, index: usize, value: f64) -> bool {
        let Some(field) = self.model.channels().get(index) else { return false };
        if !value.is_finite() {
            return false;
        }
        let mut values = self.values().to_vec();
        values[index] = if field.wrap { value.rem_euclid(field.maximum) } else { value.clamp(field.minimum, field.maximum) };
        let colour = to_rgb(self.model, &values);
        self.apply(self.model, values, colour.rgb, colour.in_gamut);
        true
    }

    /// 🌈️ Hue in degrees, saturation and brightness in percent.
    pub fn set_hsb(&mut self, hue: f64, saturation: f64, brightness: f64) {
        let finite = |value: f64| if value.is_finite() { value } else { 0.0 };
        let values = vec![finite(hue).rem_euclid(360.0), finite(saturation).clamp(0.0, 100.0), finite(brightness).clamp(0.0, 100.0)];
        let colour = to_rgb(ColourModel::Hsb, &values);
        self.apply(ColourModel::Hsb, values, colour.rgb, true);
    }

    /// 🖱️ A press in the area: fractions from the left and the top.
    pub fn set_area(&mut self, x: f64, y: f64) {
        self.set_hsb(self.hsb()[0], x * 100.0, (1.0 - y) * 100.0);
    }

    /// 🖱️ A press on the hue strip: the fraction along it, the far end staying below a full turn.
    pub fn set_hue_position(&mut self, position: f64) {
        let [_, saturation, brightness] = self.hsb();
        self.set_hsb(position.clamp(0.0, 1.0) * 359.0, saturation, brightness);
    }

    /// 📝️ Any notation of [`parse_colour`]; an alpha below 1 is not applied but reported by [`Self::alpha_dropped`]. A refusal changes nothing.
    pub fn set_text(&mut self, text: &str) -> Result<(), ColourRefusal> {
        let parsed = parse_colour(text)?;
        self.apply(parsed.model, parsed.values, parsed.rgb, parsed.in_gamut);
        self.alpha_dropped = (parsed.alpha < 1.0).then_some(parsed.alpha);
        Ok(())
    }

    /// 🎨️ A colour picked from a swatch, a harmony, a contrast fix or the screen.
    pub fn set_rgb(&mut self, rgb: [f64; 3]) {
        let rgb = rgb.map(|value| if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 });
        self.apply(ColourModel::Rgb, rgb.map(|value| value * 255.0).to_vec(), rgb, true);
    }

    fn apply(&mut self, source: ColourModel, values: Vec<f64>, rgb: [f64; 3], in_gamut: bool) {
        let hue = hued(source).then(|| values[0]);
        for model in ColourModel::ALL.into_iter().filter(|model| *model != source) {
            let mut previous = self.fields[slot(model)].clone();
            if let Some(hue) = hue.filter(|_| hued(model)) {
                previous[0] = hue;
            }
            self.fields[slot(model)] = from_rgb(model, rgb, Some(&previous));
        }
        self.fields[slot(source)] = values;
        (self.rgb, self.in_gamut, self.alpha_dropped) = (rgb, in_gamut, None);
    }

    /// ⌨️ Keys of the focused area: arrows move saturation and brightness, Shift and Page keys by ten, Home and End the saturation ends. `false` for a key the area does not take.
    pub fn area_key(&mut self, key: &str, shift: bool) -> bool {
        let [hue, saturation, brightness] = self.hsb();
        let step = if shift { PICKER_PAGE_STEP } else { PICKER_STEP };
        let (saturation, brightness) = match key {
            "ArrowLeft" => (saturation - step, brightness),
            "ArrowRight" => (saturation + step, brightness),
            "ArrowUp" => (saturation, brightness + step),
            "ArrowDown" => (saturation, brightness - step),
            "PageUp" => (saturation, brightness + PICKER_PAGE_STEP),
            "PageDown" => (saturation, brightness - PICKER_PAGE_STEP),
            "Home" => (0.0, brightness),
            "End" => (100.0, brightness),
            _ => return false,
        };
        self.set_hsb(hue, saturation, brightness);
        true
    }

    /// ⌨️ Keys of the focused hue strip; it stops at 0 and 359.
    pub fn hue_key(&mut self, key: &str, shift: bool) -> bool {
        let [hue, saturation, brightness] = self.hsb();
        let step = if shift { PICKER_PAGE_STEP } else { PICKER_STEP };
        let hue = match key {
            "ArrowLeft" | "ArrowDown" => hue - step,
            "ArrowRight" | "ArrowUp" => hue + step,
            "PageDown" => hue - PICKER_HUE_PAGE_STEP,
            "PageUp" => hue + PICKER_HUE_PAGE_STEP,
            "Home" => 0.0,
            "End" => 359.0,
            _ => return false,
        };
        self.set_hsb(hue.clamp(0.0, 359.0), saturation, brightness);
        true
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
