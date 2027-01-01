//! 📣️ The notices of the energy exchange formats: each names one object of the foreign or authored document.
//!
//! @see ../../../../../../../../../../../../🧰️framework/🔨️modules/⚠️diagnostic/📣️notice/🦀️.rs

use semio_framework_diagnostic::notice::Notice;
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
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

/// 🏷️ The object a notice is about with its code, the same in every language.
pub fn object(notice: &Notice) -> String {
    let (kind, name) = object_of(notice);
    format!("{kind} \"{name}\" ({})", notice.code.as_str())
}

/// 🔤️ One notice as a line in the reader's language.
pub fn line(notice: &Notice, german: bool) -> String {
    let (kind, name) = object_of(notice);
    format!("{kind} \"{name}\": {}", if german { &notice.text.de } else { &notice.text.en })
}

/// 📏️ The most objects a one-line summary spells out; the rest is counted.
pub const SUMMARY_OBJECTS: usize = 8;

/// 🧾️ The notices as one line in the reader's language, the first [`SUMMARY_OBJECTS`] spelled out with their reasons and the rest counted.
pub fn summary(notices: &[Notice], german: bool) -> String {
    summary_in_order(notices.iter(), notices.len(), german, usize::MAX)
}

/// 📑️ Renders the ordered prefix without allocating beyond the receipt's UTF-8 byte limit.
pub fn summary_in_order<'a>(notices: impl Iterator<Item = &'a Notice>, total: usize, german: bool, maximum_bytes: usize) -> String {
    let mut summary = String::with_capacity(maximum_bytes.min(256));
    for (index, notice) in notices.take(SUMMARY_OBJECTS).enumerate() {
        let (kind, name) = object_of(notice);
        let reason = if german { &notice.text.de } else { &notice.text.en };
        let separator = if index == 0 { "" } else { "; " };
        for part in [separator, kind, " \"", name, "\": ", reason] {
            if !push_prefix(&mut summary, part, maximum_bytes) {
                return summary;
            }
        }
        if summary.len() == maximum_bytes {
            break;
        }
    }
    if total > SUMMARY_OBJECTS {
        push_prefix(&mut summary, &format!("; +{}", total - SUMMARY_OBJECTS), maximum_bytes);
    }
    summary
}

fn push_prefix(output: &mut String, text: &str, maximum_bytes: usize) -> bool {
    let mut end = text.len().min(maximum_bytes - output.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    output.push_str(&text[..end]);
    end == text.len()
}

/// ⚠️ Every notice as a warning of an exchange hop, under its own code.
pub fn warnings(notices: &[Notice]) -> Vec<Diagnostic> {
    notices
        .iter()
        .map(|notice| {
            let mut warning = Diagnostic::error("energy.exchange.notice", TextSpan::at(1, 1), object(notice));
            warning.code = notice.code.clone();
            warning.severity = Severity::Warning;
            warning
        })
        .collect()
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
