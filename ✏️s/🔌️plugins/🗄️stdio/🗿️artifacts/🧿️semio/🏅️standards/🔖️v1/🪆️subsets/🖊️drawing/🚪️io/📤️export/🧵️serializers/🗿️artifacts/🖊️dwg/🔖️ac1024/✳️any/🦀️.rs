//! 📤️ `s.stdio.semio/v1/drawing` → `dwg` (ac1024) — mirrors the import leaf and the dxf↔drawing
//! bridge's own structure exactly. Walks each `DrawLayer`'s `DrawNode` tree into one real DWG
//! layer (`DwgDrawing::ensure_layer(&layer.name)`): `Path` segments become `LwPolyline`/`Spline`
//! entities via the relocated (ticket 26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-
//! ARTIFACTS G2) hand-rolled DWG codec's own `paths_to_dwg_drawing`, `Text` nodes become
//! `DwgGeometry::Text` entities directly (this codec's own type — the sibling import leaf's
//! `dwg_geometry_to_path_segments` deliberately has no `Text` arm, since text isn't a path).
//! Populates the shared logical DWG snapshot directly; native bytes are materialized only by the
//! DWG serializer.
//!
//! DWG is y-up: a page drawing (y-down) is mirrored about its canvas height, a world drawing
//! ([`DrawingAxis::World`]) is written as it is. A drawing with values no file can state is refused
//! with a typed [`DrawingExportRefusal`].
//!
//! A path in the two-arc circle normal form under a similarity transform is written as a real
//! `Circle` entity, or with a stroke width as a closed two-bulge `LWPOLYLINE`; the import leaf reads
//! both back to the same form. `Group` transforms are applied to child geometry — points are mapped
//! and arcs become cubics under a general affine map.
//!
//! A filled path of three or four straight corners adds a `3DFACE` of the fill colour with invisible
//! edges, which shaded views fill. A fully transparent stroke draws no outline.
//!
//! A path's style carries over as the entity colour (nearest AutoCAD colour index of the stroke, else
//! of the fill) and, for a stroke, as the constant width of an `LWPOLYLINE`; a stroked curve is
//! flattened for that, because a `SPLINE` has no width.
//!
//! Honest lossy points, each reported as a [`Notice`]: `Image` nodes are left out, a fill stays a coloured
//! outline, text keeps its anchor and content only, a gradient becomes its average colour, a clip, caps and joins
//! are not stored, transparency is mixed with white and dashes are cut into separate line pieces.

use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use crate::serializers::artifacts::dxf::v_r12::any::{corners, nearest_aci, note_unstated_paint, stated_paints};
use semio_s_artifact_stdio_semio_drawing::io::refusal::{note_loss, sanitize_drawing, DrawingExportRefusal, DrawingLossCode, Notice, Noticed};
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{circle_normal_form, compose_affine, dashed_runs, flatten, mirrored_y, semio_transform_affine, similarity_scale, transformed_segments, DrawingAxis, drawing_extent};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::paths_to_dwg_drawing;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgColor;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgEntity;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgGeometry;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgPathSegment;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId::ANY };

/// 📐 The semio-authored codec's own file magic — see the codec's own module doc for why this is
/// NOT `"AC1024"` despite living under this standard tier.

//#region 🔖️SegmentMap
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn path_segment_to_dwg(segment: &PathSegment) -> DwgPathSegment {
    match *segment {
        PathSegment::MoveTo { to } => DwgPathSegment::Move { to: [to.x, to.y] },
        PathSegment::LineTo { to } => DwgPathSegment::Line { to: [to.x, to.y] },
        PathSegment::QuadTo { c, to } => DwgPathSegment::Quad { ctrl: [c.x, c.y], to: [to.x, to.y] },
        PathSegment::CubicTo { c1, c2, to } => DwgPathSegment::Cubic { ctrl1: [c1.x, c1.y], ctrl2: [c2.x, c2.y], to: [to.x, to.y] },
        PathSegment::ArcTo { rx, ry, x_rotation, large_arc, sweep, to } => DwgPathSegment::Arc { rx, ry, rotation: x_rotation, large_arc, sweep, to: [to.x, to.y] },
        PathSegment::Close => DwgPathSegment::Close,
    }
}
//#endregion 🔖️SegmentMap

//#region 🔖️Walk
/// ✏️ One entity geometry with its colour and its line width.
struct Pen {
    color: DwgColor,
    width: Option<f64>,
}

#[derive(Default)]
struct Walk {
    paths: Vec<(Vec<PathSegment>, Pen)>,
    circles: Vec<([f64; 2], f64, DwgColor)>,
    texts: Vec<(SemioPoint2, String)>,
    faces: Vec<([[f64; 3]; 4], DwgColor)>,
}

fn pen(style: Option<&DrawStyle>, fill: Option<SemioRgba>, stroke: Option<SemioRgba>, matrix: &[f64; 6], notices: &mut Vec<Notice>) -> Pen {
    let color = stroke.or(fill).map_or(DwgColor::ByLayer, |color| DwgColor::Index(nearest_aci(color)));
    let scale = similarity_scale(matrix).unwrap_or_else(|| (matrix[0] * matrix[3] - matrix[1] * matrix[2]).abs().sqrt());
    let width = stroke.and(style.and_then(|style| style.stroke_width)).map(|width| width * scale);
    if width.is_some() && similarity_scale(matrix).is_none() {
        note_loss(notices, DrawingLossCode::StrokeUnevenScale, style.map_or("", |style| &style.name));
    }
    Pen { color, width }
}

/// ✂️ The painted pieces of a dashed outline as open line runs.
fn dash_pieces(segments: &[PathSegment], dash: &[f64], pixel_scale: f64) -> Vec<PathSegment> {
    let at = |[x, y]: [f64; 2]| SemioPoint2 { x, y };
    flatten(segments, pixel_scale)
        .into_iter()
        .filter(|subpath| subpath.points.len() > 1)
        .flat_map(|subpath| dashed_runs(&subpath.points, subpath.closed, dash))
        .flat_map(|run| run.into_iter().enumerate().map(|(index, point)| if index == 0 { PathSegment::MoveTo { to: at(point) } } else { PathSegment::LineTo { to: at(point) } }))
        .collect()
}

/// 〰️ The path with every curve cut into 32 lines.
fn straightened(path: &[DwgPathSegment]) -> Vec<DwgPathSegment> {
    let mut out = Vec::with_capacity(path.len());
    let mut from = [0.0, 0.0];
    for segment in path {
        match *segment {
            DwgPathSegment::Move { to } | DwgPathSegment::Line { to } => from = to,
            DwgPathSegment::Quad { ctrl, to } => {
                out.extend((1..=32).map(|piece| {
                    let t = f64::from(piece) / 32.0;
                    DwgPathSegment::Line { to: std::array::from_fn(|axis| (1.0 - t).powi(2) * from[axis] + 2.0 * (1.0 - t) * t * ctrl[axis] + t * t * to[axis]) }
                }));
                from = to;
                continue;
            }
            DwgPathSegment::Cubic { ctrl1, ctrl2, to } => {
                out.extend((1..=32).map(|piece| {
                    let t = f64::from(piece) / 32.0;
                    DwgPathSegment::Line { to: std::array::from_fn(|axis| (1.0 - t).powi(3) * from[axis] + 3.0 * (1.0 - t).powi(2) * t * ctrl1[axis] + 3.0 * (1.0 - t) * t * t * ctrl2[axis] + t.powi(3) * to[axis]) }
                }));
                from = to;
                continue;
            }
            _ => {}
        }
        out.push(segment.clone());
    }
    out
}

/// ⭕️ The two-arc circle normal form about `centre`.
fn two_arcs([x, y]: [f64; 2], radius: f64) -> Vec<PathSegment> {
    let (right, left) = (SemioPoint2 { x: x + radius, y }, SemioPoint2 { x: x - radius, y });
    let half = |to| PathSegment::ArcTo { rx: radius, ry: radius, x_rotation: 0.0, large_arc: true, sweep: true, to };
    vec![PathSegment::MoveTo { to: right }, half(left), half(right), PathSegment::Close]
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn collect_node(node: &DrawNode, matrix: &[f64; 6], styles: &[DrawStyle], walk: &mut Walk, notices: &mut Vec<Notice>) {
    match node {
        DrawNode::Group { transform, children } => {
            let inner = compose_affine(matrix, &semio_transform_affine(transform));
            for child in children {
                collect_node(child, &inner, styles, walk, notices);
            }
        }
        DrawNode::Path { segments, style } => {
            let style = style.as_ref().and_then(|name| styles.iter().find(|style| &style.name == name));
            let (fill, stroke) = stated_paints(style, notices);
            note_unstated_paint(style, stroke.is_some(), notices);
            let name = style.map_or("", |style| style.name.as_str());
            if let Some(fill) = fill {
                match corners(segments, matrix, DrawingAxis::World, 0.0) {
                    Some(points) => {
                        walk.faces.push(([points[0], points[1], points[3], points[2]], DwgColor::Index(nearest_aci(fill))));
                        if stroke.is_none() {
                            return;
                        }
                    }
                    None => note_loss(notices, DrawingLossCode::FillOutlined, name),
                }
            }
            let pen = pen(style, fill, stroke, matrix, notices);
            if let Some(dash) = stroke.and(style.and_then(|style| style.paint.as_ref())).map(|paint| &paint.dash).filter(|dash| !dash.is_empty()) {
                note_loss(notices, DrawingLossCode::DashSegmented, name);
                let scale = (matrix[0] * matrix[3] - matrix[1] * matrix[2]).abs().sqrt().max(1e-9);
                walk.paths.push((transformed_segments(&dash_pieces(segments, dash, scale), matrix), pen));
                return;
            }
            match (circle_normal_form(segments), similarity_scale(matrix)) {
                (Some((centre, radius)), Some(scale)) => {
                    let centre = [matrix[0] * centre[0] + matrix[2] * centre[1] + matrix[4], matrix[1] * centre[0] + matrix[3] * centre[1] + matrix[5]];
                    if pen.width.is_some() {
                        walk.paths.push((two_arcs(centre, radius * scale), pen));
                    } else {
                        walk.circles.push((centre, radius * scale, pen.color));
                    }
                }
                _ if segments.is_empty() => {}
                _ => walk.paths.push((transformed_segments(segments, matrix), pen)),
            }
        }
        DrawNode::Text { value, at, metadata, .. } => {
            if metadata.as_ref().is_some_and(|metadata| metadata.size.is_some() || metadata.transform.is_some()) {
                note_loss(notices, DrawingLossCode::TextLayoutDropped, value);
            }
            walk.texts.push((SemioPoint2 { x: matrix[0] * at.x + matrix[2] * at.y + matrix[4], y: matrix[1] * at.x + matrix[3] * at.y + matrix[5] }, value.clone()));
        }
        DrawNode::Image { mime, .. } => note_loss(notices, DrawingLossCode::ImageDropped, mime),
    }
}

/// 🔁️ Drops the vertex that repeats the first one of a closed polyline, so its last bulge closes it.
fn joined(mut geometry: DwgGeometry) -> DwgGeometry {
    if let DwgGeometry::LwPolyline { closed: true, vertices, bulges, .. } = &mut geometry {
        if vertices.len() > 2 {
            let (first, last) = (vertices[0], vertices[vertices.len() - 1]);
            if (first[0] - last[0]).hypot(first[1] - last[1]) <= 1e-9 * first[0].abs().max(first[1].abs()).max(1.0) {
                vertices.pop();
                bulges.pop();
            }
        }
    }
    geometry
}

/// 📏️ Gives the polylines of the snapshot their widths, in the order the drawing added them, and hides the
/// edges of the fill faces.
fn widen(snapshot: &mut DwgSnapshot, widths: &[Option<f64>]) {
    let mut widths = widths.iter();
    for object in &mut snapshot.drawing.objects {
        match object.body.as_mut() {
            Some(DwgLogicalObjectBody::Entity(DwgEntityBody::LwPolyline(polyline))) => polyline.constant_width = widths.next().copied().flatten(),
            Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Face3d(face))) => face.invisible_edges = 15,
            _ => {}
        }
    }
}
//#endregion 🔖️Walk

//#region 🔖️Serializer
pub struct SemioDrawingToDwg;

impl ArtifactSerializer for SemioDrawingToDwg {
    type From = SemioDrawingSnapshot;
    type Into = DwgSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        dwg_from_drawing(from, DrawingAxis::Page)
    }
}

/// 📄️ The DWG snapshot of `from`, whose `y` points the way `axis` states.
pub fn dwg_from_drawing(from: &SemioDrawingSnapshot, axis: DrawingAxis) -> Result<DwgSnapshot, store::PackError> {
    Ok(dwg_from_drawing_reporting(from, axis)?.value)
}

/// 🩹️ [`dwg_from_drawing`] with what had to be adjusted.
pub fn dwg_from_drawing_reporting(drawing_in: &SemioDrawingSnapshot, axis: DrawingAxis) -> Result<Noticed<DwgSnapshot>, store::PackError> {
    let refuse = |refusal: DrawingExportRefusal| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, refusal.to_string()));
    let mut notices = Vec::new();
    let from = &sanitize_drawing(drawing_in, &mut notices).map_err(refuse)?;
    let [left, _, right, bottom] = drawing_extent(from);
    let side = |page: f64, content: f64| if page > 0.0 { page } else { content.max(0.0) };
    let (width, height) = (side(from.canvas.width, right), side(from.canvas.height, bottom));
    let mut drawing = DwgDrawing::default();
    let mut widths = Vec::new();
    for layer in &from.layers {
        let layer_index = drawing.ensure_layer(&layer.name);
        let mut walk = Walk::default();
        collect_node(&layer.root, &[1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &from.styles, &mut walk, &mut notices);
        for (path, pen) in walk.paths {
            let placed = if axis == DrawingAxis::Page { mirrored_y(&path, height) } else { path };
            let path: Vec<_> = placed.iter().map(path_segment_to_dwg).collect();
            let path = if pen.width.is_some() { straightened(&path) } else { path };
            for mut entity in paths_to_dwg_drawing(std::slice::from_ref(&path)).entities {
                entity.layer = layer_index;
                entity.color = pen.color;
                entity.geometry = joined(entity.geometry);
                if matches!(entity.geometry, DwgGeometry::LwPolyline { .. }) {
                    widths.push(pen.width);
                }
                drawing.entities.push(entity);
            }
        }
        for (corners, color) in walk.faces {
            let corners = corners.map(|[x, y, z]| [x, axis.map_y(y, height), z]);
            drawing.entities.push(DwgEntity { layer: layer_index, color, geometry: DwgGeometry::Face3d { corners } });
        }
        for (centre, radius, color) in walk.circles {
            drawing.entities.push(DwgEntity { layer: layer_index, color, geometry: DwgGeometry::Circle { center: [centre[0], axis.map_y(centre[1], height), 0.0], radius, normal: [0.0, 0.0, 1.0] } });
        }
        for (at, content) in walk.texts {
            drawing.entities.push(DwgEntity { layer: layer_index, color: DwgColor::ByLayer, geometry: DwgGeometry::Text { at: [at.x, axis.map_y(at.y, height), 0.0], height: 1.0, rotation: 0.0, content } });
        }
    }

    let mut snapshot = DwgSnapshot::from_drawing(&drawing).map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail)))?;
    widen(&mut snapshot, &widths);
    if axis == DrawingAxis::Page {
        snapshot.header.model_space.extents_minimum = vec![left.min(0.0), (height - bottom).min(0.0), 0.0];
        snapshot.header.model_space.extents_maximum = vec![width, height, 0.0];
    }
    Ok(Noticed { value: snapshot, notices })
}
//#endregion 🔖️Serializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
