//! 🖼️ Raster play app — the composite window: the main paintable 2D surface.

use crate::config::RasterConfig;
use crate::{raster_scene, text_overlay};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot as RasterDocument;
use semio_plugin::plugin_app_close_prelude::SurfaceKind as ContractSurfaceKind;
use semio_plugin::scene_surface;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowMeasure;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const RASTER_PLAY_WINDOW_COMPOSITE: &str = "raster-composite";
pub const RASTER_PLAY_BODY_COMPOSITE: &str = "raster.play.composite";
const RASTER_PLAY_SURFACE_COMPOSITE: &str = "raster.play.composite";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::raster::create_raster_app`. `options.measures`
/// stays empty here on purpose: raster's measures are config-derived and rebuilt per frame by
/// [`window_measures`], not frozen into the manifest.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: RASTER_PLAY_WINDOW_COMPOSITE.into(),
        label: LocalizedLabel::native("Composite", "Komposit"),
        body_key: RASTER_PLAY_BODY_COMPOSITE.into(),
        surface_kind: SurfaceKind::Paint2d,
        icon_id: "image".into(),
        options: WindowOptions::default(),
        actions: [("setCamera", "Set Camera", "Kamera festlegen"), ("setCameraZoom", "Set Camera Zoom", "Kamerazoom festlegen"), ("setCompositeViewport", "Set Composite Viewport", "Komposit-Ansichtsfenster festlegen"), ("setSelectionMerge", "Set Selection Merge", "Auswahlverknüpfung festlegen")].into_iter().map(|(id, en, de)| {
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

/// 🎚️ The selection merge applies only in the addressed Composite window.
pub fn window_measures(selection_merge: &str, labels: &crate::terminology::RasterPlayLabels) -> Vec<WindowMeasure> {
    vec![options::selection::measure(selection_merge, labels)]
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🎬️ Encodes the shared `Paint2dScene` behind the semantic surface contract — the app's controller is
/// resolved by the host from the owning app instance now, so the surface node carries only the scene.
pub fn render(document: &RasterDocument, config: &RasterConfig, window: Option<&super::composite::config::RasterCompositeWindowConfig>, active_utility: &str, selection_merge: &str, selected_ids: &[String], hovered_id: Option<&str>, cancellation:Option<semio_plugin::Paint2dSelectionCancellation>, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let mut scene=raster_scene(document, config, active_utility, "composite", selected_ids, hovered_id);
    scene.camera_json = window.map(|window| semio_framework_pack_json::to_json_string(&window.viewport)).unwrap_or_else(|| semio_framework_pack_json::to_json_string(&semio_s_artifact_raster_raster_model::RasterCamera::default()));
    scene.selection_cancellation=cancellation;
    scene.selection_merge=Some(selection_merge.into());
    scene.text_edit=text_overlay(document, config);
    scene_surface(RASTER_PLAY_SURFACE_COMPOSITE, ContractSurfaceKind::Paint2d, &scene, semio_plugin::surface_name(locale, "Raster canvas", "Rasterfläche"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🪢️TaxonomyMounts
#[path = "🎚️config/🦀️.rs"]
pub mod config;
#[path = "."]
pub mod options {
    #[path = "☑️options/🎯️selection/🦀️.rs"]
    pub mod selection;
}
#[path = "🫧️transient/🦀️.rs"]
pub mod transient;
//#endregion 🪢️TaxonomyMounts
