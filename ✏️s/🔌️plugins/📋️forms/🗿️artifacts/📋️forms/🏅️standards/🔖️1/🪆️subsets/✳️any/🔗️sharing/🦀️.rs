//! 🔗️ A form that travels in a link: the Rust twin of `🟦️.ts`. The link is untrusted input.

use crate::schema::definition::FormsDefinition;
use crate::FormQuestion;
use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};

pub const SHARED_TITLE_MAXIMUM_CHARS: usize = 512;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SharedForm {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub definition: FormsDefinition,
}

#[derive(ToValue)]
struct LaunchEnvelope {
    mode: String,
    payload: String,
}

fn json(text: &str) -> Option<DslValue> {
    semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok().map(|document| semio_framework_pack_json::to_dsl_value(&document))
}

/// 🙈️ Whether a picture travels inside the form and needs nothing from elsewhere.
fn local(source: &str) -> bool {
    source.starts_with("data:image/")
}

fn coerced(kind: &str, text: &str) -> Option<DslValue> {
    match kind {
        "number" | "slider" | "rating" | "scale" => json(text.trim()).filter(|value| matches!(value, DslValue::Number(_))),
        "boolean" => match text {
            "true" => Some(DslValue::Bool(true)),
            "false" => Some(DslValue::Bool(false)),
            _ => None,
        },
        "multi" | "ranking" => Some(DslValue::Array(text.split(',').map(|item| DslValue::String(item.to_string())).collect())),
        _ => Some(DslValue::String(text.to_string())),
    }
}

/// ✍️ Takes a prefill as the question's starting answer when the question accepts it.
fn prefill(question: &mut FormQuestion, text: &str) {
    let Some(value) = coerced(&question.kind, text) else { return };
    if crate::schema::validation::answer_error(question, &value).is_none() { question.default = Some(value); }
}

/// 📖️ Reads the payload of a link and the prefill object of its fragment; `None` refuses the link.
pub fn open(payload: &str, parameters: &str) -> Option<SharedForm> {
    let mut form: SharedForm = semio_framework_pack_json::from_json_str(payload, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    if form.title.as_ref().is_some_and(|title| title.chars().count() > SHARED_TITLE_MAXIMUM_CHARS) { return None; }
    form.definition.validate().ok()?;
    let parameters = if parameters.is_empty() { None } else { json(parameters) };
    let entries = parameters.as_ref().and_then(DslValue::as_object).unwrap_or_default();
    for question in form.definition.steps.iter_mut().flat_map(|step| &mut step.blocks) {
        if question.src.as_deref().is_some_and(|source| !local(source)) { question.src = None; }
        for option in question.options.iter_mut().flatten() {
            if option.src.as_deref().is_some_and(|source| !local(source)) { option.src = None; }
        }
        if let Some((_, DslValue::String(text))) = entries.iter().find(|(key, _)| *key == question.id) { prefill(question, text); }
    }
    Some(form)
}

/// 📦️ The envelope of a link that opens the form for filling.
pub fn envelope(title: Option<String>, definition: FormsDefinition) -> String {
    let payload = semio_framework_pack_json::to_json_string(&SharedForm { title, definition });
    semio_framework_pack_json::to_json_string(&LaunchEnvelope { mode: "fill".into(), payload })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
