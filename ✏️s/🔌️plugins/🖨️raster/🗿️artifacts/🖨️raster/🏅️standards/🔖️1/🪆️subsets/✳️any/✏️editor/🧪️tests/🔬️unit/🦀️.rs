#[path = "🧰️context/🦀️.rs"]
pub mod context;

semio_plugin::history_edit_acceptance_law!("raster", RasterPlayApp, raster_app_manifest_for_tests, "../../../../../../../../..");

include!("🧰️prelude/🦀️.rs");

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    let mut app = semio_app().await;
    let json = render(&mut app, "raster.play.layers").await;
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}
