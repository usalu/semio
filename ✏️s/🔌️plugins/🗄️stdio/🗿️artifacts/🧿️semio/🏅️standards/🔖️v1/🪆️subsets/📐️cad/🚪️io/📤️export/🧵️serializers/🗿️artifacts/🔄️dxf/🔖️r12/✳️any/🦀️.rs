//! 📤️ `s.stdio.semio/v1/cad` → `dxf` — mirrors the import leaf's entity map. `z` is always written `0.0` (cad is 2D-only). The file is
//! R12 (`$ACADVER AC1009`), or R2000 (`AC1015`) when it holds an ellipse, plus a `LAYER` table built from `layers`; `DIMENSION` is
//! written with the bridge's own group codes documented on the import leaf.

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_cad::schema::snapshot::{CadBlock, CadEntity, CadEntityRecord, SemioCadSnapshot};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dxf::{
    schema::snapshot::{DxfBlock, DxfEntity, DxfArc, DxfCircle, DxfEllipse, DxfInsert, DxfLine, DxfOther, DxfPolyline, DxfSolid, DxfText, DxfHeaderVar, DxfLayer, DxfTables, DxfValue},
    DxfSnapshot,
};

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("cad") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId::ANY };

//#region 🔖️OtherGroupCodes
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn dimension_to_other(def_point: &SemioPoint2, text_position: &SemioPoint2, measurement: f64, text: &str) -> DxfEntity {
    DxfEntity::Other(DxfOther {
        kind: "DIMENSION".into(),
        group_codes: vec![
            (10, DxfValue::Double { value: def_point.x }),
            (20, DxfValue::Double { value: def_point.y }),
            (11, DxfValue::Double { value: text_position.x }),
            (21, DxfValue::Double { value: text_position.y }),
            (42, DxfValue::Double { value: measurement }),
            (1, DxfValue::Str { value: text.to_string() }),
        ],
    })
}
//#endregion 🔖️OtherGroupCodes

//#region 🔖️EntityMap
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn dxf_entity_from_cad(rec: &CadEntityRecord) -> DxfEntity {
    let layer = rec.layer.clone();
    match &rec.entity {
        CadEntity::Line { a, b } => DxfEntity::Line(DxfLine { start: [a.x, a.y, 0.0], end: [b.x, b.y, 0.0], layer, unknown_group_codes: vec![] }),
        CadEntity::Circle { center, radius } => DxfEntity::Circle(DxfCircle { center: [center.x, center.y, 0.0], radius: *radius, layer, unknown_group_codes: vec![] }),
        CadEntity::Arc { center, radius, start_angle, end_angle } => DxfEntity::Arc(DxfArc { center: [center.x, center.y, 0.0], radius: *radius, start_angle: *start_angle, end_angle: *end_angle, layer, unknown_group_codes: vec![] }),
        CadEntity::Ellipse { center, major_axis_end, ratio, start_param, end_param } => DxfEntity::Ellipse(DxfEllipse { center: [center.x, center.y, 0.0], major_axis: [major_axis_end.x - center.x, major_axis_end.y - center.y, 0.0], ratio: *ratio, start_param: *start_param, end_param: *end_param, normal: [0.0, 0.0, 1.0], layer, unknown_group_codes: vec![] }),
        CadEntity::Polyline { vertices, closed } => DxfEntity::Polyline(DxfPolyline {
            vertices: vertices.iter().map(|v| semio_s_artifact_stdio_dxf::schema::snapshot::DxfVertex { x: v.x, y: v.y, z: 0.0, bulge: 0.0, unknown_group_codes: vec![] }).collect(),
            closed: *closed,
            layer,
            unknown_group_codes: vec![],
        }),
        CadEntity::Text { position, height, content, .. } => DxfEntity::Text(DxfText { position: [position.x, position.y, 0.0], height: *height, value: content.clone(), layer, unknown_group_codes: vec![] }),
        CadEntity::Insert { block_name, insertion_point, scale, rotation } => {
            DxfEntity::Insert(DxfInsert { block_name: block_name.clone(), position: [insertion_point.x, insertion_point.y, 0.0], scale: [scale.x, scale.y, 1.0], rotation: *rotation, layer, unknown_group_codes: vec![] })
        }
        CadEntity::Solid { p1, p2, p3, p4 } => DxfEntity::Solid(DxfSolid { points: [[p1.x, p1.y, 0.0], [p2.x, p2.y, 0.0], [p3.x, p3.y, 0.0], [p4.x, p4.y, 0.0]], layer, unknown_group_codes: vec![] }),
        CadEntity::Dimension { def_point, text_position, measurement, text } => dimension_to_other(def_point, text_position, *measurement, text),
    }
}
//#endregion 🔖️EntityMap

//#region 🔖️LayerBlockMap
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn dxf_layer_from_cad(l: &semio_s_artifact_stdio_semio_cad::schema::snapshot::CadLayer) -> DxfLayer {
    DxfLayer { name: l.name.clone(), color: l.color_index, linetype: l.line_type.clone(), flags: if l.visible { 0 } else { 1 }, unknown_group_codes: vec![] }
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn dxf_block_from_cad(b: &CadBlock) -> DxfBlock {
    DxfBlock { name: b.name.clone(), base_point: [b.base_point.x, b.base_point.y, 0.0], entities: b.entities.iter().map(dxf_entity_from_cad).collect(), unknown_group_codes: vec![] }
}
//#endregion 🔖️LayerBlockMap

//#region 🔖️Serializer
pub struct SemioCadToDxf;

impl ArtifactSerializer for SemioCadToDxf {
    type From = SemioCadSnapshot;
    type Into = DxfSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let elliptical = from.entities.iter().chain(from.blocks.iter().flat_map(|block| &block.entities)).any(|record| matches!(record.entity, CadEntity::Ellipse { .. }));
        let version = if elliptical { "AC1015" } else { "AC1009" };
        Ok(DxfSnapshot {
            schema: semio_s_artifact_stdio_dxf::STDIO_DXF_DOCUMENT_SCHEMA.into(),
            header_vars: vec![DxfHeaderVar { name: "$ACADVER".into(), group_code: 1, value: DxfValue::Str { value: version.into() }, extra_group_codes: vec![] }],
            tables: DxfTables { layers: from.layers.iter().map(dxf_layer_from_cad).collect(), ..DxfTables::default() },
            other_tables: vec![],
            blocks: from.blocks.iter().map(dxf_block_from_cad).collect(),
            entities: from.entities.iter().map(dxf_entity_from_cad).collect(),
        })
    }
}
//#endregion 🔖️Serializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
