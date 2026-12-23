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
//! A path in the two-arc circle normal form under a similarity transform is written as a real
//! `Circle` entity (the import leaf reads it back to the same form). `Group` transforms are applied
//! to child geometry — points are mapped and arcs become cubics under a general affine map.
//!
//! The drawing is `y`-down and DWG `y`-up: everything is mirrored about the page height, which the header
//! extents record for the import leaf.
//!
//! A path's style carries over as the entity colour (nearest AutoCAD colour index of the stroke, else
//! of the fill) and, for a stroke, as the constant width of an `LWPOLYLINE`; a stroked curve is
//! flattened for that, because a `SPLINE` has no width.
//!
//! A filled path of three or four straight corners adds a `3DFACE` of the fill colour with invisible
//! edges, which shaded views fill. A fully transparent stroke draws no outline.
//!
//! Honest lossy points (documented, never fabricated): `Image` nodes have no equivalent in this
//! writer, and any other fill stays a coloured outline.

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use crate::serializers::artifacts::dxf::v_r12::any::{corners, nearest_aci};
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{circle_normal_form, compose_affine, drawing_extent, semio_transform_affine, similarity_scale, transformed_segments, y_up};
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
    paths: Vec<(Vec<DwgPathSegment>, Pen)>,
    circles: Vec<([f64; 2], f64, DwgColor)>,
    texts: Vec<(SemioPoint2, String)>,
    faces: Vec<([[f64; 3]; 4], DwgColor)>,
}

fn pen(style: Option<&DrawStyle>, matrix: &[f64; 6]) -> Pen {
    let Some(style) = style else { return Pen { color: DwgColor::ByLayer, width: None } };
    let stroke = style.stroke.filter(|color| color.a > 0.0);
    let color = stroke.or(style.fill.filter(|color| color.a > 0.0)).map_or(DwgColor::ByLayer, |color| DwgColor::Index(nearest_aci(color)));
    let scale = similarity_scale(matrix).unwrap_or_else(|| (matrix[0] * matrix[3] - matrix[1] * matrix[2]).abs().sqrt());
    Pen { color, width: stroke.and(style.stroke_width).map(|width| width * scale) }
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

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn collect_node(node: &DrawNode, matrix: &[f64; 6], styles: &[DrawStyle], walk: &mut Walk) {
    match node {
        DrawNode::Group { transform, children } => {
            let inner = compose_affine(matrix, &semio_transform_affine(transform));
            for child in children {
                collect_node(child, &inner, styles, walk);
            }
        }
        DrawNode::Path { segments, style } => {
            let style = style.as_ref().and_then(|name| styles.iter().find(|style| &style.name == name));
            if let Some((fill, points)) = style.and_then(|style| style.fill).filter(|fill| fill.a > 0.0).zip(corners(segments, matrix)) {
                walk.faces.push(([points[0], points[1], points[3], points[2]], DwgColor::Index(nearest_aci(fill))));
                if style.and_then(|style| style.stroke).is_some_and(|stroke| stroke.a <= 0.0) {
                    return;
                }
            }
            let pen = pen(style, matrix);
            if let (Some((centre, radius)), Some(scale), None) = (circle_normal_form(segments), similarity_scale(matrix), pen.width) {
                walk.circles.push(([matrix[0] * centre[0] + matrix[2] * centre[1] + matrix[4], matrix[1] * centre[0] + matrix[3] * centre[1] + matrix[5]], radius * scale, pen.color));
            } else if !segments.is_empty() {
                let path: Vec<_> = transformed_segments(segments, matrix).iter().map(path_segment_to_dwg).collect();
                walk.paths.push((if pen.width.is_some() { straightened(&path) } else { path }, pen));
            }
        }
        DrawNode::Text { value, at, .. } => walk.texts.push((SemioPoint2 { x: matrix[0] * at.x + matrix[2] * at.y + matrix[4], y: matrix[1] * at.x + matrix[3] * at.y + matrix[5] }, value.clone())),
        DrawNode::Image { .. } => {}
    }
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
        let mut drawing = DwgDrawing::default();
        let mut widths = Vec::new();
        let page = y_up(from);
        for layer in &page.layers {
            let layer_index = drawing.ensure_layer(&layer.name);
            let mut walk = Walk::default();
            collect_node(&layer.root, &[1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &page.styles, &mut walk);
            for (path, pen) in walk.paths {
                for mut entity in paths_to_dwg_drawing(std::slice::from_ref(&path)).entities {
                    entity.layer = layer_index;
                    entity.color = pen.color;
                    if matches!(entity.geometry, DwgGeometry::LwPolyline { .. }) {
                        widths.push(pen.width);
                    }
                    drawing.entities.push(entity);
                }
            }
            for (corners, color) in walk.faces {
                drawing.entities.push(DwgEntity { layer: layer_index, color, geometry: DwgGeometry::Face3d { corners } });
            }
            for (centre, radius, color) in walk.circles {
                drawing.entities.push(DwgEntity { layer: layer_index, color, geometry: DwgGeometry::Circle { center: [centre[0], centre[1], 0.0], radius, normal: [0.0, 0.0, 1.0] } });
            }
            for (at, content) in walk.texts {
                drawing.entities.push(DwgEntity { layer: layer_index, color: DwgColor::ByLayer, geometry: DwgGeometry::Text { at: [at.x, at.y, 0.0], height: 1.0, rotation: 0.0, content } });
            }
        }

        let [left, bottom, _, _] = drawing_extent(&page);
        let mut snapshot = DwgSnapshot::from_drawing(&drawing).map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail)))?;
        widen(&mut snapshot, &widths);
        let (minimum, maximum) = (vec![left.min(0.0), bottom.min(0.0), 0.0], vec![page.canvas.width, page.canvas.height, 0.0]);
        (snapshot.drawing.extmin, snapshot.drawing.extmax) = (minimum.clone(), maximum.clone());
        (snapshot.header.model_space.extents_minimum, snapshot.header.model_space.extents_maximum) = (minimum, maximum);
        Ok(snapshot)
    }
}
//#endregion 🔖️Serializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
