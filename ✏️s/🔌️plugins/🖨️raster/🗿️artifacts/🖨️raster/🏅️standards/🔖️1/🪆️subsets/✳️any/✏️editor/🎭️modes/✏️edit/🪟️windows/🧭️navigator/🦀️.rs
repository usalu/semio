//! 🧭️ Raster play app — the navigator window: the small overview/minimap surface.

use crate::config::RasterConfig;
use crate::{publish_raster_scene, raster_spine};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot as RasterDocument;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const RASTER_PLAY_WINDOW_NAVIGATOR: &str = "raster-navigator";
pub const RASTER_PLAY_BODY_NAVIGATOR: &str = "raster.play.navigator";
const RASTER_PLAY_SURFACE_NAVIGATOR: &str = "raster.play.navigator";
//#endregion 🔖️Constants

/// 🔗️ Picks the focused Composite, its base instance, or the stable first split.
pub fn linked_composite(view: &semio_plugin::ViewModel) -> Option<&str> {
    let candidates = view.window_instances.iter().filter(|window| window.window_kind_id == super::composite::RASTER_PLAY_WINDOW_COMPOSITE);
    if let Some(focused) = view.focused_window_id.as_deref() {
        if candidates.clone().any(|window| window.id == focused) { return Some(focused); }
    }
    candidates.clone().find(|window| window.id == super::composite::RASTER_PLAY_WINDOW_COMPOSITE).or_else(|| candidates.min_by(|left, right| left.id.cmp(&right.id))).map(|window| window.id.as_str())
}

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::raster::create_raster_app`. No `☑️options` node:
/// the navigator has no live chrome measures of its own.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: RASTER_PLAY_WINDOW_NAVIGATOR.into(),
        label: LocalizedLabel::native("Navigator", "Navigator"),
        body_key: RASTER_PLAY_BODY_NAVIGATOR.into(),
        surface_kind: SurfaceKind::Paint2d,
        icon_id: "focus".into(),
        options: WindowOptions::default(),
        actions: [("setCamera", "Set Camera", "Kamera festlegen"), ("setCameraZoom", "Set Camera Zoom", "Kamerazoom festlegen")].into_iter().map(|(id, en, de)| {
            let mut action = semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), semio_plugin::ActionKind::View) };
            action.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
            action
        }).collect(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🎬️ Same `Paint2dScene` payload as the composite window under this window's own surface id — encoded
/// behind the semantic surface contract (see the composite window's note on the dropped controller id).
pub fn render(document: &RasterDocument, config: &RasterConfig, window: Option<&super::composite::config::RasterCompositeWindowConfig>, linked: Option<&semio_plugin::WindowConfigSnapshot>, active_utility: &str, selected_ids: &[String], hovered_id: Option<&str>, locale: semio_plugin::Locale, requests: Option<&semio_plugin::WindowResourceRequests<'_>>) -> UiAssemblyResult<BuiltNode> {
    let mut scene = raster_spine(document, config, active_utility, "navigator", selected_ids, hovered_id);
    scene.camera_json = window.filter(|window| window.camera_initialized).map(|window| semio_framework_pack_json::to_json_string(&window.viewport)).unwrap_or_default();
    if let Some((snapshot, linked)) = linked.and_then(|snapshot| snapshot.get::<super::composite::config::RasterCompositeWindowConfigOwner>().map(|config| (snapshot, config))) {
        scene.composite_window_id = Some(snapshot.window_id().into());
        scene.composite_camera_json = Some(semio_framework_pack_json::to_json_string(&linked.viewport));
        scene.composite_viewport_json = (linked.viewport_width > 0.0 && linked.viewport_height > 0.0).then(|| semio_framework_pack_json::to_json_string(&semio_s_artifact_raster_raster_model::RasterViewportSize { width: linked.viewport_width, height: linked.viewport_height }));
    } else {
        scene.composite_window_id = None;
        scene.composite_camera_json = None;
        scene.composite_viewport_json = None;
    }
    publish_raster_scene(RASTER_PLAY_SURFACE_NAVIGATOR, scene, document, semio_plugin::surface_name(locale, "Raster navigator", "Rasternavigator"), semio_s_artifact_raster_raster_fault_notices::raster_surface_too_large(locale), requests)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
