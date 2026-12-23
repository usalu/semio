//! 📏️ Authored ruler guides: document lines that layers snap to and that no export contains.

/// 🔢️ Most guides one drawing holds.
pub const DRAWING_GUIDE_LIMIT: usize = 1_024;
/// 🌐️ Largest distance of a guide from the origin in document units.
pub const DRAWING_GUIDE_POSITION_MAXIMUM: f64 = 10_000_000.0;
/// 🆔️ Longest guide identity in bytes.
pub const DRAWING_GUIDE_ID_BYTES: usize = 4_096;

/// ↔️ The coordinate a guide fixes: `x` is a vertical line, `y` a horizontal line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub enum DrawingGuideAxis { X, Y }

impl DrawingGuideAxis {
    /// 🔤️ The authored spelling.
    pub const fn as_str(self) -> &'static str {
        match self { Self::X => "x", Self::Y => "y" }
    }
    /// 📥️ Reads the authored spelling.
    pub fn parse(value: &str) -> Result<Self, &'static str> {
        match value { "x" => Ok(Self::X), "y" => Ok(Self::Y), _ => Err("drawing.guide.invalid") }
    }
    /// 🔢️ The coordinate index the geometry modules use.
    pub const fn index(self) -> usize {
        match self { Self::X => 0, Self::Y => 1 }
    }
}

/// 📏️ One guide; its identity is its key in the document's guide map.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingGuide {
    pub axis: DrawingGuideAxis,
    pub position: f64,
    pub locked: bool,
}

impl DrawingGuide {
    /// ✅️ Whether the position is finite and within reach.
    pub fn valid(&self) -> bool {
        self.position.is_finite() && self.position.abs() <= DRAWING_GUIDE_POSITION_MAXIMUM
    }
}

/// ✅️ Whether `id` can name a guide.
pub fn drawing_guide_id_valid(id: &str) -> bool {
    !id.is_empty() && id.len() <= DRAWING_GUIDE_ID_BYTES
}
