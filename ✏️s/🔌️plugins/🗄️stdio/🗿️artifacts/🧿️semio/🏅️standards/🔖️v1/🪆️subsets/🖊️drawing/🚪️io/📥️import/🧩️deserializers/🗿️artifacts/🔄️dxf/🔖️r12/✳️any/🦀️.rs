//! 📥️ `dxf` (r12) → `s.stdio.semio/v1/drawing` — real, honest ENTITY-to-PATH translation (dxf is
//! entity-shaped, `drawing` is path-shaped — see the master plan's own framing). Each real DXF
//! entity kind becomes an EXACT `DrawNode::Path` (circle/arc via true elliptical arcs, not
//! polygon approximation), grouped one `DrawLayer` per real on-disk DXF layer NAME (declared in
//! `TABLES/LAYER` or not — this leaf buckets by whatever `layer` string an entity actually
//! carries, so undeclared-but-used layers still keep their geometry).
//!
//! Honest lossy points (documented, never fabricated):
//! - DXF is y-up. Read as a page (y-down) every point becomes `(x, top - y)`, where `top` is
//!   `$EXTMAX` (also the canvas size) or, without it, the highest entity point; read as a world
//!   ([`DrawingAxis::World`]) every point stays as it is.
//! - `z` is dropped (drawing is 2D-only, matching the cad↔dxf bridge's own dimensionality note).
//! - `BLOCKS`/`INSERT` (block instancing) has no equivalent in `DrawNode`'s flat recursive scene
//!   graph (no instance-reference node kind) — both are dropped. Use the cad↔dxf bridge instead
//!   when block/insert fidelity matters (this is an architectural choice, not an oversight — cad
//!   is entity+block shaped, drawing is scene-graph shaped, per the master plan).
//! - `TEXT`'s height, rotation, width factor, oblique angle and mirroring become the text size and
//!   transform; `\U+XXXX` and `%%%` are decoded. Polyline bulges become exact arcs.
//! - `SOLID`'s 4-point quad becomes a closed 4-line `Path` — exact, not approximated.
//! - `ELLIPSE` becomes exact arcs. A `SPLINE` given by control points becomes exact Béziers up to degree 3, and 16 lines
//!   per knot span when it is rational or of higher degree; a spline given by fit points only is dropped.
//! - `LWPOLYLINE` reads like `POLYLINE`; `MTEXT` becomes one text per line without its formatting codes; `3DFACE`, `MESH` and
//!   polyface meshes become the outlines of their faces.
//! - `POINT` and every `DxfEntity::Other` kind (DIMENSION, HATCH, …) are dropped — no path node stands for them.
//!   [`dxf_dropped_entities`] counts what is left out.

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::DrawingAxis;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawingSourceTextMetadata, DrawingSourceTextSize, DrawingTextAffine, PathSegment, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dxf::{schema::snapshot::{DxfEntity, DxfValue}, DxfArc, DxfCircle, DxfInsert, DxfLine, DxfMText, DxfOther, DxfPolyline, DxfSolid, DxfText, DxfSnapshot};
use semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::modern_entities::modern_entity_codes;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId::ANY };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };

//#region 🔖️Geometry
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn ellipse_path(cx: f64, cy: f64, r: f64) -> Vec<PathSegment> {
    vec![
        PathSegment::MoveTo { to: SemioPoint2 { x: cx + r, y: cy } },
        PathSegment::ArcTo { rx: r, ry: r, x_rotation: 0.0, large_arc: true, sweep: true, to: SemioPoint2 { x: cx - r, y: cy } },
        PathSegment::ArcTo { rx: r, ry: r, x_rotation: 0.0, large_arc: true, sweep: true, to: SemioPoint2 { x: cx + r, y: cy } },
        PathSegment::Close,
    ]
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn arc_path(cx: f64, cy: f64, r: f64, start_deg: f64, end_deg: f64, axis: DrawingAxis, top: f64) -> Vec<PathSegment> {
    let at = |degrees: f64| SemioPoint2 { x: cx + r * degrees.to_radians().cos(), y: axis.map_y(cy + r * degrees.to_radians().sin(), top) };
    let large_arc = (end_deg - start_deg).rem_euclid(360.0) > 180.0;
    vec![PathSegment::MoveTo { to: at(start_deg) }, PathSegment::ArcTo { rx: r, ry: r, x_rotation: 0.0, large_arc, sweep: axis.sign() > 0.0, to: at(end_deg) }]
}

/// 🌙️ One polyline edge: a straight line, or the circular arc its bulge `tan(angle / 4)` states.
fn edge(from: SemioPoint2, to: SemioPoint2, bulge: f64, axis: DrawingAxis) -> PathSegment {
    let chord = (to.x - from.x).hypot(to.y - from.y);
    if bulge == 0.0 || chord == 0.0 {
        return PathSegment::LineTo { to };
    }
    let radius = chord * (1.0 + bulge * bulge) / (4.0 * bulge.abs());
    PathSegment::ArcTo { rx: radius, ry: radius, x_rotation: 0.0, large_arc: bulge.abs() > 1.0, sweep: bulge * axis.sign() > 0.0, to }
}
//#endregion 🔖️Geometry

//#region 🔖️Curves
/// 🔢️ Every number an entity states under `code`, in file order.
fn coded(codes: &[(i32, DxfValue)], code: i32) -> Vec<f64> {
    codes.iter().filter(|(key, _)| *key == code).filter_map(|(_, value)| match value {
        DxfValue::Double { value } => Some(*value),
        DxfValue::Int { value } => Some(*value as f64),
        _ => None,
    }).collect()
}

fn first(codes: &[(i32, DxfValue)], code: i32, otherwise: f64) -> f64 {
    coded(codes, code).first().copied().unwrap_or(otherwise)
}

/// 🥚️ An `ELLIPSE` (R13): centre, major axis, axis ratio and the parameter range, counter-clockwise about its normal.
fn ellipse_arcs(codes: &[(i32, DxfValue)], axis: DrawingAxis, top: f64) -> Option<Vec<PathSegment>> {
    let (cx, cy, mx, my) = (first(codes, 10, 0.0), first(codes, 20, 0.0), first(codes, 11, 0.0), first(codes, 21, 0.0));
    let (ratio, start, end) = (first(codes, 40, 1.0), first(codes, 41, 0.0), first(codes, 42, std::f64::consts::TAU));
    let turn = if first(codes, 230, 1.0) < 0.0 { -1.0 } else { 1.0 };
    let (rx, ry) = (mx.hypot(my), mx.hypot(my) * ratio.abs());
    if !(rx > 0.0 && ry > 0.0 && rx.is_finite() && ry.is_finite() && start.is_finite() && end.is_finite()) {
        return None;
    }
    let at = |t: f64| SemioPoint2 { x: cx + t.cos() * mx - t.sin() * turn * my * ratio.abs(), y: axis.map_y(cy + t.cos() * my + t.sin() * turn * mx * ratio.abs(), top) };
    let span = (end - start).rem_euclid(std::f64::consts::TAU);
    let full = span < 1e-9 || std::f64::consts::TAU - span < 1e-9;
    let arc = |to: f64, large_arc: bool| PathSegment::ArcTo { rx, ry, x_rotation: axis.sign() * my.atan2(mx).to_degrees(), large_arc, sweep: turn * axis.sign() > 0.0, to: at(to) };
    let mut segments = vec![PathSegment::MoveTo { to: at(start) }];
    if full {
        segments.extend([arc(start + std::f64::consts::PI, false), arc(start + std::f64::consts::TAU, false), PathSegment::Close]);
    } else {
        segments.push(arc(start + span, span > std::f64::consts::PI));
    }
    Some(segments)
}

/// 🌸️ The de Boor value of knot span `span` with one parameter per level, in homogeneous coordinates.
fn blossom(knots: &[f64], points: &[[f64; 3]], span: usize, parameters: &[f64]) -> [f64; 3] {
    let degree = parameters.len();
    let mut d = points[span - degree..=span].to_vec();
    for (level, u) in parameters.iter().enumerate() {
        let r = level + 1;
        for j in (r..=degree).rev() {
            let (low, high) = (knots[j + span - degree], knots[j + 1 + span - r]);
            let alpha = if high > low { (u - low) / (high - low) } else { 0.0 };
            d[j] = std::array::from_fn(|k| (1.0 - alpha) * d[j - 1][k] + alpha * d[j][k]);
        }
    }
    d[degree]
}

/// 〰️ A `SPLINE` (R13) given by its degree, knots, control points and weights.
fn spline_path(codes: &[(i32, DxfValue)], axis: DrawingAxis, top: f64) -> Option<Vec<PathSegment>> {
    let degree = first(codes, 71, 3.0) as usize;
    let (knots, xs, ys, weights) = (coded(codes, 40), coded(codes, 10), coded(codes, 20), coded(codes, 41));
    let count = xs.len();
    if !(1..=25).contains(&degree) || count <= degree || ys.len() != count || knots.len() != count + degree + 1 || knots.windows(2).any(|pair| !(pair[0] <= pair[1])) {
        return None;
    }
    let rational = weights.len() == count && weights.iter().any(|weight| *weight != weights[0]);
    let points: Vec<[f64; 3]> = (0..count).map(|i| { let w = if rational { weights[i] } else { 1.0 }; [xs[i] * w, ys[i] * w, w] }).collect();
    let place = |p: [f64; 3]| SemioPoint2 { x: p[0] / p[2], y: axis.map_y(p[1] / p[2], top) };
    let mut segments: Vec<PathSegment> = Vec::new();
    for span in degree..count {
        let (a, b) = (knots[span], knots[span + 1]);
        if a >= b {
            continue;
        }
        let bezier = |ends: usize| place(blossom(&knots, &points, span, &(0..degree).map(|i| if i < degree - ends { a } else { b }).collect::<Vec<_>>()));
        if segments.is_empty() {
            segments.push(PathSegment::MoveTo { to: bezier(0) });
        }
        match degree {
            1 if !rational => segments.push(PathSegment::LineTo { to: bezier(1) }),
            2 if !rational => segments.push(PathSegment::QuadTo { c: bezier(1), to: bezier(2) }),
            3 if !rational => segments.push(PathSegment::CubicTo { c1: bezier(1), c2: bezier(2), to: bezier(3) }),
            _ => segments.extend((1..=16).map(|step| PathSegment::LineTo { to: place(blossom(&knots, &points, span, &vec![a + (b - a) * f64::from(step) / 16.0; degree])) })),
        }
    }
    if first(codes, 70, 0.0) as i64 & 1 != 0 && !segments.is_empty() {
        segments.push(PathSegment::Close);
    }
    (!segments.is_empty()).then_some(segments)
}

//#endregion 🔖️Curves

//#region 🔖️Text
/// 🔤️ Decodes `\U+XXXX` characters and the `%%%` percent sign of an R12 string.
fn text_value(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(first) = rest.chars().next() {
        let escaped = rest.strip_prefix("\\U+").and_then(|tail| tail.get(..4)).and_then(|digits| u32::from_str_radix(digits, 16).ok()).and_then(char::from_u32);
        let (character, width) = match escaped {
            Some(character) => (character, 7),
            None if rest.starts_with("%%%") => ('%', 3),
            None => (first, first.len_utf8()),
        };
        out.push(character);
        rest = &rest[width..];
    }
    out
}

/// 🧭️ The text size and, for a rotated, stretched, slanted or mirrored text, the transform about its anchor.
fn text_metadata(height: f64, codes: &[(i32, DxfValue)], at: SemioPoint2, axis: DrawingAxis) -> Option<DrawingSourceTextMetadata> {
    let number = |code: i32| codes.iter().find(|(key, _)| *key == code).and_then(|(_, value)| match value {
        DxfValue::Double { value } => Some(*value),
        DxfValue::Int { value } => Some(*value as f64),
        _ => None,
    });
    let (rotation, width, oblique) = (number(50).unwrap_or(0.0).to_radians(), number(41).unwrap_or(1.0), number(51).unwrap_or(0.0).to_radians().tan());
    let mirror = if number(71).is_some_and(|flags| (flags as i64) & 4 != 0) { -1.0 } else { 1.0 };
    let (sin, cos) = rotation.sin_cos();
    let sign = axis.sign();
    let (a, b, c, d) = (width * cos, sign * width * sin, sign * (oblique * cos - mirror * sin), mirror * cos + oblique * sin);
    let transform = (rotation != 0.0 || width != 1.0 || oblique != 0.0 || mirror < 0.0).then(|| DrawingTextAffine { a, b, c, d, e: at.x - (a * at.x + c * at.y), f: at.y - (b * at.x + d * at.y) });
    let size = if height > 0.0 { DrawingSourceTextSize::unitless(height).ok() } else { None };
    (size.is_some() || transform.is_some()).then(|| DrawingSourceTextMetadata { family: None, size, transform })
}
//#endregion 🔖️Text

//#region 🔖️EntityMap
fn path(segments: Vec<PathSegment>) -> DrawNode {
    DrawNode::Path { segments, style: None }
}

fn chain(vertices: impl Iterator<Item = (f64, f64, f64)>, closed: bool, axis: DrawingAxis, top: f64) -> Vec<PathSegment> {
    let (points, bulges): (Vec<SemioPoint2>, Vec<f64>) = vertices.map(|(x, y, bulge)| (SemioPoint2 { x, y: axis.map_y(y, top) }, bulge)).unzip();
    let mut segments: Vec<PathSegment> = points.first().map(|to| PathSegment::MoveTo { to: *to }).into_iter().collect();
    segments.extend(points.windows(2).zip(&bulges).map(|(pair, bulge)| edge(pair[0], pair[1], *bulge, axis)));
    if closed {
        if let (Some(first), Some(last), Some(bulge)) = (points.first(), points.last(), bulges.last()) {
            if *bulge != 0.0 {
                segments.push(edge(*last, *first, *bulge, axis));
            }
            segments.push(PathSegment::Close);
        }
    }
    segments
}

fn faces(vertices: &[[f64; 3]], faces: &[Vec<usize>], axis: DrawingAxis, top: f64) -> Option<DrawNode> {
    let children: Vec<DrawNode> = faces.iter().filter_map(|face| {
        let corners: Vec<&[f64; 3]> = face.iter().filter_map(|index| vertices.get(*index)).collect();
        (corners.len() > 1).then(|| path(chain(corners.iter().map(|p| (p[0], p[1], 0.0)), true, axis, top)))
    }).collect();
    (!children.is_empty()).then(|| DrawNode::Group { transform: SemioTransform::identity(), children })
}

/// 📃️ One text per line of an `MTEXT`, its first baseline one height below the insertion point.
fn paragraphs(text: &DxfMText, axis: DrawingAxis, top: f64) -> Option<DrawNode> {
    let codes = [(50, DxfValue::Double { value: text.rotation })];
    let (sin, cos) = text.rotation.to_radians().sin_cos();
    let children: Vec<DrawNode> = text.plain_text().split('\n').enumerate().filter(|(_, line)| !line.is_empty()).map(|(row, line)| {
        let drop = text.height * (1.0 + row as f64 * 5.0 / 3.0);
        let at = SemioPoint2 { x: text.position[0] + drop * sin, y: axis.map_y(text.position[1] - drop * cos, top) };
        DrawNode::Text { metadata: text_metadata(text.height, &codes, at, axis), value: line.to_string(), at, style: None }
    }).collect();
    match children.len() {
        0 => None,
        1 => children.into_iter().next(),
        _ => Some(DrawNode::Group { transform: SemioTransform::identity(), children }),
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn draw_node_from_entity(e: &DxfEntity, axis: DrawingAxis, top: f64) -> Option<DrawNode> {
    let flip = |x: f64, y: f64| SemioPoint2 { x, y: axis.map_y(y, top) };
    match e {
        DxfEntity::Line(DxfLine { start, end, .. }) => Some(DrawNode::Path { segments: vec![PathSegment::MoveTo { to: flip(start[0], start[1]) }, PathSegment::LineTo { to: flip(end[0], end[1]) }], style: None }),
        DxfEntity::Circle(DxfCircle { center, radius, .. }) => Some(DrawNode::Path { segments: ellipse_path(center[0], axis.map_y(center[1], top), *radius), style: None }),
        DxfEntity::Arc(DxfArc { center, radius, start_angle, end_angle, .. }) => Some(DrawNode::Path { segments: arc_path(center[0], center[1], *radius, *start_angle, *end_angle, axis, top), style: None }),
        DxfEntity::Polyline(DxfPolyline { vertices, closed, .. }) => Some(path(chain(vertices.iter().map(|v| (v.x, v.y, v.bulge)), *closed, axis, top))),
        DxfEntity::LwPolyline(polyline) => Some(path(chain(polyline.vertices.iter().map(|v| (v.x, v.y, v.bulge)), polyline.closed, axis, top))),
        DxfEntity::Text(DxfText { position, height, value, unknown_group_codes, .. }) => {
            let at = flip(position[0], position[1]);
            Some(DrawNode::Text { metadata: text_metadata(*height, unknown_group_codes, at, axis), value: text_value(value), at, style: None })
        }
        DxfEntity::Solid(DxfSolid { points, .. }) => {
            let order: &[usize] = if points[2] == points[3] { &[1, 3] } else { &[1, 3, 2] };
            let mut segments = vec![PathSegment::MoveTo { to: flip(points[0][0], points[0][1]) }];
            segments.extend(order.iter().map(|at| PathSegment::LineTo { to: flip(points[*at][0], points[*at][1]) }));
            segments.push(PathSegment::Close);
            Some(DrawNode::Path { segments, style: None })
        }
        DxfEntity::Ellipse(_) => ellipse_arcs(&modern_entity_codes(e)?.1, axis, top).map(path),
        DxfEntity::Spline(_) => spline_path(&modern_entity_codes(e)?.1, axis, top).map(path),
        DxfEntity::MText(text) => paragraphs(text, axis, top),
        DxfEntity::Face3d(face) => {
            let corners: &[usize] = if face.points[2] == face.points[3] { &[0, 1, 2] } else { &[0, 1, 2, 3] };
            Some(path(chain(corners.iter().map(|at| (face.points[*at][0], face.points[*at][1], 0.0)), true, axis, top)))
        }
        DxfEntity::Mesh(mesh) => faces(&mesh.vertices, &mesh.faces, axis, top),
        DxfEntity::PolyfaceMesh(mesh) => faces(&mesh.vertices, &mesh.faces, axis, top),
        DxfEntity::Insert(DxfInsert { .. }) | DxfEntity::Point(_) | DxfEntity::Other(DxfOther { .. }) => None,
    }
}

/// 🕳️ The entity kinds of `from` that no path stands for, with how often each occurs.
pub fn dxf_dropped_entities(from: &DxfSnapshot) -> Vec<(String, usize)> {
    let mut dropped = std::collections::BTreeMap::<String, usize>::new();
    for entity in from.entities.iter().filter(|entity| draw_node_from_entity(entity, DrawingAxis::World, 0.0).is_none()) {
        *dropped.entry(entity.kind_name().to_string()).or_default() += 1;
    }
    dropped.into_iter().collect()
}

/// 🖼️ The canvas of the drawing and the `y` that flips the file: `$EXTMAX`, else the highest entity point.
fn frame(document: &DxfSnapshot) -> (DrawCanvas, f64) {
    let number = |value: &DxfValue| match value {
        DxfValue::Double { value } => Some(*value),
        DxfValue::Int { value } => Some(*value as f64),
        _ => None,
    };
    let extent = document.header_vars.iter().find(|var| var.name == "$EXTMAX").and_then(|var| match var.value {
        DxfValue::Point { value } => Some(value),
        _ => Some([number(&var.value)?, number(&var.extra_group_codes.iter().find(|(code, _)| *code == 20)?.1)?, 0.0]),
    }).filter(|sides| sides.iter().all(|side| side.is_finite() && side.abs() < 1e19));
    let [width, height, _] = extent.unwrap_or_else(|| {
        document.entities.iter().flat_map(|entity| match entity {
            DxfEntity::Line(line) => vec![line.start, line.end],
            DxfEntity::Circle(circle) => vec![[circle.center[0] + circle.radius, circle.center[1] + circle.radius, 0.0]],
            DxfEntity::Arc(arc) => vec![[arc.center[0] + arc.radius, arc.center[1] + arc.radius, 0.0]],
            DxfEntity::Polyline(polyline) => polyline.vertices.iter().map(|v| [v.x, v.y, 0.0]).collect(),
            DxfEntity::Text(text) => vec![[text.position[0], text.position[1] + text.height, 0.0]],
            DxfEntity::Solid(solid) => solid.points.to_vec(),
            DxfEntity::LwPolyline(polyline) => polyline.vertices.iter().map(|v| [v.x, v.y, 0.0]).collect(),
            DxfEntity::Ellipse(ellipse) => {
                let reach = ellipse.major_axis[0].hypot(ellipse.major_axis[1]);
                vec![[ellipse.center[0] + reach, ellipse.center[1] + reach, 0.0]]
            }
            DxfEntity::Spline(spline) => spline.control_points.clone(),
            DxfEntity::MText(text) => vec![text.position],
            DxfEntity::Face3d(face) => face.points.to_vec(),
            DxfEntity::Mesh(mesh) => mesh.vertices.clone(),
            DxfEntity::PolyfaceMesh(mesh) => mesh.vertices.clone(),
            DxfEntity::Point(_) | DxfEntity::Other(_) | DxfEntity::Insert(_) => vec![],
        }).fold([0.0; 3], |top, point| [f64::max(top[0], point[0]), f64::max(top[1], point[1]), 0.0])
    });
    let (width, height) = (width.max(0.0), height.max(0.0));
    (DrawCanvas { width, height, background: None }, height)
}

//#endregion 🔖️EntityMap

//#region 🔖️Deserializer
pub struct SemioDrawingFromDxf;

impl ArtifactDeserializer for SemioDrawingFromDxf {
    type From = DxfSnapshot;
    type Into = SemioDrawingSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Ok(drawing_from_dxf(from, DrawingAxis::Page))
    }
}

/// 📄️ The drawing of `from`, with `y` pointing the way `axis` states.
pub fn drawing_from_dxf(from: &DxfSnapshot, axis: DrawingAxis) -> SemioDrawingSnapshot {
    let mut order: Vec<String> = Vec::new();
    let mut buckets: std::collections::HashMap<String, Vec<DrawNode>> = std::collections::HashMap::new();
    let (canvas, top) = match axis {
        DrawingAxis::Page => frame(from),
        DrawingAxis::World => (DrawCanvas::default(), 0.0),
    };
    for e in &from.entities {
        let Some(node) = draw_node_from_entity(e, axis, top) else { continue };
        let layer = Some(e.layer()).filter(|layer| !layer.is_empty()).unwrap_or("0").to_string();
        if !buckets.contains_key(&layer) {
            order.push(layer.clone());
        }
        buckets.entry(layer).or_default().push(node);
    }
    let layers = order
        .into_iter()
        .map(|name| {
            let children = buckets.remove(&name).unwrap_or_default();
            DrawLayer { id: name.clone(), name, visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } }
        })
        .collect();
    SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas, styles: Vec::new(), layers }
}
//#endregion 🔖️Deserializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
