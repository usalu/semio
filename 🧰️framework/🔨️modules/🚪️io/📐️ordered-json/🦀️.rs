//! 📐️ An insertion-ordered JSON value whose writer is byte-identical to JavaScript `JSON.stringify(value, null, 2)` and `JSON.stringify(value)`.
//! @see https://tc39.es/ecma262/#sec-json.stringify

use serde_json::Value;
use std::fmt::Write;

/// 📐️ A JSON value that keeps object keys in the order they were inserted.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn obj() -> Self { Json::Obj(Vec::new()) }
    pub fn str(value: impl Into<String>) -> Self { Json::Str(value.into()) }
    pub fn int(value: impl TryInto<i64>) -> Self { value.try_into().map_or(Json::Null, Json::Int) }
    pub fn arr(items: impl IntoIterator<Item = Json>) -> Self { Json::Arr(items.into_iter().collect()) }

    /// ➕️ Appends a key; a repeated key replaces the earlier value in place, as an object literal does.
    pub fn with(mut self, key: &str, value: Json) -> Self { self.set(key, value); self }

    /// ❓️ Appends a key only when the value exists, as a spread of an optional property does.
    pub fn with_some(self, key: &str, value: Option<Json>) -> Self { match value { Some(value) => self.with(key, value), None => self } }

    pub fn set(&mut self, key: &str, value: Json) {
        let Json::Obj(rows) = self else { panic!("object required") };
        match rows.iter_mut().find(|(name, _)| name == key) { Some(row) => row.1 = value, None => rows.push((key.to_owned(), value)) }
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        match self { Json::Obj(rows) => rows.iter().find(|(name, _)| name == key).map(|(_, value)| value), _ => None }
    }

    /// 🔁️ Converts a parsed document; its keys come out sorted because the parser does not keep their order.
    pub fn from_value(value: &Value) -> Self {
        match value {
            Value::Null => Json::Null,
            Value::Bool(flag) => Json::Bool(*flag),
            Value::Number(number) => number.as_i64().map(Json::Int).unwrap_or_else(|| number.as_u64().map_or_else(|| Json::Float(number.as_f64().unwrap_or(0.0)), |big| i64::try_from(big).map_or(Json::Float(big as f64), Json::Int))),
            Value::String(text) => Json::Str(text.clone()),
            Value::Array(items) => Json::Arr(items.iter().map(Json::from_value).collect()),
            Value::Object(map) => Json::Obj(map.iter().map(|(key, item)| (key.clone(), Json::from_value(item))).collect()),
        }
    }

    /// 📖️ Parses a document keeping the order of its keys; `None` when it is not valid JSON.
    pub fn parse(text: &str) -> Option<Self> {
        let mut at = Reader { bytes: text.as_bytes(), at: 0 };
        let value = at.value()?;
        at.space();
        (at.at == at.bytes.len()).then_some(value)
    }

    pub fn as_str(&self) -> Option<&str> { match self { Json::Str(text) => Some(text), _ => None } }
    pub fn as_f64(&self) -> Option<f64> { match self { Json::Int(number) => Some(*number as f64), Json::Float(number) => Some(*number), _ => None } }
    pub fn as_bool(&self) -> Option<bool> { match self { Json::Bool(flag) => Some(*flag), _ => None } }
    pub fn as_array(&self) -> &[Json] { match self { Json::Arr(items) => items, _ => &[] } }
    pub fn entries(&self) -> &[(String, Json)] { match self { Json::Obj(rows) => rows, _ => &[] } }
    pub fn is_null(&self) -> bool { matches!(self, Json::Null) }

    /// 🔤️ `String(value)` of a scalar; `None` for a container.
    pub fn display(&self) -> Option<String> {
        match self {
            Json::Null => Some("null".into()),
            Json::Bool(flag) => Some(flag.to_string()),
            Json::Int(number) => Some(number.to_string()),
            Json::Float(number) => { let mut out = String::new(); self::number(*number, &mut out); Some(if out == "null" { "NaN".into() } else { out }) }
            Json::Str(text) => Some(text.clone()),
            _ => None,
        }
    }

    /// 🖨️ `JSON.stringify(value, null, 2)`.
    pub fn pretty(&self) -> String { let mut out = String::new(); write(self, &mut out, Some(0)); out }

    /// 🖨️ `JSON.stringify(value)`.
    pub fn compact(&self) -> String { let mut out = String::new(); write(self, &mut out, None); out }
}

impl From<&str> for Json { fn from(value: &str) -> Self { Json::Str(value.to_owned()) } }
impl From<String> for Json { fn from(value: String) -> Self { Json::Str(value) } }
impl From<bool> for Json { fn from(value: bool) -> Self { Json::Bool(value) } }
impl From<i64> for Json { fn from(value: i64) -> Self { Json::Int(value) } }
impl From<u64> for Json { fn from(value: u64) -> Self { i64::try_from(value).map_or(Json::Float(value as f64), Json::Int) } }
impl From<usize> for Json { fn from(value: usize) -> Self { Json::from(value as u64) } }
impl From<u32> for Json { fn from(value: u32) -> Self { Json::Int(i64::from(value)) } }
impl From<i32> for Json { fn from(value: i32) -> Self { Json::Int(i64::from(value)) } }
impl From<f64> for Json { fn from(value: f64) -> Self { Json::Float(value) } }
impl<T: Into<Json>> From<Option<T>> for Json { fn from(value: Option<T>) -> Self { value.map_or(Json::Null, Into::into) } }

struct Reader<'a> { bytes: &'a [u8], at: usize }

impl Reader<'_> {
    fn space(&mut self) { while self.bytes.get(self.at).is_some_and(|byte| matches!(byte, b' ' | b'\n' | b'\r' | b'\t')) { self.at += 1; } }
    fn eat(&mut self, byte: u8) -> Option<()> { self.space(); (self.bytes.get(self.at) == Some(&byte)).then(|| self.at += 1) }
    fn word(&mut self, word: &str, value: Json) -> Option<Json> { self.bytes[self.at..].starts_with(word.as_bytes()).then(|| { self.at += word.len(); value }) }
    fn value(&mut self) -> Option<Json> {
        self.space();
        match *self.bytes.get(self.at)? {
            b'{' => {
                self.at += 1;
                let mut object = Json::obj();
                self.space();
                if self.bytes.get(self.at) == Some(&b'}') { self.at += 1; return Some(object); }
                loop {
                    self.space();
                    let key = self.string()?;
                    self.eat(b':')?;
                    let value = self.value()?;
                    object.set(&key, value);
                    self.space();
                    match self.bytes.get(self.at)? { b',' => self.at += 1, b'}' => { self.at += 1; return Some(object); } _ => return None }
                }
            }
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                self.space();
                if self.bytes.get(self.at) == Some(&b']') { self.at += 1; return Some(Json::Arr(items)); }
                loop {
                    items.push(self.value()?);
                    self.space();
                    match self.bytes.get(self.at)? { b',' => self.at += 1, b']' => { self.at += 1; return Some(Json::Arr(items)); } _ => return None }
                }
            }
            b'"' => self.string().map(Json::Str),
            b't' => self.word("true", Json::Bool(true)),
            b'f' => self.word("false", Json::Bool(false)),
            b'n' => self.word("null", Json::Null),
            _ => {
                let start = self.at;
                while self.bytes.get(self.at).is_some_and(|byte| matches!(byte, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) { self.at += 1; }
                let text = std::str::from_utf8(&self.bytes[start..self.at]).ok()?;
                text.parse::<i64>().map(Json::Int).ok().or_else(|| text.parse::<f64>().ok().map(Json::Float))
            }
        }
    }
    fn string(&mut self) -> Option<String> {
        if self.bytes.get(self.at) != Some(&b'"') { return None; }
        self.at += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let byte = *self.bytes.get(self.at)?;
            self.at += 1;
            match byte {
                b'"' => return String::from_utf8(out).ok(),
                b'\\' => {
                    let escape = *self.bytes.get(self.at)?;
                    self.at += 1;
                    let character = match escape {
                        b'n' => '\n', b'r' => '\r', b't' => '\t', b'b' => '\u{8}', b'f' => '\u{c}', b'"' => '"', b'\\' => '\\', b'/' => '/',
                        b'u' => {
                            let mut unit = self.hex4()?;
                            if (0xd800..0xdc00).contains(&unit) && self.bytes[self.at..].starts_with(b"\\u") {
                                self.at += 2;
                                let low = self.hex4()?;
                                unit = 0x10000 + ((unit - 0xd800) << 10) + (low.wrapping_sub(0xdc00) & 0x3ff);
                            }
                            char::from_u32(unit).unwrap_or('\u{fffd}')
                        }
                        _ => return None,
                    };
                    let mut buffer = [0; 4];
                    out.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
                }
                other => out.push(other),
            }
        }
    }
    fn hex4(&mut self) -> Option<u32> {
        let text = std::str::from_utf8(self.bytes.get(self.at..self.at + 4)?).ok()?;
        self.at += 4;
        u32::from_str_radix(text, 16).ok()
    }
}

fn number(value: f64, out: &mut String) {
    if !value.is_finite() { out.push_str("null"); return; }
    if value == 0.0 { out.push('0'); return; }
    let magnitude = value.abs();
    if (1e-6..1e21).contains(&magnitude) { let _ = write!(out, "{value}"); return; }
    let text = format!("{value:e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let sign = if exponent.starts_with('-') { "" } else { "+" };
    let _ = write!(out, "{mantissa}e{sign}{exponent}");
}

fn quote(text: &str, out: &mut String) {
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
            control if (control as u32) < 0x20 => { let _ = write!(out, "\\u{:04x}", control as u32); }
            other => out.push(other),
        }
    }
    out.push('"');
}

fn write(value: &Json, out: &mut String, depth: Option<usize>) {
    let line = |out: &mut String, level: usize| if depth.is_some() { out.push('\n'); out.push_str(&"  ".repeat(level)); };
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Json::Int(integer) => { let _ = write!(out, "{integer}"); }
        Json::Float(float) => number(*float, out),
        Json::Str(text) => quote(text, out),
        Json::Arr(items) if items.is_empty() => out.push_str("[]"),
        Json::Obj(rows) if rows.is_empty() => out.push_str("{}"),
        Json::Arr(items) => {
            let base = depth.unwrap_or(0);
            let level = base + 1;
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 { out.push(','); }
                line(out, level);
                write(item, out, depth.map(|_| level));
            }
            line(out, base);
            out.push(']');
        }
        Json::Obj(rows) => {
            let base = depth.unwrap_or(0);
            let level = base + 1;
            out.push('{');
            for (index, (key, item)) in rows.iter().enumerate() {
                if index > 0 { out.push(','); }
                line(out, level);
                quote(key, out);
                out.push(':');
                if depth.is_some() { out.push(' '); }
                write(item, out, depth.map(|_| level));
            }
            line(out, base);
            out.push('}');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Json;

    #[test]
    fn pretty_matches_javascript_layout() {
        let value = Json::obj().with("b", Json::arr([Json::from(1), Json::Null])).with("a", Json::obj()).with("c", Json::arr([])).with("d", Json::from("é\n\u{1}"));
        assert_eq!(value.pretty(), "{\n  \"b\": [\n    1,\n    null\n  ],\n  \"a\": {},\n  \"c\": [],\n  \"d\": \"é\\n\\u0001\"\n}");
        assert_eq!(value.compact(), "{\"b\":[1,null],\"a\":{},\"c\":[],\"d\":\"é\\n\\u0001\"}");
    }

    #[test]
    fn numbers_follow_javascript() {
        assert_eq!(Json::arr([Json::from(1.5), Json::from(1e21), Json::from(1e-7), Json::from(100.0), Json::from(-0.0)]).compact(), "[1.5,1e+21,1e-7,100,0]");
    }

    #[test]
    fn repeated_key_replaces_in_place() {
        assert_eq!(Json::obj().with("a", 1.into()).with("b", 2.into()).with("a", 3.into()).compact(), "{\"a\":3,\"b\":2}");
    }

    #[test]
    fn parse_keeps_key_order_and_round_trips() {
        let text = "{\"b\":[1,2.5,null,true],\"a\":{\"z\":\"\\u00e9\\n\",\"y\":-3},\"c\":[]}";
        assert_eq!(Json::parse(text).unwrap().compact(), "{\"b\":[1,2.5,null,true],\"a\":{\"z\":\"é\\n\",\"y\":-3},\"c\":[]}");
        assert!(Json::parse("{\"a\":1,}").is_none());
    }
}
