
use crate::modes::view::windows::board::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_board_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, BODY_KEY);
    assert!(matches!(definition.surface_kind, SurfaceKind::Canvas2d));
}

#[semio_framework_async_macros::async_test]
async fn scene_projects_authored_kind_and_handles() {
    use semio_s_artifact_block_2d_model::{Block2dHandleKind, Block2dHandleTemplate};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️fixtures/🔣️canvas-preview.json")).unwrap();
    let mut document = semio_s_artifact_block_2d_io::text::snapshot::empty_block2d_snapshot();
    document.node_kind.id = "kind".into();
    document.node_kind.label = fixture["name"].as_str().unwrap().into();
    document.presentation.radius = fixture["radius"].as_f64();
    document.presentation.color = fixture["color"].as_str().map(str::to_string);
    document.camera2d.x = fixture["camera"]["x"].as_f64().unwrap();
    document.camera2d.zoom = fixture["camera"]["zoom"].as_f64().unwrap();
    document.handle_kinds.push(Block2dHandleKind { id: "k1".into(), name: "k1".into(), label: "Cable".into(), color: "#ff0000".into(), default_wire_kind: "cable.link".into() });
    document.handles.push(Block2dHandleTemplate { id: "h1".into(), handle_kind: "k1".into(), angle: fixture["handle"]["angle"].as_f64().unwrap(), radius: fixture["handle"]["radius"].as_f64().unwrap() });
    let scene = semio_s_artifact_block_2d_model::canvas_scene(&document, true);
    let layers: serde_json::Value = serde_json::from_str(&scene.layers_json).unwrap();
    assert_eq!(scene.camera_x, 7.0);
    assert_eq!(scene.zoom, 2.0);
    assert_eq!(layers[0]["id"], "block2d-kind");
    assert_eq!(layers[0]["role"], "overlay");
    assert_eq!(layers[0]["width"], fixture["expected"]["bodyWidth"]);
    assert_eq!(layers[0]["fill"]["color"], fixture["expected"]["bodyColor"]);
    assert_eq!(layers[1]["id"], "handle:h1");
    assert_eq!(layers[1]["x"], fixture["expected"]["handleX"]);
    assert_eq!(layers[1]["fill"]["color"], fixture["expected"]["handleColor"]);
    assert!(layers[0]["segments"].as_array().unwrap().len() > 3);
    let meta = layers.as_array().unwrap().iter().find(|row| row["role"] == "meta").unwrap();
    assert_eq!(meta["pickSelect"], true);
    assert_eq!(meta["pick"]["domainId"], "handle");
    assert_eq!(meta["pick"]["granularity"], "handle");
    let viewer: serde_json::Value = serde_json::from_str(&semio_s_artifact_block_2d_model::canvas_scene(&document, false).layers_json).unwrap();
    assert!(!viewer.as_array().unwrap().iter().any(|row| row["pickSelect"] == true));
}

#[semio_framework_async_macros::async_test]
async fn render_mounts_the_board_surface() {
    let document = semio_s_artifact_block_2d_io::text::snapshot::empty_block2d_snapshot();
    let tree = semio_plugin::built_to_component_tree(render(&document, semio_ui_locale::Locale::En).expect("board render"));
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).expect("board projection");
    assert!(json.contains("block2d.view.canvas2d/board"), "board surface must be mounted: {json}");
}
