//! 🔏️ Repository SHA-256 and ordered JSON with Go-compatible encoding.

pub use semio_framework_hash::sha256_hex;

/// 🔐️ Hashes a complete byte slice with the repository's shared SHA-256 implementation.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    semio_framework_hash::Sha256::digest(data)
}

//#region 🧾️Json

/// 🧾️ An ordered JSON value written exactly the way Go's `encoding/json` writes it, so both
/// implementations produce byte-identical wire frames and byte-identical event hashes.
#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Int(i64),
    UInt(u64),
    Float(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
    Raw(String),
}

impl J {
    /// 🏷️ Builds an object from already-ordered members, dropping the ones a Go `omitempty` tag would omit.
    pub fn object(members: Vec<(&str, Option<J>)>) -> J {
        J::Obj(members.into_iter().filter_map(|(name, value)| value.map(|value| (name.to_string(), value))).collect())
    }

    /// ✍️ Renders the value into Go's exact output form.
    pub fn write(&self, out: &mut String) {
        match self {
            J::Null => out.push_str("null"),
            J::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            J::Int(value) => out.push_str(&value.to_string()),
            J::UInt(value) => out.push_str(&value.to_string()),
            J::Float(value) => out.push_str(&go_float(*value)),
            J::Str(value) => go_string(value, out),
            J::Arr(items) => {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            J::Obj(members) => {
                out.push('{');
                for (index, (name, value)) in members.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    go_string(name, out);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
            J::Raw(text) => out.push_str(text),
        }
    }

    /// 📤️ Renders the value into a fresh string.
    pub fn text(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    /// 🔁️ Adopts an arbitrary parsed value, sorting object keys the way Go sorts map keys.
    pub fn from_value(value: &serde_json::Value) -> J {
        match value {
            serde_json::Value::Null => J::Null,
            serde_json::Value::Bool(inner) => J::Bool(*inner),
            serde_json::Value::Number(number) => J::Raw(number.to_string()),
            serde_json::Value::String(inner) => J::Str(inner.clone()),
            serde_json::Value::Array(items) => J::Arr(items.iter().map(J::from_value).collect()),
            serde_json::Value::Object(members) => J::Obj(members.iter().map(|(name, value)| (name.clone(), J::from_value(value))).collect()),
        }
    }
}

/// 🔢️ Formats a float the way Go's encoder does for the magnitudes this protocol carries.
fn go_float(value: f64) -> String {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 1e21 {
        return format!("{}", value as i64);
    }
    let text = format!("{value}");
    if text.contains('e') {
        return text.replace('e', "e+").replace("e+-", "e-");
    }
    text
}

/// 🔣️ Escapes a string exactly as Go's `encoding/json` does, HTML escaping included.
pub(super) fn go_string(value: &str, out: &mut String) {
    out.push('"');
    let mut start = 0;
    for (index, character) in value.char_indices() {
        let escape = match character {
            '"' => "\\\"",
            '\\' => "\\\\",
            '\u{8}' => "\\b",
            '\u{c}' => "\\f",
            '\n' => "\\n",
            '\r' => "\\r",
            '\t' => "\\t",
            '<' => "\\u003c",
            '>' => "\\u003e",
            '&' => "\\u0026",
            '\u{2028}' => "\\u2028",
            '\u{2029}' => "\\u2029",
            control if control < ' ' => {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                out.push_str(&value[start..index]);
                out.push_str("\\u00");
                let byte = control as usize;
                out.push(HEX[byte >> 4] as char);
                out.push(HEX[byte & 15] as char);
                start = index + 1;
                continue;
            }
            _ => continue,
        };
        out.push_str(&value[start..index]);
        out.push_str(escape);
        start = index + character.len_utf8();
    }
    out.push_str(&value[start..]);
    out.push('"');
}

/// 🗜️ Strips insignificant whitespace and applies Go's HTML escaping to an already-valid JSON document.
pub fn compact(raw: &[u8]) -> String {
    let text = String::from_utf8_lossy(raw);
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    let mut escaped = false;
    for character in text.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
        } else if character == '"' {
            in_string = true;
        } else if character == ' ' || character == '\t' || character == '\n' || character == '\r' {
            continue;
        }
        match character {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
#[test]
fn string_encoding_matches_wire_vectors() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/string-encoding.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut output = String::new();
        go_string(row["text"].as_str().unwrap(), &mut output);
        assert_eq!(output, row["wire"].as_str().unwrap());
    }
}

//#endregion 🧾️Json
