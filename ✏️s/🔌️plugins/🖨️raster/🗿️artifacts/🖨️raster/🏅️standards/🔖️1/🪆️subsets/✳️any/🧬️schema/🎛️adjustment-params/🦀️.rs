//! 🎛️ The closed list of adjustment kinds, their integer parameters with identity defaults, and the one parser of a parameter map.
//! `brightnessContrast` keeps its two decimal parameters; the other ten kinds become a
//! [pixel effect](https://www.w3.org/TR/compositing-1/) of `semio-framework-pixels-adjust`.

use super::*;
use semio_framework_pixels_adjust::{parse_cube, Channel, Cube, Distribution};
use semio_framework_value::DslValue;

pub use semio_framework_pixels_adjust::{Effect, Kernel};

/// 📇️ Every adjustment layer kind in the order pickers offer them.
pub const RASTER_ADJUSTMENT_KINDS: [&str; 11] = ["brightnessContrast", "levels", "curves", "hueSaturation", "colorBalance", "threshold", "posterize", "noise", "exposure", "vibrance", "lut"];

/// 🏷️ The parameter names of one kind, empty for an unknown kind.
pub fn adjustment_parameter_names(kind: &str) -> &'static [&'static str] {
    match kind {
        "brightnessContrast" => &["brightness", "contrast"],
        "levels" => &["channel", "inputBlack", "inputWhite", "gamma", "outputBlack", "outputWhite"],
        "curves" => &["channel", "points"],
        "hueSaturation" => &["hue", "saturation", "lightness"],
        "colorBalance" => &["shadows", "midtones", "highlights", "preserveLuminosity"],
        "threshold" => &["level"],
        "posterize" => &["levels"],
        "noise" => &["seed", "amount", "distribution", "monochrome"],
        "exposure" => &["exposure", "offset", "gamma"],
        "vibrance" => &["vibrance", "saturation"],
        "lut" => &["cube", "amount"],
        _ => &[],
    }
}

/// 🫥️ The value a parameter has when a layer does not state it.
pub fn adjustment_parameter_default(kind: &str, name: &str) -> Option<DslValue> {
    let list = |values: &[u64]| DslValue::Array(values.iter().map(|value| DslValue::uint(*value)).collect());
    Some(match (kind, name) {
        ("brightnessContrast", "brightness" | "contrast") | ("levels", "inputBlack" | "outputBlack") | ("hueSaturation", "hue" | "saturation" | "lightness") | ("noise", "amount") => DslValue::uint(0),
        ("levels" | "curves", "channel") => DslValue::String("rgb".into()),
        ("levels", "inputWhite" | "outputWhite") => DslValue::uint(255),
        ("levels", "gamma") => DslValue::uint(100),
        ("curves", "points") => DslValue::Array(vec![list(&[0, 0]), list(&[255, 255])]),
        ("colorBalance", "shadows" | "midtones" | "highlights") => list(&[0, 0, 0]),
        ("colorBalance", "preserveLuminosity") => DslValue::Bool(true),
        ("threshold", "level") => DslValue::uint(128),
        ("posterize", "levels") => DslValue::uint(4),
        ("noise", "seed") => DslValue::uint(1),
        ("noise", "distribution") => DslValue::String("uniform".into()),
        ("noise", "monochrome") => DslValue::Bool(false),
        ("exposure", "exposure" | "offset") | ("vibrance", "vibrance" | "saturation") => DslValue::uint(0),
        ("exposure", "gamma") | ("lut", "amount") => DslValue::uint(100),
        ("lut", "cube") => DslValue::String(String::new()),
        _ => return None,
    })
}

/// 🌱️ Every parameter of one kind at its default.
pub fn default_adjustment_params(kind: &str) -> RasterOwnedMap<DslValue> {
    let mut params = RasterOwnedMap::new();
    for name in adjustment_parameter_names(kind) {
        if let Some(value) = adjustment_parameter_default(kind, name) {
            params.insert((*name).into(), value).map_err(|rejected| rejected.reason).expect("adjustment defaults fit the owned map");
        }
    }
    params
}

fn integer(value: &DslValue, minimum: i64, maximum: i64) -> Option<i64> {
    let number = value.as_f64()?;
    (number.fract() == 0.0 && number >= minimum as f64 && number <= maximum as f64).then_some(number as i64)
}

/// 🗺️ Where the parser reads a stated parameter from.
pub type AdjustmentLookup<'a, 'v> = &'a dyn Fn(&str) -> Option<&'v DslValue>;

/// 🔎️ Reads the parameters of one kind, an absent one as its default.
struct Parameters<'a, 'v> {
    kind: &'a str,
    stated: AdjustmentLookup<'a, 'v>,
}

impl Parameters<'_, '_> {
    fn read<T>(&self, name: &'static str, parse: impl Fn(&DslValue) -> Option<T>) -> Result<T, &'static str> {
        match (self.stated)(name) {
            Some(value) => parse(value),
            None => adjustment_parameter_default(self.kind, name).as_ref().and_then(parse),
        }
        .ok_or(name)
    }

    fn number(&self, name: &'static str, minimum: i64, maximum: i64) -> Result<i64, &'static str> {
        self.read(name, |value| integer(value, minimum, maximum))
    }

    fn flag(&self, name: &'static str) -> Result<bool, &'static str> {
        self.read(name, DslValue::as_bool)
    }

    fn channel(&self) -> Result<Channel, &'static str> {
        self.read("channel", |value| match value.as_str()? {
            "rgb" => Some(Channel::Rgb),
            "red" => Some(Channel::Red),
            "green" => Some(Channel::Green),
            "blue" => Some(Channel::Blue),
            _ => None,
        })
    }

    fn balance(&self, name: &'static str) -> Result<[i32; 3], &'static str> {
        self.read(name, |value| {
            let [red, green, blue] = value.as_array()? else { return None };
            Some([integer(red, -100, 100)? as i32, integer(green, -100, 100)? as i32, integer(blue, -100, 100)? as i32])
        })
    }

    fn points(&self) -> Result<Vec<[u8; 2]>, &'static str> {
        self.read("points", |value| {
            let rows = value.as_array()?;
            if !(2..=16).contains(&rows.len()) {
                return None;
            }
            let points = rows
                .iter()
                .map(|row| {
                    let [input, output] = row.as_array()? else { return None };
                    Some([integer(input, 0, 255)? as u8, integer(output, 0, 255)? as u8])
                })
                .collect::<Option<Vec<_>>>()?;
            points.windows(2).all(|pair| pair[0][0] < pair[1][0]).then_some(points)
        })
    }
}

/// 🚦️ Parses the parameters of one of the ten effect kinds, checking the whole effect. The error names the offending
/// field, `kind` for a kind that is no effect. Unknown names are ignored.
pub fn effect_from_params(kind: &str, params: &RasterOwnedMap<DslValue>) -> Result<Effect, &'static str> {
    effect_from_lookup(kind, &|name| params.get(name))
}

/// 🚦️ [`effect_from_params`] over any parameter source, for checking a change before it is applied.
pub fn effect_from_lookup<'v>(kind: &str, stated: AdjustmentLookup<'_, 'v>) -> Result<Effect, &'static str> {
    let read = Parameters { kind, stated };
    Ok(match kind {
        "levels" => {
            let (input_black, input_white) = (read.number("inputBlack", 0, 254)? as u8, read.number("inputWhite", 1, 255)? as u8);
            if input_white <= input_black {
                return Err("inputWhite");
            }
            Effect::Levels { channel: read.channel()?, input_black, input_white, gamma: read.number("gamma", 10, 999)? as u32, output_black: read.number("outputBlack", 0, 255)? as u8, output_white: read.number("outputWhite", 0, 255)? as u8 }
        }
        "curves" => Effect::Curves { channel: read.channel()?, points: read.points()? },
        "hueSaturation" => Effect::HueSaturation { hue: read.number("hue", -180, 180)? as i32, saturation: read.number("saturation", -100, 100)? as i32, lightness: read.number("lightness", -100, 100)? as i32 },
        "colorBalance" => Effect::ColorBalance { shadows: read.balance("shadows")?, midtones: read.balance("midtones")?, highlights: read.balance("highlights")?, preserve_luminosity: read.flag("preserveLuminosity")? },
        "threshold" => Effect::Threshold { level: read.number("level", 0, 255)? as u8 },
        "posterize" => Effect::Posterize { levels: read.number("levels", 2, 256)? as u32 },
        "noise" => Effect::Noise {
            seed: read.number("seed", 0, i64::from(u32::MAX))? as u32,
            amount: read.number("amount", 0, 255)? as u8,
            distribution: read.read("distribution", |value| match value.as_str()? {
                "uniform" => Some(Distribution::Uniform),
                "gaussian" => Some(Distribution::Gaussian),
                _ => None,
            })?,
            monochrome: read.flag("monochrome")?,
        },
        "exposure" => Effect::Exposure { exposure: read.number("exposure", -500, 500)? as i32, offset: read.number("offset", -500, 500)? as i32, gamma: read.number("gamma", 10, 999)? as u32 },
        "vibrance" => Effect::Vibrance { vibrance: read.number("vibrance", -100, 100)? as i32, saturation: read.number("saturation", -100, 100)? as i32 },
        "lut" => {
            let cube = read.read("cube", |value| match value.as_str()? {
                "" => Some(Cube { size: 2, table: (0..8_u8).map(|at| [(at & 1) * 255, ((at >> 1) & 1) * 255, (at >> 2) * 255]).collect() }),
                text if text.len() <= RASTER_OWNED_FIELD_BYTES => parse_cube(text).ok(),
                _ => None,
            })?;
            Effect::Lut { size: cube.size, table: cube.table, amount: read.number("amount", 0, 100)? as u8 }
        }
        _ => return Err("kind"),
    })
}

/// ☀️ Parses the two decimal parameters of `brightnessContrast`, each in `-1..=1`.
pub fn brightness_contrast_from_lookup<'v>(stated: AdjustmentLookup<'_, 'v>) -> Result<(f64, f64), &'static str> {
    let read = |name: &'static str| match stated(name) {
        None => Ok(0.0),
        Some(value) => value.as_f64().filter(|number| (-1.0..=1.0).contains(number)).ok_or(name),
    };
    Ok((read("brightness")?, read("contrast")?))
}

/// ✅️ Checks all parameters of any adjustment kind.
pub fn validate_adjustment<'v>(kind: &str, stated: AdjustmentLookup<'_, 'v>) -> Result<(), &'static str> {
    if kind == "brightnessContrast" {
        brightness_contrast_from_lookup(stated).map(drop)
    } else {
        effect_from_lookup(kind, stated).map(drop)
    }
}
