//! 🧮️ Trinity Rewriting app — Expression window: the condition or one assignment as code, with highlighting, completion and the
//! place it stops being readable. The preview follows every readable text; saving writes it into the rule.

use crate::editor::rewriting::expression_editor::{self, Draft, ExpressionTarget};
use crate::editor::rewriting::ids::TRINITY_REWRITING_PLAY_SURFACE_EXPRESSION;
use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::ui::{button, line, stack};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use semio_plugin::{scene_surface, BuiltNode, Locale, TextEditorScene, UiAssemblyResult};
use semio_ui_contract::SurfaceKind;

/// ⌨️ The code editor of the drafted expression.
pub fn render(state: &RewritingSnapshot, graph: &SemioGraphSnapshot, draft: &Draft, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let text = draft.shown(&state.rule).to_owned();
    let title = match &draft.target {
        ExpressionTarget::Condition => Message::Condition.text(locale).to_owned(),
        ExpressionTarget::Assignment { var, property } => format!("{var}.{property}"),
        ExpressionTarget::GroupCondition { group } => Message::GroupCondition.fill(locale, &[group]),
    };
    let diagnostics = expression_editor::error_span(&text).map(|(start, end)| semio_framework_pack_json::json!([{ "start": start, "end": end, "severity": "error", "message": Message::ExpressionAt.fill(locale, &[&expression_editor::marked(&text).unwrap_or_default()]) }]).to_string());
    let readable = diagnostics.is_none();
    let selection = semio_framework_pack_json::json!({ "start": draft.cursor.0, "end": draft.cursor.1 }).to_string();
    let completions = expression_editor::completions_json(&text, draft.cursor.1 as usize, &expression_editor::scope(&state.rule, graph));
    let scene = TextEditorScene { diagnostics_json: diagnostics, selection_json: Some(selection), tokens_json: Some(expression_editor::tokens_json(&text)), completions_json: Some(completions), ..TextEditorScene::base(text, None, None) };
    let body = "trinity-rewriting.expression";
    let changed = draft.text.as_ref().is_some_and(|text| text != Draft::of(draft.target.clone()).shown(&state.rule));
    let toolbar = stack(&format!("{body}.tools"), true, false, [
        line(&format!("{body}.target"), &title)?,
        button(&format!("{body}.save"), Message::SaveExpression.text(locale), "check", changed && readable, "submit", &[])?,
        button(&format!("{body}.revert"), Message::RevertExpression.text(locale), "undo", changed, "revertExpression", &[])?,
    ])?;
    let surface = scene_surface(TRINITY_REWRITING_PLAY_SURFACE_EXPRESSION, SurfaceKind::TextEditor, &scene, &title, None)?;
    stack(&format!("{body}.body"), false, true, [toolbar, surface])
}
