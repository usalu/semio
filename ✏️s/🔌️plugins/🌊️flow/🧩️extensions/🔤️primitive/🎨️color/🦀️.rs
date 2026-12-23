//! 🎨️ Colour operators over sRGB components from 0 to 1.
//! @see https://www.w3.org/TR/css-color-4/#the-hsl-notation
//! @see https://www.w3.org/TR/WCAG21/#dfn-contrast-ratio

use super::declaration::{declare, invalid, number_default, port, tagged, text_default};
use flow_extension_sdk::authoring::{number, outputs, read_number, read_text, text};
use neural_engine::{Atom, ChannelSpec, Dictionary, EvalError, Registry, Value};

/// 🌈️ Red, green, blue and alpha from 0 to 1.
type Rgba = [f64; 4];

const COMPONENTS: [&str; 4] = ["red", "green", "blue", "alpha"];

fn color(value: Rgba) -> Value {
    tagged("color", [("red", Atom::Decimal(value[0])), ("green", Atom::Decimal(value[1])), ("blue", Atom::Decimal(value[2])), ("alpha", Atom::Decimal(value[3]))])
}

fn read_color(input: &Dictionary, key: &str) -> Result<Rgba, EvalError> {
    let refusal = || invalid(format!("{key} expects a color"));
    let value = input.get(key).filter(|value| !value.is_null()).ok_or_else(|| EvalError::MissingInput(key.into()))?;
    let dictionary = value.as_dictionary().filter(|dictionary| dictionary.schema() == Some("color")).ok_or_else(refusal)?;
    let mut rgba = [0.0; 4];
    for (slot, component) in rgba.iter_mut().zip(COMPONENTS) {
        *slot = dictionary.get(component).and_then(Value::as_atom).and_then(Atom::as_f64).filter(|number| (0.0..=1.0).contains(number)).ok_or_else(refusal)?;
    }
    Ok(rgba)
}

fn read_unit(input: &Dictionary, key: &str) -> Result<f64, EvalError> {
    let value = read_number(input, key)?;
    if (0.0..=1.0).contains(&value) { Ok(value) } else { Err(invalid(format!("{key} must be between 0 and 1"))) }
}

fn from_hsl(hue: f64, saturation: f64, lightness: f64, alpha: f64) -> Rgba {
    let amplitude = saturation * lightness.min(1.0 - lightness);
    let channel = |offset: f64| {
        let k = (offset + hue.rem_euclid(360.0) / 30.0).rem_euclid(12.0);
        (lightness - amplitude * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)).clamp(0.0, 1.0)
    };
    [channel(0.0), channel(8.0), channel(4.0), alpha]
}

fn to_hsl([red, green, blue, _]: Rgba) -> (f64, f64, f64) {
    let (high, low) = (red.max(green).max(blue), red.min(green).min(blue));
    let (chroma, lightness) = (high - low, (high + low) / 2.0);
    if chroma == 0.0 { return (0.0, 0.0, lightness); }
    let sector = if high == red { ((green - blue) / chroma).rem_euclid(6.0) } else if high == green { (blue - red) / chroma + 2.0 } else { (red - green) / chroma + 4.0 };
    (sector * 60.0, (chroma / (1.0 - (2.0 * lightness - 1.0).abs())).clamp(0.0, 1.0), lightness)
}

fn to_byte(component: f64) -> u8 {
    (component * 255.0).round() as u8
}

/// #️⃣ Writes a colour as `#rrggbb`, with `aa` only when it is not opaque.
pub(crate) fn to_hex(rgba: Rgba) -> String {
    let [red, green, blue, alpha] = rgba.map(to_byte);
    if alpha == 255 { format!("#{red:02x}{green:02x}{blue:02x}") } else { format!("#{red:02x}{green:02x}{blue:02x}{alpha:02x}") }
}

/// 🎨️ Reads a colour and writes it as hex text.
pub(crate) fn hex_of(input: &Dictionary, key: &str) -> Result<String, EvalError> {
    read_color(input, key).map(to_hex)
}

fn from_hex(raw: &str) -> Option<Rgba> {
    let digits = raw.trim();
    let digits = digits.strip_prefix('#').unwrap_or(digits).as_bytes();
    let nibbles: Vec<u8> = digits.iter().take(9).map(|byte| (*byte as char).to_digit(16).map(|digit| digit as u8)).collect::<Option<_>>()?;
    let bytes: Vec<u8> = match nibbles.len() {
        3 | 4 => nibbles.iter().map(|nibble| nibble * 17).collect(),
        6 | 8 => nibbles.chunks(2).map(|pair| pair[0] * 16 + pair[1]).collect(),
        _ => return None,
    };
    let mut rgba = [1.0; 4];
    for (slot, byte) in rgba.iter_mut().zip(bytes) { *slot = f64::from(byte) / 255.0; }
    Some(rgba)
}

fn luminance([red, green, blue, _]: Rgba) -> f64 {
    let linear = |component: f64| if component <= 0.04045 { component / 12.92 } else { ((component + 0.055) / 1.055).powf(2.4) };
    0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
}

fn contrast(foreground: Rgba, background: Rgba) -> Result<f64, EvalError> {
    if background[3] < 1.0 { return Err(invalid("background must be opaque")); }
    let mut seen = foreground;
    for index in 0..3 { seen[index] = foreground[index] * foreground[3] + background[index] * (1.0 - foreground[3]); }
    let (first, second) = (luminance(seen), luminance(background));
    Ok((first.max(second) + 0.05) / (first.min(second) + 0.05))
}

flow_extension_sdk::immediate_operator!(
    /// 🎨️ Builds a colour from red, green, blue and alpha.
    FromRgba, |input| {
        let rgba = [read_unit(input, "red")?, read_unit(input, "green")?, read_unit(input, "blue")?, read_unit(input, "alpha")?];
        Ok(outputs([("color", color(rgba))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🌈️ Builds a colour from hue, saturation and lightness.
    FromHsl, |input| {
        let (hue, saturation, lightness, alpha) = (read_number(input, "hue")?, read_unit(input, "saturation")?, read_unit(input, "lightness")?, read_unit(input, "alpha")?);
        Ok(outputs([("color", color(from_hsl(hue, saturation, lightness, alpha)))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// #️⃣ Builds a colour from a hex text.
    FromHex, |input| {
        let rgba = from_hex(read_text(input, "hex")?).ok_or_else(|| invalid("hex expects #rgb, #rgba, #rrggbb or #rrggbbaa"))?;
        Ok(outputs([("color", color(rgba))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🧩️ Takes a colour apart.
    Parts, |input| {
        let rgba = read_color(input, "color")?;
        let (hue, saturation, lightness) = to_hsl(rgba);
        let parts = [number(rgba[0])?, number(rgba[1])?, number(rgba[2])?, number(rgba[3])?, number(hue)?, number(saturation)?, number(lightness)?];
        let [red, green, blue, alpha, hue, saturation, lightness] = parts;
        Ok(outputs([("red", red), ("green", green), ("blue", blue), ("alpha", alpha), ("hue", hue), ("saturation", saturation), ("lightness", lightness), ("hex", text(to_hex(rgba)))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🖌️ Blends two colours component by component.
    Mix, |input| {
        let (first, second, weight) = (read_color(input, "first")?, read_color(input, "second")?, read_unit(input, "weight")?);
        let mut mixed = first;
        for (slot, target) in mixed.iter_mut().zip(second) { *slot = (*slot + (target - *slot) * weight).clamp(0.0, 1.0); }
        Ok(outputs([("mixed", color(mixed))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🔆️ Raises the HSL lightness of a colour; a negative amount darkens it.
    Lighten, |input| {
        let (rgba, amount) = (read_color(input, "color")?, read_number(input, "amount")?);
        if !(-1.0..=1.0).contains(&amount) { return Err(invalid("amount must be between -1 and 1")); }
        let (hue, saturation, lightness) = to_hsl(rgba);
        Ok(outputs([("lightened", color(from_hsl(hue, saturation, (lightness + amount).clamp(0.0, 1.0), rgba[3])))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🌓️ Computes the WCAG contrast ratio of a text colour on a background.
    ContrastRatio, |input| {
        let ratio = number(contrast(read_color(input, "foreground")?, read_color(input, "background")?)?)?;
        Ok(outputs([("ratio", ratio)]))
    }
);

/// 📦️ Registers the colour operators.
pub(crate) fn register(registry: &mut Registry) {
    let unit = |names: [&str; 4], default: f64| -> ChannelSpec { port(names, &["number"]).with_default(number_default(default)) };
    let input = |names: [&str; 4], default: Rgba| -> ChannelSpec { port(names, &["color"]).with_default(color(default)) };
    let output = |names: [&str; 4]| port(names, &["color"]);
    let made = || output(["C", "Col", "color", "Color"]);
    let alpha = || unit(["A", "Alph", "alpha", "Alpha"], 1.0);
    let (black, white) = ([0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]);
    declare(registry, ["primitive.color", "Color", "Col", "🎨️", "Color", "A color from red, green, blue and alpha"], vec![unit(["R", "Red", "red", "Red"], 0.0), unit(["G", "Grn", "green", "Green"], 0.0), unit(["B", "Blu", "blue", "Blue"], 0.0), alpha()], vec![made()], FromRgba);
    declare(registry, ["primitive.colorFromHsl", "HSL Color", "HSL", "🌈️", "Color", "A color from hue, saturation and lightness"], vec![unit(["H", "Hue", "hue", "Hue"], 0.0), unit(["S", "Sat", "saturation", "Saturation"], 1.0), unit(["L", "Lght", "lightness", "Lightness"], 0.5), alpha()], vec![made()], FromHsl);
    declare(registry, ["primitive.colorFromHex", "Hex Color", "Hex", "#️⃣", "Color", "A color from a hex text"], vec![port(["HX", "Hex", "hex", "Hex text"], &["text"]).with_default(text_default("#000000"))], vec![made()], FromHex);
    let part = |names: [&str; 4]| port(names, &["number"]);
    declare(registry, ["primitive.colorParts", "Color Parts", "ColP", "🧩️", "Color", "The components of a color"], vec![input(["C", "Col", "color", "Color"], black)], vec![part(["R", "Red", "red", "Red"]), part(["G", "Grn", "green", "Green"]), part(["B", "Blu", "blue", "Blue"]), part(["A", "Alph", "alpha", "Alpha"]), part(["H", "Hue", "hue", "Hue"]), part(["S", "Sat", "saturation", "Saturation"]), part(["L", "Lght", "lightness", "Lightness"]), port(["HX", "Hex", "hex", "Hex text"], &["text"])], Parts);
    declare(registry, ["primitive.mixColor", "Mix Colors", "Mix", "🖌️", "Color", "Blends two colors"], vec![input(["1", "1st", "first", "First color"], black), input(["2", "2nd", "second", "Second color"], white), unit(["W", "Wght", "weight", "Weight of the second"], 0.5)], vec![output(["M", "Mix", "mixed", "Mixed color"])], Mix);
    declare(registry, ["primitive.lighten", "Lighten", "Lite", "🔆️", "Color", "Makes a color lighter or darker"], vec![input(["C", "Col", "color", "Color"], black), unit(["N", "Amt", "amount", "Amount"], 0.1)], vec![output(["LI", "Lit", "lightened", "Lightened color"])], Lighten);
    declare(registry, ["primitive.contrastRatio", "Contrast Ratio", "Ctr", "🌓️", "Color", "WCAG contrast between two colors"], vec![input(["F", "Fg", "foreground", "Foreground"], black), input(["BG", "Bg", "background", "Background"], white)], vec![port(["R", "Rat", "ratio", "Contrast ratio"], &["number"])], ContrastRatio);
}
