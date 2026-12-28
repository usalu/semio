//! 📐️ Reads the bounded native Raster clipboard geometry and layer style record without retaining a JSON tree.
use semio_s_artifact_raster_raster_import_ingress::InlineText;
use semio_s_artifact_raster_raster_model::{parse_style_color, LayerColorOverlay, LayerDropShadow, LayerGlow, LayerGradientOverlay, LayerOutline, LayerOutlinePosition, LayerStyle, RasterBlendMode, RasterLayerNode, RasterTransform};
use semio_framework_pack_json::{JsonNumberCursor, Number};
use semio_framework_value::{ValueError, ValueRefusalKind};

pub const GEOMETRY_MAXIMUM_BYTES: usize = 2048;

/// 🎭️ The mask a copied layer carries: its switches, extent, placement and the asset holding its pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipboardMask {
    pub enabled: bool,
    pub linked: bool,
    pub invert: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub transform: [f64; 6],
    pub image_key: Option<InlineText>,
}

/// 🔢️ Members of all seven effects, in the order the record lists them.
pub const EFFECT_VALUES: usize = 23;

/// 💄️ The effects of a copied layer as plain numbers: a presence bit per effect and every member, colours as `0xrrggbbaa`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipboardEffects {
    pub present: u8,
    pub values: [f64; EFFECT_VALUES],
}

fn packed(color: &str, bytes: usize) -> Option<f64> {
    parse_style_color(color, bytes).ok().map(|rgba| f64::from(u32::from_be_bytes(rgba)))
}

fn colour(value: f64, bytes: usize) -> Option<String> {
    (value.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&value)).then(|| (value as u32).to_be_bytes()[..bytes].iter().fold(String::from("#"), |text, byte| text + &format!("{byte:02x}")))
}

impl ClipboardEffects {
    /// 🧲️ `None` for a style that paints nothing or holds a colour it cannot carry.
    pub fn of(style: &LayerStyle) -> Option<Self> {
        let mut values = [0.0; EFFECT_VALUES];
        let mut present = 0;
        for (bit, at, shadow) in [(0, 0, &style.drop_shadow), (2, 8, &style.inner_shadow)] {
            if let Some(shadow) = shadow {
                present |= 1 << bit;
                values[at..at + 5].copy_from_slice(&[packed(&shadow.color, 3)?, shadow.opacity, shadow.offset_x, shadow.offset_y, shadow.blur]);
            }
        }
        for (bit, at, glow) in [(3, 13, &style.outer_glow), (4, 16, &style.inner_glow)] {
            if let Some(glow) = glow {
                present |= 1 << bit;
                values[at..at + 3].copy_from_slice(&[packed(&glow.color, 3)?, glow.opacity, glow.size]);
            }
        }
        if let Some(outline) = &style.outline {
            present |= 1 << 1;
            let position = LayerOutlinePosition::ALL.iter().position(|position| *position == outline.position)?;
            values[5..8].copy_from_slice(&[packed(&outline.color, 4)?, outline.width, position as f64]);
        }
        if let Some(overlay) = &style.color_overlay {
            present |= 1 << 5;
            values[19] = packed(&overlay.color, 4)?;
        }
        if let Some(gradient) = &style.gradient_overlay {
            present |= 1 << 6;
            values[20..23].copy_from_slice(&[packed(&gradient.from, 4)?, packed(&gradient.to, 4)?, gradient.angle]);
        }
        (present != 0).then_some(Self { present, values })
    }

    /// 💄️ The style the numbers name, `None` when a member is out of range.
    pub fn style(&self) -> Option<LayerStyle> {
        let values = &self.values;
        let on = |bit: u8| self.present & (1 << bit) != 0;
        let shadow = |at: usize| Some(LayerDropShadow { color: colour(values[at], 3)?, opacity: values[at + 1], offset_x: values[at + 2], offset_y: values[at + 3], blur: values[at + 4] });
        let glow = |at: usize| Some(LayerGlow { color: colour(values[at], 3)?, opacity: values[at + 1], size: values[at + 2] });
        let style = LayerStyle {
            drop_shadow: if on(0) { Some(shadow(0)?) } else { None },
            outline: if on(1) { Some(LayerOutline { color: colour(values[5], 4)?, width: values[6], position: *LayerOutlinePosition::ALL.get(values[7] as usize)? }) } else { None },
            inner_shadow: if on(2) { Some(shadow(8)?) } else { None },
            outer_glow: if on(3) { Some(glow(13)?) } else { None },
            inner_glow: if on(4) { Some(glow(16)?) } else { None },
            color_overlay: if on(5) { Some(LayerColorOverlay { color: colour(values[19], 4)? }) } else { None },
            gradient_overlay: if on(6) { Some(LayerGradientOverlay { from: colour(values[20], 4)?, to: colour(values[21], 4)?, angle: values[22] }) } else { None },
        };
        (!style.is_empty() && style.validate().is_ok()).then_some(style)
    }
}

/// 🎨️ What a copied layer keeps besides its pixels and position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipboardLayerStyle {
    pub name: InlineText,
    pub opacity: f32,
    pub blend_mode: RasterBlendMode,
    pub mask: Option<ClipboardMask>,
    pub effects: Option<ClipboardEffects>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipboardGeometry {
    pub dimensions: [u32; 2],
    pub origin: [u32; 2],
    pub transform: [f64; 6],
    pub style: ClipboardLayerStyle,
}

impl ClipboardLayerStyle {
    /// 🧲️ Reads what a pixel layer carries; a mask whose asset key is too long to carry is left behind.
    pub fn of(layer: &RasterLayerNode) -> Result<Self, ValueError> {
        let RasterLayerNode::Pixel { name, opacity, blend_mode, mask, style, .. } = layer else { return Err(invalid()) };
        let effects = style.as_ref().and_then(ClipboardEffects::of);
        let mask = mask.as_ref().and_then(|mask| {
            let image_key = match &mask.image_key { Some(key) => Some(InlineText::exact(key)?), None => None };
            let RasterTransform { x, y, a, b, c, d } = mask.transform;
            Some(ClipboardMask { enabled: mask.enabled, linked: mask.linked, invert: mask.invert, width: mask.width, height: mask.height, transform: [x, y, a, b, c, d], image_key })
        });
        Ok(Self { name: InlineText::truncated(name), opacity: opacity.clamp(0.0, 1.0), blend_mode: *blend_mode, mask, effects })
    }
}

fn invalid() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "Raster clipboard geometry is malformed")
}

struct Fields<'a>(&'a str);

impl Fields<'_> {
    fn trim(&mut self) {
        self.0 = self.0.trim_start_matches([' ', '\n', '\r', '\t']);
    }

    fn eat(&mut self, character: char) -> bool {
        self.trim();
        let Some(rest) = self.0.strip_prefix(character) else { return false };
        self.0 = rest;
        true
    }

    fn require(&mut self, character: char) -> Result<(), ValueError> {
        self.eat(character).then_some(()).ok_or_else(invalid)
    }

    fn number(&mut self) -> Result<Number, ValueError> {
        self.trim();
        let mut cursor = JsonNumberCursor::new();
        loop {
            if let Some(number) = cursor.step(self.0).map_err(|_| invalid())? {
                self.0 = &self.0[cursor.position()..];
                return Ok(number);
            }
        }
    }

    fn unsigned(&mut self) -> Result<u32, ValueError> {
        match self.number()? {
            Number::UInt(number) => u32::try_from(number).map_err(|_| invalid()),
            _ => Err(invalid()),
        }
    }

    fn float(&mut self) -> Result<f64, ValueError> {
        Ok(match self.number()? {
            Number::UInt(number) => number as f64,
            Number::Int(number) => number as f64,
            Number::Float(number) => number,
        })
    }

    fn string(&mut self) -> Result<&str, ValueError> {
        self.require('"')?;
        let text = self.0;
        let (value, rest) = text.split_once('"').ok_or_else(invalid)?;
        self.0 = rest;
        Ok(value)
    }

    fn hex(&mut self) -> Result<InlineText, ValueError> {
        InlineText::from_hex(self.string()?).ok_or_else(invalid)
    }

    fn tuple<T: Copy, const N: usize>(&mut self, initial: T, read: fn(&mut Self) -> Result<T, ValueError>) -> Result<[T; N], ValueError> {
        self.require('[')?;
        let mut values = [initial; N];
        for (index, value) in values.iter_mut().enumerate() {
            if index != 0 { self.require(',')?; }
            *value = read(self)?;
        }
        self.require(']')?;
        Ok(values)
    }
}

impl ClipboardGeometry {
    pub fn parse(text: &str) -> Result<Self, ValueError> {
        if text.len() > GEOMETRY_MAXIMUM_BYTES { return Err(invalid()); }
        let mut fields = Fields(text);
        fields.require('{')?;
        let (mut version, mut width, mut height, mut origin, mut transform) = (None, None, None, None, None);
        let (mut name, mut opacity, mut blend_mode, mut mask, mut mask_transform, mut mask_key) = (None, None, None, None, None, None);
        let mut effects = None;
        loop {
            fields.require('"')?;
            let (key, rest) = fields.0.split_once('"').ok_or_else(invalid)?;
            fields.0 = rest;
            fields.require(':')?;
            match key {
                "version" if version.is_none() => version = Some(fields.unsigned()?),
                "width" if width.is_none() => width = Some(fields.unsigned()?),
                "height" if height.is_none() => height = Some(fields.unsigned()?),
                "origin" if origin.is_none() => origin = Some(fields.tuple(0, Fields::unsigned)?),
                "transform" if transform.is_none() => transform = Some(fields.tuple(0.0, Fields::float)?),
                "name" if name.is_none() => name = Some(fields.hex()?),
                "opacity" if opacity.is_none() => opacity = Some(fields.float()?),
                "blendMode" if blend_mode.is_none() => {
                    let wire = fields.string()?;
                    blend_mode = Some(RasterBlendMode::ALL.into_iter().find(|mode| mode.name() == wire).ok_or_else(invalid)?);
                }
                "mask" if mask.is_none() => mask = Some(fields.tuple::<u32, 5>(0, Fields::unsigned)?),
                "maskTransform" if mask_transform.is_none() => mask_transform = Some(fields.tuple(0.0, Fields::float)?),
                "maskKey" if mask_key.is_none() => mask_key = Some(fields.hex()?),
                "effects" if effects.is_none() => {
                    let listed = fields.tuple::<f64, { EFFECT_VALUES + 1 }>(0.0, Fields::float)?;
                    let mut values = [0.0; EFFECT_VALUES];
                    values.copy_from_slice(&listed[1..]);
                    let carried = ClipboardEffects { present: listed[0] as u8, values };
                    if carried.style().is_none() { return Err(invalid()); }
                    effects = Some(carried);
                }
                _ => return Err(invalid()),
            }
            if fields.eat('}') { break; }
            fields.require(',')?;
        }
        fields.trim();
        let mask = match (mask, mask_transform) {
            (Some([enabled @ 0..=1, linked @ 0..=1, invert @ 0..=1, mask_width, mask_height]), Some(transform)) => Some(ClipboardMask {
                enabled: enabled == 1, linked: linked == 1, invert: invert == 1,
                width: (mask_width != 0).then_some(mask_width), height: (mask_height != 0).then_some(mask_height),
                transform, image_key: mask_key,
            }),
            (None, None) if mask_key.is_none() => None,
            _ => return Err(invalid()),
        };
        let (Some(name), Some(opacity), Some(blend_mode)) = (name, opacity, blend_mode) else { return Err(invalid()) };
        if !(0.0..=1.0).contains(&opacity) { return Err(invalid()); }
        match (fields.0, version, width, height, origin, transform) {
            ("", Some(1), Some(width), Some(height), Some(origin), Some(transform)) if width > 0 && height > 0 =>
                Ok(Self { dimensions: [width, height], origin, transform, style: ClipboardLayerStyle { name, opacity: opacity as f32, blend_mode, mask, effects } }),
            _ => Err(invalid()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raster_geometry_and_style_follow_the_shared_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🎨️layer-style.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let geometry = ClipboardGeometry::parse(case["record"].as_str().unwrap()).unwrap();
            let layer = &case["layer"];
            assert_eq!(geometry.dimensions, [case["width"].as_u64().unwrap() as u32, case["height"].as_u64().unwrap() as u32]);
            assert_eq!(geometry.style.name.as_str(), layer["name"].as_str().unwrap());
            assert_eq!(f64::from(geometry.style.opacity), layer["opacity"].as_f64().unwrap());
            assert_eq!(geometry.style.blend_mode.name(), layer["blendMode"].as_str().unwrap());
            assert_eq!(geometry.style.mask.is_some(), !layer["mask"].is_null());
            let effects = geometry.style.effects.and_then(|effects| effects.style());
            let expected = layer.get("style").map(|style| semio_framework_pack_json::from_json_str::<LayerStyle>(&style.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
            assert_eq!(effects, expected);
            if let Some(style) = &expected {
                assert_eq!(ClipboardEffects::of(style).and_then(|effects| effects.style()).as_ref(), Some(style));
            }
            if let Some(mask) = geometry.style.mask {
                assert_eq!([mask.enabled, mask.linked, mask.invert], ["enabled", "linked", "invert"].map(|key| layer["mask"][key].as_bool().unwrap()));
                assert_eq!(mask.image_key.as_ref().map(InlineText::as_str), layer["mask"]["imageKey"].as_str());
            }
        }
        for record in fixture["refused"].as_array().unwrap() {
            assert!(ClipboardGeometry::parse(record.as_str().unwrap()).is_err());
        }
    }
}
