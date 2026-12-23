//! 📥️ `dwg` (ac1024) → `s.stdio.semio/v1/drawing` — reads the shared logical `DwgSnapshot`
//! drawing model and maps it with `dwg_geometry_to_path_segments`. One `DrawLayer` per DWG layer, one
//! `DrawNode` per entity, in entity order — the exact inverse of the sibling export leaf's own
//! per-layer `paths_to_dwg_drawing` + `DwgGeometry::Text` push order.
//!
//! Honest lossy points (documented, never fabricated):
//! - DWG is y-up. Read as a page (y-down) every point becomes `(x, top - y)` about the file's
//!   `extmax`, which is also the canvas size; read as a world ([`DrawingAxis::World`]) it stays.
//! - `z` is dropped (drawing is 2D-only, matching the cad↔dxf/dxf↔drawing bridges' own
//!   dimensionality note).
//! - Lines, 3D polylines (projected), circles, arcs and ellipses in the world XY plane (`+Z` or `−Z`
//!   extrusion) become paths (`dwg_geometry_to_path_segments`); a 3D face parallel to the XY plane is the form the
//!   export leaf writes a fill in and becomes a closed path filled with its index colour; points, tilted faces, polyface meshes,
//!   splines other than one cubic Bézier span and any entity on a tilted plane have no `DrawNode`
//!   equivalent here and are dropped — mesh-shaped content is the `🔺️mesh` bridge's job.
//! - Malformed logical geometry is a hard `Err`, not a fabricated empty drawing.

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{aci_rgb, mirrored_y, y_down, DrawingAxis};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::dwg_geometry_to_path_segments;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgColor;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgEntity;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgGeometry;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId::ANY };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };

//#region 🔖️SegmentMap
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn dwg_segment_to_path(segment: &semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgPathSegment) -> PathSegment {
    use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgPathSegment;
    match *segment {
        DwgPathSegment::Move { to } => PathSegment::MoveTo { to: SemioPoint2 { x: to[0], y: to[1] } },
        DwgPathSegment::Line { to } => PathSegment::LineTo { to: SemioPoint2 { x: to[0], y: to[1] } },
        DwgPathSegment::Quad { ctrl, to } => PathSegment::QuadTo { c: SemioPoint2 { x: ctrl[0], y: ctrl[1] }, to: SemioPoint2 { x: to[0], y: to[1] } },
        DwgPathSegment::Cubic { ctrl1, ctrl2, to } => PathSegment::CubicTo { c1: SemioPoint2 { x: ctrl1[0], y: ctrl1[1] }, c2: SemioPoint2 { x: ctrl2[0], y: ctrl2[1] }, to: SemioPoint2 { x: to[0], y: to[1] } },
        DwgPathSegment::Arc { rx, ry, rotation, large_arc, sweep, to } => PathSegment::ArcTo { rx, ry, x_rotation: rotation, large_arc, sweep, to: SemioPoint2 { x: to[0], y: to[1] } },
        DwgPathSegment::Close => PathSegment::Close,
    }
}
//#endregion 🔖️SegmentMap

//#region 🔖️Face
/// 🟥️ The closed outline of a face parallel to the XY plane; `None` for a tilted one, which a 2D path cannot carry.
fn face_segments(corners: &[[f64; 3]; 4], axis: DrawingAxis, top: f64) -> Option<Vec<PathSegment>> {
    if corners.iter().any(|corner| (corner[2] - corners[0][2]).abs() > 1e-9) {
        return None;
    }
    let ring = if corners[3] == corners[2] { &corners[..3] } else { &corners[..] };
    let mut segments: Vec<PathSegment> = ring
        .iter()
        .enumerate()
        .map(|(index, corner)| {
            let to = SemioPoint2 { x: corner[0], y: axis.map_y(corner[1], top) };
            if index == 0 { PathSegment::MoveTo { to } } else { PathSegment::LineTo { to } }
        })
        .collect();
    segments.push(PathSegment::Close);
    Some(segments)
}

/// 🎨️ The name of the fill style of an entity colour, added to `styles` on its first use.
fn face_style(color: DwgColor, layer_color: u8, styles: &mut Vec<DrawStyle>) -> String {
    let index = match color {
        DwgColor::Index(index) => index,
        DwgColor::ByLayer => layer_color,
        DwgColor::ByBlock => 7,
    };
    let name = format!("aci-{index}");
    if !styles.iter().any(|style| style.name == name) {
        let [r, g, b] = aci_rgb(index).map(|channel| (channel / 255.0) as f32);
        styles.push(DrawStyle { name: name.clone(), fill: Some(SemioRgba { r, g, b, a: 1.0 }), stroke: None, stroke_width: None, opacity: None, paint: None });
    }
    name
}
//#endregion 🔖️Face

//#region 🔖️EntityMap
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn draw_node_from_entity(entity: &DwgEntity, layer_color: u8, axis: DrawingAxis, top: f64, styles: &mut Vec<DrawStyle>) -> Option<DrawNode> {
    let geometry = &entity.geometry;
    if let DwgGeometry::Face3d { corners } = geometry {
        let segments = face_segments(corners, axis, top)?;
        return Some(DrawNode::Path { segments, style: Some(face_style(entity.color, layer_color, styles)) });
    }
    if let DwgGeometry::Text { at, content, .. } = geometry {
        return Some(DrawNode::Text { metadata: None, value: content.clone(), at: SemioPoint2 { x: at[0], y: axis.map_y(at[1], top) }, style: None });
    }
    dwg_geometry_to_path_segments(geometry).map(|segments| {
        let segments: Vec<PathSegment> = segments.iter().map(dwg_segment_to_path).collect();
        DrawNode::Path { segments: if axis == DrawingAxis::Page { mirrored_y(&segments, top) } else { segments }, style: None }
    })
}
//#endregion 🔖️EntityMap

//#region 🔖️Deserializer
pub struct SemioDrawingFromDwg;

impl ArtifactDeserializer for SemioDrawingFromDwg {
    type From = DwgSnapshot;
    type Into = SemioDrawingSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        drawing_from_dwg(from, DrawingAxis::Page)
    }
}

/// 📄️ The drawing of `from`, with `y` pointing the way `axis` states.
pub fn drawing_from_dwg(from: &DwgSnapshot, axis: DrawingAxis) -> Result<SemioDrawingSnapshot, store::PackError> {
    let drawing: DwgDrawing = from.drawing.to_native().map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail)))?;
    let known = |sides: &[f64]| match sides {
        [x, y, ..] if [x, y].iter().all(|side| side.is_finite() && side.abs() < 1e19) => Some([x.max(0.0), y.max(0.0)]),
        _ => None,
    };
    let extents = known(&from.header.model_space.extents_maximum).or_else(|| known(&drawing.extmax));
    let unframed = axis == DrawingAxis::Page && extents.is_none();
    let axis = if unframed { DrawingAxis::World } else { axis };
    let [width, top] = extents.unwrap_or_default();
    let canvas = match axis {
        DrawingAxis::Page => DrawCanvas { width, height: top, background: None },
        DrawingAxis::World => DrawCanvas::default(),
    };
    let mut styles = Vec::new();
    let layers = drawing
        .layers
        .iter()
        .enumerate()
        .filter_map(|(layer_index, layer)| {
            let children: Vec<DrawNode> = drawing.entities.iter().filter(|e| e.layer == layer_index).filter_map(|e| draw_node_from_entity(e, layer.color, axis, top, &mut styles)).collect();
            if children.is_empty() {
                return None;
            }
            Some(DrawLayer { id: layer.name.clone(), name: layer.name.clone(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } })
        })
        .collect();
    let read = SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas, styles, layers };
    Ok(if unframed { y_down(&read, None) } else { read })
}
//#endregion 🔖️Deserializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
