//! 📤️ `s.stdio.semio/v1/drawing` → `dxf` (r12) — mirrors the import leaf. R12 has no bezier/
//! general-arc entity, so this leaf makes a real, honest export decision per path: a `Path`
//! matching exactly the closed two-arc CIRCLE shape the import leaf's own `ellipse_path` (and
//! the cad↔dxf bridge's own convention) produces round-trips EXACTLY back to a `CIRCLE` entity;
//! every other `Path` (lines, general arcs, bezier curves) is FLATTENED into a real, sampled
//! `POLYLINE` (curves sampled at 32 segments — a genuine, documented curve-flattening
//! approximation, not a silent drop). `Text`→`TEXT` (height/rotation default, no source field —
//! see the import leaf's doc). `Group` transforms are applied to the geometry they contain (a circle
//! stays a `CIRCLE` under a similarity, anything else is mapped point by point); `Image` has no
//! DXF entity equivalent and is dropped.
//!
//! The drawing is `y`-down and DXF `y`-up: everything is mirrored about the page height, which `$EXTMAX`
//! records for the import leaf.
//!
//! A path's style carries over as the entity colour (group 62, nearest AutoCAD colour index, alpha
//! composed over white) and polyline width (groups 40/41). A filled path of three or four straight
//! corners becomes a `SOLID`; any other fill stays a coloured outline.

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{arc_to_cubics, compose_affine, drawing_extent, semio_transform_affine, similarity_scale, transformed_segments, y_up};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dxf::{
    schema::snapshot::{DxfEntity, DxfCircle, DxfPolyline, DxfSolid, DxfText, DxfHeaderVar, DxfLayer, DxfTables, DxfValue},
    DxfSnapshot,
};

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId::ANY };

const EPS: f64 = 1e-6;

//#region 🔖️CirclePattern
/// ⭕️ Recognizes the EXACT closed two-arc shape this bridge's own import leaf (and the
/// cad↔dxf/svg↔drawing bridges' matching `ellipse_path` helpers) produce for a real circle —
/// `[MoveTo(cx+r,cy), ArcTo(r,r,..,cx-r,cy), ArcTo(r,r,..,cx+r,cy), Close]` — giving an EXACT
/// (not flattened) round trip for genuinely circular content.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn as_circle(segments: &[PathSegment]) -> Option<(f64, f64, f64)> {
    if let [PathSegment::MoveTo { to: m }, PathSegment::ArcTo { rx: r1, ry: ry1, to: a1, .. }, PathSegment::ArcTo { rx: r2, ry: ry2, to: a2, .. }, PathSegment::Close] = segments {
        if (r1 - ry1).abs() < EPS && (r2 - ry2).abs() < EPS && (r1 - r2).abs() < EPS && (m.x - a2.x).abs() < EPS && (m.y - a2.y).abs() < EPS {
            let cx = (m.x + a1.x) / 2.0;
            let cy = (m.y + a1.y) / 2.0;
            return Some((cx, cy, *r1));
        }
    }
    None
}
//#endregion 🔖️CirclePattern

//#region 🔖️Flatten
/// 📐️ Real parametric curve flattening (32 samples) — cubic/quadratic Bezier and elliptical arc
/// all sampled the standard way, not approximated by their endpoints alone.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn flatten_to_polyline(segments: &[PathSegment]) -> (Vec<SemioPoint2>, bool) {
    let mut points = Vec::new();
    let mut closed = false;
    let mut cur = SemioPoint2::default();
    let mut start = SemioPoint2::default();
    for seg in segments {
        match *seg {
            PathSegment::MoveTo { to } => {
                points.push(to);
                cur = to;
                start = to;
            }
            PathSegment::LineTo { to } => {
                points.push(to);
                cur = to;
            }
            PathSegment::CubicTo { c1, c2, to } => {
                for i in 1..=32 {
                    let t = i as f64 / 32.0;
                    let mt = 1.0 - t;
                    let x = mt * mt * mt * cur.x + 3.0 * mt * mt * t * c1.x + 3.0 * mt * t * t * c2.x + t * t * t * to.x;
                    let y = mt * mt * mt * cur.y + 3.0 * mt * mt * t * c1.y + 3.0 * mt * t * t * c2.y + t * t * t * to.y;
                    points.push(SemioPoint2 { x, y });
                }
                cur = to;
            }
            PathSegment::QuadTo { c, to } => {
                for i in 1..=32 {
                    let t = i as f64 / 32.0;
                    let mt = 1.0 - t;
                    let x = mt * mt * cur.x + 2.0 * mt * t * c.x + t * t * to.x;
                    let y = mt * mt * cur.y + 2.0 * mt * t * c.y + t * t * to.y;
                    points.push(SemioPoint2 { x, y });
                }
                cur = to;
            }
            PathSegment::ArcTo { rx, ry, x_rotation, large_arc, sweep, to } => {
                for [c1, c2, end] in arc_to_cubics([cur.x, cur.y], rx, ry, x_rotation, large_arc, sweep, [to.x, to.y]) {
                    points.extend((1..=8).map(|i| {
                        let t = f64::from(i) / 8.0;
                        let mt = 1.0 - t;
                        let at = |from: f64, c1: f64, c2: f64, to: f64| mt * mt * mt * from + 3.0 * mt * mt * t * c1 + 3.0 * mt * t * t * c2 + t * t * t * to;
                        SemioPoint2 { x: at(cur.x, c1[0], c2[0], end[0]), y: at(cur.y, c1[1], c2[1], end[1]) }
                    }));
                    cur = SemioPoint2 { x: end[0], y: end[1] };
                }
                cur = to;
            }
            PathSegment::Close => {
                closed = true;
                cur = start;
            }
        }
    }
    (points, closed)
}

//#endregion 🔖️Flatten

//#region 🔖️Style
/// 🎨️ The sRGB colour of AutoCAD colour index `index`, from 1 to 255; 7, black on paper, counts as black.
fn aci_rgb(index: u8) -> [f64; 3] {
    const BASE: [[f64; 3]; 9] = [[255.0, 0.0, 0.0], [255.0, 255.0, 0.0], [0.0, 255.0, 0.0], [0.0, 255.0, 255.0], [0.0, 0.0, 255.0], [255.0, 0.0, 255.0], [0.0, 0.0, 0.0], [128.0, 128.0, 128.0], [192.0, 192.0, 192.0]];
    const GREY: [f64; 6] = [51.0, 91.0, 132.0, 173.0, 214.0, 255.0];
    const VALUE: [f64; 5] = [255.0, 165.0, 127.0, 76.0, 38.0];
    match index {
        0..=9 => BASE[usize::from(index.max(1)) - 1],
        250..=255 => [GREY[usize::from(index - 250)]; 3],
        _ => {
            let (hue, shade) = (f64::from(index / 10 - 1) * 15.0, index % 10);
            let value = VALUE[usize::from(shade / 2)];
            let low = if shade % 2 == 1 { value * 0.5 } else { 0.0 };
            [5.0, 3.0, 1.0].map(|n: f64| {
                let k = (n + hue / 60.0) % 6.0;
                (value - (value - low) * k.min(4.0 - k).clamp(0.0, 1.0)).floor()
            })
        }
    }
}

/// 🎯️ The AutoCAD colour index nearest to `color` composed over white.
pub fn nearest_aci(color: SemioRgba) -> u8 {
    let alpha = f64::from(color.a);
    let target = [color.r, color.g, color.b].map(|channel| (f64::from(channel) * alpha + 1.0 - alpha) * 255.0);
    let distance = |index: u8| aci_rgb(index).iter().zip(target).map(|(a, b)| (a - b) * (a - b)).sum::<f64>();
    (1..=255).min_by(|a, b| distance(*a).total_cmp(&distance(*b))).unwrap_or(7)
}

/// 🔺️ The corners of a closed path of three or four straight edges.
pub(crate) fn corners(segments: &[PathSegment], matrix: &[f64; 6]) -> Option<[[f64; 3]; 4]> {
    if !matches!(segments.last(), Some(PathSegment::Close)) || segments.iter().any(|segment| !matches!(segment, PathSegment::MoveTo { .. } | PathSegment::LineTo { .. } | PathSegment::Close)) {
        return None;
    }
    let (points, _) = flatten_to_polyline(&transformed_segments(segments, matrix));
    let at = |index: usize| [points[index].x, points[index].y, 0.0];
    match points.len() {
        3 => Some([at(0), at(1), at(2), at(2)]),
        4 => Some([at(0), at(1), at(3), at(2)]),
        _ => None,
    }
}

/// 🖌️ The entities of one path under its style: a `SOLID` for a fillable polygon, then the coloured line.
fn styled(entity: DxfEntity, segments: &[PathSegment], matrix: &[f64; 6], layer: &str, style: Option<&DrawStyle>, out: &mut Vec<DxfEntity>) {
    let visible = |color: Option<SemioRgba>| color.filter(|color| color.a > 0.0);
    let (fill, stroke) = style.map_or((None, None), |style| (visible(style.fill), visible(style.stroke)));
    let colour = |color: SemioRgba| (62, DxfValue::Int { value: i64::from(nearest_aci(color)) });
    let solid = fill.zip(corners(segments, matrix));
    if let Some((fill, points)) = solid {
        out.push(DxfEntity::Solid(DxfSolid { points, layer: layer.into(), unknown_group_codes: vec![colour(fill)] }));
        if stroke.is_none() {
            return;
        }
    }
    let scale = similarity_scale(matrix).unwrap_or_else(|| (matrix[0] * matrix[3] - matrix[1] * matrix[2]).abs().sqrt());
    let width = stroke.and(style.and_then(|style| style.stroke_width)).map(|width| width * scale);
    let mut codes: Vec<_> = stroke.or(fill).map(colour).into_iter().collect();
    out.push(match entity {
        DxfEntity::Polyline(mut polyline) => {
            codes.extend(width.into_iter().flat_map(|value| [(40, DxfValue::Double { value }), (41, DxfValue::Double { value })]));
            polyline.unknown_group_codes = codes;
            DxfEntity::Polyline(polyline)
        }
        DxfEntity::Circle(mut circle) => {
            circle.unknown_group_codes = codes;
            DxfEntity::Circle(circle)
        }
        other => other,
    });
}
//#endregion 🔖️Style

//#region 🔖️EntityBuild
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn dxf_entity_from_node(node: &DrawNode, matrix: &[f64; 6], layer: &str) -> Option<DxfEntity> {
    let map = |p: SemioPoint2| [matrix[0] * p.x + matrix[2] * p.y + matrix[4], matrix[1] * p.x + matrix[3] * p.y + matrix[5]];
    match node {
        DrawNode::Path { segments, .. } => {
            if let Some(scale) = similarity_scale(matrix) {
                if let Some((cx, cy, r)) = as_circle(segments) {
                    let [x, y] = map(SemioPoint2 { x: cx, y: cy });
                    return Some(DxfEntity::Circle(DxfCircle { center: [x, y, 0.0], radius: r * scale, layer: layer.into(), unknown_group_codes: vec![] }));
                }
            }
            let (points, closed) = flatten_to_polyline(&transformed_segments(segments, matrix));
            if points.len() < 2 {
                return None;
            }
            let vertices = points.iter().map(|p| semio_s_artifact_stdio_dxf::schema::snapshot::DxfVertex { x: p.x, y: p.y, z: 0.0, bulge: 0.0, unknown_group_codes: vec![] }).collect();
            Some(DxfEntity::Polyline(DxfPolyline { vertices, closed, layer: layer.into(), unknown_group_codes: vec![] }))
        }
        DrawNode::Text { value, at, .. } => {
            let [x, y] = map(*at);
            Some(DxfEntity::Text(DxfText { position: [x, y, 0.0], height: 1.0, value: value.clone(), layer: layer.into(), unknown_group_codes: vec![] }))
        }
        DrawNode::Group { .. } | DrawNode::Image { .. } => None,
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn collect_entities(node: &DrawNode, matrix: &[f64; 6], layer: &str, styles: &[DrawStyle], out: &mut Vec<DxfEntity>) {
    match node {
        DrawNode::Group { transform, children } => {
            let inner = compose_affine(matrix, &semio_transform_affine(transform));
            for c in children {
                collect_entities(c, &inner, layer, styles, out);
            }
        }
        DrawNode::Path { segments, style } => {
            if let Some(entity) = dxf_entity_from_node(node, matrix, layer) {
                let style = style.as_ref().and_then(|name| styles.iter().find(|style| &style.name == name));
                styled(entity, segments, matrix, layer, style, out);
            }
        }
        other => {
            if let Some(e) = dxf_entity_from_node(other, matrix, layer) {
                out.push(e);
            }
        }
    }
}
//#endregion 🔖️EntityBuild

//#region 🔖️Serializer
pub struct SemioDrawingToDxf;

impl ArtifactSerializer for SemioDrawingToDxf {
    type From = SemioDrawingSnapshot;
    type Into = DxfSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let mut entities = Vec::new();
        let mut layer_defs = Vec::new();
        let page = y_up(from);
        for layer in &page.layers {
            layer_defs.push(DxfLayer { name: layer.id.clone(), color: 7, linetype: "CONTINUOUS".into(), flags: if layer.visible { 0 } else { 1 }, unknown_group_codes: vec![] });
            collect_entities(&layer.root, &[1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &layer.id, &page.styles, &mut entities);
        }
        let [left, bottom, _, _] = drawing_extent(&page);
        let extent = |name: &str, x: f64, y: f64| DxfHeaderVar { name: name.into(), group_code: 10, value: DxfValue::Point { value: [x, y, 0.0] }, extra_group_codes: vec![] };
        Ok(DxfSnapshot {
            schema: semio_s_artifact_stdio_dxf::STDIO_DXF_DOCUMENT_SCHEMA.into(),
            header_vars: vec![DxfHeaderVar { name: "$ACADVER".into(), group_code: 1, value: DxfValue::Str { value: "AC1009".into() }, extra_group_codes: vec![] }, extent("$EXTMIN", left.min(0.0), bottom.min(0.0)), extent("$EXTMAX", page.canvas.width, page.canvas.height)],
            tables: DxfTables { layers: layer_defs, ..DxfTables::default() },
            other_tables: vec![],
            blocks: vec![],
            entities,
        })
    }
}
//#endregion 🔖️Serializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
