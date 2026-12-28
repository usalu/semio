//! 🧬 Validates the bounded JSON Schema vocabulary used by process records.
use serde_json::Value;

pub(crate) fn pattern(value: &str, pattern: &str) -> bool {
    let bytes = value.as_bytes();
    match pattern {
        "^[a-f0-9]{64}$" => bytes.len() == 64 && bytes.iter().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
        "^[0-9a-f]{12}$" => bytes.len() == 12 && bytes.iter().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
        "^[a-z][a-z0-9]{0,11}$" => bytes.len() <= 12 && bytes.first().is_some_and(u8::is_ascii_lowercase)
            && bytes.iter().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()),
        "^[A-Za-z0-9._-]{1,64}$" => (1..=64).contains(&bytes.len())
            && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')),
        "^[A-Za-z0-9_-]{8,32}$" | "^[A-Za-z0-9_-]{22}$" => {
            let length = if pattern.ends_with("{22}$") { bytes.len() == 22 } else { (8..=32).contains(&bytes.len()) };
            length && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
        }
        "^[A-Za-z0-9._:-]{1,128}$" => (1..=128).contains(&bytes.len())
            && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-')),
        "^[^\\s]{1,200}$" => (1..=200).contains(&value.chars().count()) && !value.chars().any(|character| character.is_whitespace() || character=='\u{feff}'),
        "^[^\\u0000-\\u001F\\u007F-\\u009F]{1,120}$" => (1..=120).contains(&value.chars().count()) && !value.chars().any(char::is_control),
        "^[a-z][a-z0-9-]*$" => bytes.first().is_some_and(u8::is_ascii_lowercase)
            && bytes.iter().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-'),
        "^[^\\p{Cc}]{1,120}$" => (1..=120).contains(&value.chars().count()) && !value.chars().any(char::is_control),
        "^[0-9a-f]{12}\\.[a-z][a-z0-9]{0,11}$" => address_parts(value).is_some(),
        "^(?:[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}|native-[0-9a-f]{12}-[1-9][0-9]{0,15}-[1-9][0-9]{0,15})$" => broker_id(value),
        _ => false,
    }
}

/// 📮️ A compile broker's identity: a version 4 UUID, or a native broker's digest, birth and ordinal.
fn broker_id(value: &str) -> bool {
    let hex = |part: &str, length: usize| part.len() == length && part.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
    let number = |part: &str| (1..=16).contains(&part.len()) && !part.starts_with('0') && part.bytes().all(|byte| byte.is_ascii_digit());
    let parts: Vec<&str> = value.split('-').collect();
    match parts.as_slice() {
        ["native", digest, birth, ordinal] => hex(digest, 12) && number(birth) && number(ordinal),
        [a, b, c, d, e] => hex(a, 8) && hex(b, 4) && hex(c, 4) && c.starts_with('4') && hex(d, 4) && d.starts_with(['8', '9', 'a', 'b']) && hex(e, 12),
        _ => false,
    }
}

pub fn validates(value: &Value, rule: &Value, document: &Value) -> bool {
    if let Some(reference) = rule["$ref"].as_str() {
        return reference.strip_prefix('#').and_then(|pointer| document.pointer(pointer)).is_some_and(|rule| validates(value, rule, document));
    }
    if rule.get("const").is_some_and(|expected| value != expected) || rule["enum"].as_array().is_some_and(|choices| !choices.contains(value)) {
        return false;
    }
    if let Some(choices) = rule["anyOf"].as_array() {
        return choices.iter().any(|rule| validates(value, rule, document));
    }
    let type_value = &rule["type"];
    if let Some(types) = type_value.as_array() {
        return types.iter().any(|kind| {
            let mut rule = rule.clone();
            rule["type"] = kind.clone();
            validates(value, &rule, document)
        });
    }
    match type_value.as_str().unwrap_or_default() {
        "object" => value.as_object().is_some_and(|fields| {
            let properties = &rule["properties"];
            rule["required"].as_array().into_iter().flatten().all(|key| key.as_str().is_some_and(|key| fields.contains_key(key)))
                && rule["maxProperties"].as_u64().is_none_or(|maximum|fields.len() as u64<=maximum)
                && fields.iter().all(|(key,value)| {
                    if let Some(names)=rule.get("propertyNames") {
                        if names["pattern"].as_str().is_some_and(|expression|!pattern(key,expression)){return false;}
                    }
                    properties.get(key).or_else(||rule["additionalProperties"].is_object().then_some(&rule["additionalProperties"]))
                        .map_or(rule["additionalProperties"] != false, |rule| validates(value,rule,document))
                })
        }),
        "array" => value.as_array().is_some_and(|items| {
            rule["maxItems"].as_u64().is_none_or(|maximum| items.len() as u64 <= maximum)
                && items.iter().all(|item| validates(item, &rule["items"], document))
                && (rule["uniqueItems"] != true || items.iter().enumerate().all(|(index, item)| !items[..index].contains(item)))
        }),
        "string" => value.as_str().is_some_and(|value| {
            let length = value.encode_utf16().count() as u64;
            rule["minLength"].as_u64().is_none_or(|minimum| length >= minimum)
                && rule["maxLength"].as_u64().is_none_or(|maximum| length <= maximum)
                && rule["pattern"].as_str().is_none_or(|expression| pattern(value, expression))
        }),
        "integer" => value.as_f64().is_some_and(|value| value.fract() == 0.0
            && rule["minimum"].as_f64().is_none_or(|minimum| value >= minimum)
            && rule["maximum"].as_f64().is_none_or(|maximum| value <= maximum)),
        "number" => value.as_f64().is_some_and(|value| rule["minimum"].as_f64().is_none_or(|minimum| value >= minimum)
            && rule["maximum"].as_f64().is_none_or(|maximum| value <= maximum)),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        _ => true,
    }
}

pub fn address_parts(address: &str) -> Option<(&str, &str)> {
    let (tree, id) = address.split_once('.')?;
    (pattern(tree, "^[0-9a-f]{12}$") && pattern(id, "^[a-z][a-z0-9]{0,11}$")).then_some((tree, id))
}


#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
