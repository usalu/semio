//! 📐️ Reads the bounded native Raster clipboard geometry and layer style record without retaining a JSON tree.
use semio_s_artifact_raster_raster_import_ingress::InlineText;
use semio_s_artifact_raster_raster_model::{RasterBlendMode, RasterLayerNode, RasterTransform};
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

/// 🎨️ What a copied layer keeps besides its pixels and position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipboardLayerStyle {
    pub name: InlineText,
    pub opacity: f32,
    pub blend_mode: RasterBlendMode,
    pub mask: Option<ClipboardMask>,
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
        let RasterLayerNode::Pixel { name, opacity, blend_mode, mask, .. } = layer else { return Err(invalid()) };
        let mask = mask.as_ref().and_then(|mask| {
            let image_key = match &mask.image_key { Some(key) => Some(InlineText::exact(key)?), None => None };
            let RasterTransform { x, y, a, b, c, d } = mask.transform;
            Some(ClipboardMask { enabled: mask.enabled, linked: mask.linked, invert: mask.invert, width: mask.width, height: mask.height, transform: [x, y, a, b, c, d], image_key })
        });
        Ok(Self { name: InlineText::truncated(name), opacity: opacity.clamp(0.0, 1.0), blend_mode: *blend_mode, mask })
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
                Ok(Self { dimensions: [width, height], origin, transform, style: ClipboardLayerStyle { name, opacity: opacity as f32, blend_mode, mask } }),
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
