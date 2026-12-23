//! 📥️ `dxf` (r12) → `s.stdio.semio/v1/drawing` — real, honest ENTITY-to-PATH translation (dxf is
//! entity-shaped, `drawing` is path-shaped — see the master plan's own framing). Each real DXF
//! entity kind becomes an EXACT `DrawNode::Path` (circle/arc via true elliptical arcs, not
//! polygon approximation), grouped one `DrawLayer` per real on-disk DXF layer NAME (declared in
//! `TABLES/LAYER` or not — this leaf buckets by whatever `layer` string an entity actually
//! carries, so undeclared-but-used layers still keep their geometry).
//!
//! DXF is `y`-up and the drawing `y`-down: everything is mirrored about `$EXTMAX`, else the top of the content.
//! A polyline bulge becomes the arc it names.
//!
//! Honest lossy points (documented, never fabricated):
//! - `z` is dropped (drawing is 2D-only, matching the cad↔dxf bridge's own dimensionality note).
//! - `BLOCKS`/`INSERT` (block instancing) has no equivalent in `DrawNode`'s flat recursive scene
//!   graph (no instance-reference node kind) — both are dropped. Use the cad↔dxf bridge instead
//!   when block/insert fidelity matters (this is an architectural choice, not an oversight — cad
//!   is entity+block shaped, drawing is scene-graph shaped, per the master plan).
//! - `TEXT`'s DXF `height`/rotation have no field on `DrawNode::Text` (value/at/style only) — both
//!   dropped.
//! - `SOLID`'s corners, stored in the order 1, 2, 4, 3, become a closed `Path` around them — exact.
//! - Every OTHER unmodeled `DxfEntity::Other` kind (3DFACE, POINT, DIMENSION, …) is dropped — no
//!   raw-retention path node kind exists on `DrawNode`.

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::y_down;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, PathSegment, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dxf::{schema::snapshot::DxfEntity, DxfArc, DxfCircle, DxfInsert, DxfLine, DxfOther, DxfPolyline, DxfSolid, DxfText, DxfSnapshot, schema::snapshot::DxfValue};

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
fn arc_path(cx: f64, cy: f64, r: f64, start_deg: f64, end_deg: f64) -> Vec<PathSegment> {
    let (sr, er) = (start_deg.to_radians(), end_deg.to_radians());
    let start = SemioPoint2 { x: cx + r * sr.cos(), y: cy + r * sr.sin() };
    let end = SemioPoint2 { x: cx + r * er.cos(), y: cy + r * er.sin() };
    let sweep_deg = (end_deg - start_deg).rem_euclid(360.0);
    let large_arc = sweep_deg > 180.0;
    vec![PathSegment::MoveTo { to: start }, PathSegment::ArcTo { rx: r, ry: r, x_rotation: 0.0, large_arc, sweep: true, to: end }]
}

/// 🌙️ The segment a polyline bulge (the tangent of a quarter of the included angle, positive counterclockwise)
/// names from `from` to `to`.
fn bulge_segment(from: SemioPoint2, to: SemioPoint2, bulge: f64) -> PathSegment {
    if bulge == 0.0 {
        return PathSegment::LineTo { to };
    }
    let radius = (to.x - from.x).hypot(to.y - from.y) * (1.0 + bulge * bulge) / (4.0 * bulge.abs());
    PathSegment::ArcTo { rx: radius, ry: radius, x_rotation: 0.0, large_arc: bulge.abs() > 1.0, sweep: bulge > 0.0, to }
}
//#endregion 🔖️Geometry

//#region 🔖️EntityMap
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn draw_node_from_entity(e: &DxfEntity) -> Option<DrawNode> {
    match e {
        DxfEntity::Line(DxfLine { start, end, .. }) => Some(DrawNode::Path { segments: vec![PathSegment::MoveTo { to: SemioPoint2 { x: start[0], y: start[1] } }, PathSegment::LineTo { to: SemioPoint2 { x: end[0], y: end[1] } }], style: None }),
        DxfEntity::Circle(DxfCircle { center, radius, .. }) => Some(DrawNode::Path { segments: ellipse_path(center[0], center[1], *radius), style: None }),
        DxfEntity::Arc(DxfArc { center, radius, start_angle, end_angle, .. }) => Some(DrawNode::Path { segments: arc_path(center[0], center[1], *radius, *start_angle, *end_angle), style: None }),
        DxfEntity::Polyline(DxfPolyline { vertices, closed, .. }) => {
            let at = |index: usize| SemioPoint2 { x: vertices[index].x, y: vertices[index].y };
            let mut segments: Vec<PathSegment> = (0..vertices.len()).map(|index| if index == 0 { PathSegment::MoveTo { to: at(0) } } else { bulge_segment(at(index - 1), at(index), vertices[index - 1].bulge) }).collect();
            if *closed {
                if let Some(last) = vertices.last().filter(|last| last.bulge != 0.0) {
                    segments.push(bulge_segment(at(vertices.len() - 1), at(0), last.bulge));
                }
                segments.push(PathSegment::Close);
            }
            Some(DrawNode::Path { segments, style: None })
        }
        DxfEntity::Text(DxfText { position, value, .. }) => Some(DrawNode::Text { metadata: None, value: value.clone(), at: SemioPoint2 { x: position[0], y: position[1] }, style: None }),
        DxfEntity::Solid(DxfSolid { points, .. }) => {
            let order: &[usize] = if points[2] == points[3] { &[0, 1, 2] } else { &[0, 1, 3, 2] };
            let mut segments: Vec<PathSegment> = order.iter().enumerate().map(|(index, &corner)| {
                let to = SemioPoint2 { x: points[corner][0], y: points[corner][1] };
                if index == 0 { PathSegment::MoveTo { to } } else { PathSegment::LineTo { to } }
            }).collect();
            segments.push(PathSegment::Close);
            Some(DrawNode::Path { segments, style: None })
        }
        DxfEntity::Insert(DxfInsert { .. }) | DxfEntity::Other(DxfOther { .. }) => None,
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn entity_layer(e: &DxfEntity) -> Option<&str> {
    match e {
        DxfEntity::Line(DxfLine { layer, .. }) | DxfEntity::Circle(DxfCircle { layer, .. }) | DxfEntity::Arc(DxfArc { layer, .. }) | DxfEntity::Polyline(DxfPolyline { layer, .. }) | DxfEntity::Text(DxfText { layer, .. }) | DxfEntity::Solid(DxfSolid { layer, .. }) | DxfEntity::Insert(DxfInsert { layer, .. }) => {
            Some(layer.as_str())
        }
        DxfEntity::Other(DxfOther { .. }) => None,
    }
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
        let mut order: Vec<String> = Vec::new();
        let mut buckets: std::collections::HashMap<String, Vec<DrawNode>> = std::collections::HashMap::new();
        for e in &from.entities {
            let Some(node) = draw_node_from_entity(e) else { continue };
            let layer = entity_layer(e).unwrap_or("0").to_string();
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
        let extents = from.header_vars.iter().find(|var| var.name == "$EXTMAX").and_then(|var| match var.value {
            DxfValue::Point { value: [x, y, _] } => Some([x, y]),
            _ => None,
        });
        Ok(y_down(&SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas: DrawCanvas::default(), styles: Vec::new(), layers }, extents))
    }
}
//#endregion 🔖️Deserializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
