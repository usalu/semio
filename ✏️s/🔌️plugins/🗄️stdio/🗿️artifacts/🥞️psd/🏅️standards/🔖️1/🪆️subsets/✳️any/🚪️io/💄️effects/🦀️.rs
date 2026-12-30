//! 💄️ Layer effects stored as an `lfx2` action descriptor, read with bounded depth and item counts.

use crate::decode::Reader;
use crate::*;

const MAXIMUM_DEPTH: usize = 12;
const MAXIMUM_ITEMS: usize = 4096;

/// 🌑️ A drop or inner shadow; the angle points towards the light, counterclockwise in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PsdShadow {
    pub color: [u8; 3],
    pub opacity: f64,
    pub angle: f64,
    pub distance: f64,
    pub blur: f64,
}

/// 💡️ An outer or inner glow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PsdGlow {
    pub color: [u8; 3],
    pub opacity: f64,
    pub size: f64,
}

/// 🧭️ Where a stroke lies relative to the edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PsdStrokePosition {
    #[default]
    Outside,
    Center,
    Inside,
}

/// 🖊️ A solid stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PsdStroke {
    pub color: [u8; 3],
    pub opacity: f64,
    pub size: f64,
    pub position: PsdStrokePosition,
}

/// 🌈️ A linear gradient overlay reduced to its end colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PsdGradient {
    pub from: [u8; 4],
    pub to: [u8; 4],
    pub angle: f64,
}

/// 💄️ The enabled effects of one layer; `ignored` names what is enabled but not represented here.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PsdEffects {
    pub drop_shadow: Option<PsdShadow>,
    pub inner_shadow: Option<PsdShadow>,
    pub outer_glow: Option<PsdGlow>,
    pub inner_glow: Option<PsdGlow>,
    pub color_overlay: Option<[u8; 4]>,
    pub gradient: Option<PsdGradient>,
    pub stroke: Option<PsdStroke>,
    pub ignored: Vec<String>,
}

enum Value {
    Object(Vec<(Vec<u8>, Value)>),
    List(Vec<Value>),
    Number(f64),
    Bool(bool),
    Enumeration(Vec<u8>),
    Other,
}

impl Value {
    fn get(&self, key: &[u8]) -> Option<&Value> {
        match self {
            Self::Object(items) => items.iter().find(|(name, _)| name == key).map(|(_, value)| value),
            _ => None,
        }
    }

    fn number(&self, key: &[u8]) -> f64 {
        match self.get(key) {
            Some(Self::Number(number)) if number.is_finite() => *number,
            _ => 0.0,
        }
    }

    fn flag(&self, key: &[u8]) -> bool {
        matches!(self.get(key), Some(Self::Bool(true)))
    }

    fn color(&self) -> [u8; 3] {
        let channel = |key: &[u8]| self.get(b"Clr ").map_or(0.0, |color| color.number(key)).round().clamp(0.0, 255.0) as u8;
        [channel(b"Rd  "), channel(b"Grn "), channel(b"Bl  ")]
    }
}

fn identifier(reader: &mut Reader<'_>) -> Result<Vec<u8>, PsdError> {
    let length = reader.u32()? as usize;
    Ok(reader.take(if length == 0 { 4 } else { length })?.to_vec())
}

fn unicode(reader: &mut Reader<'_>) -> Result<(), PsdError> {
    let units = reader.u32()? as usize;
    reader.take(units.checked_mul(2).ok_or(PsdError::Malformed("a descriptor"))?)?;
    Ok(())
}

fn object(reader: &mut Reader<'_>, depth: usize, budget: &mut usize) -> Result<Value, PsdError> {
    unicode(reader)?;
    identifier(reader)?;
    let count = reader.u32()? as usize;
    let mut items = Vec::new();
    for _ in 0..count {
        let key = identifier(reader)?;
        items.push((key, value(reader, depth + 1, budget)?));
    }
    Ok(Value::Object(items))
}

fn value(reader: &mut Reader<'_>, depth: usize, budget: &mut usize) -> Result<Value, PsdError> {
    let fault = PsdError::Malformed("a descriptor");
    *budget = budget.checked_sub(1).ok_or_else(|| fault.clone())?;
    if depth > MAXIMUM_DEPTH {
        return Err(fault);
    }
    let double = |reader: &mut Reader<'_>| Ok::<f64, PsdError>(f64::from_bits(reader.u64()?));
    Ok(match &reader.array::<4>()? {
        b"Objc" | b"GlbO" => object(reader, depth, budget)?,
        b"VlLs" => {
            let count = reader.u32()? as usize;
            let mut items = Vec::new();
            for _ in 0..count {
                items.push(value(reader, depth + 1, budget)?);
            }
            Value::List(items)
        }
        b"doub" => Value::Number(double(reader)?),
        b"UntF" => {
            reader.take(4)?;
            Value::Number(double(reader)?)
        }
        b"long" => Value::Number(f64::from(reader.i32()?)),
        b"comp" => Value::Number(reader.u64()? as i64 as f64),
        b"bool" => Value::Bool(reader.u8()? != 0),
        b"enum" => {
            identifier(reader)?;
            Value::Enumeration(identifier(reader)?)
        }
        b"TEXT" => {
            unicode(reader)?;
            Value::Other
        }
        b"tdta" | b"alis" => {
            let length = reader.length(false)?;
            reader.take(length)?;
            Value::Other
        }
        b"type" | b"GlbC" => {
            unicode(reader)?;
            identifier(reader)?;
            Value::Other
        }
        _ => return Err(fault),
    })
}

fn shadow(effect: &Value, global_angle: f64) -> PsdShadow {
    let angle = if effect.flag(b"uglg") { global_angle } else { effect.number(b"lagl") };
    PsdShadow { color: effect.color(), opacity: effect.number(b"Opct") / 100.0, angle, distance: effect.number(b"Dstn"), blur: effect.number(b"blur") }
}

fn gradient(effect: &Value) -> Option<PsdGradient> {
    let stops = |list: &[u8]| match effect.get(b"Grad").and_then(|grad| grad.get(list)) {
        Some(Value::List(stops)) if !stops.is_empty() => Some(stops),
        _ => None,
    };
    let colors = stops(b"Clrs")?;
    let alpha = |end: usize| {
        let opacity = effect.number(b"Opct") / 100.0;
        let stop = stops(b"Trns").map_or(100.0, |stops| stops[if end == 0 { 0 } else { stops.len() - 1 }].number(b"Opct"));
        (opacity * stop * 2.55).round().clamp(0.0, 255.0) as u8
    };
    let rgba = |end: usize| {
        let [red, green, blue] = colors[if end == 0 { 0 } else { colors.len() - 1 }].color();
        [red, green, blue, alpha(end)]
    };
    Some(PsdGradient { from: rgba(0), to: rgba(1), angle: effect.number(b"Angl") })
}

impl PsdEffects {
    /// 🔎️ The effects of a layer; `global_angle` is the document's light angle.
    pub fn read(layer: &PsdLayer, global_angle: f64) -> Result<Option<Self>, PsdError> {
        let Some(data) = layer.block(b"lfx2") else { return Ok(None) };
        let mut reader = Reader::new(data, "the layer effects");
        reader.take(8)?;
        let mut budget = MAXIMUM_ITEMS;
        let root = object(&mut reader, 0, &mut budget)?;
        let mut effects = Self::default();
        if matches!(root.get(b"masterFXSwitch"), Some(Value::Bool(false))) {
            return Ok(Some(effects));
        }
        let Value::Object(items) = &root else { return Ok(Some(effects)) };
        for (key, effect) in items {
            if matches!(effect, Value::List(entries) if entries.iter().any(|entry| entry.flag(b"enab"))) {
                effects.ignored.push(String::from_utf8_lossy(key).into_owned());
            }
            if !matches!(effect, Value::Object(_) | Value::List(_)) || !effect.flag(b"enab") {
                continue;
            }
            let opacity = effect.number(b"Opct") / 100.0;
            let glow = PsdGlow { color: effect.color(), opacity, size: effect.number(b"blur") };
            let [red, green, blue] = effect.color();
            match key.as_slice() {
                b"DrSh" => effects.drop_shadow = Some(shadow(effect, global_angle)),
                b"IrSh" => effects.inner_shadow = Some(shadow(effect, global_angle)),
                b"OrGl" => effects.outer_glow = Some(glow),
                b"IrGl" => effects.inner_glow = Some(glow),
                b"SoFi" => effects.color_overlay = Some([red, green, blue, (opacity * 255.0).round().clamp(0.0, 255.0) as u8]),
                b"FrFX" if matches!(effect.get(b"PntT"), Some(Value::Enumeration(paint)) if paint == b"SClr") => {
                    let position = match effect.get(b"Styl") {
                        Some(Value::Enumeration(style)) if style == b"InsF" => PsdStrokePosition::Inside,
                        Some(Value::Enumeration(style)) if style == b"CtrF" => PsdStrokePosition::Center,
                        _ => PsdStrokePosition::Outside,
                    };
                    effects.stroke = Some(PsdStroke { color: effect.color(), opacity, size: effect.number(b"Sz  "), position });
                }
                b"GrFl" => match gradient(effect) {
                    Some(gradient) => effects.gradient = Some(gradient),
                    None => effects.ignored.push("GrFl".into()),
                },
                other => effects.ignored.push(String::from_utf8_lossy(other).into_owned()),
            }
        }
        Ok(Some(effects))
    }

    /// 🧱️ The `lfx2` block of these effects.
    pub fn block(&self) -> PsdBlock {
        let color = |[red, green, blue]: [u8; 3]| {
            object_bytes(b"RGBC", &[(b"Rd  ", number(f64::from(red))), (b"Grn ", number(f64::from(green))), (b"Bl  ", number(f64::from(blue)))])
        };
        let shadow = |class: &[u8], shadow: &PsdShadow| {
            object_bytes(class, &[(b"enab", flag(true)), (b"Clr ", color(shadow.color)), (b"Opct", unit(b"#Prc", shadow.opacity * 100.0)), (b"uglg", flag(false)), (b"lagl", unit(b"#Ang", shadow.angle)), (b"Dstn", unit(b"#Pxl", shadow.distance)), (b"blur", unit(b"#Pxl", shadow.blur))])
        };
        let glow = |class: &[u8], glow: &PsdGlow| object_bytes(class, &[(b"enab", flag(true)), (b"Clr ", color(glow.color)), (b"Opct", unit(b"#Prc", glow.opacity * 100.0)), (b"blur", unit(b"#Pxl", glow.size))]);
        let mut items: Vec<(&[u8], Vec<u8>)> = vec![(b"masterFXSwitch", flag(true))];
        if let Some(value) = &self.drop_shadow {
            items.push((b"DrSh", shadow(b"DrSh", value)));
        }
        if let Some(value) = &self.inner_shadow {
            items.push((b"IrSh", shadow(b"IrSh", value)));
        }
        if let Some(value) = &self.outer_glow {
            items.push((b"OrGl", glow(b"OrGl", value)));
        }
        if let Some(value) = &self.inner_glow {
            items.push((b"IrGl", glow(b"IrGl", value)));
        }
        if let Some([red, green, blue, alpha]) = self.color_overlay {
            items.push((b"SoFi", object_bytes(b"SoFi", &[(b"enab", flag(true)), (b"Opct", unit(b"#Prc", f64::from(alpha) / 2.55)), (b"Clr ", color([red, green, blue]))])));
        }
        if let Some(value) = &self.gradient {
            let stops = |alpha: bool| {
                let stop = |rgba: [u8; 4], location: u32| {
                    let body = if alpha { (b"Opct".as_slice(), unit(b"#Prc", f64::from(rgba[3]) / 2.55)) } else { (b"Clr ".as_slice(), color([rgba[0], rgba[1], rgba[2]])) };
                    object_bytes(if alpha { b"TrnS" } else { b"Clrt" }, &[body, (b"Lctn", integer(location))])
                };
                list(&[stop(value.from, 0), stop(value.to, 4096)])
            };
            let grad = object_bytes(b"Grdn", &[(b"Clrs", stops(false)), (b"Trns", stops(true))]);
            items.push((b"GrFl", object_bytes(b"GrFl", &[(b"enab", flag(true)), (b"Opct", unit(b"#Prc", 100.0)), (b"Angl", unit(b"#Ang", value.angle)), (b"Grad", grad)])));
        }
        if let Some(value) = &self.stroke {
            let style: &[u8] = match value.position {
                PsdStrokePosition::Outside => b"OutF",
                PsdStrokePosition::Center => b"CtrF",
                PsdStrokePosition::Inside => b"InsF",
            };
            items.push((b"FrFX", object_bytes(b"FrFX", &[(b"enab", flag(true)), (b"Styl", enumeration(b"FStl", style)), (b"PntT", enumeration(b"FrFl", b"SClr")), (b"Opct", unit(b"#Prc", value.opacity * 100.0)), (b"Sz  ", unit(b"#Pxl", value.size)), (b"Clr ", color(value.color))])));
        }
        let mut data = vec![0, 0, 0, 0, 0, 0, 0, 16];
        data.extend_from_slice(&object_bytes(b"null", &items)[4..]);
        data.resize(data.len().next_multiple_of(4), 0);
        PsdBlock::new(b"lfx2", data)
    }
}

fn name_bytes(name: &[u8]) -> Vec<u8> {
    let mut out = if name.len() == 4 { vec![0; 4] } else { (name.len() as u32).to_be_bytes().to_vec() };
    out.extend_from_slice(name);
    out
}

fn tagged(tag: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut out = tag.to_vec();
    out.extend_from_slice(body);
    out
}

fn object_bytes(class: &[u8], items: &[(&[u8], Vec<u8>)]) -> Vec<u8> {
    let mut body = vec![0, 0, 0, 1, 0, 0];
    body.extend(name_bytes(class));
    body.extend((items.len() as u32).to_be_bytes());
    for (key, value) in items {
        body.extend(name_bytes(key));
        body.extend_from_slice(value);
    }
    tagged(b"Objc", &body)
}

fn list(values: &[Vec<u8>]) -> Vec<u8> {
    let mut body = (values.len() as u32).to_be_bytes().to_vec();
    values.iter().for_each(|value| body.extend_from_slice(value));
    tagged(b"VlLs", &body)
}

fn number(value: f64) -> Vec<u8> {
    tagged(b"doub", &value.to_be_bytes())
}

fn integer(value: u32) -> Vec<u8> {
    tagged(b"long", &value.to_be_bytes())
}

fn flag(value: bool) -> Vec<u8> {
    tagged(b"bool", &[u8::from(value)])
}

fn unit(unit: &[u8; 4], value: f64) -> Vec<u8> {
    let mut body = unit.to_vec();
    body.extend(value.to_be_bytes());
    tagged(b"UntF", &body)
}

fn enumeration(kind: &[u8], value: &[u8]) -> Vec<u8> {
    let mut body = name_bytes(kind);
    body.extend(name_bytes(value));
    tagged(b"enum", &body)
}
