//! 📐️ Reads the bounded native Raster clipboard geometry record without retaining a JSON tree.
use semio_framework_pack_json::{JsonNumberCursor, Number};
use semio_framework_value::{ValueError, ValueRefusalKind};

pub const GEOMETRY_MAXIMUM_BYTES: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipboardGeometry {
    pub dimensions: [u32; 2],
    pub origin: [u32; 2],
    pub transform: [f64; 6],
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
                "transform" if transform.is_none() => transform = Some(fields.tuple(0.0, |fields| Ok(match fields.number()? {
                    Number::UInt(number) => number as f64,
                    Number::Int(number) => number as f64,
                    Number::Float(number) => number,
                }))?),
                _ => return Err(invalid()),
            }
            if fields.eat('}') { break; }
            fields.require(',')?;
        }
        fields.trim();
        match (fields.0, version, width, height, origin, transform) {
            ("", Some(1), Some(width), Some(height), Some(origin), Some(transform)) if width > 0 && height > 0 =>
                Ok(Self { dimensions: [width, height], origin, transform }),
            _ => Err(invalid()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raster_geometry_checks_dimensions_order_and_numeric_bounds() {
        let text = r#"{ "transform":[0,1,-1,0,1.0e1,2.0e1], "origin":[2,3], "height":2, "width":4, "version":1 }"#;
        assert_eq!(ClipboardGeometry::parse(text).unwrap(), ClipboardGeometry {
            dimensions: [4, 2], origin: [2, 3], transform: [0.0, 1.0, -1.0, 0.0, 10.0, 20.0],
        });
        for invalid in [text.replace("\"width\":4", "\"width\":0"), text.replace("\"width\":4", "\"width\":4,\"width\":4"), text.replace("1.0e1", "1.0e999"), text.replace("\"version\":1", "\"version\":2")] {
            assert!(ClipboardGeometry::parse(&invalid).is_err());
        }
    }
}
