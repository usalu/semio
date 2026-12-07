//! 🔗 Native linker data uses JavaScript string semantics in the addon cache key.

use serde_json::{Value, value::RawValue};
use std::{collections::BTreeMap, fmt::Write};

fn text_units(raw: &RawValue, maximum: usize) -> Option<Vec<u16>> {
    let mut chars = raw.get().strip_prefix('"')?.strip_suffix('"')?.chars();
    let mut units = Vec::new();
    while let Some(character) = chars.next() {
        match character {
            '\\' => units.push(match chars.next()? {
                escaped @ ('"' | '\\' | '/') => escaped as u16,
                'u' => (0..4).try_fold(0_u16, |value, _| {
                    Some((value << 4) | chars.next()?.to_digit(16)? as u16)
                })?,
                _ => return None,
            }),
            plain => units.extend_from_slice(plain.encode_utf16(&mut [0; 2])),
        }
    }
    (!units.is_empty() && units.len() <= maximum
        && !units.iter().any(|&unit| matches!(unit, 0..=31 | 127)))
    .then_some(units)
}

fn absolute(command: &[u16], platform: &str) -> bool {
    const SLASH: u16 = b'/' as u16;
    const BACKSLASH: u16 = b'\\' as u16;
    const COLON: u16 = b':' as u16;
    matches!(command, [SLASH, ..])
        || (platform == "win32"
            && (matches!(command, [BACKSLASH, ..])
                || matches!(command, [drive, COLON, SLASH | BACKSLASH, ..]
                    if u8::try_from(*drive).is_ok_and(|letter| letter.is_ascii_alphabetic()))))
}

fn quote(output: &mut String, units: Vec<u16>) {
    output.push('"');
    for character in char::decode_utf16(units) {
        match character {
            Ok(character @ ('"' | '\\')) => {
                output.push('\\');
                output.push(character);
            }
            Ok(character) => output.push(character),
            Err(error) => write!(output, "\\u{:04x}", error.unpaired_surrogate()).expect("write to string"),
        }
    }
    output.push('"');
}

/// 📝 Projects a closed linker invocation to the exact JSON fed into the Node addon digest.
pub(super) fn linker_json(definitions: &Value, platform: &str, wire: &str) -> Option<String> {
    if wire.encode_utf16().take(32769).count() > 32768 || !wire.trim_start().starts_with('{') {
        return None;
    }
    let policy = &definitions["Linker"]["properties"];
    let fields = serde_json::from_str::<BTreeMap<String, &RawValue>>(wire).ok()?;
    let version = policy["version"]["const"].as_u64()?;
    if fields.len() != 3 || fields.get("version")?.get().parse::<f64>().ok()? != version as f64 {
        return None;
    }
    let maximum = usize::try_from(policy["command"]["maxLength"].as_u64()?).ok()?;
    let command = text_units(fields.get("command")?, maximum)?;
    let arguments = serde_json::from_str::<Vec<&RawValue>>(fields.get("arguments")?.get()).ok()?;
    if !absolute(&command, platform)
        || arguments.len() > usize::try_from(policy["arguments"]["maxItems"].as_u64()?).ok()?
    {
        return None;
    }
    let mut output = format!(r#"{{"version":{version},"command":"#);
    quote(&mut output, command);
    output.push_str(r#","arguments":["#);
    for (index, argument) in arguments.into_iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        quote(&mut output, text_units(argument, maximum)?);
    }
    output.push_str("]}");
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{cache_key, schema};
    use serde_json::json;

    #[test]
    fn linker_wire_and_digest_match_node_vectors() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/wire.json")).unwrap();
        let definitions = &schema()["definitions"];
        let source = fixture["source"].as_str().unwrap().as_bytes();
        for row in fixture["cases"].as_array().unwrap() {
            let wire = row["wire"].as_str().unwrap();
            let platform = row["platform"].as_str().unwrap();
            let name = row["name"].as_str().unwrap();
            assert_eq!(linker_json(definitions, platform, wire).as_deref(), row["canonical"].as_str(), "{name}");
            assert_eq!(cache_key(definitions, platform, "x64", source, Some(wire)).as_deref(), row["key"].as_str(), "{name}");
        }
    }

    #[test]
    fn linker_wire_bounds_count_utf16_code_units() {
        let definitions = &schema()["definitions"];
        let policy = &definitions["Linker"]["properties"];
        let maximum = policy["command"]["maxLength"].as_u64().unwrap() as usize;
        let max_items = policy["arguments"]["maxItems"].as_u64().unwrap() as usize;
        let command = format!("/{}", "x".repeat(maximum - 1));
        let argument = "🧰".repeat(maximum / 2);
        let wire = |command: &str, arguments: &[&str]| {
            json!({"command": command, "arguments": arguments, "version": 1}).to_string()
        };
        let accepted = wire(&command, &[&argument]);
        let padded = format!("{accepted}{}", "\t".repeat(32768 - accepted.encode_utf16().count()));
        for wire in [accepted, padded.clone(), wire("/bin/ld", &vec!["x"; max_items])] {
            assert!(linker_json(definitions, "linux", &wire).is_some());
        }
        for wire in [
            format!("{padded} "),
            wire(&format!("{command}x"), &[]),
            wire("/bin/ld", &[&format!("{argument}🧰")]),
            wire("/bin/ld", &vec!["x"; max_items + 1]),
        ] {
            assert!(linker_json(definitions, "linux", &wire).is_none());
        }
    }
}
