//! 🧵️ Binds a text layer's baseline to the geometry of another layer; a reference to a deleted layer lays the text out straight.

/// ↔️ Side of the referenced path the glyphs stand on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub enum DrawingTextPathSide { #[default] Left, Right }

impl DrawingTextPathSide {
    pub const fn as_str(self) -> &'static str {
        match self { Self::Left => "left", Self::Right => "right" }
    }
    pub fn parse(value: &str) -> Result<Self, &'static str> {
        match value { "left" => Ok(Self::Left), "right" => Ok(Self::Right), _ => Err("drawing.text.invalid-text-path-side") }
    }
}

/// 🧵️ The path or shape layer a text follows, the arc length where its line starts and the side it stands on.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingTextPath {
    pub layer_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    pub start_offset: f64,
    pub side: DrawingTextPathSide,
}

impl DrawingTextPath {
    /// ✅️ Whether the reference names a layer and starts at an admitted arc length.
    pub fn valid(&self) -> bool {
        !self.layer_id.is_empty() && self.start_offset.abs() <= crate::typography::MAX_TEXT_EXTENT
    }
}

/// 📏️ The vertex `[x, y, length, tx, ty]` that extends a measured polyline to `[x, y]`, keeping the curve's unit tangent there (zero when unknown); a jump adds no length.
pub fn measure_vertex(line: &[[f64; 5]], [x, y]: [f64; 2], jump: bool, [dx, dy]: [f64; 2]) -> [f64; 5] {
    let length = line.last().map_or(0.0, |last| last[2] + if jump { 0.0 } else { (x - last[0]).hypot(y - last[1]) });
    let size = dx.hypot(dy);
    let [dx, dy] = if size > 0.0 { [dx / size, dy / size] } else { [0.0, 0.0] };
    [x, y, length, dx, dy]
}

/// 🎯️ The point and unit tangent at arc length `at` of a measured polyline, or nothing beyond its ends.
pub fn point_at(line: &[[f64; 5]], at: f64) -> Option<([f64; 2], [f64; 2])> {
    if !(at >= 0.0 && at <= line.last()?[2]) { return None; }
    let next = line.partition_point(|vertex| vertex[2] < at).max(1);
    let next = next + line.get(next..)?.iter().position(|vertex| vertex[2] > line[next - 1][2])?;
    let (from, to) = (line[next - 1], line[next]);
    let span = (to[0] - from[0]).hypot(to[1] - from[1]);
    let chord = [(to[0] - from[0]) / span, (to[1] - from[1]) / span];
    let along = (at - from[2]) / (to[2] - from[2]);
    let [dx, dy] = [from[3] + (to[3] - from[3]) * along, from[4] + (to[4] - from[4]) * along];
    let size = dx.hypot(dy);
    let tangent = if size > 1e-9 { [dx / size, dy / size] } else { chord };
    Some(([from[0] + chord[0] * (at - from[2]), from[1] + chord[1] * (at - from[2])], tangent))
}

/// 🧭️ The rigid motion that stands one glyph on the path: its advance midpoint on the baseline moves to `point`, turned along `tangent`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphPlacement { pub anchor: [f64; 2], pub point: [f64; 2], pub tangent: [f64; 2] }

impl GlyphPlacement {
    /// 📍️ The placement of a glyph laid out straight along the baseline starting at `[x, y]` with its pen at `glyph_x`, or nothing when its midpoint leaves the path.
    pub fn on(line: &[[f64; 5]], path: &DrawingTextPath, [x, y]: [f64; 2], glyph_x: f64, advance: f64) -> Option<Self> {
        let middle = glyph_x + advance / 2.0;
        let at = path.start_offset + middle - x;
        let (point, tangent) = match path.side {
            DrawingTextPathSide::Left => point_at(line, at)?,
            DrawingTextPathSide::Right => point_at(line, line.last()?[2] - at).map(|(point, [tx, ty])| (point, [-tx, -ty]))?,
        };
        Some(Self { anchor: [middle, y], point, tangent })
    }

    /// 🔁️ One straight layout point moved onto the path.
    pub fn apply(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (along, below) = (x - self.anchor[0], y - self.anchor[1]);
        [self.point[0] + self.tangent[0] * along - self.tangent[1] * below, self.point[1] + self.tangent[1] * along + self.tangent[0] * below]
    }

    /// ✏️ One outline segment moved onto the path; the motion is rigid, so control points move with their curve.
    pub fn segment(&self, segment: crate::PathSegment) -> crate::PathSegment {
        use crate::PathSegment as S;
        match segment {
            S::Move { to } => S::Move { to: self.apply(to) },
            S::Line { to } => S::Line { to: self.apply(to) },
            S::Quad { ctrl, to } => S::Quad { ctrl: self.apply(ctrl), to: self.apply(to) },
            S::Cubic { ctrl1, ctrl2, to } => S::Cubic { ctrl1: self.apply(ctrl1), ctrl2: self.apply(ctrl2), to: self.apply(to) },
            S::Arc { rx, ry, rotation, large_arc, sweep, to } => S::Arc { rx, ry, rotation: rotation + self.tangent[1].atan2(self.tangent[0]).to_degrees(), large_arc, sweep, to: self.apply(to) },
            S::Close => S::Close,
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
