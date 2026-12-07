//! 📐️ Layout play app — the Blueprint window: the editable authoring surface with chrome (guides,
//! margins, dashed inherited-frame strokes) — the only window content-authoring actions are scoped to.

use crate::canvas::canvas_layers;
use crate::LayoutInteractionSnapshot;
use crate::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use crate::modes::edit::windows::blueprint::transient::LayoutWindowTransient;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

#[path = "🪛️utilities/🖱️select/🦀️.rs"]
pub mod select;
#[path = "🪛️utilities/🔄️transform/🦀️.rs"]
pub mod transform;

//#region 🔖️Constants
pub const LAYOUT_PLAY_WINDOW_BLUEPRINT: &str = "layout-blueprint";
pub const LAYOUT_PLAY_BODY_BLUEPRINT: &str = "layout.play.blueprint";
pub const LAYOUT_PLAY_SURFACE_BLUEPRINT: &str = "layout.play.blueprint";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::layout::create_layout_app`. `options.measures`
/// stays empty: layout declares no config-derived chrome measures for this window.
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
        utilities: vec![select::UTILITY_ID.into(), transform::UTILITY_ID.into()],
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

pub fn render(doc: &LayoutSnapshot, config: &LayoutWindowConfig, transient: &LayoutWindowTransient, interaction: &LayoutInteractionSnapshot, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let camera = &config.camera;
    semio_plugin::scene_surface(
        LAYOUT_PLAY_SURFACE_BLUEPRINT,
        semio_ui_contract::SurfaceKind::Canvas2d,
        &Canvas2dScene { framing: None, camera_x: camera.x, camera_y: camera.y, zoom: camera.zoom, layers_json: canvas_layers(doc, config, transient, interaction, true), snapshot: None, tool_run_trace: None, lanes: Vec::new() },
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
//#endregion 🪢️TaxonomyMounts

/// 🪟 The addressed window is a mounted Blueprint instance.
pub fn owns_addressed_window(view: Option<&semio_plugin::ViewModel>) -> bool {
    view.is_some_and(|view| {
        let Some(id) = view.window_id.as_deref() else { return false };
        view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == LAYOUT_PLAY_WINDOW_BLUEPRINT)
    })
}
