//! 📐️ Layout play app — the Blueprint window: the editable authoring surface with chrome (guides,
//! margins, dashed inherited-frame strokes) — the only window content-authoring actions are scoped to.

use crate::canvas::canvas_layers;
use crate::config::LayoutConfig;
use crate::LayoutInteractionSnapshot;
use crate::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use crate::modes::edit::windows::blueprint::transient::LayoutWindowTransient;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const LAYOUT_PLAY_WINDOW_BLUEPRINT: &str = "layout-blueprint";
pub const LAYOUT_PLAY_BODY_BLUEPRINT: &str = "layout.play.blueprint";
pub const LAYOUT_PLAY_SURFACE_BLUEPRINT: &str = "layout.play.blueprint";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `create_layout_app`. The static `options` carry no measures: the live
/// page select of this window is published per window by `LayoutPlayApp::window_measures`, and `setActivePage` writes it back to this window's config.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: LAYOUT_PLAY_WINDOW_BLUEPRINT.into(),
        label: LocalizedLabel::native("Blueprint", "Entwurf"),
        body_key: LAYOUT_PLAY_BODY_BLUEPRINT.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "layout".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: vec![crate::modes::edit::windows::pan::UTILITY_ID.into()],
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🏷️ The localized accessible name of this window's canvas.
pub fn canvas_name(locale: semio_plugin::Locale) -> &'static str {
    semio_plugin::surface_name(locale, "Layout blueprint", "Layoutentwurf")
}

pub fn render(doc: &LayoutSnapshot, app: &LayoutConfig, config: &LayoutWindowConfig, transient: &LayoutWindowTransient, interaction: &LayoutInteractionSnapshot, active_tool: &str, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let camera = &config.camera;
    let notice = transient.export_report.as_deref().map(|report| report.lines(locale)).unwrap_or_default();
    semio_plugin::scene_surface(
        LAYOUT_PLAY_SURFACE_BLUEPRINT,
        semio_ui_contract::SurfaceKind::Canvas2d,
        &Canvas2dScene { framing: crate::modes::edit::windows::zoom::window_framing(doc, &config.active_page_id, &config.framing), camera_x: camera.x, camera_y: camera.y, zoom: camera.zoom, layers_json: canvas_layers(doc, app, &crate::canvas::CanvasWindow { notice: &notice, ..config.canvas() }, Some(transient), interaction, active_tool), snapshot: None, tool_run_trace: None, raster_sources_json: None, selection_outline_json: None, overlay_layers_json: None, lanes: Vec::new() },
        canvas_name(locale),
        None,
    )
}
//#endregion 🔖️Render


//#region 🪢️TaxonomyMounts
#[path = "🎚️config/🦀️.rs"]
pub mod config;
#[path = "🫧️transient/🦀️.rs"]
pub mod transient;
#[path = "☑️options/🦀️.rs"]
pub mod options;
//#endregion 🪢️TaxonomyMounts

/// 🪟 The addressed window is a mounted Blueprint instance.
pub fn owns_addressed_window(view: Option<&semio_plugin::ViewModel>) -> bool {
    view.is_some_and(|view| {
        let Some(id) = view.window_id.as_deref() else { return false };
        view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == LAYOUT_PLAY_WINDOW_BLUEPRINT)
    })
}
