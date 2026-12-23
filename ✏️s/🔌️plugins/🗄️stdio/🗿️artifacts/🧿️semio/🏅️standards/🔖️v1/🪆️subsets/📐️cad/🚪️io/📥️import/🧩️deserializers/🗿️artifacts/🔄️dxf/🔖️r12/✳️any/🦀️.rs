//! 📥️ `dxf` (r12) → `s.stdio.semio/v1/cad` — DXF is genuinely entity-shaped (matches `cad`'s own
//! entity-record model closely: `CadEntity`'s Line/Arc/Circle/Polyline/Text/Insert/Solid variants
//! map 1:1 onto R12's typed `DxfEntity` variants of the same name). Two real, honest impedance
//! mismatches, both handled explicitly (never silently dropped):
//! - **Dimensionality**: DXF entity points are `[f64;3]`; `cad`'s `SemioPoint2` is 2D-only (per
//!   this subset's own spec). The `z` component is dropped — documented, not fabricated.
//! - **Curves**: `ELLIPSE` maps to `CadEntity::Ellipse`. Polyline bulges become straight segments of at most 5 degrees and a
//!   `SPLINE` becomes a polyline, since `CadEntity::Polyline` holds points only.
//! - **Surfaces**: `3DFACE` becomes a `Solid`, every face of a `MESH` or polyface mesh a closed polyline. `MTEXT` becomes one
//!   `Text` per line without its formatting codes.
//! - `DIMENSION` has no typed `DxfEntity`: the bridge reads 10/20 definition point, 11/21 text position, 42 measurement and 1
//!   text override from `Other{kind:"DIMENSION"}`.
//! - `POINT` and every other `DxfEntity::Other` kind have no `CadEntity` and are dropped; [`dxf_dropped_entities`] counts them.
//! - `handle` (DXF group code 5) is not specially typed by this codec's `DxfEntity` (it lands in
//!   `unknown_group_codes` when present) — `CadEntityRecord.handle` is synthesized sequentially
//!   (`"E{n}"` top-level, `"B{block}#{n}"` inside a block), a documented synthetic identity.

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_cad::schema::snapshot::{CadBlock, CadEntity, CadEntityRecord, CadLayer, SemioCadSnapshot, STDIO_SEMIOCAD_DOCUMENT_SCHEMA};
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dxf::{
    schema::snapshot::{DxfBlock, DxfEntity, DxfArc, DxfCircle, DxfInsert, DxfLine, DxfMText, DxfOther, DxfPolyline, DxfSolid, DxfText, DxfLayer, DxfValue},
    standards::v_r12::subsets::any::io::text::snapshot::drawing::bulged,
    DxfSnapshot,
};

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId::ANY };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("cad") };

//#region 🔖️OtherGroupCodes
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn code_f64(codes: &[(i32, DxfValue)], code: i32) -> f64 {
    codes.iter().find(|(c, _)| *c == code).map_or(0.0, |(_, v)| match v {
        DxfValue::Double { value } => *value,
        DxfValue::Int { value } => *value as f64,
        _ => 0.0,
    })
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn code_str(codes: &[(i32, DxfValue)], code: i32) -> String {
    codes
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, v)| match v {
            DxfValue::Str { value } => value.clone(),
            other => format!("{other:?}"),
        })
        .unwrap_or_default()
}

/// 📏️ This bridge's own convention for a raw-retained `DIMENSION` (R12's own typed group-code
/// table is complex/derived — see module doc): 10/20 definition point, 11/21 text position, 42
/// measurement, 1 text override.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn dimension_from_other(group_codes: &[(i32, DxfValue)]) -> CadEntity {
    CadEntity::Dimension {
        def_point: SemioPoint2 { x: code_f64(group_codes, 10), y: code_f64(group_codes, 20) },
        text_position: SemioPoint2 { x: code_f64(group_codes, 11), y: code_f64(group_codes, 21) },
        measurement: code_f64(group_codes, 42),
        text: code_str(group_codes, 1),
    }
}
//#endregion 🔖️OtherGroupCodes

//#region 🔖️EntityMap
const SPLINE_STEPS: usize = 16;

fn planar(p: [f64; 3]) -> SemioPoint2 {
    SemioPoint2 { x: p[0], y: p[1] }
}

/// 🌙️ A polyline with every bulged edge flattened.
fn polyline(vertices: &[(f64, f64, f64)], closed: bool) -> CadEntity {
    let mut points: Vec<[f64; 2]> = vertices.first().map(|v| [v.0, v.1]).into_iter().collect();
    for pair in vertices.windows(2) {
        points.extend(bulged([pair[0].0, pair[0].1], [pair[1].0, pair[1].1], pair[0].2));
    }
    if let (Some(first), Some(last)) = (vertices.first(), vertices.last().filter(|last| closed && last.2 != 0.0)) {
        points.extend(bulged([last.0, last.1], [first.0, first.1], last.2));
        points.pop();
    }
    CadEntity::Polyline { vertices: points.into_iter().map(|[x, y]| SemioPoint2 { x, y }).collect(), closed }
}

fn faces(vertices: &[[f64; 3]], faces: &[Vec<usize>]) -> Vec<CadEntity> {
    faces.iter().map(|face| CadEntity::Polyline { vertices: face.iter().filter_map(|index| vertices.get(*index)).map(|p| planar(*p)).collect(), closed: true }).collect()
}

fn paragraphs(text: &DxfMText) -> Vec<CadEntity> {
    let (sin, cos) = text.rotation.to_radians().sin_cos();
    text.plain_text().split('\n').enumerate().filter(|(_, line)| !line.is_empty()).map(|(row, line)| {
        let drop = text.height * (1.0 + row as f64 * 5.0 / 3.0);
        CadEntity::Text { position: SemioPoint2 { x: text.position[0] + drop * sin, y: text.position[1] - drop * cos }, height: text.height, rotation: text.rotation, content: line.to_string() }
    }).collect()
}

/// 🧩️ The cad entities one DXF entity becomes; empty when `cad` has none for it.
fn cad_entities_from_dxf(e: &DxfEntity) -> Vec<CadEntity> {
    vec![match e {
        DxfEntity::Line(DxfLine { start, end, .. }) => CadEntity::Line { a: planar(*start), b: planar(*end) },
        DxfEntity::Circle(DxfCircle { center, radius, .. }) => CadEntity::Circle { center: planar(*center), radius: *radius },
        DxfEntity::Arc(DxfArc { center, radius, start_angle, end_angle, .. }) => CadEntity::Arc { center: planar(*center), radius: *radius, start_angle: *start_angle, end_angle: *end_angle },
        DxfEntity::Polyline(DxfPolyline { vertices, closed, .. }) => polyline(&vertices.iter().map(|v| (v.x, v.y, v.bulge)).collect::<Vec<_>>(), *closed),
        DxfEntity::LwPolyline(e) => polyline(&e.vertices.iter().map(|v| (v.x, v.y, v.bulge)).collect::<Vec<_>>(), e.closed),
        DxfEntity::Ellipse(e) => CadEntity::Ellipse { center: planar(e.center), major_axis_end: SemioPoint2 { x: e.center[0] + e.major_axis[0], y: e.center[1] + e.major_axis[1] }, ratio: e.ratio, start_param: e.start_param, end_param: e.end_param },
        DxfEntity::Spline(e) => {
            let points = e.sample(SPLINE_STEPS);
            if points.len() < 2 {
                return Vec::new();
            }
            CadEntity::Polyline { vertices: points.into_iter().map(planar).collect(), closed: e.flags & 1 == 1 }
        }
        DxfEntity::Text(DxfText { position, height, value, .. }) => CadEntity::Text { position: planar(*position), height: *height, rotation: 0.0, content: value.clone() },
        DxfEntity::MText(text) => return paragraphs(text),
        DxfEntity::Solid(DxfSolid { points, .. }) => CadEntity::Solid { p1: planar(points[0]), p2: planar(points[1]), p3: planar(points[2]), p4: planar(points[3]) },
        DxfEntity::Face3d(e) => CadEntity::Solid { p1: planar(e.points[0]), p2: planar(e.points[1]), p3: planar(e.points[3]), p4: planar(e.points[2]) },
        DxfEntity::Mesh(e) => return faces(&e.vertices, &e.faces),
        DxfEntity::PolyfaceMesh(e) => return faces(&e.vertices, &e.faces),
        DxfEntity::Insert(DxfInsert { block_name, position, scale, rotation, .. }) => CadEntity::Insert { block_name: block_name.clone(), insertion_point: planar(*position), scale: SemioPoint2 { x: scale[0], y: scale[1] }, rotation: *rotation },
        DxfEntity::Other(DxfOther { kind, group_codes }) if kind == "DIMENSION" => dimension_from_other(group_codes),
        DxfEntity::Point(_) | DxfEntity::Other(DxfOther { .. }) => return Vec::new(),
    }]
}

/// 🕳️ The entity kinds of `from` and its blocks that `cad` has no entity for, with how often each occurs.
pub fn dxf_dropped_entities(from: &DxfSnapshot) -> Vec<(String, usize)> {
    let mut dropped = std::collections::BTreeMap::<String, usize>::new();
    for entity in from.entities.iter().chain(from.blocks.iter().flat_map(|block| &block.entities)).filter(|entity| cad_entities_from_dxf(entity).is_empty()) {
        *dropped.entry(entity.kind_name().to_string()).or_default() += 1;
    }
    dropped.into_iter().collect()
}

fn records_from_entities(entities: &[DxfEntity], handle_prefix: &str) -> Vec<CadEntityRecord> {
    entities.iter().enumerate().flat_map(|(i, e)| {
        let parts = cad_entities_from_dxf(e);
        let single = parts.len() == 1;
        parts.into_iter().enumerate().map(move |(part, entity)| CadEntityRecord { handle: if single { format!("{handle_prefix}{i}") } else { format!("{handle_prefix}{i}.{part}") }, layer: e.layer().to_string(), entity })
    }).collect()
}
//#endregion 🔖️EntityMap

//#region 🔖️LayerBlockMap
/// 🚦️ DXF `LAYER` flags bit 0 = frozen (AutoCAD DXF R12 group 70 convention) — the closest real
/// on-disk signal to `CadLayer.visible`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn cad_layer_from_dxf(l: &DxfLayer) -> CadLayer {
    CadLayer { name: l.name.clone(), color_index: l.color, line_type: l.linetype.clone(), visible: (l.flags & 1) == 0 }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn cad_block_from_dxf(b: &DxfBlock) -> CadBlock {
    CadBlock { name: b.name.clone(), base_point: SemioPoint2 { x: b.base_point[0], y: b.base_point[1] }, entities: records_from_entities(&b.entities, &format!("B{}#", b.name)) }
}
//#endregion 🔖️LayerBlockMap

//#region 🔖️Deserializer
pub struct SemioCadFromDxf;

impl ArtifactDeserializer for SemioCadFromDxf {
    type From = DxfSnapshot;
    type Into = SemioCadSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Ok(SemioCadSnapshot {
            schema: STDIO_SEMIOCAD_DOCUMENT_SCHEMA.into(),
            layers: from.tables.layers.iter().map(cad_layer_from_dxf).collect(),
            blocks: from.blocks.iter().map(cad_block_from_dxf).collect(),
            entities: records_from_entities(&from.entities, "E"),
        })
    }
}
//#endregion 🔖️Deserializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
