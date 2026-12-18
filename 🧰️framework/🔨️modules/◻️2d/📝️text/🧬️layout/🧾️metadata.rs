//! 🧾️ Source typography retained from a drawing import.
use super::DrawingTextAffine;
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError, ValueRefusalKind};
use semio_framework_value::native_decoding::NativeDecodeControl;
use semio_framework_value::native_encoding::NativeEncodeControl;
use semio_framework_pack_json::{ArtifactCanonicalJsonNode, ArtifactCanonicalJsonText, ArtifactCanonicalJsonTree};

fn valid_text(value: &str) -> bool {
    value.len() <= 4096 && value.chars().any(|c| !matches!(c, ' ' | '\t' | '\n' | '\r'))
        && value.chars().all(|c| !matches!(c as u32, 0..=8 | 11 | 12 | 14..=31 | 0xfffe | 0xffff))
}
fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "invalid source typography") }

#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned)]
pub struct DrawingNamedFamily(String);
impl DrawingNamedFamily {
    pub fn accepts(value: &str) -> bool { valid_text(value) }
    pub fn new(value: String) -> Result<Self, ValueError> { if Self::accepts(&value) { Ok(Self(value)) } else { Err(invalid()) } }
    pub fn as_str(&self) -> &str { &self.0 }
}
impl FromValue for DrawingNamedFamily {
    fn from_value(value: DslValue) -> Result<Self, ValueError> { Self::new(String::from_value(value)?) }
    fn from_value_controlled(value: &DslValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> { Self::new(String::from_value_controlled(value, control)?) }
}
impl ToValue for DrawingNamedFamily {
    fn to_value(&self) -> DslValue { self.0.to_value() }
    fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<DslValue, ValueError> { self.0.to_value_controlled(control) }
}
impl ArtifactCanonicalJsonTree for DrawingNamedFamily {
    fn canonical_tree_node(&self) -> Result<ArtifactCanonicalJsonNode<'_>, ValueError> { self.0.canonical_tree_node() }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> { self.0.canonical_tree_child(ordinal) }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<ArtifactCanonicalJsonText<'_>, ValueError> { self.0.canonical_tree_key(ordinal) }
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned)]
enum SourceTextSize { Unitless(f64), Expression(String) }
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned)]
pub struct DrawingSourceTextSize(SourceTextSize);
impl DrawingSourceTextSize {
    pub fn unitless(value: f64) -> Result<Self, ValueError> { if value.is_finite() && value >= 0.0 { Ok(Self(SourceTextSize::Unitless(value))) } else { Err(invalid()) } }
    pub fn accepts_expression(value: &str) -> bool { valid_text(value) }
    pub fn expression(value: String) -> Result<Self, ValueError> { if Self::accepts_expression(&value) { Ok(Self(SourceTextSize::Expression(value))) } else { Err(invalid()) } }
    pub fn as_unitless(&self) -> Option<f64> { if let SourceTextSize::Unitless(value) = &self.0 { Some(*value) } else { None } }
    pub fn as_expression(&self) -> Option<&str> { if let SourceTextSize::Expression(value) = &self.0 { Some(value) } else { None } }
}
impl FromValue for DrawingSourceTextSize {
    fn from_value(value: DslValue) -> Result<Self, ValueError> { match value { DslValue::String(value) => Self::expression(value), other => Self::unitless(f64::from_value(other)?) } }
    fn from_value_controlled(value: &DslValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> { match value { DslValue::String(_) => Self::expression(String::from_value_controlled(value, control)?), _ => Self::unitless(f64::from_value_controlled(value, control)?) } }
}
impl ToValue for DrawingSourceTextSize {
    fn to_value(&self) -> DslValue { match &self.0 { SourceTextSize::Unitless(value) => value.to_value(), SourceTextSize::Expression(value) => value.to_value() } }
    fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<DslValue, ValueError> { match &self.0 { SourceTextSize::Unitless(value) => value.to_value_controlled(control), SourceTextSize::Expression(value) => value.to_value_controlled(control) } }
}
impl ArtifactCanonicalJsonTree for DrawingSourceTextSize {
    fn canonical_tree_node(&self) -> Result<ArtifactCanonicalJsonNode<'_>, ValueError> { match &self.0 { SourceTextSize::Unitless(value) => value.canonical_tree_node(), SourceTextSize::Expression(value) => value.canonical_tree_node() } }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> { match &self.0 { SourceTextSize::Unitless(value) => value.canonical_tree_child(ordinal), SourceTextSize::Expression(value) => value.canonical_tree_child(ordinal) } }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<ArtifactCanonicalJsonText<'_>, ValueError> { match &self.0 { SourceTextSize::Unitless(value) => value.canonical_tree_key(ordinal), SourceTextSize::Expression(value) => value.canonical_tree_key(ordinal) } }
}

#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::FromValue, semio_framework_value::ToValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving)]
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
