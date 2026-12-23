use super::*;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn sample_dxf() -> DxfSnapshot {
    DxfSnapshot {
        tables: semio_s_artifact_stdio_dxf::schema::snapshot::DxfTables { layers: vec![DxfLayer { name: "0".into(), color: 7, linetype: "CONTINUOUS".into(), flags: 0, ..Default::default() }], ..Default::default() },
        blocks: vec![DxfBlock { name: "door".into(), base_point: [0.0, 0.0, 0.0], entities: vec![DxfEntity::Line(DxfLine { start: [0.0, 0.0, 0.0], end: [1.0, 0.0, 0.0], layer: "0".into(), unknown_group_codes: vec![] })], unknown_group_codes: vec![] }],
        entities: vec![
            DxfEntity::Circle(DxfCircle { center: [2.0, 2.0, 0.0], radius: 1.5, layer: "0".into(), unknown_group_codes: vec![] }),
            DxfEntity::Insert(DxfInsert { block_name: "door".into(), position: [5.0, 5.0, 0.0], scale: [1.0, 1.0, 1.0], rotation: 90.0, layer: "0".into(), unknown_group_codes: vec![] }),
            DxfEntity::Ellipse(semio_s_artifact_stdio_dxf::DxfEllipse { center: [1.0, 1.0, 0.0], major_axis: [3.0, 0.0, 0.0], ratio: 0.5, start_param: 0.0, end_param: 6.28, normal: [0.0, 0.0, 1.0], layer: "0".into(), unknown_group_codes: vec![] }),
            DxfEntity::Other(DxfOther { kind: "3DFACE".into(), group_codes: vec![] }),
        ],
        ..DxfSnapshot::default()
    }
}

#[semio_framework_async_macros::async_test]
async fn maps_layers_blocks_and_entities() {
    let cad = ::semio_framework_async::poll::resolve_ready(SemioCadFromDxf::deserialize(&sample_dxf())).expect("deserialize");
    assert_eq!(cad.layers.len(), 1);
    assert_eq!(cad.layers[0].visible, true);
    assert_eq!(cad.blocks.len(), 1);
    assert_eq!(cad.blocks[0].entities.len(), 1);
    assert!(matches!(cad.blocks[0].entities[0].entity, CadEntity::Line { .. }));
    assert_eq!(cad.entities.len(), 3);
    assert!(matches!(cad.entities[0].entity, CadEntity::Circle { .. }));
    assert!(matches!(cad.entities[1].entity, CadEntity::Insert { .. }));
    match &cad.entities[2].entity {
        CadEntity::Ellipse { center, major_axis_end, ratio, .. } => {
            assert_eq!(*center, SemioPoint2 { x: 1.0, y: 1.0 });
            assert_eq!(*major_axis_end, SemioPoint2 { x: 4.0, y: 1.0 });
            assert_eq!(*ratio, 0.5);
        }
        other => panic!("expected Ellipse, got {other:?}"),
    }
}

/// 🧪️ The R2000 fixture of the DXF codec lands as cad entities; what `cad` cannot hold is counted.
#[semio_framework_async_macros::async_test]
async fn modern_entities_become_cad_entities_and_drops_are_counted() {
    let document = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(include_str!("../../../../../../../../../../../../../../🖋️dxf/🏅️standards/🔖️r12/🪆️subsets/📰️header/🧪️tests/🧫️fixtures/🆕️modern-entities/⬅️before.dxf")).expect("parse");
    let cad = ::semio_framework_async::poll::resolve_ready(SemioCadFromDxf::deserialize(&document)).expect("deserialize");
    let count = |test: fn(&CadEntity) -> bool| cad.entities.iter().filter(|record| test(&record.entity)).count();
    assert_eq!(count(|e| matches!(e, CadEntity::Ellipse { .. })), 1);
    assert_eq!(count(|e| matches!(e, CadEntity::Text { .. })), 2);
    assert_eq!(count(|e| matches!(e, CadEntity::Solid { .. })), 1);
    assert_eq!(count(|e| matches!(e, CadEntity::Polyline { .. })), 5);
    assert_eq!(dxf_dropped_entities(&document), vec![("HATCH".to_string(), 1), ("POINT".to_string(), 1)]);
}
