//! 🔣️ Portable rectangle projection of one stored drawing and its canonical wire form, schema-first from `🧬️schema/🔣️.json`. See [`super`].

use super::*;

/// 📏️ Most bytes one rectangle projection wire may take.
pub const RECTANGLE_PROJECTION_MAX_BYTES: usize = 512;

/// 🖌️ Portable solid outline: butt caps, miter joins and no dashes.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RectangleStroke {
    pub color: [f64; 4],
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
        [self.x, self.y, self.width, self.height].iter().chain(self.fill.iter().flatten()).chain(self.stroke.iter().flat_map(|stroke| stroke.color.iter().chain([&stroke.width]))).all(|value| value.is_finite())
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
    (node.transform == Affine2D::identity() && node.clip.is_none() && node.opacity == 1.0).then_some(())?;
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
        Some(stroke) if stroke.cap == LineCap::Butt && stroke.join == LineJoin::Miter && stroke.dash.is_empty() => Some(Some(RectangleStroke { color: stroke.color, width: stroke.width })),
        Some(_) => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
