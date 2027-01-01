//! 🎛️ Trinity Rewriting app — Parameters window: the strategy and its limits, and one typed input per rule parameter. A number
//! previews while it is dragged and commits once; text commits on blur or Enter.

use crate::editor::rewriting::expression_editor;
use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::ui::{button, field, labelled, line, option, stack, stepper, switch};
use crate::standards::v1::subsets::any::schema::rule::{ParameterKind, ParameterSpec, RuleDangling, RuleMode};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_framework_graph_manifest::PropertyValue;
use semio_plugin::{BuiltNode, Locale, UiAssemblyResult};
use semio_ui_contract::InputKind;

const BODY: &str = "trinity-rewriting.parameters";

/// 🔤️ A bound value as the text its control shows.
pub fn value_text(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Integer(text) | PropertyValue::String(text) => text.clone(),
        PropertyValue::Number(number) => number.to_string(),
        PropertyValue::Bool(flag) => flag.to_string(),
        _ => String::new(),
    }
}

fn parameter(state: &RewritingSnapshot, spec: &ParameterSpec, preview: Option<&PropertyValue>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{BODY}.value.{}", spec.name);
    let value = preview.or_else(|| state.parameter_bindings.get(&spec.name)).unwrap_or(&spec.default);
    let args = [("name", spec.name.as_str())];
    let exact = || field(&format!("{id}.exact"), &format!("{} ({})", spec.name, Message::ExactNumber.text(locale)), &value_text(value), InputKind::Text, "setParameter", &args);
    let control = match (spec.kind, value) {
        (ParameterKind::Number, PropertyValue::Number(number)) => stack(&format!("{id}.controls"), true, false, [
            stepper(&id, &spec.name, *number, "setParameter", &args)?,
            exact()?,
        ])?,
        (ParameterKind::Number, _) => exact()?,
        (ParameterKind::Boolean, value) => switch(&id, &spec.name, matches!(value, PropertyValue::Bool(true)), "setParameter", &args)?,
        (ParameterKind::String, value) => field(&id, &spec.name, &value_text(value), InputKind::Text, "setParameter", &args)?,
    };
    let remove = button(&format!("{BODY}.remove.{}", spec.name), Message::RemoveParameter.text(locale), "trash", true, "removeParameter", &args)?;
    stack(&format!("{BODY}.row.{}", spec.name), true, false, [labelled(&format!("{BODY}.name.{}", spec.name), &spec.name, control)?, remove])
}

fn choices(state: &RewritingSnapshot, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let strategy = &state.rule.strategy;
    let mark = |chosen: bool| if chosen { "circle-dot" } else { "circle" };
    let choice = |id: &str, message: Message, chosen: bool, field_name: &str, value: &str| option(&format!("{BODY}.{id}"), message.text(locale), mark(chosen), chosen, "setStrategy", &[("field", field_name), ("choice", value)]);
    let limit = |id: &'static str, message: Message, value: u32| labelled(&format!("{BODY}.{id}.row"), message.text(locale), field(&format!("{BODY}.{id}"), message.text(locale), &value.to_string(), InputKind::Number, "setStrategy", &[("field", id)])?);
    let mut rows = vec![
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
    ];
    if strategy.mode == RuleMode::Exhaustive {
        let times = strategy.times.map(|times| times.to_string()).unwrap_or_default();
        let control = field(&format!("{BODY}.times"), Message::TimesField.text(locale), &times, InputKind::Number, "setStrategy", &[("field", "times")])?;
        rows.push(labelled(&format!("{BODY}.times.row"), Message::TimesField.text(locale), control)?);
    }
    Ok(rows)
}

/// 🧮️ The condition as one line, with the place it stops being readable; the expression window edits it with completion.
fn condition(state: &RewritingSnapshot, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let text = state.rule.condition.as_deref().unwrap_or_default();
    let mut rows = vec![labelled(&format!("{BODY}.condition.row"), Message::Condition.text(locale), field(&format!("{BODY}.condition"), Message::Condition.text(locale), text, InputKind::Text, "setCondition", &[])?)?];
    if let Some(mark) = expression_editor::marked(text) {
        rows.push(line(&format!("{BODY}.condition.error"), &Message::ExpressionAt.fill(locale, &[&mark]))?);
    }
    Ok(rows)
}

/// 🖼️ The window body; `previews` holds the values being dragged.
pub fn render(state: &RewritingSnapshot, previews: &semio_framework_graph_manifest::PropertyBag, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut children = choices(state, locale)?;
    children.extend(condition(state, locale)?);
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
