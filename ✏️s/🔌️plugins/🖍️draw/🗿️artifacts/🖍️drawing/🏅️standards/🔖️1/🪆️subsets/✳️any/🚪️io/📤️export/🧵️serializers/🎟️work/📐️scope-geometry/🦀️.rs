//! 📐️ Scope geometry the vector writers share: painted extents, hard mask outlines, effect reach and the flat wedges of a conic gradient, without any output format.
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneNode, DocumentSceneContent};
use semio_framework_pixels::compositing::effect::{effect_spread, CompositeEffect, CompositeShadow};
use semio_s_artifact_draw_drawing_model::{DrawingSceneEffect, DrawingSceneShadow, FillStyle, GradientStop, StrokeStyle, PathSegment};
use semio_framework_value_persistent::list::PagedList;

/// 🥧️ Flat wedges of one conic gradient: one degree each.
pub(crate) const CONIC_WEDGES: usize = 360;
/// 🫙️ The extent of nothing.
pub(crate) const UNPAINTED: [f64; 4] = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];

/// 🖌️ Fill, stroke and winding rule of a painted node.
pub(crate) fn paint(node: &DocumentSceneNode) -> (Option<&FillStyle>, Option<&StrokeStyle>, &str) {
    match &node.content { DocumentSceneContent::Path { fill, stroke, fill_rule, .. } | DocumentSceneContent::Glyphs { fill, stroke, fill_rule, .. } => (fill.as_ref(), stroke.as_ref(), fill_rule.as_str()), _ => (None, None, "nonzero") }
}
/// ✂️ Whether one mask member is a hard outline: an opaque unstroked shape that nothing fades, filters or blends.
pub(crate) fn hard_outline(node: &DocumentSceneNode, depth: usize) -> bool {
    node.opacity == 1.0 && node.blend_mode == "normal" && node.groups[depth + 1].blend_mode == "maskAlpha" && node.groups[depth + 1].opacity == 1.0 && node.groups[depth + 1].effect.is_none() && node.groups[depth + 2..].iter().all(|group| group.opacity == 1.0 && group.blend_mode == "normal" && group.effect.is_none()) && matches!(paint(node), (Some(FillStyle::Solid { color }), stroke, _) if color[3] == 1.0 && stroke.is_none_or(|stroke| stroke.width <= 0.0))
}
/// 🔍️ One effect in pixels at `k` pixels per unit.
pub(crate) fn scaled(effect: DrawingSceneEffect, k: f64) -> DrawingSceneEffect { DrawingSceneEffect { blur: effect.blur * k, shadow: effect.shadow.map(|shadow| DrawingSceneShadow { dx: shadow.dx * k, dy: shadow.dy * k, blur: shadow.blur * k, color: shadow.color }) } }
/// ✨️ How far one effect paints beyond its content.
pub(crate) fn spread(effect: DrawingSceneEffect) -> f64 { effect_spread(&CompositeEffect { blur: effect.blur, shadow: effect.shadow.map(|shadow| CompositeShadow { dx: shadow.dx, dy: shadow.dy, blur: shadow.blur, color: shadow.color }) }) }
/// 📍️ One point under an affine matrix.
pub(crate) fn place(m: [f64; 6], p: [f64; 2]) -> [f64; 2] { [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]] }
/// 📐️ Grows an extent by one segment's control points; arcs by their largest diameter.
pub(crate) fn extend(bounds: &mut [f64; 4], m: [f64; 6], segment: &PathSegment, pad: f64) {
    let norm = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2] + m[3] * m[3]).sqrt();
    let mut add = |p: [f64; 2], pad: f64| { let [x, y] = place(m, p); *bounds = [bounds[0].min(x - pad), bounds[1].min(y - pad), bounds[2].max(x + pad), bounds[3].max(y + pad)]; };
    match segment { PathSegment::Move { to } | PathSegment::Line { to } => add(*to, pad), PathSegment::Quad { ctrl, to } => { add(*ctrl, pad); add(*to, pad) } PathSegment::Cubic { ctrl1, ctrl2, to } => { add(*ctrl1, pad); add(*ctrl2, pad); add(*to, pad) } PathSegment::Arc { rx, ry, to, .. } => add(*to, pad + 2.0 * rx.abs().max(ry.abs()) * norm), PathSegment::Close => {} }
}
/// ↔️ Whether two extents share no area.
pub(crate) fn apart(a: [f64; 4], b: [f64; 4]) -> bool { a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1] }
/// 📏️ The farthest one segment can lie from a centre.
pub(crate) fn reach(segment: &PathSegment, cx: f64, cy: f64) -> f64 {
    let far = |point: &[f64; 2]| (point[0] - cx).hypot(point[1] - cy);
    match segment { PathSegment::Move { to } | PathSegment::Line { to } => far(to), PathSegment::Quad { ctrl, to } => far(ctrl).max(far(to)), PathSegment::Cubic { ctrl1, ctrl2, to } => far(ctrl1).max(far(ctrl2)).max(far(to)), PathSegment::Arc { rx, ry, to, .. } => far(to) + 2.0 * rx.abs().max(ry.abs()), PathSegment::Close => 0.0 }
}
/// 🥧️ Corners and flat colour of wedge `part`: the centre and two points at radius `2 * reach`, coloured at the middle angle. `order` lists the stops by offset.
pub(crate) fn conic_wedge(center: [f64; 2], angle: f64, reach: f64, part: usize, stops: &PagedList<GradientStop, {usize::MAX}>, order: &[usize]) -> ([[f64; 2]; 3], [f64; 4]) {
    let [cx, cy] = center;
    let turn = |step: f64| angle + step / CONIC_WEDGES as f64 * std::f64::consts::TAU;
    let (from, to, k) = (turn(part as f64), turn(part as f64 + 1.0), 2.0 * reach);
    let at = (part as f64 + 0.5) / CONIC_WEDGES as f64;
    let right = order.partition_point(|&index| stops[index].offset <= at);
    let color = if right == 0 { stops[order[0]].color } else if right == order.len() { stops[order[right - 1]].color } else {
        let (a, b) = (&stops[order[right - 1]], &stops[order[right]]);
        let t = (at - a.offset) / (b.offset - a.offset);
        std::array::from_fn(|channel| a.color[channel] + (b.color[channel] - a.color[channel]) * t)
    };
    ([[cx, cy], [cx + k * from.cos(), cy + k * from.sin()], [cx + k * to.cos(), cy + k * to.sin()]], color)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
