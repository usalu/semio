
use crate::text::snapshot::*;
use semio_s_artifact_block_5d_model::{Block5dGripKind, Block5dGripTemplate, Block5dPart2d, Block5dPart3d};
use semio_s_plugin_block::{BlockCamera2d, BlockCamera3d, BlockKindIdentity, BlockRepresentation};

pub fn hexagonal_cut_concrete_forest_left() -> Block5dSnapshot {
    let mut definition = Block5dSnapshot {
        part_kind: BlockKindIdentity { id: "Hexagonal Cut Concrete Forest Left".into(), name: "Hexagonal Cut Concrete Forest Left".into(), label: "Hexagonal Cut Concrete Forest Left".into(), ..Default::default() },
        part_2d: Block5dPart2d { shape: Some("circle".into()), radius: Some(20.0), ..Default::default() },
        part_3d: Block5dPart3d { orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None },
        camera2d: BlockCamera2d { x: 230.7, y: 93.5, zoom: 2.0 },
        camera3d: BlockCamera3d { position: [30.0, -30.0, 20.0], target: [7.0, 0.0, 3.0], zoom: 3.0 },
        ..Block5dSnapshot::default()
    };
    definition.representations.push(BlockRepresentation {
        id: "r0".into(),
        name: "default".into(),
        mesh_url: Some("/mesh/🧊️hexagonal-cut-concrete-forest-left.glb".into()),
        tags: Vec::new(),
        lod: None,
        description: String::new(),
        attributes: Vec::new(),
    });
    for (id, hue) in [("b-l", 206), ("b-l-m", 290), ("b-s", 55), ("b-s-m", 124), ("c-b", 37), ("c-t", 169)] {
        definition.grip_kinds.push(Block5dGripKind { id: id.into(), name: id.into(), label: id.into(), color: format!("hsl({hue} 52% 48%)"), default_rope_kind: "rope.link".into() });
    }
    let grips: [(&str, f64, [f64; 3], [f64; 3]); 11] = [
        ("b-l", -1.5707963267948966, [4.05001, 4.676537, 3.0], [0.0, 1.0, 0.0]),
        ("b-l-m", -0.9995976625058433, [6.75001, 4.676537, 3.0], [0.0, 1.0, 0.0]),
        ("b-l", -0.42839899821678995, [9.45001, 4.676537, 3.0], [0.0, 1.0, 0.0]),
        ("b-s-m", 0.14279966607226324, [6.75001, 0.0, 3.0], [0.0, -1.0, 0.0]),
        ("b-s", 0.7139983303613167, [4.05001, 0.0, 3.0], [0.0, -1.0, 0.0]),
        ("b-s-m", 1.28519699465037, [1.35001, 0.0, 3.0], [0.0, -1.0, 0.0]),
        ("b-s", 1.856395658939423, [9.45001, 2.338269, 3.0], [0.866025, -0.5, 0.0]),
        ("c-b", 2.4275943232284765, [2.70001, 2.338269, 0.0], [0.0, 0.0, -1.0]),
        ("c-t", 2.99879298751753, [2.70001, 2.338269, 3.0], [0.0, 0.0, 1.0]),
        ("c-b", 3.569991651806583, [8.10001, 2.338269, 0.0], [0.0, 0.0, -1.0]),
        ("c-t", 4.141190316095637, [8.10001, 2.338269, 3.0], [0.0, 0.0, 1.0]),
    ];
    for (index, (kind, angle, position, direction)) in grips.into_iter().enumerate() {
        definition.grips.push(Block5dGripTemplate { id: format!("g{index}"), grip_kind: kind.into(), angle, radius_2d: 20.0, position, direction, radius_3d: 0.36 });
    }
    definition
}

#[semio_framework_async_macros::async_test]
async fn block5d_definition_dsl_round_trips() {
    let empty = Block5dSnapshot::default();
    semio_os_store_test_support::assert_dsl_round_trip(&empty);
    semio_os_store_test_support::assert_dsl_pack_equivalence(&empty);
    let definition = hexagonal_cut_concrete_forest_left();
    semio_os_store_test_support::assert_dsl_round_trip(&definition);
    semio_os_store_test_support::assert_dsl_pack_equivalence(&definition);
}

#[semio_framework_async_macros::async_test]
async fn block5d_example_fixtures_parse_and_round_trip_as_dsl() {
    for dsl_text in [BLOCK5D_CONCRETE_FOREST_LEFT_EXAMPLE_TEXT, BLOCK5D_NAKAGIN_CAPSULE_EXAMPLE_TEXT] {
        let definition = parse_dsl(dsl_text).expect("example fixture parses as dsl");
        semio_os_store_test_support::assert_dsl_round_trip(&definition);
    }
}
