//! 👁️ Generation2d play app — the preview window: the evaluated 2D canvas.

use semio_s_artifact_procedural_2d_editor_config::Generation2dConfig;
use semio_s_artifact_procedural_2d_model::GENERATION2D_PLAY_APP_ID;
use semio_os_flow_preview::evaluated_drawing_layers_with_text;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_os_flow::FlowEvalSession;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

#[path = "🎚️config/🦀️.rs"]
pub mod config;

//#region 🔖️Constants
pub const GENERATION2D_PLAY_WINDOW_PREVIEW: &str = "generation2d-preview";
pub const GENERATION2D_PLAY_BODY_PREVIEW: &str = "generation2d.play.preview";
const GENERATION2D_PLAY_SURFACE_PREVIEW: &str = "generation2d.play.preview";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: GENERATION2D_PLAY_WINDOW_PREVIEW.into(),
        label: LocalizedLabel::native("Preview", "Vorschau"),
        body_key: GENERATION2D_PLAY_BODY_PREVIEW.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "preview".into(),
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
//#endregion 🔖️Definition

//#region 🔖️Render
/// 👁️ Overlays evaluated draw-handle layers, plus (in `"wire"` show mode) a schematic node box per
/// visible widget.
pub fn render(document: &Generation2dSnapshot, app_config: &Generation2dConfig, window_config: &config::Generation2dEditPreviewWindowConfig, session: &FlowEvalSession, locale: semio_ui_locale::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_with_text(document, app_config, window_config, session, locale, |_| None)
}

/// 📮 Renders the accepted Text reply for its evaluated drawing handle.
pub fn render_with_text<'a>(document: &Generation2dSnapshot, app_config: &Generation2dConfig, window_config: &config::Generation2dEditPreviewWindowConfig, session: &FlowEvalSession, locale: semio_ui_locale::Locale, text_reply: impl FnMut(&str) -> Option<&'a semio_framework_value::DslValue>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let fixture = &document.host_snapshot;
    let mut layers = evaluated_drawing_layers_with_text(session.eval_json(), "generation2d-preview", text_reply);
    if app_config.show_mode == "wire" {
        for widget in &fixture.widgets {
            let id = semio_s_artifact_procedural_2d_model::widget_id(widget).to_string();
            let (x, y) = fixture.layout.get(&id).map_or((48.0, 240.0), |layout| (layout.x, layout.y));
            layers.push(semio_framework_pack_json::Value::Object(
                [
                    ("id".to_string(), semio_framework_pack_json::Value::from(format!("widget-{id}"))),
                    ("kind".to_string(), semio_framework_pack_json::Value::from("node")),
                    ("name".to_string(), semio_framework_pack_json::Value::from(id)),
                    ("x".to_string(), semio_framework_pack_json::Value::from(x)),
                    ("y".to_string(), semio_framework_pack_json::Value::from(y)),
                    ("width".to_string(), semio_framework_pack_json::Value::from(96.0)),
                    ("height".to_string(), semio_framework_pack_json::Value::from(48.0)),
                ]
                .into_iter()
                .collect(),
            ));
        }
    }
    let _ = GENERATION2D_PLAY_APP_ID;
    semio_s_procedural_core_semantic_ui::scene_surface(
        GENERATION2D_PLAY_SURFACE_PREVIEW,
        semio_plugin::plugin_app_close_prelude::SurfaceKind::Canvas2d,
        &Canvas2dScene { framing: None, camera_x: window_config.viewport.x, camera_y: window_config.viewport.y, zoom: window_config.viewport.zoom, layers_json: semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::from(layers)), snapshot: None, tool_run_trace: None, selection_outline_json: None, overlay_layers_json: None, raster_sources_json: None, lanes: Vec::new() },
        semio_plugin::surface_name(locale, "Preview", "Vorschau"),
        None,
    )
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
