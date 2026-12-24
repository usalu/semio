//! 🏛️ CAD play app — the Structure Classic window: the `aec.building.structure.classic` pane's world-3d viewport.

use semio_s_artifact_cad_cad_config::CadDislocateOptions;
use crate as edit;
use crate::options;
use semio_ui_locale::{Locale, Terminology};
use semio_s_artifact_cad_cad_kit::editor::cad::terminology::CadLabels;
use semio_s_artifact_cad_cad_kit::{CadPlayRuntime, CadPlayView};
use semio_s_artifact_cad_cad_model::snapshot::CadPaneId;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowMeasure;
use semio_plugin::WindowOptions;
use semio_ui_declaration::ui::SurfaceKind;

#[path = "🎚️config/🦀️.rs"]
pub mod config;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "cad-play-structure-classic";
pub const BODY_KEY: &str = "cad.play.structure-classic";
pub const SURFACE_ID: &str = "cad.play.scene3d/structure-classic";
pub const PANE: CadPaneId = CadPaneId::StructureClassic;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::cad::create_cad_app`. `options.measures` stays
/// empty on purpose: cad's measures are config-derived and rebuilt per frame by [`window_measures`],
/// never frozen into the manifest.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Structure Classic", "Tragwerk Klassisch"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "component".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🎚️ The live chrome measures for this window, collected from the mode's `☑️options/*` components.
pub fn window_measures(runtime: &CadPlayRuntime, locale: semio_plugin::Locale) -> Vec<WindowMeasure> {
    let is_de = locale == semio_plugin::Locale::De;
    vec![options::projection::measure(runtime, PANE, locale), options::sun::measure(runtime, is_de), options::dislocate::measure(runtime.dislocate_options(WINDOW_KIND_ID), is_de), options::view::display(&runtime.view, is_de), options::view::section(&runtime.view, is_de), options::view::pick_filter(&runtime.view, is_de), options::view::snaps(&runtime.view, is_de)]
}
//#endregion 🔖️Definition

//#region 🔖️Render
pub fn render(view: &CadPlayView, active_utility: Option<&str>, options: CadDislocateOptions, terminology: Terminology, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    edit::build_world_scene_for_pane(view, PANE, SURFACE_ID, active_utility, options, terminology, locale)
}

pub fn engagement(runtime: &CadPlayRuntime, selected_count: usize, labels: &CadLabels, terminology: Terminology, locale: Locale) -> WindowEngagement {
    edit::cad_window_engagement(runtime, selected_count, PANE, labels, terminology, locale)
}
//#endregion 🔖️Render
