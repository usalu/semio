//! 🎛️ Trinity Rewriting app — Parameters window: the strategy and its limits, and one typed input per rule parameter. A number
//! previews while it is dragged and commits once; text commits on blur or Enter.

use crate::editor::rewriting::expression_editor::{self, Draft, ExpressionTarget};
use crate::editor::rewriting::ids::TRINITY_REWRITING_PLAY_SURFACE_EXPRESSION;
use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::ui::{button, field, line, stack, stepper, switch};
use crate::standards::v1::subsets::any::schema::rule::{ParameterKind, ParameterSpec, RuleDangling, RuleMode};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_framework_graph_manifest::PropertyValue;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use semio_plugin::{scene_surface, BuiltNode, Locale, TextEditorScene, UiAssemblyResult};
use semio_ui_contract::{InputKind, SurfaceKind};

const BODY: &str = "trinity-rewriting.parameters";

/// 🔤️ A bound value as the text its control shows.
pub fn value_text(value: &PropertyValue) -> String {
    match value {
        PropertyValue::String(text) => text.clone(),
        PropertyValue::Number(number) => number.to_string(),
        PropertyValue::Bool(flag) => flag.to_string(),
        _ => String::new(),
    }
}

fn parameter(state: &RewritingSnapshot, spec: &ParameterSpec, preview: Option<&PropertyValue>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{BODY}.value.{}", spec.name);
    let value = preview.or_else(|| state.parameter_bindings.get(&spec.name)).unwrap_or(&spec.default);
    let args = [("name", spec.name.as_str())];
    let control = match (spec.kind, value) {
        (ParameterKind::Number, PropertyValue::Number(number)) => stepper(&id, &spec.name, *number, "setParameter", &args)?,
        (ParameterKind::Number, _) => field(&id, &spec.name, &value_text(value), InputKind::Number, "setParameter", &args)?,
        (ParameterKind::Boolean, value) => switch(&id, &spec.name, matches!(value, PropertyValue::Bool(true)), "setParameter", &args)?,
        (ParameterKind::String, value) => field(&id, &spec.name, &value_text(value), InputKind::Text, "setParameter", &args)?,
    };
    let remove = button(&format!("{BODY}.remove.{}", spec.name), Message::RemoveParameter.text(locale), "trash", true, "removeParameter", &args)?;
    stack(&format!("{BODY}.row.{}", spec.name), true, false, [line(&format!("{BODY}.name.{}", spec.name), &spec.name)?, control, remove])
}

fn choices(state: &RewritingSnapshot, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let strategy = &state.rule.strategy;
    let mark = |chosen: bool| if chosen { "circle-dot" } else { "circle" };
    let choice = |id: &str, message: Message, chosen: bool, field_name: &str, value: &str| button(&format!("{BODY}.{id}"), message.text(locale), mark(chosen), true, "setStrategy", &[("field", field_name), ("value", value)]);
    let limit = |id: &'static str, message: Message, value: u32| field(&format!("{BODY}.{id}"), message.text(locale), &value.to_string(), InputKind::Number, "setStrategy", &[("field", id)]);
    Ok(vec![
        line(&format!("{BODY}.strategy"), Message::Strategy.text(locale))?,
        choice("once", Message::ModeOnce, strategy.mode == RuleMode::Once, "mode", "once")?,
        choice("all", Message::ModeAll, strategy.mode == RuleMode::All, "mode", "all")?,
        choice("exhaustive", Message::ModeExhaustive, strategy.mode == RuleMode::Exhaustive, "mode", "exhaustive")?,
        choice("dangling-delete", Message::DanglingDelete, strategy.dangling == RuleDangling::Delete, "dangling", "delete")?,
        choice("dangling-refuse", Message::DanglingRefuse, strategy.dangling == RuleDangling::Refuse, "dangling", "refuse")?,
        choice("injective", Message::Injective, strategy.injective, "injective", if strategy.injective { "false" } else { "true" })?,
        limit("steps", Message::StepLimitField, strategy.limits.steps)?,
        limit("elements", Message::ElementLimitField, strategy.limits.elements)?,
        limit("matches", Message::MatchLimitField, strategy.limits.matches)?,
    ])
}

/// 🧮️ The code editor of the drafted expression with its error mark, and the buttons that keep or drop it.
fn expression(state: &RewritingSnapshot, graph: &SemioGraphSnapshot, draft: &Draft, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let text = draft.shown(&state.rule).to_owned();
    let title = match &draft.target {
        ExpressionTarget::Condition => Message::Condition.text(locale).to_owned(),
        ExpressionTarget::Assignment { var, property } => format!("{var}.{property}"),
    };
    let diagnostics = expression_editor::error_span(&text).map(|(start, end)| semio_framework_pack_json::json!([{ "start": start, "end": end, "severity": "error", "message": Message::ExpressionAt.fill(locale, &[&expression_editor::marked(&text).unwrap_or_default()]) }]).to_string());
    let selection = semio_framework_pack_json::json!({ "start": draft.cursor.0, "end": draft.cursor.1 }).to_string();
    let completions = expression_editor::completions_json(&text, draft.cursor.1 as usize, &expression_editor::scope(&state.rule, graph));
    let scene = TextEditorScene { diagnostics_json: diagnostics, selection_json: Some(selection), tokens_json: Some(expression_editor::tokens_json(&text)), completions_json: Some(completions), ..TextEditorScene::base(text, None, None) };
    let changed = draft.text.is_some();
    Ok(vec![
        line(&format!("{BODY}.expression.title"), &title)?,
        scene_surface(TRINITY_REWRITING_PLAY_SURFACE_EXPRESSION, SurfaceKind::TextEditor, &scene, &title, None)?,
        button(&format!("{BODY}.expression.save"), Message::SaveExpression.text(locale), "check", changed, "commitExpression", &[])?,
        button(&format!("{BODY}.expression.revert"), Message::RevertExpression.text(locale), "undo", changed, "revertExpression", &[])?,
    ])
}

/// 🖼️ The window body; `previews` holds the values being dragged, `draft` the expression being typed.
pub fn render(state: &RewritingSnapshot, graph: &SemioGraphSnapshot, previews: &semio_framework_graph_manifest::PropertyBag, draft: &Draft, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut children = choices(state, locale)?;
    children.extend(expression(state, graph, draft, locale)?);
    children.push(line(&format!("{BODY}.heading"), if state.rule.parameters.is_empty() { Message::NoParameters.text(locale) } else { Message::Parameters.text(locale) })?);
    for spec in &state.rule.parameters {
        children.push(parameter(state, spec, previews.get(&spec.name), locale)?);
    }
    let add = |kind: &str, message: Message| field(&format!("{BODY}.new.{kind}"), &format!("{} ({})", Message::NewParameter.text(locale), message.text(locale)), "", InputKind::Text, "addParameter", &[("kind", kind)]);
    children.push(add("string", Message::TextValue)?);
    children.push(add("number", Message::NumberValue)?);
    children.push(add("boolean", Message::SwitchValue)?);
    stack(BODY, false, true, children)
}
