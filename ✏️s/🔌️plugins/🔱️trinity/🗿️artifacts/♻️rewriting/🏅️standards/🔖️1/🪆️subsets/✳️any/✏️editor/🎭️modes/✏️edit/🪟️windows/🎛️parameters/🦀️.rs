//! 🎛️ Trinity Rewriting app — Parameters window: the strategy and its limits, and one typed input per rule parameter. A number
//! previews while it is dragged and commits once; text commits on blur or Enter.

use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::ui::{button, field, line, stack, stepper, switch};
use crate::standards::v1::subsets::any::schema::rule::{ParameterKind, ParameterSpec, RuleDangling, RuleMode};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_framework_graph_manifest::PropertyValue;
use semio_plugin::{BuiltNode, Locale, UiAssemblyResult};
use semio_ui_contract::InputKind;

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

/// 🖼️ The window body; `previews` holds the values being dragged.
pub fn render(state: &RewritingSnapshot, previews: &semio_framework_graph_manifest::PropertyBag, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut children = choices(state, locale)?;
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
