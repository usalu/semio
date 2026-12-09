//! 🪢️ JavaScript-faithful JSON for the twin projection: an insertion-ordered value whose object key order follows `JSON.parse` (array-index keys first, ascending), `JSON.stringify` layout and number text, and the string helpers (`trim`, UTF-16 order) the generators rely on.
//! @see https://262.ecma-international.org/15.0/#sec-json.stringify

use std::cmp::Ordering;

/// 🧱️ A JSON value as `JSON.parse` yields it.
#[derive(Clone, Debug, PartialEq)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(Map) }

/// 🫙️ The empty object, the value `asDict` falls back to.
pub static EMPTY: Json = Json::Obj(Map::empty());

/// 🗂️ A JSON object that keeps the property order of a JavaScript object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Map { entries: Vec<(String, Json)> }

/// 🔢️ True for a canonical array index, the keys a JavaScript object orders before every other key.
pub fn is_index_key(key: &str) -> bool {
    !key.is_empty() && key.bytes().all(|byte| byte.is_ascii_digit()) && (key == "0" || !key.starts_with('0')) && key.len() <= 10 && key.parse::<u64>().is_ok_and(|value| value < 4_294_967_295)
}

impl Map {
    /// 🫙️ The object without a property.
    pub const fn empty() -> Map { Map { entries: Vec::new() } }

    /// 📄️ The entries in JavaScript property order.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Json)> { self.entries.iter().map(|(key, value)| (key, value)) }

    /// 🔑️ The keys in JavaScript property order.
    pub fn keys(&self) -> impl Iterator<Item = &String> { self.entries.iter().map(|(key, _)| key) }

    /// 🔎️ The value stored under a key.
    pub fn get(&self, key: &str) -> Option<&Json> { self.entries.iter().find(|(name, _)| name == key).map(|(_, value)| value) }

    /// ✏️ The value stored under a key, for in-place edits.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Json> { self.entries.iter_mut().find(|(name, _)| name == key).map(|(_, value)| value) }

    /// 🧮️ How many properties the object has.
    pub fn len(&self) -> usize { self.entries.len() }

    /// 🕳️ True when the object has no property.
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }

    /// ✍️ Sets a property: an existing key keeps its place, an index key goes among the index keys, any other key goes last.
    pub fn insert(&mut self, key: &str, value: Json) {
        if let Some(slot) = self.entries.iter_mut().find(|(name, _)| name == key) { slot.1 = value; return; }
        if is_index_key(key) {
            let number = key.parse::<u64>().unwrap_or(0);
            let at = self.entries.iter().position(|(name, _)| !is_index_key(name) || name.parse::<u64>().unwrap_or(0) > number).unwrap_or(self.entries.len());
            self.entries.insert(at, (key.to_owned(), value));
        } else { self.entries.push((key.to_owned(), value)); }
    }

    /// 🗑️ Removes a property.
    pub fn remove(&mut self, key: &str) { self.entries.retain(|(name, _)| name != key); }

    /// 🪞️ A copy with one property set, the object spread `{ ...node, key: value }`.
    pub fn with(&self, key: &str, value: Json) -> Map { let mut copy = self.clone(); copy.insert(key, value); copy }
}

impl Json {
    /// 🪪️ An object from `(key, value)` pairs in order.
    pub fn object(entries: impl IntoIterator<Item = (String, Json)>) -> Json {
        let mut map = Map::default();
        for (key, value) in entries { map.insert(&key, value); }
        Json::Obj(map)
    }

    /// 🔎️ The property of an object, `None` for an absent property or a non-object (JavaScript `undefined`).
    pub fn get(&self, key: &str) -> Option<&Json> { if let Json::Obj(map) = self { map.get(key) } else { None } }

    /// 🔤️ The text of a string value.
    pub fn as_str(&self) -> Option<&str> { if let Json::Str(text) = self { Some(text) } else { None } }

    /// 🔢️ The number of a number value.
    pub fn as_f64(&self) -> Option<f64> { if let Json::Num(number) = self { Some(*number) } else { None } }

    /// 📚️ The items of an array value.
    pub fn as_array(&self) -> Option<&Vec<Json>> { if let Json::Arr(items) = self { Some(items) } else { None } }

    /// ✏️ The map of an object value, for in-place edits.
    pub fn as_object_mut(&mut self) -> Option<&mut Map> { if let Json::Obj(map) = self { Some(map) } else { None } }

    /// 🗂️ The map of an object value.
    pub fn as_object(&self) -> Option<&Map> { if let Json::Obj(map) = self { Some(map) } else { None } }

    /// 🔣️ True for a JSON object (never an array, never `null`).
    pub fn is_object(&self) -> bool { matches!(self, Json::Obj(_)) }

    /// 🧬️ JavaScript truthiness of a schema value (`[]` and `{}` count as empty here, as the type renderer reads them).
    pub fn is_filled(&self) -> bool {
        match self { Json::Null | Json::Bool(false) => false, Json::Num(number) => *number != 0.0, Json::Str(text) => !text.is_empty(), Json::Arr(items) => !items.is_empty(), Json::Obj(map) => !map.is_empty(), Json::Bool(true) => true }
    }

    /// 🔤️ The text `String(value)` gives.
    pub fn display(&self) -> String {
        match self {
            Json::Null => "null".to_owned(),
            Json::Bool(flag) => flag.to_string(),
            Json::Num(number) => number_text(*number),
            Json::Str(text) => text.clone(),
            Json::Arr(items) => items.iter().map(|item| if matches!(item, Json::Null) { String::new() } else { item.display() }).collect::<Vec<_>>().join(","),
            Json::Obj(_) => "[object Object]".to_owned(),
        }
    }
}

/// 🔢️ The text `Number.prototype.toString` gives for a finite number.
pub fn number_text(value: f64) -> String {
    if value == 0.0 { return "0".to_owned(); }
    if !value.is_finite() { return if value.is_nan() { "NaN".to_owned() } else if value > 0.0 { "Infinity".to_owned() } else { "-Infinity".to_owned() }; }
    let sign = if value < 0.0 { "-" } else { "" };
    let scientific = format!("{:e}", value.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let point = exponent.parse::<i32>().unwrap_or(0) + 1;
    let length = i32::try_from(digits.len()).unwrap_or(0);
    let body = if length <= point && point <= 21 { format!("{digits}{}", "0".repeat(usize::try_from(point - length).unwrap_or(0))) }
        else if 0 < point && point <= 21 { format!("{}.{}", &digits[..usize::try_from(point).unwrap_or(0)], &digits[usize::try_from(point).unwrap_or(0)..]) }
        else if -6 < point && point <= 0 { format!("0.{}{digits}", "0".repeat(usize::try_from(-point).unwrap_or(0))) }
        else {
            let shift = point - 1;
            let signed = if shift < 0 { format!("-{}", -shift) } else { format!("+{shift}") };
            if length == 1 { format!("{digits}e{signed}") } else { format!("{}.{}e{signed}", &digits[..1], &digits[1..]) }
        };
    format!("{sign}{body}")
}

/// 🧵️ A JSON string literal as `JSON.stringify` writes it.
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

/// 🖨️ `JSON.stringify(value)` (compact) or `JSON.stringify(value, null, indent)`.
pub fn stringify(value: &Json, indent: Option<usize>) -> String {
    let mut out = String::new();
    write_value(&mut out, value, indent, 0);
    out
}

fn write_value(out: &mut String, value: &Json, indent: Option<usize>, depth: usize) {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Json::Num(number) => out.push_str(&if number.is_finite() { number_text(*number) } else { "null".to_owned() }),
        Json::Str(text) => out.push_str(&quote(text)),
        Json::Arr(items) if items.is_empty() => out.push_str("[]"),
        Json::Obj(map) if map.is_empty() => out.push_str("{}"),
        Json::Arr(items) => {
            out.push('[');
            for (at, item) in items.iter().enumerate() {
                if at > 0 { out.push(','); }
                break_line(out, indent, depth + 1);
                write_value(out, item, indent, depth + 1);
            }
            break_line(out, indent, depth);
            out.push(']');
        }
        Json::Obj(map) => {
            out.push('{');
            for (at, (key, item)) in map.iter().enumerate() {
                if at > 0 { out.push(','); }
                break_line(out, indent, depth + 1);
                out.push_str(&quote(key));
                out.push(':');
                if indent.is_some() { out.push(' '); }
                write_value(out, item, indent, depth + 1);
            }
            break_line(out, indent, depth);
            out.push('}');
        }
    }
}

fn break_line(out: &mut String, indent: Option<usize>, depth: usize) {
    if let Some(width) = indent { out.push('\n'); out.push_str(&" ".repeat(width * depth)); }
}

/// 📖️ `JSON.parse`: strict RFC 8259 text, a duplicate key keeps the place of the first and the value of the last; a lone surrogate escape reads as U+FFFD.
pub fn parse(text: &str) -> Result<Json, String> {
    let mut reader = Reader { bytes: text.as_bytes(), at: 0 };
    reader.blank();
    let value = reader.value(0)?;
    reader.blank();
    if reader.at < reader.bytes.len() { return Err(reader.fail("unexpected token")); }
    Ok(value)
}

struct Reader<'a> { bytes: &'a [u8], at: usize }

impl Reader<'_> {
    fn fail(&self, what: &str) -> String { format!("JSON.parse: {what} at {}", self.at) }

    fn blank(&mut self) { while matches!(self.bytes.get(self.at), Some(b' ' | b'\t' | b'\n' | b'\r')) { self.at += 1; } }

    fn expect(&mut self, word: &str) -> Result<(), String> {
        if self.bytes[self.at..].starts_with(word.as_bytes()) { self.at += word.len(); Ok(()) } else { Err(self.fail("unexpected token")) }
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > 1500 { return Err(self.fail("nesting too deep")); }
        match self.bytes.get(self.at) {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') => { self.expect("true")?; Ok(Json::Bool(true)) }
            Some(b'f') => { self.expect("false")?; Ok(Json::Bool(false)) }
            Some(b'n') => { self.expect("null")?; Ok(Json::Null) }
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(self.fail("unexpected token")),
        }
    }

    fn object(&mut self, depth: usize) -> Result<Json, String> {
        self.at += 1;
        let mut map = Map::default();
        self.blank();
        if self.bytes.get(self.at) == Some(&b'}') { self.at += 1; return Ok(Json::Obj(map)); }
        loop {
            self.blank();
            if self.bytes.get(self.at) != Some(&b'"') { return Err(self.fail("expected a property name")); }
            let key = self.string()?;
            self.blank();
            if self.bytes.get(self.at) != Some(&b':') { return Err(self.fail("expected ':'")); }
            self.at += 1;
            self.blank();
            let value = self.value(depth + 1)?;
            map.insert(&key, value);
            self.blank();
            match self.bytes.get(self.at) {
                Some(b',') => self.at += 1,
                Some(b'}') => { self.at += 1; return Ok(Json::Obj(map)); }
                _ => return Err(self.fail("expected ',' or '}'")),
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Json, String> {
        self.at += 1;
        let mut items = Vec::new();
        self.blank();
        if self.bytes.get(self.at) == Some(&b']') { self.at += 1; return Ok(Json::Arr(items)); }
        loop {
            self.blank();
            items.push(self.value(depth + 1)?);
            self.blank();
            match self.bytes.get(self.at) {
                Some(b',') => self.at += 1,
                Some(b']') => { self.at += 1; return Ok(Json::Arr(items)); }
                _ => return Err(self.fail("expected ',' or ']'")),
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let digits = self.bytes.get(self.at..self.at + 4).ok_or_else(|| self.fail("bad escape"))?;
        let text = std::str::from_utf8(digits).map_err(|_| self.fail("bad escape"))?;
        if !text.bytes().all(|byte| byte.is_ascii_hexdigit()) { return Err(self.fail("bad escape")); }
        self.at += 4;
        u32::from_str_radix(text, 16).map_err(|_| self.fail("bad escape"))
    }

    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let byte = *self.bytes.get(self.at).ok_or_else(|| self.fail("unterminated string"))?;
            self.at += 1;
            match byte {
                b'"' => return Ok(String::from_utf8_lossy(&out).into_owned()),
                0..=0x1f => return Err(self.fail("control character in string")),
                b'\\' => {
                    let escape = *self.bytes.get(self.at).ok_or_else(|| self.fail("bad escape"))?;
                    self.at += 1;
                    match escape {
                        b'"' => out.push(b'"'),
                        b'\\' => out.push(b'\\'),
                        b'/' => out.push(b'/'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'u' => {
                            let first = self.hex4()?;
                            let code = if (0xd800..0xdc00).contains(&first) && self.bytes[self.at..].starts_with(b"\\u") {
                                let saved = self.at;
                                self.at += 2;
                                match self.hex4() {
                                    Ok(second) if (0xdc00..0xe000).contains(&second) => 0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00),
                                    _ => { self.at = saved; first }
                                }
                            } else { first };
                            let mut buffer = [0u8; 4];
                            out.extend_from_slice(char::from_u32(code).unwrap_or('\u{fffd}').encode_utf8(&mut buffer).as_bytes());
                        }
                        _ => return Err(self.fail("bad escape")),
                    }
                }
                other => out.push(other),
            }
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.at;
        if self.bytes.get(self.at) == Some(&b'-') { self.at += 1; }
        match self.bytes.get(self.at) {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => while matches!(self.bytes.get(self.at), Some(b'0'..=b'9')) { self.at += 1; },
            _ => return Err(self.fail("bad number")),
        }
        if self.bytes.get(self.at) == Some(&b'.') {
            self.at += 1;
            let from = self.at;
            while matches!(self.bytes.get(self.at), Some(b'0'..=b'9')) { self.at += 1; }
            if self.at == from { return Err(self.fail("bad number")); }
        }
        if matches!(self.bytes.get(self.at), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.bytes.get(self.at), Some(b'+' | b'-')) { self.at += 1; }
            let from = self.at;
            while matches!(self.bytes.get(self.at), Some(b'0'..=b'9')) { self.at += 1; }
            if self.at == from { return Err(self.fail("bad number")); }
        }
        let text = std::str::from_utf8(&self.bytes[start..self.at]).map_err(|_| self.fail("bad number"))?;
        text.parse::<f64>().map(Json::Num).map_err(|_| self.fail("bad number"))
    }
}

/// 🫧️ True for a character a JavaScript `\s` matches.
pub fn is_space(character: char) -> bool {
    matches!(character, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

/// 📏️ True for a JavaScript line terminator.
pub fn is_line_end(character: char) -> bool { matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}') }

/// ✂️ `String.prototype.trim`.
pub fn trim(text: &str) -> &str { text.trim_matches(is_space) }

/// ✂️ `String.prototype.trimStart`.
pub fn trim_start(text: &str) -> &str { text.trim_start_matches(is_space) }

/// ✂️ `String.prototype.trimEnd`.
pub fn trim_end(text: &str) -> &str { text.trim_end_matches(is_space) }

/// 🔤️ True for an ASCII word character, the `\w` of a regular expression without the `i` flag.
pub fn is_word(character: char) -> bool { character.is_ascii_alphanumeric() || character == '_' }

/// 🔀️ Orders two strings by UTF-16 code unit, the default `Array.prototype.sort` order.
pub fn utf16_order(left: &str, right: &str) -> Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

/// ✂️ The first `count` UTF-16 code units of a string (`slice(0, count)`).
pub fn utf16_prefix(text: &str, count: usize) -> String { String::from_utf16_lossy(&text.encode_utf16().take(count).collect::<Vec<_>>()) }
