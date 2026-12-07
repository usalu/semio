//! 🧭️ Read-only Raster Navigator window.

use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const RASTER_VIEW_WINDOW_NAVIGATOR: &str = "raster-view-navigator";
pub const RASTER_VIEW_BODY_NAVIGATOR: &str = "raster.view.navigator";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Declares the read-only Paint2d Navigator.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: RASTER_VIEW_WINDOW_NAVIGATOR.into(),
        label: LocalizedLabel::native("Navigator", "Navigator"),
        body_key: RASTER_VIEW_BODY_NAVIGATOR.into(),
        surface_kind: SurfaceKind::Paint2d,
        icon_id: "focus".into(),
        options: WindowOptions::default(),
        actions: navigation_actions(false),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

/// 🎛️ Internal renderer actions update only the addressed window configuration.
pub fn navigation_actions(image: bool) -> Vec<semio_plugin::ActionDefinition> {
    let mut ids = vec![("setCamera", "Set Camera", "Kamera festlegen"), ("setCameraZoom", "Set Camera Zoom", "Kamerazoom festlegen")];
    if image { ids.push(("setCompositeViewport", "Set Viewport", "Ansichtsfenster festlegen")); }
    ids.into_iter().map(|(id, en, de)| {
        let mut action = semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), semio_plugin::ActionKind::View) };
        action.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
        action
    }).collect()
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
