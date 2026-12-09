//! 📖️ JSON with JavaScript `JSON.parse` / `JSON.stringify(value, null, 2)` semantics: objects keep their insertion order (a duplicate key keeps its first
//! position and takes the last value), parse failures carry the runtime message the TypeScript reports as `error.message` (JavaScriptCore wording).
//! Approximation: a lone surrogate escape (`\ud800`) becomes U+FFFD because a Rust string cannot hold it.
//! @see https://tc39.es/ecma262/#sec-json.parse

use std::collections::HashMap;

/// 🧱️ One parsed JSON value.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(Object),
}

/// 🗝️ An insertion-ordered JSON object with constant-time lookup.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Object {
    entries: Vec<(String, Json)>,
    index: HashMap<String, usize>,
}

impl Object {
    /// 🆕️ An empty object.
    pub fn new() -> Self { Self::default() }

    /// ➕️ Sets one member; an existing key keeps its position.
    pub fn insert(&mut self, key: impl Into<String>, value: Json) {
        let key = key.into();
        match self.index.get(&key) {
            Some(&at) => self.entries[at].1 = value,
            None => { self.index.insert(key.clone(), self.entries.len()); self.entries.push((key, value)); }
        }
    }

    /// 🔎️ The member `key`, like `Object.hasOwn` followed by a read.
    pub fn get(&self, key: &str) -> Option<&Json> { self.index.get(key).map(|&at| &self.entries[at].1) }

    /// 🔑️ Whether the member exists (`Object.hasOwn`).
    pub fn has(&self, key: &str) -> bool { self.index.contains_key(key) }

    /// 🔢️ The member count (`Object.keys(...).length`).
    pub fn len(&self) -> usize { self.entries.len() }

    /// 🕳️ True without members.
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }

    /// 📋️ Members in insertion order (`Object.entries`).
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Json)> { self.entries.iter().map(|(key, value)| (key.as_str(), value)) }

    /// 🗝️ Keys in insertion order (`Object.keys`).
    pub fn keys(&self) -> impl Iterator<Item = &str> { self.entries.iter().map(|(key, _)| key.as_str()) }

    /// 🎁️ Values in insertion order (`Object.values`).
    pub fn values(&self) -> impl Iterator<Item = &Json> { self.entries.iter().map(|(_, value)| value) }
}

impl Json {
    /// 🧰️ An object built from ordered pairs.
    pub fn object<K: Into<String>>(pairs: impl IntoIterator<Item = (K, Json)>) -> Json {
        let mut object = Object::new();
        for (key, value) in pairs { object.insert(key, value); }
        Json::Object(object)
    }

    /// 🔤️ A string value.
    pub fn text(value: impl Into<String>) -> Json { Json::String(value.into()) }

    /// 🔢️ A number value from an integer.
    pub fn int(value: usize) -> Json { Json::Number(value as f64) }

    /// 🧾️ The non-array object, like `value && typeof value === "object" && !Array.isArray(value)`.
    pub fn as_record(&self) -> Option<&Object> { if let Json::Object(object) = self { Some(object) } else { None } }

    /// 📚️ The array items.
    pub fn as_array(&self) -> Option<&[Json]> { if let Json::Array(items) = self { Some(items) } else { None } }

    /// 🔤️ The string content.
    pub fn as_str(&self) -> Option<&str> { if let Json::String(text) = self { Some(text) } else { None } }

    /// 🔢️ The number.
    pub fn as_number(&self) -> Option<f64> { if let Json::Number(number) = self { Some(*number) } else { None } }

    /// 🎯️ A member of an object value, `None` for every other value (arrays, primitives and `null` have none).
    pub fn field(&self, key: &str) -> Option<&Json> { self.as_record().and_then(|object| object.get(key)) }

    /// 🫙️ Whether a value is `typeof "object"` and not `null` (arrays included).
    pub fn is_object_like(&self) -> bool { matches!(self, Json::Object(_) | Json::Array(_)) }
}

struct Parser<'a> {
    text: &'a str,
    bytes: &'a [u8],
    at: usize,
}

type Parsed<T> = Result<T, String>;

fn failure<T>(message: impl AsRef<str>) -> Parsed<T> { Err(format!("JSON Parse error: {}", message.as_ref())) }

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> { self.bytes.get(self.at).copied() }

    fn skip_space(&mut self) { while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) { self.at += 1; } }

    fn character(&self) -> char { self.text[self.at..].chars().next().unwrap_or('\u{fffd}') }

    fn value(&mut self) -> Parsed<Json> {
        match self.peek() {
            None => failure("Unexpected EOF"),
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'"') => self.string().map(Json::String),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(byte) if byte.is_ascii_alphabetic() => self.literal(),
            Some(b'\'') => failure("Single quotes (') are not allowed in JSON"),
            Some(byte @ (b'}' | b']' | b',' | b':' | b'.')) => failure(format!("Unexpected token '{}'", byte as char)),
            Some(_) => failure(format!("Unrecognized token '{}'", self.character())),
        }
    }

    fn literal(&mut self) -> Parsed<Json> {
        let start = self.at;
        for (word, value) in [("true", Json::Bool(true)), ("false", Json::Bool(false)), ("null", Json::Null)] {
            if self.text[start..].starts_with(word) { self.at += word.len(); return Ok(value); }
        }
        while matches!(self.peek(), Some(byte) if byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$') { self.at += 1; }
        failure(format!("Unexpected identifier \"{}\"", &self.text[start..self.at]))
    }

    fn digits(&mut self) -> usize {
        let start = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) { self.at += 1; }
        self.at - start
    }

    fn number(&mut self) -> Parsed<Json> {
        let start = self.at;
        if self.peek() == Some(b'-') { self.at += 1; }
        match self.peek() {
            Some(b'0') => {
                self.at += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) { return failure("Unable to parse JSON string"); }
            }
            Some(b'1'..=b'9') => { self.digits(); }
            _ => return failure("Invalid number"),
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            if self.digits() == 0 { return failure("Invalid digits after decimal point"); }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            let mark = self.at;
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) { self.at += 1; }
            if self.digits() == 0 { self.at = mark; }
        }
        self.text[start..self.at].parse::<f64>().map(Json::Number).or_else(|_| failure("Invalid number"))
    }

    fn hex4(&mut self) -> Parsed<u32> {
        if self.bytes.len() < self.at + 4 { return failure("\\u must be followed by 4 hex digits"); }
        let raw = String::from_utf8_lossy(&self.bytes[self.at..self.at + 4]).into_owned();
        if !raw.bytes().all(|byte| byte.is_ascii_hexdigit()) { return failure(format!("\"\\u{raw}\" is not a valid unicode escape")); }
        self.at += 4;
        Ok(u32::from_str_radix(&raw, 16).unwrap_or(0xfffd))
    }

    fn string(&mut self) -> Parsed<String> {
        self.at += 1;
        let mut out = String::new();
        loop {
            let start = self.at;
            while matches!(self.peek(), Some(byte) if byte != b'"' && byte != b'\\' && byte >= 0x20) { self.at += 1; }
            out.push_str(&self.text[start..self.at]);
            match self.peek() {
                Some(b'"') => { self.at += 1; return Ok(out); }
                Some(b'\\') => {
                    self.at += 1;
                    let Some(next) = self.peek() else { return failure("Unterminated string") };
                    self.at += 1;
                    match next {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let first = self.hex4()?;
                            if (0xd800..0xdc00).contains(&first) && self.text[self.at..].starts_with("\\u") {
                                let mark = self.at;
                                self.at += 2;
                                let second = self.hex4()?;
                                if (0xdc00..0xe000).contains(&second) { out.push(char::from_u32(0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)).unwrap_or('\u{fffd}')); } else { self.at = mark; out.push('\u{fffd}'); }
                            } else { out.push(char::from_u32(first).unwrap_or('\u{fffd}')); }
                        }
                        _ => { self.at -= 1; let shown = self.character(); return failure(format!("Invalid escape character {shown}")); }
                    }
                }
                _ => return failure("Unterminated string"),
            }
        }
    }

    fn array(&mut self) -> Parsed<Json> {
        self.at += 1;
        let mut items = Vec::new();
        self.skip_space();
        if self.peek() == Some(b']') { self.at += 1; return Ok(Json::Array(items)); }
        loop {
            self.skip_space();
            items.push(self.value()?);
            self.skip_space();
            match self.peek() {
                Some(b',') => {
                    self.at += 1;
                    self.skip_space();
                    if self.peek() == Some(b']') { return failure("Unexpected comma at the end of array expression"); }
                }
                Some(b']') => { self.at += 1; return Ok(Json::Array(items)); }
                _ => return failure("Expected ']'"),
            }
        }
    }

    fn object(&mut self) -> Parsed<Json> {
        self.at += 1;
        let mut object = Object::new();
        self.skip_space();
        if self.peek() == Some(b'}') { self.at += 1; return Ok(Json::Object(object)); }
        let mut first = true;
        loop {
            self.skip_space();
            match self.peek() {
                Some(b'"') => {}
                Some(b'\'') => return failure("Single quotes (') are not allowed in JSON"),
                _ if first => return failure("Expected '}'"),
                _ => return failure("Property name must be a string literal"),
            }
            first = false;
            let key = self.string()?;
            self.skip_space();
            if self.peek() != Some(b':') { return failure("Expected ':' before value in object property definition"); }
            self.at += 1;
            self.skip_space();
            let value = self.value()?;
            object.insert(key, value);
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => { self.at += 1; return Ok(Json::Object(object)); }
                _ => return failure("Expected '}'"),
            }
        }
    }
}

/// 📥️ Parses JSON text; the error is the JavaScript `error.message` of the same input.
pub fn parse(text: &str) -> Result<Json, String> {
    let mut parser = Parser { text, bytes: text.as_bytes(), at: 0 };
    parser.skip_space();
    let value = parser.value()?;
    parser.skip_space();
    if parser.at < parser.bytes.len() { return failure("Unable to parse JSON string"); }
    Ok(value)
}

/// 🔤️ `JSON.stringify` of one string.
pub fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if (control as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", control as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn number_text(number: f64) -> String {
    if !number.is_finite() { return "null".to_owned(); }
    if number == 0.0 { return "0".to_owned(); }
    let scientific = format!("{:e}", number.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits: String = mantissa.chars().filter(|character| *character != '.').collect();
    let (count, point) = (digits.len() as i32, exponent.parse::<i32>().unwrap_or(0) + 1);
    let sign = if number < 0.0 { "-" } else { "" };
    let body = if count <= point && point <= 21 { format!("{digits}{}", "0".repeat((point - count) as usize)) }
        else if 0 < point && point <= 21 { format!("{}.{}", &digits[..point as usize], &digits[point as usize..]) }
        else if -6 < point && point <= 0 { format!("0.{}{digits}", "0".repeat((-point) as usize)) }
        else {
            let shifted = point - 1;
            let tail = format!("e{}{}", if shifted < 0 { '-' } else { '+' }, shifted.abs());
            if count == 1 { format!("{digits}{tail}") } else { format!("{}.{}{tail}", &digits[..1], &digits[1..]) }
        };
    format!("{sign}{body}")
}

fn write(value: &Json, indent: Option<usize>, depth: usize, out: &mut String) {
    let line = |out: &mut String, level: usize| { if let Some(width) = indent { out.push('\n'); out.extend(std::iter::repeat_n(' ', width * level)); } };
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Json::Number(number) => out.push_str(&number_text(*number)),
        Json::String(text) => out.push_str(&quote(text)),
        Json::Array(items) if items.is_empty() => out.push_str("[]"),
        Json::Array(items) => {
            out.push('[');
            for (position, item) in items.iter().enumerate() {
                if position > 0 { out.push(','); }
                line(out, depth + 1);
                write(item, indent, depth + 1, out);
            }
            line(out, depth);
            out.push(']');
        }
        Json::Object(object) if object.is_empty() => out.push_str("{}"),
        Json::Object(object) => {
            out.push('{');
            for (position, (key, member)) in object.iter().enumerate() {
                if position > 0 { out.push(','); }
                line(out, depth + 1);
                out.push_str(&quote(key));
                out.push(':');
                if indent.is_some() { out.push(' '); }
                write(member, indent, depth + 1, out);
            }
            line(out, depth);
            out.push('}');
        }
    }
}

/// 🖨️ `JSON.stringify(value)`.
pub fn compact(value: &Json) -> String {
    let mut out = String::new();
    write(value, None, 0, &mut out);
    out
}

/// 🖨️ `JSON.stringify(value, null, 2)`.
pub fn pretty(value: &Json) -> String {
    let mut out = String::new();
    write(value, Some(2), 0, &mut out);
    out
}
