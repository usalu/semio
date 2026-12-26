//! 🔎️ Trinity Rewriting app — Jack window: the readable form of the rule.

use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_plugin::{scene_surface, BuiltNode, TextEditorScene, UiAssemblyResult};
use semio_ui_contract::SurfaceKind;

/// 📝️ The rule in Jack's clause style.
pub fn render(state: &RewritingSnapshot, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let query = crate::viewer::rewriting::rule_text::rule_text(&state.rule);
    scene_surface(
        crate::editor::rewriting::ids::TRINITY_REWRITING_PLAY_SURFACE_JACK,
        SurfaceKind::TextEditor,
        &TextEditorScene { tokens_json: Some(semio_framework_pack_json::to_json_string(&semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::language_service::semantic_tokens(&query))), settings_json: Some(r#"{"readOnly":true}"#.into()), ..TextEditorScene::base(query, Some("jack".into()), None) },
        semio_plugin::surface_name(locale, "Jack query", "Jack-Abfrage"),
        None,
    )
}
