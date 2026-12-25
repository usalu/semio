//! 🧱️ Hatches (boundary loops, solid and pattern fill), solids, heavy polylines, attributes, MTEXT and rays.
//! [Hatch boundary paths](https://ezdxf.readthedocs.io/en/stable/dxfentities/hatch.html)

use std::f64::consts::TAU;

use semio_s_artifact_stdio_dwg_snapshot_objects_entities::*;

use crate::scene::curves::{bulge_arc, cubic_spans, Curve, Nurbs};
use crate::scene::math::*;
use crate::scene::project::{body, Context, Projector, Style, CHARACTER_ADVANCE};
use crate::scene::style::Paint;
use crate::scene::text::{mtext_lines, DwgTextRun};
use crate::scene::{DwgFill, DwgGripKind, DwgTextAlign};

const MAXIMUM_HATCH_PIECES: usize = 50_000;

/// 🧱️ The parts of a family of parallel dashed lines inside closed rings (even-odd).
pub fn hatch_lines(rings: &[Vec<P>], angle: f64, base: P, offset: P, dashes: &[f64], budget: usize) -> Option<Vec<(P, P)>> {
    let direction = polar(angle, 1.0);
    let normal = left(direction);
    let spacing = dot(offset, normal);
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for point in rings.iter().flatten() {
        let height = dot(sub(*point, base), normal);
        (low, high) = (low.min(height), high.max(height));
    }
    if !(low <= high) || spacing.abs() <= 0.0 || !spacing.is_finite() {
        return Some(Vec::new());
    }
    let (from, to) = if spacing > 0.0 { (low / spacing, high / spacing) } else { (high / spacing, low / spacing) };
    if (to - from) > budget as f64 {
        return None;
    }
    let period: f64 = dashes.iter().map(|dash| dash.abs()).sum();
    let mut pieces = Vec::new();
    for k in from.ceil() as i64..=to.floor() as i64 {
        let origin = add(base, mul(offset, k as f64));
        let mut crossings: Vec<f64> = rings
            .iter()
            .flat_map(|ring| (0..ring.len()).map(move |i| (ring[i], ring[(i + 1) % ring.len()])))
            .filter_map(|(a, b)| {
                let (ha, hb) = (dot(sub(a, origin), normal), dot(sub(b, origin), normal));
                ((ha > 0.0) != (hb > 0.0)).then(|| dot(sub(lerp(a, b, ha / (ha - hb)), origin), direction))
            })
            .collect();
        crossings.sort_by(f64::total_cmp);
        for span in crossings.chunks_exact(2) {
            let mut piece = |a: f64, b: f64| pieces.push((add(origin, mul(direction, a)), add(origin, mul(direction, b))));
            if dashes.len() < 2 || period <= 0.0 {
                piece(span[0], span[1]);
                continue;
            }
            let first = (span[0] / period).floor();
            if (span[1] - span[0]) / period > budget as f64 || (first + 1.0) * period <= first * period {
                return None;
            }
            for cycle in 0..=(span[1] / period - first).ceil() as usize {
                let start = (first + cycle as f64) * period;
                let mut along = 0.0;
                for dash in dashes {
                    let (from, to) = (start + along, start + along + dash.abs());
                    along += dash.abs();
                    let inked = if *dash > 0.0 { to > span[0] && from < span[1] } else { *dash == 0.0 && from >= span[0] && from <= span[1] };
                    if inked {
                        piece(from.max(span[0]), to.min(span[1]));
                    }
                }
            }
        }
        if pieces.len() > budget {
            return None;
        }
    }
    Some(pieces)
}

/// 🧱️ One boundary path as curves in hatch coordinates.
fn boundary(path: &DwgHatchPath) -> Vec<Curve> {
    let xy = |values: &[f64], at: usize| [values.get(at).copied().unwrap_or_default(), values.get(at + 1).copied().unwrap_or_default()];
    if path.flags & 2 != 0 {
        let count = path.vertices.len();
        return (0..count).map(|i| bulge_arc(xy(&path.vertices[i].point, 0), xy(&path.vertices[(i + 1) % count].point, 0), path.vertices[i].bulge)).collect();
    }
    let mut curves = Vec::new();
    for edge in &path.edges {
        let turn = if edge.counter_clockwise { 1.0 } else { -1.0 };
        let sweep = (edge.end_angle - edge.start_angle).rem_euclid(TAU);
        let sweep = turn * if sweep < 1e-9 { TAU } else { sweep };
        match edge.kind {
            DwgHatchEdgeKind::Line => curves.push(Curve::Segment(xy(&edge.points, 0), xy(&edge.points, 2))),
            DwgHatchEdgeKind::CircularArc => curves.push(Curve::Conic { center: xy(&edge.points, 0), u: [edge.radius, 0.0], v: [0.0, edge.radius], start: turn * edge.start_angle, sweep }),
            DwgHatchEdgeKind::EllipticalArc => {
                let major = xy(&edge.points, 2);
                curves.push(Curve::Conic { center: xy(&edge.points, 0), u: major, v: mul(left(major), edge.axis_ratio), start: turn * edge.start_angle, sweep });
            }
            DwgHatchEdgeKind::Spline => {
                let controls: Vec<P3> = edge.control_points.chunks_exact(2).map(|p| [p[0], p[1], 0.0]).collect();
                let weights: &[f64] = if edge.rational { &edge.weights } else { &[] };
                if let Some(nurbs) = Nurbs::new(edge.degree as usize, &controls, &edge.knots, weights, edge.periodic) {
                    let mut spans = Vec::new();
                    nurbs.beziers().iter().for_each(|polygon| cubic_spans(polygon, &mut spans));
                    curves.extend(spans.iter().map(|span| Curve::Cubic(span.map(|p| [p[0], p[1]]))));
                }
            }
        }
    }
    curves
}

/// 📐️ Even-odd area of nested rings: each ring counts against the rings that contain it.
fn even_odd_area(rings: &[Vec<P>], areas: &[f64]) -> f64 {
    let holds = |ring: &[P], point: P| (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()])).filter(|(a, b)| (a[1] > point[1]) != (b[1] > point[1]) && point[0] < a[0] + (point[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])).count() % 2 == 1;
    rings
        .iter()
        .enumerate()
        .map(|(i, ring)| {
            let depth = ring.first().map_or(0, |point| rings.iter().enumerate().filter(|(j, other)| *j != i && areas[*j] > areas[i] && holds(other, *point)).count());
            if depth % 2 == 0 { areas[i] } else { -areas[i] }
        })
        .sum::<f64>()
        .abs()
}

impl Projector<'_> {
    pub(crate) fn hatch(&mut self, handle: u64, hatch: &DwgHatchEntity, style: &Style, context: &Context) {
        let transform = context.transform.then(&Affine::object(&hatch.extrusion));
        let z = hatch.elevation;
        let place = |p: P| transform.point([p[0], p[1], z]);
        let local: Vec<Vec<Curve>> = hatch.paths.iter().map(boundary).filter(|curves| !curves.is_empty()).collect();
        let outlines: Vec<Vec<Curve>> = local
            .iter()
            .map(|curves| {
                curves
                    .iter()
                    .map(|curve| match *curve {
                        Curve::Segment(a, b) => Curve::Segment(place(a), place(b)),
                        Curve::Conic { center, u, v, start, sweep } => Self::arc(&transform, [center[0], center[1], z], [u[0], u[1], 0.0], [v[0], v[1], 0.0], start, sweep),
                        Curve::Cubic(c) => Curve::Cubic(c.map(place)),
                    })
                    .collect()
            })
            .collect();
        let rings: Vec<Vec<P>> = local
            .iter()
            .map(|curves| {
                let mut ring = Vec::new();
                curves.iter().for_each(|curve| curve.flatten(32, &mut ring));
                ring
            })
            .collect();
        let areas: Vec<f64> = local.iter().map(|curves| curves.first().map_or(0.0, |first| curves.iter().map(|curve| curve.area(first.start())).sum::<f64>().abs())).collect();
        if !context.nested {
            let magnification = transform.magnification();
            self.out.area = Some(even_odd_area(&rings, &areas) * magnification * magnification);
        }
        if let Some(point) = outlines.first().and_then(|curves| curves.first()) {
            self.grip(context, DwgGripKind::Vertex(0), point.start());
        }
        let boundaries: Vec<Curve> = outlines.iter().flatten().copied().collect();
        if hatch.solid || hatch.gradient.enabled != 0 {
            let first = self.out.items.len();
            self.area(handle, style, outlines, boundaries);
            if hatch.gradient.enabled != 0 {
                if let (Some(rgb), Some(item)) = (hatch.gradient.colors.first().map(|stop| stop.color.rgb), self.out.items.get_mut(first)) {
                    let paint = Paint::packed(rgb);
                    item.fill = Some(DwgFill { color: paint.color, foreground: false });
                }
            }
            return;
        }
        let mut segments = Vec::new();
        for line in &hatch.pattern_lines {
            let pair = |values: &[f64]| [values.first().copied().unwrap_or_default(), values.get(1).copied().unwrap_or_default()];
            let budget = MAXIMUM_HATCH_PIECES.saturating_sub(segments.len());
            let Some(pieces) = hatch_lines(&rings, line.angle, pair(&line.base), pair(&line.offset), &line.dashes, budget) else {
                let mut faint = style.clone();
                faint.paint.color[3] *= 0.35;
                self.area(handle, &faint, outlines, boundaries);
                return;
            };
            segments.extend(pieces.into_iter().map(|(a, b)| Curve::Segment(place(a), place(b))));
        }
        let mut solid_style = style.clone();
        solid_style.dashes.clear();
        self.stroke(handle, &solid_style, segments, false);
    }

    pub(crate) fn solid(&mut self, handle: u64, solid: &DwgSolidEntity, style: &Style, context: &Context) {
        let transform = context.transform.then(&Affine::object(&solid.extrusion));
        let corners: Vec<P> = solid.corners.chunks_exact(2).map(|p| transform.point([p[0], p[1], solid.elevation])).collect();
        if corners.len() < 3 {
            return;
        }
        corners.iter().enumerate().for_each(|(i, point)| self.grip(context, DwgGripKind::Vertex(i), *point));
        let mut ring: Vec<P> = [0, 1, 3, 2].iter().filter_map(|&i| corners.get(i).copied()).collect();
        ring.dedup();
        let curves: Vec<Curve> = (0..ring.len()).map(|i| Curve::Segment(ring[i], ring[(i + 1) % ring.len()])).collect();
        self.out.closed = !context.nested;
        self.area(handle, style, vec![curves.clone()], curves);
    }

    pub(crate) fn polyline_2d(&mut self, handle: u64, polyline: &DwgPolyline2dEntity, style: &Style, context: &Context) {
        let mut vertices = Vec::with_capacity(polyline.vertex_handles.len());
        for child in &polyline.vertex_handles {
            self.depend(*child);
            if let Some(DwgEntityBody::Vertex2d(vertex)) = self.object(*child).and_then(body) {
                if vertex.flags & 16 == 0 {
                    let width = |own: f64, shared: f64| Some(if own > 0.0 { own } else { shared });
                    vertices.push(DwgLwPolylineVertex { point: vertex.point.iter().copied().take(2).collect(), bulge: vertex.bulge, vertex_id: None, start_width: width(vertex.start_width, polyline.start_width), end_width: width(vertex.end_width, polyline.end_width) });
                }
            }
        }
        let light = DwgLwPolylineEntity { common: polyline.common.clone(), closed: polyline.flags & 1 != 0, constant_width: None, elevation: polyline.elevation, thickness: polyline.thickness, extrusion: polyline.extrusion.clone(), vertices };
        self.polyline(handle, &light, style, context);
    }

    pub(crate) fn attribute(&mut self, handle: u64, attribute: &DwgAttributeEntity, value: &str, style: &Style, context: &Context) {
        let text = DwgTextEntity {
            common: attribute.common.clone(),
            elevation: attribute.elevation,
            insertion: attribute.insertion.clone(),
            alignment: attribute.alignment.clone(),
            extrusion: attribute.extrusion.clone(),
            thickness: attribute.thickness,
            oblique_angle: attribute.oblique_angle,
            rotation: attribute.rotation,
            height: attribute.height,
            width_factor: attribute.width_factor,
            value: value.to_string(),
            generation: attribute.generation,
            horizontal_alignment: attribute.horizontal_alignment,
            vertical_alignment: attribute.vertical_alignment,
            style_handle: attribute.style_handle,
        };
        self.text(handle, &text, style, context);
    }

    pub(crate) fn multiline(&mut self, handle: u64, text: &DwgMTextEntity, style: &Style, context: &Context) {
        let insertion = p3(&text.insertion);
        let normal = Affine::object(&text.extrusion).columns[2];
        let mut x = p3(&text.x_axis_direction);
        if x == [0.0; 3] {
            x = [1.0, 0.0, 0.0];
        }
        let span = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
        x = x.map(|value| value / span);
        let y = [normal[1] * x[2] - normal[2] * x[1], normal[2] * x[0] - normal[0] * x[2], normal[0] * x[1] - normal[1] * x[0]];
        let frame = context.transform.then(&Affine { columns: [x, y, normal], translation: insertion });
        let lines = wrap(mtext_lines(&text.value, text.height), text.rectangle_width / (CHARACTER_ADVANCE * text.height));
        let attachment = text.attachment.clamp(1, 9) - 1;
        let spacing = text.height * 5.0 / 3.0 * if text.line_spacing_factor > 0.0 { text.line_spacing_factor } else { 1.0 };
        let total = text.height + spacing * lines.len().saturating_sub(1) as f64;
        let top = match attachment / 3 {
            0 => -text.height,
            1 => total / 2.0 - text.height,
            _ => total - text.height,
        };
        let align = [DwgTextAlign::Left, DwgTextAlign::Center, DwgTextAlign::Right][usize::from(attachment % 3)];
        let placed: Vec<_> = lines.into_iter().enumerate().filter_map(|(i, runs)| self.line_of_text(&frame, [0.0, top - spacing * i as f64, 0.0], 0.0, text.height, 1.0, 0.0, align, None, [false, false], runs)).collect();
        let at = context.transform.point(insertion);
        self.grip(context, DwgGripKind::Insertion, at);
        self.texts(handle, style, placed, at);
    }

    pub(crate) fn ray(&mut self, handle: u64, ray: &DwgRayEntity, both: bool, style: &Style, context: &Context) {
        let origin = context.transform.point(p3(&ray.point));
        let direction = unit(context.transform.vector(p3(&ray.direction)));
        let reach = self.settings.ray_reach;
        let from = if both { add(origin, mul(direction, -reach)) } else { origin };
        self.grip(context, DwgGripKind::Vertex(0), origin);
        self.grip(context, DwgGripKind::Vertex(1), add(origin, direction));
        let first = self.out.items.len();
        self.stroke(handle, style, vec![Curve::Segment(from, add(origin, mul(direction, reach)))], false);
        if let Some(item) = self.out.items.get_mut(first) {
            item.unbounded = true;
        }
    }
}

/// ↩️ Breaks lines at word boundaries once they exceed `limit` characters.
fn wrap(lines: Vec<Vec<DwgTextRun>>, limit: f64) -> Vec<Vec<DwgTextRun>> {
    if !(limit >= 1.0) || !limit.is_finite() {
        return lines;
    }
    let mut wrapped = Vec::new();
    for line in lines {
        let mut current: Vec<DwgTextRun> = Vec::new();
        let mut used = 0.0;
        for run in line {
            for word in run.text.split_inclusive(' ') {
                let width = word.trim_end().chars().count() as f64 * run.height_factor;
                if used > 0.0 && used + width > limit {
                    wrapped.push(std::mem::take(&mut current));
                    used = 0.0;
                }
                used += word.chars().count() as f64 * run.height_factor;
                match current.last_mut() {
                    Some(last) if (DwgTextRun { text: String::new(), ..last.clone() }) == (DwgTextRun { text: String::new(), ..run.clone() }) => last.text.push_str(word),
                    _ => current.push(DwgTextRun { text: word.to_string(), ..run.clone() }),
                }
            }
        }
        wrapped.push(current);
    }
    wrapped
}
