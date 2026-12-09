#[allow(unused_imports)] use semio_plugin::SurfaceKind;
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::*;
use semio_s_artifact_layout_layout_editor::unit_tests::context::{layout_app, render as render_body, scene as body_scene};

#[semio_framework_async_macros::async_test]
async fn renders_preview_canvas_scene() {
    let mut app = layout_app().await;
    assert!(render_body(&mut app, LAYOUT_PLAY_BODY_PREVIEW).await.contains("canvas-2d"));
}

#[semio_framework_async_macros::async_test]
async fn preview_scene_has_white_background_and_no_guides() {
    let mut app = layout_app().await;
    let json = body_scene(&mut app, LAYOUT_PLAY_BODY_PREVIEW).await.layers_json;
    assert!(json.contains("layout.page-bg"));
    assert!(!json.contains("layout.guide."));
}

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_canvas_2d_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, LAYOUT_PLAY_BODY_PREVIEW);
    assert!(matches!(definition.surface_kind, SurfaceKind::Canvas2d));
    assert!(definition.options.measures.is_empty());
}

#[test]
fn a_preview_config_is_its_own_read_model_for_the_shared_canvas_helpers() {
    use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::config::LayoutPreviewWindowConfig;
    use semio_s_artifact_layout_layout_engine::scene::canvas_layers::CanvasChrome;
    let config = LayoutPreviewWindowConfig { active_page_id: "page-second".into(), camera: semio_s_artifact_layout_layout_model::LayoutCamera { x: 3.0, y: -4.0, zoom: 2.0 }, ..LayoutPreviewWindowConfig::default() };
    let window = config.canvas();
    assert_eq!((window.page_id, window.camera.x, window.camera.y, window.camera.zoom), ("page-second", 3.0, -4.0, 2.0));
    assert_eq!(window.chrome, CanvasChrome::default());
}

#[test]
fn the_preview_render_follows_its_own_page_and_draws_no_authoring_chrome() {
    use semio_s_artifact_layout_layout_editor_commands::{canvas::canvas_layers, config::LayoutConfig, LayoutInteractionSnapshot};
    use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::config::LayoutPreviewWindowConfig;
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut second = document.pages[0].clone();
    second.id = "page-second".into();
    second.width = document.pages[0].width + 111.0;
    document.pages.push(second);
    let layers = |page: &str| canvas_layers(&document, &LayoutConfig::default(), &LayoutPreviewWindowConfig { active_page_id: page.into(), ..LayoutPreviewWindowConfig::default() }.canvas(), None, &LayoutInteractionSnapshot::default(), "select");
    let (first, other) = (layers(&document.pages[0].id), layers("page-second"));
    assert_ne!(first, other, "the preview shows the page its own config names");
    assert!(!first.contains("layout.guide.") && !other.contains("layout.guide."), "a preview draws no guides");
}
