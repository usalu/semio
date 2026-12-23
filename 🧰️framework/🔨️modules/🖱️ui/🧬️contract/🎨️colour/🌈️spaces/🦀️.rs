//! 🌈️ Colour models over sRGB in `0..=1`: channel tables, conversions, typed text and gamut; twin of `🟦️.ts`.
//! Formulas and matrices: <https://www.w3.org/TR/css-color-4/#color-conversion-code>.

/// 📏️ The longest typed colour that is read.
pub const COLOUR_TEXT_LIMIT: usize = 128;
/// 🚧️ A colour is in gamut when clipping moves no channel further than half an 8-bit step.
pub const GAMUT_TOLERANCE: f64 = 0.5 / 255.0;
const GREY: f64 = 1e-9;

/// 🌈️ A colour model. CMYK is the naive device formula `1 - (1 - ink)(1 - black)`: it is not colour managed and no print profile is applied. Lab is CIE Lab under D50 as CSS `lab()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColourModel {
    Rgb,
    Hsl,
    Hsb,
    Hwb,
    Cmyk,
    Lab,
    Oklch,
}

/// 🎚️ One field of a model: its value range, step, printed decimals and whether it wraps (a hue).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColourChannel {
    pub id: &'static str,
    pub minimum: f64,
    pub maximum: f64,
    pub step: f64,
    pub decimals: u8,
    pub wrap: bool,
}

const fn channel(id: &'static str, minimum: f64, maximum: f64, step: f64, decimals: u8) -> ColourChannel {
    ColourChannel { id, minimum, maximum, step, decimals, wrap: false }
}

const fn hue(decimals: u8) -> ColourChannel {
    ColourChannel { id: "h", minimum: 0.0, maximum: 360.0, step: 1.0, decimals, wrap: true }
}

const RGB: [ColourChannel; 3] = [channel("r", 0.0, 255.0, 1.0, 0), channel("g", 0.0, 255.0, 1.0, 0), channel("b", 0.0, 255.0, 1.0, 0)];
const HSL: [ColourChannel; 3] = [hue(1), channel("s", 0.0, 100.0, 1.0, 1), channel("l", 0.0, 100.0, 1.0, 1)];
const HSB: [ColourChannel; 3] = [hue(1), channel("s", 0.0, 100.0, 1.0, 1), channel("b", 0.0, 100.0, 1.0, 1)];
const HWB: [ColourChannel; 3] = [hue(1), channel("w", 0.0, 100.0, 1.0, 1), channel("b", 0.0, 100.0, 1.0, 1)];
const CMYK: [ColourChannel; 4] = [channel("c", 0.0, 100.0, 1.0, 1), channel("m", 0.0, 100.0, 1.0, 1), channel("y", 0.0, 100.0, 1.0, 1), channel("k", 0.0, 100.0, 1.0, 1)];
const LAB: [ColourChannel; 3] = [channel("l", 0.0, 100.0, 1.0, 2), channel("a", -125.0, 125.0, 1.0, 2), channel("b", -125.0, 125.0, 1.0, 2)];
const OKLCH: [ColourChannel; 3] = [channel("l", 0.0, 1.0, 0.01, 4), channel("c", 0.0, 0.4, 0.005, 4), hue(2)];

impl ColourModel {
    pub const ALL: [Self; 7] = [Self::Rgb, Self::Hsl, Self::Hsb, Self::Hwb, Self::Cmyk, Self::Lab, Self::Oklch];

    /// 🏷️ The function name the model is written and read with.
    pub fn id(self) -> &'static str {
        match self {
            Self::Rgb => "rgb",
            Self::Hsl => "hsl",
            Self::Hsb => "hsb",
            Self::Hwb => "hwb",
            Self::Cmyk => "cmyk",
            Self::Lab => "lab",
            Self::Oklch => "oklch",
        }
    }

    /// 🎚️ The fields a picker builds for the model, in value order.
    pub fn channels(self) -> &'static [ColourChannel] {
        match self {
            Self::Rgb => &RGB,
            Self::Hsl => &HSL,
            Self::Hsb => &HSB,
            Self::Hwb => &HWB,
            Self::Cmyk => &CMYK,
            Self::Lab => &LAB,
            Self::Oklch => &OKLCH,
        }
    }
}

/// 🚧️ An sRGB colour clipped channel by channel into `0..=1`, and whether it already was inside (within [`GAMUT_TOLERANCE`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamutColour {
    pub rgb: [f64; 3],
    pub in_gamut: bool,
}

/// 📝️ A colour read from text: the model and its field values, alpha, and the clipped sRGB.
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedColour {
    pub model: ColourModel,
    pub values: Vec<f64>,
    pub alpha: f64,
    pub rgb: [f64; 3],
    pub in_gamut: bool,
}

/// ⛔️ Why typed text is no colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColourRefusal {
    Empty,
    TooLong,
    Syntax,
    Function,
}

/// 💡️ The linear-light value of an sRGB component, sign preserving outside `0..=1`.
pub fn linear_channel(value: f64) -> f64 {
    let magnitude = value.abs();
    if magnitude <= 0.04045 { value / 12.92 } else { ((magnitude + 0.055) / 1.055).powf(2.4).copysign(value) }
}

/// 💡️ The inverse of [`linear_channel`].
pub fn encoded_channel(value: f64) -> f64 {
    let magnitude = value.abs();
    if magnitude <= 0.0031308 { value * 12.92 } else { (1.055 * magnitude.powf(1.0 / 2.4) - 0.055).copysign(value) }
}

type Matrix = [[f64; 3]; 3];
const D50: [f64; 3] = [0.3457 / 0.3585, 1.0, (1.0 - 0.3457 - 0.3585) / 0.3585];
const D50_TO_D65: Matrix = [[0.955473421488075, -0.02309845494876471, 0.06325924320057072], [-0.0283697093338637, 1.0099953980813041, 0.021041441191917323], [0.012314014864481998, -0.020507649298898964, 1.330365926242124]];
const D65_TO_D50: Matrix = [[1.0479297925449969, 0.022946870601609652, -0.05019226628920524], [0.02962780877005599, 0.9904344267538799, -0.017073799063418826], [-0.009243040646204504, 0.015055191490298152, 0.7518742814281371]];
const RGB_TO_XYZ: Matrix = [[506752.0 / 1228815.0, 87881.0 / 245763.0, 12673.0 / 70218.0], [87098.0 / 409605.0, 175762.0 / 245763.0, 12673.0 / 175545.0], [7918.0 / 409605.0, 87881.0 / 737289.0, 1001167.0 / 1053270.0]];
const XYZ_TO_RGB: Matrix = [[12831.0 / 3959.0, -329.0 / 214.0, -1974.0 / 3959.0], [-851781.0 / 878810.0, 1648619.0 / 878810.0, 36519.0 / 878810.0], [705.0 / 12673.0, -2585.0 / 12673.0, 705.0 / 667.0]];
const XYZ_TO_LMS: Matrix = [[0.819022437996703, 0.3619062600528904, -0.1288737815209879], [0.0329836539323885, 0.9292868615863434, 0.0361446663506424], [0.0481771893596242, 0.2642395317527308, 0.6335478284694309]];
const LMS_TO_XYZ: Matrix = [[1.2268798758459243, -0.5578149944602171, 0.2813910456659647], [-0.0405757452148008, 1.112286803280317, -0.0717110580655164], [-0.0763729366746601, -0.4214933324022432, 1.5869240198367816]];
const OKLAB_TO_LMS: Matrix = [[1.0, 0.3963377773761749, 0.2158037573099136], [1.0, -0.1055613458156586, -0.0638541728258133], [1.0, -0.0894841775298119, -1.2914855480194092]];
const LMS_TO_OKLAB: Matrix = [[0.210454268309314, 0.7936177747023054, -0.0040720430116193], [1.9779985324311684, -2.42859224204858, 0.450593709617411], [0.0259040424655478, 0.7827717124575296, -0.8086757549230774]];

fn multiply(matrix: &Matrix, vector: [f64; 3]) -> [f64; 3] {
    matrix.map(|row| row[0] * vector[0] + row[1] * vector[1] + row[2] * vector[2])
}

fn rgb_to_lab(rgb: [f64; 3]) -> [f64; 3] {
    let xyz = multiply(&D65_TO_D50, multiply(&RGB_TO_XYZ, rgb.map(linear_channel)));
    let f = |value: f64| if value > 216.0 / 24389.0 { value.cbrt() } else { (value * 24389.0 / 27.0 + 16.0) / 116.0 };
    let [x, y, z] = [f(xyz[0] / D50[0]), f(xyz[1] / D50[1]), f(xyz[2] / D50[2])];
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

fn lab_to_rgb([l, a, b]: [f64; 3]) -> [f64; 3] {
    let y = (l + 16.0) / 116.0;
    let [x, z] = [a / 500.0 + y, y - b / 200.0];
    let inverse = |f: f64| if f.powi(3) > 216.0 / 24389.0 { f.powi(3) } else { (116.0 * f - 16.0) * 27.0 / 24389.0 };
    let luma = if l > 8.0 { y.powi(3) } else { l * 27.0 / 24389.0 };
    let xyz = [inverse(x) * D50[0], luma * D50[1], inverse(z) * D50[2]];
    multiply(&XYZ_TO_RGB, multiply(&D50_TO_D65, xyz)).map(encoded_channel)
}

fn rgb_to_oklch(rgb: [f64; 3]) -> [f64; 3] {
    let lms = multiply(&XYZ_TO_LMS, multiply(&RGB_TO_XYZ, rgb.map(linear_channel)));
    let [l, a, b] = multiply(&LMS_TO_OKLAB, lms.map(f64::cbrt));
    [l, a.hypot(b), b.atan2(a).to_degrees().rem_euclid(360.0)]
}

fn oklch_to_rgb([l, c, h]: [f64; 3]) -> [f64; 3] {
    let lms = multiply(&OKLAB_TO_LMS, [l, c * h.to_radians().cos(), c * h.to_radians().sin()]).map(|value| value.powi(3));
    multiply(&XYZ_TO_RGB, multiply(&LMS_TO_XYZ, lms)).map(encoded_channel)
}

fn extrema(rgb: [f64; 3]) -> (f64, f64) {
    (rgb[0].max(rgb[1]).max(rgb[2]), rgb[0].min(rgb[1]).min(rgb[2]))
}

fn hexagon_hue([r, g, b]: [f64; 3]) -> f64 {
    let (maximum, minimum) = extrema([r, g, b]);
    let delta = maximum - minimum;
    let sector = if maximum == r { (g - b) / delta } else if maximum == g { (b - r) / delta + 2.0 } else { (r - g) / delta + 4.0 };
    (sector * 60.0).rem_euclid(360.0)
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> [f64; 3] {
    let amplitude = s * l.min(1.0 - l);
    [0.0, 8.0, 4.0].map(|offset: f64| {
        let k = (offset + h / 30.0) % 12.0;
        l - amplitude * (k - 3.0).min(9.0 - k).min(1.0).max(-1.0)
    })
}

fn hsb_to_rgb(h: f64, s: f64, v: f64) -> [f64; 3] {
    [5.0, 3.0, 1.0].map(|offset: f64| {
        let k = (offset + h / 60.0) % 6.0;
        v - v * s * k.min(4.0 - k).min(1.0).max(0.0)
    })
}

/// ✂️ One field value made usable: a hue wraps, Lab `a`/`b` and OKLCH chroma may exceed the field range (bounded at 512 and 10), the rest clamps; non-finite is 0.
fn limited(model: ColourModel, field: &ColourChannel, value: f64) -> f64 {
    let value = if value.is_finite() { value } else { 0.0 };
    match (model, field.id) {
        _ if field.wrap => value.rem_euclid(field.maximum) % field.maximum,
        (ColourModel::Lab, "a" | "b") => value.clamp(-512.0, 512.0),
        (ColourModel::Oklch, "c") => value.clamp(0.0, 10.0),
        _ => value.clamp(field.minimum, field.maximum),
    }
}

/// 🔀️ The field values of `rgb` in `model`. What `rgb` cannot determine is kept from `previous` (values of the same model, 0 without it): the hue of a grey, the saturation at black (HSL and HSB) and at white (HSL), and the inks of CMYK black.
pub fn from_rgb(model: ColourModel, rgb: [f64; 3], previous: Option<&[f64]>) -> Vec<f64> {
    let rgb = rgb.map(|value| if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 });
    let kept = |index: usize| previous.and_then(|values| values.get(index).copied()).map_or(0.0, |value| limited(model, &model.channels()[index], value));
    let (maximum, minimum) = extrema(rgb);
    let grey = maximum - minimum < GREY;
    let black = maximum < GREY;
    let turn = |index: usize| if grey { kept(index) } else { hexagon_hue(rgb) };
    match model {
        ColourModel::Rgb => rgb.map(|value| value * 255.0).to_vec(),
        ColourModel::Hsl => {
            let lightness = (maximum + minimum) / 2.0;
            let saturation = if black || minimum > 1.0 - GREY { kept(1) } else if grey { 0.0 } else { 100.0 * (maximum - minimum) / (1.0 - (2.0 * lightness - 1.0).abs()) };
            vec![turn(0), saturation, lightness * 100.0]
        }
        ColourModel::Hsb => {
            let saturation = if black { kept(1) } else { 100.0 * (maximum - minimum) / maximum };
            vec![turn(0), saturation, maximum * 100.0]
        }
        ColourModel::Hwb => vec![turn(0), minimum * 100.0, (1.0 - maximum) * 100.0],
        ColourModel::Cmyk => {
            let mut inks: Vec<f64> = (0..3).map(|index| if black { kept(index) } else { 100.0 * (maximum - rgb[index]) / maximum }).collect();
            inks.push((1.0 - maximum) * 100.0);
            inks
        }
        ColourModel::Lab => {
            let [l, a, b] = rgb_to_lab(rgb);
            if grey { vec![l, 0.0, 0.0] } else { vec![l, a, b] }
        }
        ColourModel::Oklch => {
            let [l, c, h] = rgb_to_oklch(rgb);
            if grey { vec![l, 0.0, kept(2)] } else { vec![l, c, h] }
        }
    }
}

/// 🔀️ The sRGB of field values in `model` (missing fields are 0), clipped per channel.
pub fn to_rgb(model: ColourModel, values: &[f64]) -> GamutColour {
    let v: Vec<f64> = model.channels().iter().enumerate().map(|(index, field)| limited(model, field, values.get(index).copied().unwrap_or(0.0))).collect();
    let raw = match model {
        ColourModel::Rgb => [v[0] / 255.0, v[1] / 255.0, v[2] / 255.0],
        ColourModel::Hsl => hsl_to_rgb(v[0], v[1] / 100.0, v[2] / 100.0),
        ColourModel::Hsb => hsb_to_rgb(v[0], v[1] / 100.0, v[2] / 100.0),
        ColourModel::Hwb => {
            let (white, black) = (v[1] / 100.0, v[2] / 100.0);
            if white + black >= 1.0 { [white / (white + black); 3] } else { hsb_to_rgb(v[0], 1.0, 1.0).map(|value| value * (1.0 - white - black) + white) }
        }
        ColourModel::Cmyk => [0, 1, 2].map(|index: usize| (1.0 - v[index] / 100.0) * (1.0 - v[3] / 100.0)),
        ColourModel::Lab => lab_to_rgb([v[0], v[1], v[2]]),
        ColourModel::Oklch => oklch_to_rgb([v[0], v[1], v[2]]),
    };
    GamutColour { rgb: raw.map(|value| value.clamp(0.0, 1.0)), in_gamut: raw.iter().all(|value| (-GAMUT_TOLERANCE..=1.0 + GAMUT_TOLERANCE).contains(value)) }
}

fn number(word: &str) -> Option<f64> {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let unsigned = |part: &str| part.strip_prefix(['+', '-']).unwrap_or(part).to_string();
    let (mantissa, exponent) = match word.split_once('e') {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (word, None),
    };
    let body = unsigned(mantissa);
    let mantissa_ok = match body.split_once('.') {
        Some((whole, fraction)) => (whole.is_empty() || digits(whole)) && digits(fraction),
        None => digits(&body),
    };
    let exponent_ok = exponent.is_none_or(|part| digits(&unsigned(part)));
    word.parse::<f64>().ok().filter(|value| mantissa_ok && exponent_ok && value.is_finite())
}

fn alpha_value(word: &str) -> Option<f64> {
    let value = match word.strip_suffix('%') {
        Some(percent) => number(percent)? / 100.0,
        None => number(word)?,
    };
    Some(value.clamp(0.0, 1.0))
}

fn field_value(field: &ColourChannel, word: &str) -> Option<f64> {
    if field.wrap {
        for (unit, degrees) in [("deg", 1.0), ("grad", 0.9), ("rad", 180.0 / std::f64::consts::PI), ("turn", 360.0)] {
            if let Some(amount) = word.strip_suffix(unit) {
                return Some(number(amount)? * degrees);
            }
        }
        return number(word);
    }
    match word.strip_suffix('%') {
        Some(percent) => Some(number(percent)? / 100.0 * field.maximum),
        None => number(word),
    }
}

/// 📝️ Reads hex (3, 4, 6 or 8 digits, `#` optional) or `rgb()`, `hsl()`, `hsb()`, `hwb()`, `cmyk()`, `lab()`, `oklch()` with spaces and `/ alpha` or with commas. `%` is of the field's maximum, hues take `deg`, `grad`, `rad` or `turn`, out-of-range fields clamp as in CSS.
pub fn parse_colour(text: &str) -> Result<ParsedColour, ColourRefusal> {
    if text.chars().nth(COLOUR_TEXT_LIMIT).is_some() {
        return Err(ColourRefusal::TooLong);
    }
    let text = text.trim().to_ascii_lowercase();
    if text.is_empty() {
        return Err(ColourRefusal::Empty);
    }
    if let Some([r, g, b, alpha]) = semio_ui_contract_components::parse_ui_color_hex(&text) {
        let values = vec![r * 255.0, g * 255.0, b * 255.0];
        return Ok(ParsedColour { model: ColourModel::Rgb, values, alpha, rgb: [r, g, b], in_gamut: true });
    }
    let (name, rest) = text.split_once('(').ok_or(ColourRefusal::Syntax)?;
    let body = rest.strip_suffix(')').ok_or(ColourRefusal::Syntax)?;
    let model = match name {
        "rgba" => ColourModel::Rgb,
        "hsla" => ColourModel::Hsl,
        _ => ColourModel::ALL.into_iter().find(|model| model.id() == name).ok_or(ColourRefusal::Function)?,
    };
    let count = model.channels().len();
    let (words, alpha): (Vec<&str>, Option<&str>) = if body.contains(',') {
        let mut words: Vec<&str> = body.split(',').map(str::trim).collect();
        let alpha = if words.len() == count + 1 { words.pop() } else { None };
        (words, alpha)
    } else {
        match body.split_once('/') {
            Some((words, alpha)) => (words.split_whitespace().collect(), Some(alpha.trim())),
            None => (body.split_whitespace().collect(), None),
        }
    };
    if words.len() != count {
        return Err(ColourRefusal::Syntax);
    }
    let mut values = Vec::with_capacity(count);
    for (field, word) in model.channels().iter().zip(words) {
        values.push(limited(model, field, field_value(field, word).ok_or(ColourRefusal::Syntax)?));
    }
    let alpha = match alpha {
        Some(word) => alpha_value(word).ok_or(ColourRefusal::Syntax)?,
        None => 1.0,
    };
    let GamutColour { rgb, in_gamut } = to_rgb(model, &values);
    Ok(ParsedColour { model, values, alpha, rgb, in_gamut })
}

fn printed(value: f64, decimals: u8) -> f64 {
    let scale = 10f64.powi(i32::from(decimals));
    (value * scale).round() / scale + 0.0
}

/// 🖨️ Field values as CSS-style text, rounded to each field's decimals, `/ alpha` only below 1.
pub fn format_colour(model: ColourModel, values: &[f64], alpha: f64) -> String {
    let percent = matches!(model, ColourModel::Hsl | ColourModel::Hsb | ColourModel::Hwb | ColourModel::Cmyk);
    let words: Vec<String> = model
        .channels()
        .iter()
        .enumerate()
        .map(|(index, field)| {
            let mut value = printed(limited(model, field, values.get(index).copied().unwrap_or(0.0)), field.decimals);
            if field.wrap && value >= field.maximum {
                value -= field.maximum;
            }
            if percent && !field.wrap { format!("{value}%") } else { format!("{value}") }
        })
        .collect();
    let alpha = printed(if alpha.is_finite() { alpha.clamp(0.0, 1.0) } else { 1.0 }, 3);
    let tail = if alpha < 1.0 { format!(" / {alpha}") } else { String::new() };
    format!("{}({}{tail})", model.id(), words.join(" "))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
