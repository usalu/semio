//! 🔣️ Portable rectangle projection of one stored drawing and its canonical wire form, schema-first from `🧬️schema/🔣️.json`. See [`super`].

use super::*;

/// 📏️ Most bytes one rectangle projection wire may take.
pub const RECTANGLE_PROJECTION_MAX_BYTES: usize = 1024;

/// 📏️ Most dash and gap lengths a portable outline carries.
pub const STROKE_DASH_CAPACITY: usize = 16;

/// ➖️ Portable dash pattern of at most [`STROKE_DASH_CAPACITY`] lengths, held inline so a view stays a fixed-size value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrokeDash {
    lengths: [f64; STROKE_DASH_CAPACITY],
    count: usize,
}
semio_framework_value::artifact_retire_leaf!(StrokeDash);

impl StrokeDash {
    /// 🧵️ The pattern of `lengths`, or `None` beyond the capacity.
    pub fn new(lengths: &[f64]) -> Option<Self> {
        let mut dash = Self { count: lengths.len(), ..Self::default() };
        dash.lengths.get_mut(..lengths.len())?.copy_from_slice(lengths);
        Some(dash)
    }

    /// 🔎️ The dash and gap lengths; empty is a solid line.
    pub fn lengths(&self) -> &[f64] {
        &self.lengths[..self.count]
    }
}

impl serde::Serialize for StrokeDash {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.lengths().serialize(serializer)
    }
}

impl<'de> serde::Deserialize<'de> for StrokeDash {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let lengths = <Vec<f64> as serde::Deserialize>::deserialize(deserializer)?;
        Self::new(&lengths).ok_or_else(|| serde::de::Error::custom("dash pattern exceeds the portable capacity"))
    }
}

/// 🖌️ Portable solid outline with its cap, join and dash; members are declared in the wire's ascending key order.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RectangleStroke {
    pub cap: LineCap,
    pub color: [f64; 4],
    pub dash: StrokeDash,
    pub join: LineJoin,
    pub width: f64,
}
semio_framework_value::artifact_retire_leaf!(RectangleStroke);

/// 🖼️ Portable authoritative rectangle: identity transform, opaque, unclipped, solid fill and outline only.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RectangleView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<[f64; 4]>,
    pub height: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<RectangleStroke>,
    pub width: f64,
    pub x: f64,
    pub y: f64,
}

impl RectangleView {
    fn finite(&self) -> bool {
        [self.x, self.y, self.width, self.height].iter().chain(self.fill.iter().flatten()).chain(self.stroke.iter().flat_map(|stroke| stroke.color.iter().chain(stroke.dash.lengths()).chain([&stroke.width]))).all(|value| value.is_finite())
    }
}

/// 🔣️ Encodes the canonical wire; no portable rectangle, or one beyond the wire bound, is the empty string.
pub fn encode_rectangle_projection(view: Option<RectangleView>) -> String {
    view.filter(RectangleView::finite).and_then(|view| serde_json::to_string(&view).ok()).filter(|wire| wire.len() <= RECTANGLE_PROJECTION_MAX_BYTES).unwrap_or_default()
}

/// 🔣️ Decodes only the canonical wire, refusing unknown members, non-finite numbers and any non-canonical spelling.
pub fn decode_rectangle_projection(wire: &str) -> Result<RectangleView, ValueError> {
    let refuse = || ValueError::literal(ValueRefusalKind::InvalidValue, "rectangle projection is not canonical");
    if wire.len() > RECTANGLE_PROJECTION_MAX_BYTES {
        return Err(refuse());
    }
    let view: RectangleView = serde_json::from_str(wire).map_err(|_| refuse())?;
    (encode_rectangle_projection(Some(view)) == wire).then_some(view).ok_or_else(refuse)
}

/// 🖼️ Projects an authored rectangle node, or `None` when any style or placement is not portable.
pub(in crate::store_and_geometry) fn rectangle_view(node: &StoredNode) -> Option<RectangleView> {
    let DrawingNode::Rect { x, y, width, height } = &node.node else { return None };
    (node.transform == Affine2D::identity() && node.clip.is_none() && node.opacity == 1.0 && node.fill_rule.is_none() && node.miter_limit.is_none()).then_some(())?;
    Some(RectangleView { x: *x, y: *y, width: *width, height: *height, fill: portable_fill(&node.fill)?, stroke: portable_stroke(&node.stroke)? })
}

pub(super) fn portable_fill(fill: &Option<FillStyle>) -> Option<Option<[f64; 4]>> {
    match fill {
        None => Some(None),
        Some(FillStyle::Solid { color }) => Some(Some(*color)),
        Some(_) => None,
    }
}

pub(super) fn portable_stroke(stroke: &Option<StrokeStyle>) -> Option<Option<RectangleStroke>> {
    match stroke {
        None => Some(None),
        Some(stroke) => StrokeDash::new(&stroke.dash).map(|dash| Some(RectangleStroke { cap: stroke.cap, color: stroke.color, dash, join: stroke.join, width: stroke.width })),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
