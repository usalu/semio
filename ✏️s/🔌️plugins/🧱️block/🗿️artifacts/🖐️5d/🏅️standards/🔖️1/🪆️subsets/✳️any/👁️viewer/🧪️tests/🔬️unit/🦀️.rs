
use crate::*;

#[semio_framework_async_macros::async_test]
async fn create_block5d_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_block5d_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, BLOCK5D_DIALECT.into());
    assert!(def.window_kinds.iter().any(|window| window.id == crate::modes::view::windows::board::WINDOW_KIND_ID));
    assert!(def.window_kinds.iter().any(|window| window.id == crate::modes::view::windows::world::WINDOW_KIND_ID));
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<Block5dViewer as ArtifactViewer>::DIALECT, BLOCK5D_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn viewer_exposes_a_read_only_planar_preview() {
    let board = crate::modes::view::windows::board::definition();
    assert!(matches!(board.surface_kind, semio_plugin::SurfaceKind::Canvas2d));
    let mut document = Block5dSnapshot::default();
    document.part_2d.shape = Some("rectangle".into());
    document.part_2d.width = Some(64.0);
    document.part_2d.height = Some(32.0);
    let scene = semio_s_artifact_block_5d_model::canvas_scene(&document, false);
    assert!(scene.layers_json.contains("\"role\":\"meta\""));
    assert!(!scene.layers_json.contains("pickSelect"));
    let node = crate::modes::view::windows::board::render(&document, semio_ui_locale::Locale::En).unwrap();
    let tree = semio_plugin::built_to_component_tree(node);
    let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap();
    assert!(projection.contains(crate::modes::view::windows::board::BODY_KEY));
}
