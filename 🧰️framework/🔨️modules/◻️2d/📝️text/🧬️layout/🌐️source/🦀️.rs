//! 🌐️ Explicit source typography retained without assigning a catalog fallback.
use semio_framework_value::{ValueError, ValueRefusalKind};
use super::DrawingTextAffine;

pub(super) fn valid_text(value: &str) -> bool {
    value.len() <= 4096 && value.chars().any(|character| !matches!(character, ' ' | '\t' | '\n' | '\r')) && value.chars().all(|character| matches!(character, '\u{9}' | '\u{a}' | '\u{d}' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}'))
}

/// 🔤️ A source-declared family or family list, preserved exactly.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
pub struct DrawingNamedFamily(String);

impl DrawingNamedFamily {
    pub fn accepts(value: &str) -> bool { valid_text(value) }
    pub fn new(value: String) -> Result<Self, ValueError> {
        if !valid_text(&value) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid source font family")); }
        Ok(Self(value))
    }
    pub fn as_str(&self) -> &str { &self.0 }
}

impl semio_framework_value::ToValue for DrawingNamedFamily {
    fn to_value(&self) -> semio_framework_value::DslValue { semio_framework_value::ToValue::to_value(&self.0) }
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_value::DslValue, ValueError> {
        semio_framework_value::ToValue::to_value_controlled(&self.0, control)
    }
}

impl semio_framework_value::FromValue for DrawingNamedFamily {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, ValueError> {
        let semio_framework_value::DslValue::String(value) = value else { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "expected source font family")) };
        Self::new(value)
    }
    fn from_value_controlled(value: &semio_framework_value::DslValue, control: &mut semio_framework_value::NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        use semio_framework_value::FromValue;
        let text = value.as_str().filter(|text| text.len() <= 4096).ok_or_else(|| ValueError::new(ValueRefusalKind::InvalidValue, "invalid source font family"))?;
        for _ in 0..4 { for _ in text.as_bytes() { control.step()?; } }
        if !valid_text(text) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid source font family")); }
        Self::new(String::from_value_controlled(value, control)?)
    }
}

/// 📏️ A unitless authored size or an exact source expression with its original units.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
enum SourceSize { Unitless(f64), Expression(String) }

/// 🧮️ Validated source text size with its original representation.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
pub struct DrawingSourceTextSize(SourceSize);

impl DrawingSourceTextSize {
    pub fn accepts_expression(value: &str) -> bool { valid_text(value) }
    pub fn unitless(value: f64) -> Result<Self, ValueError> {
        if !value.is_finite() || value < 0.0 { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid unitless text size")); }
        Ok(Self(SourceSize::Unitless(value)))
    }
    pub fn expression(value: String) -> Result<Self, ValueError> {
        if !valid_text(&value) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid source text size")); }
        Ok(Self(SourceSize::Expression(value)))
    }
    pub fn as_unitless(&self) -> Option<f64> { match &self.0 { SourceSize::Unitless(value) => Some(*value), SourceSize::Expression(_) => None } }
    pub fn as_expression(&self) -> Option<&str> { match &self.0 { SourceSize::Unitless(_) => None, SourceSize::Expression(value) => Some(value) } }
    pub fn unitless_line_baseline(&self, first: f64, index: usize) -> Option<f64> { self.as_unitless().map(|size| first + index as f64 * size * super::super::DRAWING_TEXT_LINE_HEIGHT) }
}

impl semio_framework_value::ToValue for DrawingSourceTextSize {
    fn to_value(&self) -> semio_framework_value::DslValue {
        use semio_framework_value::ToValue;
        match &self.0 { SourceSize::Unitless(value) => value.to_value(), SourceSize::Expression(value) => value.to_value() }
    }
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_value::DslValue, ValueError> {
        use semio_framework_value::ToValue;
        match &self.0 { SourceSize::Unitless(value) => value.to_value_controlled(control), SourceSize::Expression(value) => value.to_value_controlled(control) }
    }
}

impl semio_framework_value::FromValue for DrawingSourceTextSize {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, ValueError> {
        match value { semio_framework_value::DslValue::String(text) => Self::expression(text), other => Self::unitless(other.as_f64().ok_or_else(|| ValueError::new(ValueRefusalKind::InvalidValue, "invalid source text size"))?) }
    }
    fn from_value_controlled(value: &semio_framework_value::DslValue, control: &mut semio_framework_value::NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        use semio_framework_value::FromValue;
        control.checkpoint()?;
        if let Some(text) = value.as_str() {
            if text.len() > 4096 { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid source text size")); }
            for _ in 0..4 { for _ in text.as_bytes() { control.step()?; } }
            if !valid_text(text) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid source text size")); }
            return Self::expression(String::from_value_controlled(value, control)?);
        }
        Self::unitless(value.as_f64().ok_or_else(|| ValueError::new(ValueRefusalKind::InvalidValue, "invalid source text size"))?)
    }
}

/// 🧾️ Optional source typography, with absence distinct from an authored default.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(deny_unknown_fields)]
pub struct DrawingSourceTextMetadata {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<DrawingNamedFamily>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<DrawingSourceTextSize>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub transform: Option<DrawingTextAffine>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_source_typography_is_not_substituted() {
        use semio_framework_value::{FromValue, ToValue};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for value in fixture["families"].as_array().unwrap() { let value = value.as_str().unwrap(); let family = DrawingNamedFamily::new(value.into()).unwrap(); assert_eq!(family.as_str(), value); assert_eq!(DrawingNamedFamily::from_value(family.to_value()).unwrap(), family); }
        for value in fixture["expressions"].as_array().unwrap() { let value = value.as_str().unwrap(); let size = DrawingSourceTextSize::expression(value.into()).unwrap(); assert_eq!(size.as_expression(), Some(value)); assert_eq!(DrawingSourceTextSize::from_value(size.to_value()).unwrap(), size); }
        for value in fixture["invalid"].as_array().unwrap() { let value = value.as_str().unwrap(); assert!(DrawingNamedFamily::new(value.into()).is_err()); assert!(DrawingSourceTextSize::expression(value.into()).is_err()); }
        for value in fixture["unitless"].as_array().unwrap() { let value = value.as_f64().unwrap(); let size = DrawingSourceTextSize::unitless(value).unwrap(); assert_eq!(size.as_unitless(), Some(value)); assert_eq!(DrawingSourceTextSize::from_value(size.to_value()).unwrap(), size); }
        let count = fixture["temporaryMaximumUtf8Bytes"].as_u64().unwrap() as usize / 2 + 1;
        assert!(DrawingNamedFamily::new("é".repeat(count)).is_err());
        assert!(DrawingSourceTextSize::unitless(-1.0).is_err());
    }
    #[test]
    fn source_metadata_keeps_absence_and_exact_values() {
        use semio_framework_value::{FromValue, ToValue};
        let empty = DrawingSourceTextMetadata::default();
        assert_eq!(serde_json::Value::from(&empty.to_value()), serde_json::json!({}));
        let metadata = DrawingSourceTextMetadata { family: Some(DrawingNamedFamily::new("Helvetica, serif".into()).unwrap()), size: Some(DrawingSourceTextSize::expression("125%".into()).unwrap()), transform: Some(DrawingTextAffine { a: 1.0, b: 0.0, c: 0.5, d: 1.0, e: 4.0, f: 5.0 }) };
        assert_eq!(DrawingSourceTextMetadata::from_value(metadata.to_value()).unwrap(), metadata);
    }
}
