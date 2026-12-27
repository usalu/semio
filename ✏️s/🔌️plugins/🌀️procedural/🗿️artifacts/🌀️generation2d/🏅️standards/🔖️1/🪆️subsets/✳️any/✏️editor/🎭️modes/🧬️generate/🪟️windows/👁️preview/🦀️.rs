//! 👁️ Generation2d play app — the generation output-preview window (generate mode).

use semio_s_artifact_procedural_2d_terminology::Generation2dLabels;
use semio_s_artifact_procedural_2d_model::GENERATION2D_PLAY_APP_ID;
use semio_os_flow_preview::evaluated_drawing_layers_with_text;
use semio_plugin::built_text_node;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

#[path = "🎚️config/🦀️.rs"]
pub mod config;

//#region 🔖️Constants
pub const GENERATION2D_PLAY_WINDOW_GENERATE_PREVIEW: &str = "generation2d-generate-preview";
pub const GENERATION2D_PLAY_BODY_GENERATE_PREVIEW: &str = "generation2d.play.generate-preview";
const GENERATION2D_PLAY_SURFACE_GENERATE_PREVIEW: &str = "generation2d.play.generate-preview";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: GENERATION2D_PLAY_WINDOW_GENERATE_PREVIEW.into(),
        label: LocalizedLabel::native("Preview", "Vorschau"),
        body_key: GENERATION2D_PLAY_BODY_GENERATE_PREVIEW.into(),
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
pub fn render(config: &config::Generation2dGeneratePreviewWindowConfig, preview_text: Option<&str>, labels: &Generation2dLabels, locale: semio_ui_locale::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_with_text(config, preview_text, labels, locale, |_| None)
}

/// 📮 Renders the accepted Text reply for its evaluated drawing handle.
pub fn render_with_text<'a>(config: &config::Generation2dGeneratePreviewWindowConfig, preview_text: Option<&str>, labels: &Generation2dLabels, locale: semio_ui_locale::Locale, text_reply: impl FnMut(&str) -> Option<&'a semio_framework_value::DslValue>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let eval_json = preview_text.filter(|value| !value.is_empty()).unwrap_or("");
    if eval_json.is_empty() {
        return built_text_node(semio_ui_locale::Label::data(labels.preview_hint.as_str())).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.generate-preview.hint", "fixed UI hint admission failed"));
    }
    let layers = evaluated_drawing_layers_with_text(eval_json, "generation2d-generate-preview", text_reply);
    let layers = semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::from(layers));
    let _ = GENERATION2D_PLAY_APP_ID;
    semio_s_procedural_core_semantic_ui::scene_surface(
        GENERATION2D_PLAY_SURFACE_GENERATE_PREVIEW,
        semio_plugin::plugin_app_close_prelude::SurfaceKind::Canvas2d,
        &Canvas2dScene { framing: None, camera_x: config.viewport.x, camera_y: config.viewport.y, zoom: config.viewport.zoom, layers_json: layers, snapshot: None, tool_run_trace: None, selection_outline_json: None, overlay_layers_json: None, raster_sources_json: None, lanes: Vec::new() },
        semio_plugin::surface_name(locale, "Preview", "Vorschau"),
        None,
    )
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluated_text_requests_only_its_handle() {
        let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        let labels = semio_s_artifact_procedural_2d_terminology::generation2d_labels(&view);
        let config = config::Generation2dGeneratePreviewWindowConfig::default();
        let handle = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let evaluation = format!(r#"{{"visible":{{"out":{{"$schema":"draw.drawing","handle":"{handle}","kind":"text","projection":"unsupported"}}}}}}"#);
        let mut requested = Vec::new();
        let result = render_with_text(&config, Some(&evaluation), labels, semio_ui_locale::Locale::En, |candidate| {
            requested.push(candidate.to_owned());
            None
        });
        assert!(result.is_ok());
        assert_eq!(requested, [handle]);
    }
}
//#endregion 🧪️Tests
