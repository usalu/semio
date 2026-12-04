//! 🧪️ Drives the actual empty and demo GIS2D document loads.
#[path = "../🔬️unit/🎟️fixture.rs"]
mod fixture;
use fixture::{app,close,dispatch};
use semio_plugin::PluginApp;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::example::{set_active_example,DEFAULT_EXAMPLE_ID};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::Gis2dCommand;

#[semio_framework_async_macros::async_test]
async fn set_active_example_loads_the_document_without_history() {
    let mut app = app().await;
    assert!(!app.snapshot().expect("projection").positions.is_empty());
    dispatch(&mut app, Gis2dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: String::new() })).await;
    assert!(app.snapshot().expect("projection").positions.is_empty(), "the empty example loads an empty map");
    dispatch(&mut app, Gis2dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: DEFAULT_EXAMPLE_ID.into() })).await;
    assert!(!app.snapshot().expect("projection").positions.is_empty(), "the demo example loads its features");
    close(&mut app);
}
