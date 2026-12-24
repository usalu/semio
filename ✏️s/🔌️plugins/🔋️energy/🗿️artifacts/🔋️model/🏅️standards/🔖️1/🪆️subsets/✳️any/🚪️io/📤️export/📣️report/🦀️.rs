//! 📣️ The notices of the energy exchange formats: each names one object of the foreign or authored document.
//!
//! @see ../../../../../../../../../../../../🧰️framework/🔨️modules/⚠️diagnostic/📣️notice/🦀️.rs

use semio_framework_diagnostic::notice::Notice;
use semio_framework_pack_json::{Object, Value};

/// 🏗️ One notice about the object `name` of type `kind`.
pub fn notice(code: &str, kind: &str, name: &str, en: impl Into<String>, de: impl Into<String>) -> Notice {
    Notice::new(code, &[("kind", kind.to_string()), ("name", name.to_string())], en, de)
}

fn param<'a>(notice: &'a Notice, wanted: &str) -> &'a str {
    notice.params.0.iter().find(|(name, _)| name.as_str() == wanted).map_or("", |(_, value)| value.as_str())
}

/// 🔎️ The object type and name a notice is about.
pub fn object_of(notice: &Notice) -> (&str, &str) {
    (param(notice, "kind"), param(notice, "name"))
}

/// 🔤️ One notice as a line of a refusal, in every language.
pub fn line(notice: &Notice) -> String {
    let (kind, name) = object_of(notice);
    format!("{kind} \"{name}\": {} / {}", notice.text.en, notice.text.de)
}

/// 🧾️ Every notice as one line.
pub fn summary(notices: &[Notice]) -> String {
    notices.iter().map(line).collect::<Vec<_>>().join("; ")
}

/// 🌉️ One notice as the JSON object the out-of-crate test adapters read.
pub fn to_json(notice: &Notice) -> Value {
    let (kind, name) = object_of(notice);
    let text = |value: &str| Value::String(value.into());
    let message = Object::from_iter([("en".to_string(), text(&notice.text.en)), ("de".to_string(), text(&notice.text.de))]);
    Value::Object(Object::from_iter([("code".to_string(), text(notice.code.as_str())), ("kind".to_string(), text(kind)), ("name".to_string(), text(name)), ("text".to_string(), Value::Object(message))]))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
