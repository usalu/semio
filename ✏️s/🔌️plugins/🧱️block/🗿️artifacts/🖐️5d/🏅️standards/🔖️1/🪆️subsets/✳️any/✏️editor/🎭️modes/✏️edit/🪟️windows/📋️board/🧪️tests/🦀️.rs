//! 🧪️ Checks the Block 5D board preview against the shared scene payload.

use super::board_scene;
use semio_s_artifact_block_5d_model::{Block5dGripKind, Block5dGripTemplate, Block5dSnapshot};
use serde_json::{Value, from_str};

#[test]
fn board_projects_planar_geometry_and_grips() {
    let fixture: Value = from_str(include_str!("../../../../../../../../../../../../🧪️tests/🧫️fixtures/🔣️plan5d.json")).unwrap();
    let mut document = Block5dSnapshot::default();
    document.part_kind.id = fixture["part"]["id"].as_str().unwrap().into();
    document.part_kind.name = fixture["part"]["name"].as_str().unwrap().into();
    document.part_kind.label = fixture["part"]["label"].as_str().unwrap().into();
    document.part_2d.shape = Some(fixture["presentation"]["shape"].as_str().unwrap().into());
    document.part_2d.width = fixture["presentation"]["width"].as_f64();
    document.part_2d.height = fixture["presentation"]["height"].as_f64();
    document.part_2d.color = Some(fixture["presentation"]["color"].as_str().unwrap().into());
    document.camera2d.x = fixture["camera"]["x"].as_f64().unwrap();
    document.camera2d.y = fixture["camera"]["y"].as_f64().unwrap();
    document.camera2d.zoom = fixture["camera"]["zoom"].as_f64().unwrap();
    document.grips = vec![Block5dGripTemplate {
        id: fixture["grip"]["id"].as_str().unwrap().into(), grip_kind: fixture["grip"]["gripKind"].as_str().unwrap().into(),
        angle: fixture["grip"]["angle"].as_f64().unwrap(), radius_2d: fixture["grip"]["radius"].as_f64().unwrap(),
        position: [10.0, 20.0, 30.0], direction: [0.0, 0.0, 1.0], radius_3d: 2.0,
    }];
    document.grip_kinds = vec![Block5dGripKind {
        id: fixture["gripKind"]["id"].as_str().unwrap().into(), name: fixture["gripKind"]["name"].as_str().unwrap().into(),
        color: fixture["gripKind"]["color"].as_str().unwrap().into(), default_rope_kind: fixture["gripKind"]["defaultWireKind"].as_str().unwrap().into(), label: "Socket".into(),
    }];
    let scene = board_scene(&document);
    let value: Value = from_str(&scene.layers_json).unwrap();
    let node = &value[1];
    let handle = &value[2];
    assert_eq!(value[0]["role"], "meta");
    let gestures: Value = from_str(include_str!("../../../../../🧩️entities/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for (key, expected) in gestures["planGestures"]["meta"].as_object().unwrap() {
        assert_eq!(&value[0][key], expected, "{key}");
    }
    assert!(value[0].get("leftDragPans").is_none());
    assert_eq!(value[0]["pickSelect"], true);
    assert_eq!(value[0]["pick"], fixture["pick"]);
    assert_eq!(node["role"], "overlay");
    assert_eq!(node["name"], "");
    let label = value.as_array().unwrap().iter().find(|layer| layer["id"] == "part-label").expect("the part name is drawn");
    assert_eq!(label["text"]["content"], fixture["part"]["label"]);
    assert!(label["y"].as_f64().unwrap() > node["height"].as_f64().unwrap() / 2.0, "the name stands below the body");
    assert_eq!(node["kind"], fixture["presentation"]["shape"]);
    assert_eq!(node["width"].as_f64(), fixture["presentation"]["width"].as_f64());
    assert_eq!(node["height"].as_f64(), fixture["presentation"]["height"].as_f64());
    assert_eq!(handle["id"], "grip:east");
    assert_eq!(handle["color"], fixture["gripKind"]["color"]);
    assert_eq!(handle["kind"], "circle");
    for (index, key) in ["x", "y", "width", "height"].iter().enumerate() {
        assert!((handle[*key].as_f64().unwrap() - fixture["gripBounds"][index].as_f64().unwrap()).abs() < 1e-9, "{key}");
    }
    assert_eq!(Some(scene.camera_x), fixture["camera"]["x"].as_f64());
    assert_eq!(Some(scene.camera_y), fixture["camera"]["y"].as_f64());
    assert_eq!(Some(scene.zoom), fixture["camera"]["zoom"].as_f64());
}
