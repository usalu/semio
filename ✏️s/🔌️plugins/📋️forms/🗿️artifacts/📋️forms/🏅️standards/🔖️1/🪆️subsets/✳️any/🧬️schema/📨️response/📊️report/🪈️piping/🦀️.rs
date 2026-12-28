//! 🪈️ Answer piping: `{{questionId}}` in a later text shows that earlier answer as plain text. The TypeScript twin `🟦️.ts` runs the
//! same fixtures.

use super::{answer_text, question_column, ReportWords};
use crate::playbook::PlaybookValues;
use crate::schema::definition::FormsDefinition;

/// 🔢️ Characters one inserted answer may take; longer answers end in an ellipsis.
pub const PIPED_ANSWER_CHARS: usize = 200;

/// 📍️ Where a text stands; only the questions before it can be inserted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PipeAnchor<'a> {
    Step(&'a str),
    Question(&'a str),
    End,
}

/// 🧩️ Text cut at every placeholder: `(literal before, raw placeholder, referenced id)`, then the rest.
fn split(template: &str) -> (Vec<(&str, &str, &str)>, &str) {
    let (mut parts, mut done, mut from) = (Vec::new(), 0, 0);
    while let Some(found) = template[from..].find("{{") {
        let open = from + found;
        let inner = open + 2;
        let close = template[inner..].find(['{', '}']).map(|at| inner + at);
        match close.filter(|close| template[*close..].starts_with("}}")) {
            Some(close) => {
                parts.push((&template[done..open], &template[open..close + 2], template[inner..close].trim()));
                done = close + 2;
                from = done;
            }
            None => from = open + 1,
        }
    }
    (parts, &template[done..])
}

/// 🔎️ The ids `template` names, in order.
pub fn placeholders(template: &str) -> Vec<&str> {
    split(template).0.into_iter().map(|(_, _, id)| id).collect()
}

fn substituted(template: &str, mut replacement: impl FnMut(&str) -> Option<String>) -> String {
    let (parts, rest) = split(template);
    let mut text = String::with_capacity(template.len());
    for (before, raw, id) in parts {
        text.push_str(before);
        match replacement(id) {
            Some(value) => text.push_str(&value),
            None => text.push_str(raw),
        }
    }
    text.push_str(rest);
    text
}

/// 🏷️ Replaces only answer placeholders that name a copied question.
pub(crate) fn rename_placeholders<'a>(template: &str, mut rename: impl FnMut(&str) -> Option<&'a str>) -> String {
    substituted(template, |id| rename(id).map(|name| format!("{{{{{name}}}}}")))
}

fn clipped(text: String) -> String {
    if text.chars().count() <= PIPED_ANSWER_CHARS { return text; }
    text.chars().take(PIPED_ANSWER_CHARS - 1).chain(['…']).collect()
}

/// 🪈️ `template` with every earlier answer of `values` inserted. A later, unanswered, deleted or unknown question inserts nothing,
/// empty braces stay as written, and inserted text is never read again.
pub fn piped(definition: &FormsDefinition, anchor: PipeAnchor<'_>, template: &str, values: &PlaybookValues, words: &ReportWords<'_>) -> String {
    if !template.contains("{{") { return template.to_string(); }
    substituted(template, |id| {
        let mut earlier = true;
        for step in &definition.steps {
            if anchor == PipeAnchor::Step(&step.id) { earlier = false; }
            for question in &step.blocks {
                if anchor == PipeAnchor::Question(&question.id) { earlier = false; }
                if question.id != id { continue; }
                let value = values.get(id).filter(|_| earlier);
                return Some(value.map_or_else(String::new, |value| clipped(answer_text(&question_column(question), value, words))));
            }
        }
        (!id.is_empty()).then(String::new)
    })
}

/// 👓️ `template` for a reader without answers: every reference shows the referenced question's label in brackets.
pub fn preview(definition: &FormsDefinition, template: &str) -> String {
    if !template.contains("{{") { return template.to_string(); }
    substituted(template, |id| definition.steps.iter().flat_map(|step| &step.blocks).find(|question| question.id == id).map(|question| format!("[{}]", question.label)).or_else(|| (!id.is_empty()).then(|| "[?]".to_string())))
}

pub(super) fn preview_indexed(template: &str, labels: &std::collections::HashMap<&str, &str>) -> String {
    if !template.contains("{{") { return template.to_string(); }
    substituted(template, |id| labels.get(id).map(|label| format!("[{label}]")).or_else(|| (!id.is_empty()).then(|| "[?]".to_string())))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
