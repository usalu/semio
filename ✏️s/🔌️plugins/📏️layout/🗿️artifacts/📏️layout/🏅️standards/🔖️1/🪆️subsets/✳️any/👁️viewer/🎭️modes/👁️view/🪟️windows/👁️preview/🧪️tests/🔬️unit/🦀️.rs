use super::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_a_canvas_2d_preview_window() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
    assert!(matches!(def.surface_kind, SurfaceKind::Canvas2d));
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_scene_node_for_the_default_document() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let node = render(&document, &config::ViewerPageConfig::default(), semio_plugin::Locale::En).expect("layout preview surface");
    assert!(matches!(node.component, semio_plugin::plugin_app_close_prelude::Component::Surface(_)));
}

#[semio_framework_async_macros::async_test]
async fn viewer_canvas_layers_renders_the_page_background() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let json = viewer_canvas_layers(&document, &config::ViewerPageConfig::default());
    assert!(json.contains("layout.page-bg"));
}

#[test]
fn addressed_page_changes_the_rendered_page_and_stale_selection_falls_back() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut second = document.pages[0].clone();
    second.id = "second".into();
    second.width = document.pages[0].width + 123.0;
    document.pages.push(second);
    let first = viewer_canvas_layers(&document, &config::ViewerPageConfig { active_page_id: document.pages[0].id.as_str().into(), ..Default::default() });
    let selected = viewer_canvas_layers(&document, &config::ViewerPageConfig { active_page_id: "second".into(), ..Default::default() });
    let stale = viewer_canvas_layers(&document, &config::ViewerPageConfig { active_page_id: "missing".into(), ..Default::default() });
    assert_ne!(selected, first);
    assert_eq!(stale, first);
}

#[test]
fn preview_scene_uses_the_addressed_window_camera() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut config = config::ViewerPageConfig::default();
    config.camera = semio_s_artifact_layout_layout_model::LayoutCamera { x: 12.0, y: -8.0, zoom: 2.0 };
    let scene = canvas_scene(&document, &config);
    assert_eq!((scene.camera_x, scene.camera_y, scene.zoom), (12.0, -8.0, 2.0));
}
