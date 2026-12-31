//! 📐️ Scope geometry the vector writers share: painted extents, hard mask outlines, effect reach and the flat wedges of a conic gradient, without any output format.
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneNode, DocumentSceneContent};
use semio_framework_pixels::editing::{MAX_IMAGE_PIXELS, MAX_IMAGE_SIDE};
use semio_framework_pixels::compositing::effect::{effect_spread, CompositeEffect, CompositeShadow};
use semio_s_artifact_draw_drawing_model::{DrawingSceneEffect, DrawingSceneShadow, FillStyle, GradientStop, StrokeStyle, PathSegment};
use semio_s_artifact_draw_drawing_geometry::arc_geometry;
use semio_s_artifact_draw_drawing_scene::view::prepared_segment_bounds;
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
/// 🌗️ Adds blur and the directional reach of its translated shadow.
pub(crate) fn add_effect_insets(insets: &mut [f64; 4], effect: DrawingSceneEffect) {
    let blur = (3.0 * effect.blur).ceil();
    if let Some(shadow) = effect.shadow {
        let halo = 3.0 * shadow.blur;
        for (inset, offset) in insets.iter_mut().zip([-shadow.dx, -shadow.dy, shadow.dx, shadow.dy]) {
            *inset += blur + ((offset + halo).ceil() + 1.0).max(0.0);
        }
    } else {
        for inset in insets { *inset += blur; }
    }
}

/// 🖼️ Unions world bounds after expanding one member by its directional reach.
pub(crate) fn union_expanded(bounds: &mut [f64; 4], member: [f64; 4], reach: [f64; 4]) {
    *bounds = [
        bounds[0].min(member[0] - reach[0]), bounds[1].min(member[1] - reach[1]),
        bounds[2].max(member[2] + reach[2]), bounds[3].max(member[3] + reach[3]),
    ];
}
/// 📐️ Highest scale permitted by an area limit after reserving pixel-space padding.
fn fit_raster_scale(width: f64, height: f64, pad: f64, limit: f64) -> f64 {
    let cross=pad*(width+height);
    let room=limit-pad*pad;
    if room>0.0 { 2.0*room/((cross*cross+4.0*width*height*room).sqrt()+cross) } else { 0.0 }
}

/// 🖨️ Clips the output and fits both it and its effect input halo inside the raster contract.
pub(crate) fn effect_raster_extent(bounds: [f64;4], page: [f64;4], full: f64, limit: f64, effects: usize, sample_halo: f64) -> Option<([f64;2],f64,u32,u32)> {
    let [x,y,width,height]=page;
    let [left,top,right,bottom]=[x.max(bounds[0]),y.max(bounds[1]),(x+width).min(bounds[2]),(y+height).min(bounds[3])];
    if !(right>left&&bottom>top) { return None; }
    let full_width=(right*full).ceil()-(left*full).floor();
    let full_height=(bottom*full).ceil()-(top*full).floor();
    let full_halo=2.0*(sample_halo*full).ceil();
    let(source_width,source_height)=(full_width+full_halo,full_height+full_halo);
    let(side,area)=(f64::from(MAX_IMAGE_SIDE),MAX_IMAGE_PIXELS as f64);
    let(mut scale,mut guard)=(full,0.0);
    if full_width*full_height>limit||source_width>side||source_height>side||source_width*source_height>area {
        guard=2.0*effects as f64;
        let(w,h,pad)=(right-left,bottom-top,2.0*(guard+1.0));
        let input_w=w+2.0*sample_halo;
        let input_h=h+2.0*sample_halo;
        let input_pad=pad+if sample_halo>0.0 { 6.0*effects as f64 } else { 0.0 };
        scale=full.min(fit_raster_scale(w,h,pad,limit))
            .min((side-input_pad)/input_w.max(input_h))
            .min(fit_raster_scale(input_w,input_h,input_pad,area));
        if !(scale>0.0) { return None; }
    }
    let origin=[(x*scale).floor().max((left*scale).floor()-guard),(y*scale).floor().max((top*scale).floor()-guard)];
    let wide=(((x+width)*scale).ceil().min((right*scale).ceil()+guard)-origin[0]).max(1.0) as u32;
    let high=(((y+height)*scale).ceil().min((bottom*scale).ceil()+guard)-origin[1]).max(1.0) as u32;
    Some((origin,scale,wide,high))
}
/// 📍️ One point under an affine matrix.
pub(crate) fn place(m: [f64; 6], p: [f64; 2]) -> [f64; 2] { [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]] }
/// 📌️ Expands world bounds by a transformed point and world padding.
pub(crate) fn extend_point(bounds: &mut [f64; 4], m: [f64; 6], point: [f64; 2], pad: f64) {
    extend_world(bounds, place(m, point), pad);
}

fn extend_world(bounds: &mut [f64; 4], [x, y]: [f64; 2], pad: f64) {
    *bounds = [bounds[0].min(x - pad), bounds[1].min(y - pad), bounds[2].max(x + pad), bounds[3].max(y + pad)];
}

/// 🖼️ Accumulates transformed path bounds from one segment per turn.
#[derive(Default)]
pub(crate) struct PaintPathCursor {
    from: Option<[f64; 2]>,
    start: Option<[f64; 2]>,
}

impl PaintPathCursor {
    pub(crate) fn extend(&mut self, bounds: &mut [f64; 4], m: [f64; 6], segment: &PathSegment, pad: f64) {
        let to = match *segment {
            PathSegment::Move { to } => { self.start = Some(to); to }
            PathSegment::Line { to } => to,
            PathSegment::Quad { ctrl, to } => { extend_point(bounds, m, ctrl, pad); to }
            PathSegment::Cubic { ctrl1, ctrl2, to } => {
                extend_point(bounds, m, ctrl1, pad);
                extend_point(bounds, m, ctrl2, pad);
                to
            }
            PathSegment::Arc { to, .. } => {
                if let Some(from) = self.from {
                    let [x, y, width, height] = prepared_segment_bounds(segment, from, self.start.unwrap_or(from), m);
                    extend_world(bounds, [x, y], pad);
                    extend_world(bounds, [x + width, y + height], pad);
                }
                to
            }
            PathSegment::Close => { self.from = self.start; return; }
        };
        extend_point(bounds, m, to, pad);
        self.from = Some(to);
    }
}
/// ↔️ Whether two extents share no area.
pub(crate) fn apart(a: [f64; 4], b: [f64; 4]) -> bool { a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1] }
/// 📏️ Incremental radius of a path from the conic centre, in local space.
#[derive(Default)]
pub(crate) struct ConicPathReach {
    from: Option<[f64; 2]>,
    start: Option<[f64; 2]>,
}

impl ConicPathReach {
    pub(crate) fn include(&mut self, segment: &PathSegment, cx: f64, cy: f64) -> f64 {
        let from = self.from;
        let far = |point: [f64; 2]| (point[0] - cx).hypot(point[1] - cy);
        match *segment {
            PathSegment::Move { to } => { self.from = Some(to); self.start = Some(to); far(to) }
            PathSegment::Line { to } => { self.from = Some(to); far(to) }
            PathSegment::Quad { ctrl, to } => { self.from = Some(to); far(ctrl).max(far(to)) }
            PathSegment::Cubic { ctrl1, ctrl2, to } => { self.from = Some(to); far(ctrl1).max(far(ctrl2)).max(far(to)) }
            PathSegment::Arc { rx, ry, rotation, large_arc, sweep, to } => {
                self.from = Some(to);
                let arc = from.and_then(|from| arc_geometry(from, [rx, ry], rotation, large_arc, sweep, to));
                arc.map_or_else(|| far(to), |arc| far(arc.center) + arc.radii[0].max(arc.radii[1]))
            }
            PathSegment::Close => { self.from = self.start; 0.0 }
        }
    }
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
