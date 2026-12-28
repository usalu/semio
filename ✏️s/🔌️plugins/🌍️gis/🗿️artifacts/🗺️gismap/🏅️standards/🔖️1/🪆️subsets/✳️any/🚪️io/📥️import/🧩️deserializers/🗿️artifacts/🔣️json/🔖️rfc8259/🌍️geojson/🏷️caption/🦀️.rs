//! 🏷️ The `label` an imported feature is captioned with: the file's own name of it, the attribute staying as it is. The
//! payload records under [`CAPTION_MEMBER`] where the caption came from, so that an export writes the file's attributes.
use serde_json::{Map, Value};

/// 📇️ The attribute names that name a feature, best first, compared without case; `name:<ui language>` follows them.
const NAMES: [&str; 4] = ["label", "name", "title", "bezeichnung"];

/// 🧷️ The payload member `{ from, text, blank? }`: the attribute an import copied into `label`, the copied text, and
/// whether the file itself held an empty `label`.
pub const CAPTION_MEMBER: &str = "captionSource";

/// ✍️ Fills an absent or empty `label` with the first naming attribute that has a text or number.
pub fn caption(properties: &mut Map<String, Value>, language: &str) {
    let own = properties.get("label");
    let blank = own.is_some();
    if own.is_some_and(|label| label.as_str() != Some("")) {
        return;
    }
    let localized = (!language.is_empty()).then(|| format!("name:{language}"));
    let found = NAMES.iter().copied().chain(localized.as_deref()).find_map(|wanted| {
        properties.iter().filter(|(key, _)| key.eq_ignore_ascii_case(wanted)).find_map(|(key, value)| match value {
            Value::String(text) if !text.trim().is_empty() => Some((key.clone(), text.clone())),
            Value::Number(number) => Some((key.clone(), number.to_string())),
            _ => None,
        })
    });
    if let Some((from, label)) = found {
        let mut source = Map::from_iter([("from".to_string(), Value::String(from)), ("text".to_string(), Value::String(label.clone()))]);
        if blank {
            source.insert("blank".into(), Value::Bool(true));
        }
        properties.insert("label".into(), Value::String(label));
        properties.insert(CAPTION_MEMBER.into(), Value::Object(source));
    }
}

/// ↩️ Undoes [`caption`] before an export. A caption the person has changed since is written to the attribute it came
/// from; where that attribute is gone, `label` stays, as it is then the only name of the feature.
pub fn restore(properties: &mut Map<String, Value>) {
    let Some(source) = properties.remove(CAPTION_MEMBER) else { return };
    let (Some(from), Some(text)) = (source.get("from").and_then(Value::as_str), source.get("text").and_then(Value::as_str)) else { return };
    let Some(label) = properties.get("label").cloned() else { return };
    let renamed = label.as_str() != Some(text);
    if renamed {
        let Some(named) = properties.get_mut(from) else { return };
        *named = label;
    }
    if source.get("blank").is_none() {
        properties.remove("label");
    } else if !renamed {
        properties.insert("label".into(), Value::String(String::new()));
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
