//! 🚶️ The read-only walk through a form: its screens, the chunks of long questions, the position and the conditions in words. The
//! TypeScript twin `🟦️.ts` runs the same fixtures.

use crate::answering::render::{choice_page_size_for, SHOWN_CHOICES, SHOWN_ROWS};
use crate::schema::definition::FormsDefinition;
use crate::{FormExpr, FormQuestion};
use semio_framework_value::DslValue;

//#region 🔖️Screens
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    Step(usize),
    Thanks,
}

/// 🔢️ A form without pages has no screens.
pub fn screen_count(definition: &FormsDefinition) -> usize {
    if definition.steps.is_empty() { 0 } else { definition.steps.len() + 1 + usize::from(definition.welcome.is_some()) }
}

pub fn screen_at(definition: &FormsDefinition, index: usize) -> Screen {
    match index.checked_sub(usize::from(definition.welcome.is_some())) {
        None => Screen::Welcome,
        Some(step) if step < definition.steps.len() => Screen::Step(step),
        Some(_) => Screen::Thanks,
    }
}

/// 🪟️ The first shown choice or row of every chunk one question is split into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionChunk { Control(usize), Columns(usize) }

pub fn question_chunks(question: &FormQuestion) -> Vec<QuestionChunk> {
    question_chunks_for(question, false)
}

/// 🖼️ Splits a question using the same resource mode as its rendered controls.
pub fn question_chunks_for(question: &FormQuestion, resources: bool) -> Vec<QuestionChunk> {
    let options = question.options.as_ref().map_or(0, Vec::len);
    let (total, size) = match question.kind.as_str() {
        "single" | "multi" => (options, choice_page_size_for(question, resources, false)),
        "ranking" => (options, SHOWN_ROWS),
        "matrix" => (question.rows.as_ref().map_or(0, Vec::len), SHOWN_ROWS),
        _ => (0, 1),
    };
    let mut chunks: Vec<_> = (0..total.div_ceil(size).max(1)).map(|index| QuestionChunk::Control(index * size)).collect();
    if question.kind == "matrix" && options > SHOWN_CHOICES {
        chunks.extend((0..options).step_by(SHOWN_CHOICES).map(QuestionChunk::Columns));
    }
    chunks
}

/// 🧭️ The screen and part a navigation request leads to; a jump value wins and unreadable input keeps the place.
pub fn move_viewer(at: (u32, u32), screen: Option<&str>, page: Option<&str>, value: Option<&str>) -> (u32, u32) {
    let count = |text: Option<&str>| text.filter(|text| text.bytes().all(|byte| byte.is_ascii_digit())).and_then(|text| text.parse::<u32>().ok());
    if let Some(jump) = count(value) { return (jump, 0); }
    let page = if page == Some("last") { Some(u32::MAX) } else { count(page) };
    (count(screen).unwrap_or(at.0), page.unwrap_or(at.1))
}
//#endregion 🔖️Screens

//#region 🔖️Conditions
fn found<'a>(definition: &'a FormsDefinition, id: &str) -> Option<&'a FormQuestion> {
    definition.steps.iter().flat_map(|step| step.blocks.iter()).find(|question| question.id == id)
}

fn quoted(text: &str, german: bool) -> String {
    if german { format!("„{text}“") } else { format!("“{text}”") }
}

fn word(german: bool, english: &'static str, translated: &'static str) -> &'static str {
    if german { translated } else { english }
}

fn operand(definition: &FormsDefinition, expr: &FormExpr, subject: Option<&FormQuestion>, german: bool) -> String {
    match expr {
        FormExpr::Var { name } => quoted(found(definition, name).map_or(name.as_str(), |question| question.label.as_str()), german),
        FormExpr::Const { value } => match value {
            DslValue::Bool(true) => word(german, "Yes", "Ja").to_string(),
            DslValue::Bool(false) => word(german, "No", "Nein").to_string(),
            DslValue::String(text) => subject.and_then(|question| question.options.iter().flatten().find(|option| &option.value == text)).map_or_else(|| quoted(text, german), |option| option.label.clone()),
            DslValue::Number(_) => value.as_f64().map_or_else(String::new, |number| number.to_string()),
            _ => word(german, "empty", "leer").to_string(),
        },
        _ => format!("({})", describe_condition(definition, expr, german)),
    }
}

fn compared(definition: &FormsDefinition, left: &FormExpr, right: &FormExpr, german: bool, english: &str, translated: (&str, &str)) -> String {
    let subject = match left {
        FormExpr::Var { name } => found(definition, name),
        _ => None,
    };
    let (first, second) = (operand(definition, left, subject, german), operand(definition, right, subject, german));
    if german { format!("{first}{}{second}{}", translated.0, translated.1) } else { format!("{first} {english} {second}") }
}

fn answered(definition: &FormsDefinition, inner: &FormExpr, negated: bool, german: bool) -> String {
    if !matches!(inner, FormExpr::Var { .. }) {
        let described = describe_condition(definition, inner, german);
        return if negated { format!("{} ({described})", word(german, "not", "nicht")) } else { described };
    }
    let name = operand(definition, inner, None, german);
    if german { format!("{name} {}wahr ist", if negated { "nicht " } else { "" }) } else { format!("{name} is {}true", if negated { "not " } else { "" }) }
}

fn joined(definition: &FormsDefinition, items: &[FormExpr], german: bool, separator: &str, none: bool) -> String {
    if items.is_empty() { return truth(none, german).to_string(); }
    let nested = |item: &FormExpr| {
        let described = describe_condition(definition, item, german);
        if matches!(item, FormExpr::And { .. } | FormExpr::Or { .. }) { format!("({described})") } else { described }
    };
    items.iter().map(nested).collect::<Vec<_>>().join(separator)
}

fn truth(value: bool, german: bool) -> &'static str {
    if value { word(german, "always", "immer") } else { word(german, "never", "nie") }
}

/// 🗣️ One condition as a clause; German is verb-final so it fits "Nur sichtbar, wenn …".
pub fn describe_condition(definition: &FormsDefinition, expr: &FormExpr, german: bool) -> String {
    match expr {
        FormExpr::Const { value } => truth(matches!(value, DslValue::Bool(true)), german).to_string(),
        FormExpr::Var { .. } => answered(definition, expr, false, german),
        FormExpr::Truthy { expr } => answered(definition, expr, false, german),
        FormExpr::Eq { left, right } => compared(definition, left, right, german, "is", (" ", " ist")),
        FormExpr::Greater { left, right } => compared(definition, left, right, german, "is greater than", (" größer als ", " ist")),
        FormExpr::Less { left, right } => compared(definition, left, right, german, "is less than", (" kleiner als ", " ist")),
        FormExpr::Contains { left, right } => compared(definition, left, right, german, "contains", (" ", " enthält")),
        FormExpr::And { items } => joined(definition, items, german, word(german, " and ", " und "), true),
        FormExpr::Or { items } => joined(definition, items, german, word(german, " or ", " oder "), false),
        FormExpr::Add { .. } | FormExpr::Subtract { .. } | FormExpr::Multiply { .. } | FormExpr::Divide { .. } | FormExpr::Concat { .. } => crate::schema::definition::formula::format(expr).unwrap_or_default(),
        FormExpr::Not { expr } => match expr.as_ref() {
            FormExpr::Eq { left, right } => compared(definition, left, right, german, "is not", (" nicht ", " ist")),
            FormExpr::Truthy { expr } => answered(definition, expr, true, german),
            inner => format!("{} ({})", word(german, "not", "nicht"), describe_condition(definition, inner, german)),
        },
    }
}
//#endregion 🔖️Conditions

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
