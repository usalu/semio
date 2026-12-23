//! ✨️ Authored compositing facet of a layer: group mask, Gaussian blur and drop shadow.

/// 🌫️ Largest authored blur: a Gaussian standard deviation (as SVG feGaussianBlur) in the layer's local units.
pub const MAX_EFFECT_BLUR: f64 = 500.0;
/// ↔️ Largest authored magnitude of a shadow offset in the layer's local units.
pub const MAX_SHADOW_OFFSET: f64 = 1e6;

/// 🎭️ How a group mask reads its source child.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub enum DrawingMaskMode { #[default] Clip, Alpha, Luminance }

impl DrawingMaskMode {
    pub const fn as_str(self) -> &'static str {
        match self { Self::Clip => "clip", Self::Alpha => "alpha", Self::Luminance => "luminance" }
    }
    pub fn parse(value: &str) -> Result<Self, &'static str> {
        match value { "clip" => Ok(Self::Clip), "alpha" => Ok(Self::Alpha), "luminance" => Ok(Self::Luminance), _ => Err("drawing.mask.mode") }
    }
}

/// ✂️ Restricts a group to one of its own children: `source` names it, absent means the lowest child.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingMask {
    pub mode: DrawingMaskMode,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub source: Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>,
}

/// 🌑️ A blurred, offset, tinted copy of the layer's alpha painted beneath it; `color` alpha is the shadow opacity.
/// `blur` is a Gaussian standard deviation; `blur`, `dx` and `dy` are in the layer's local units.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingDropShadow {
    pub dx: f64,
    pub dy: f64,
    pub blur: f64,
    pub color: [f64; 4],
}

impl DrawingDropShadow {
    pub fn valid(&self) -> bool {
        self.dx.is_finite() && self.dx.abs() <= MAX_SHADOW_OFFSET && self.dy.is_finite() && self.dy.abs() <= MAX_SHADOW_OFFSET
            && (0.0..=MAX_EFFECT_BLUR).contains(&self.blur) && self.color.iter().all(|channel| (0.0..=1.0).contains(channel))
    }
}

/// ✨️ Everything that composites a layer beyond opacity and blend mode; every absent member is inactive.
/// `blur` is a Gaussian standard deviation (as SVG feGaussianBlur) in the layer's local units.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingCompositing {
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    #[dsl(block)]
    pub mask: Option<DrawingMask>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub blur: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    #[dsl(block)]
    pub shadow: Option<DrawingDropShadow>,
}

impl DrawingCompositing {
    /// ✅️ Whether every authored member lies in its admitted range.
    pub fn valid(&self) -> bool {
        self.blur.is_none_or(|blur| (0.0..=MAX_EFFECT_BLUR).contains(&blur)) && self.shadow.is_none_or(|shadow| shadow.valid())
            && self.mask.as_ref().is_none_or(|mask| mask.source.as_ref().is_none_or(|source| !source.is_empty()))
    }
    /// 🧽️ The stored form: a zero blur is absent and an empty facet is no facet.
    pub fn canonical(self) -> Option<Self> {
        let value = Self { blur: self.blur.filter(|blur| *blur != 0.0), ..self };
        (value != Self::default()).then_some(value)
    }
}
