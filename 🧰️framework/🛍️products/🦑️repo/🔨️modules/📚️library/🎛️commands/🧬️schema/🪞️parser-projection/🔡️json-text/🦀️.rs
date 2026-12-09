//! 🔡️ Text and dictionary helpers of the parser projection: an order-preserving JSON reader that keeps integers beyond 2^53 exact, Python-compatible JSON text (separators and escapes),
//! schema-node truthiness, JavaScript number text and code-point ordering, so the projected sources stay byte-stable across implementations.
//! @see https://docs.python.org/3/library/json.html#json.dumps
//! @see ../🔡️json-text/🟦️.ts

use semio_framework_repo_js_regex::Regex;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// 🔢️ A JSON number: the double JavaScript reads, and the exact decimal text of an integer beyond 2^53 (a `bigint` in the TypeScript).
#[derive(Debug, Clone, PartialEq)]
pub struct Num { pub value: f64, pub big: Option<String> }

/// 💎️ A JSON value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value { Null, Bool(bool), Num(Num), Str(String), Arr(Vec<Value>), Obj(Dict) }

/// 🧱️ A JSON object in document order; a repeated key keeps the position of its first occurrence and the value of its last.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dict { entries: Vec<(String, Value)> }

static EMPTY: Dict = Dict { entries: Vec::new() };

fn is_index_key(key: &str) -> bool { key.parse::<u64>().is_ok_and(|number| number < u64::from(u32::MAX) && number.to_string() == key) }

impl Dict {
    /// 🆕️ An empty object.
    pub fn new() -> Dict { Dict::default() }
    /// 🔎️ The value a key states.
    pub fn get(&self, key: &str) -> Option<&Value> { self.entries.iter().find(|(name, _)| name == key).map(|(_, value)| value) }
    /// ⌨️ True when the object states `key` itself.
    pub fn has(&self, key: &str) -> bool { self.entries.iter().any(|(name, _)| name == key) }
    /// ✍️ Sets a key, keeping the position of an existing one.
    pub fn set(&mut self, key: &str, value: Value) {
        match self.entries.iter_mut().find(|(name, _)| name == key) { Some(slot) => slot.1 = value, None => self.entries.push((key.to_owned(), value)) }
    }
    /// 📄️ The entries in document order.
    pub fn entries(&self) -> &[(String, Value)] { &self.entries }
    /// 🔑️ The number of keys.
    pub fn len(&self) -> usize { self.entries.len() }
    /// 🪫️ True without keys.
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    /// 🗂️ The entries in the order `Object.entries` lists them: array-index keys first, ascending.
    pub fn js_entries(&self) -> Vec<(&String, &Value)> {
        let mut indexes: Vec<(u64, &String, &Value)> = self.entries.iter().filter(|(key, _)| is_index_key(key)).map(|(key, value)| (key.parse().unwrap_or(0), key, value)).collect();
        indexes.sort_by_key(|row| row.0);
        indexes.into_iter().map(|(_, key, value)| (key, value)).chain(self.entries.iter().filter(|(key, _)| !is_index_key(key)).map(|(key, value)| (key, value))).collect()
    }
    /// 📄️ The entries in document order, or `None` when an array-index key makes that order unrecoverable.
    pub fn ordered_entries(&self) -> Option<Vec<(&String, &Value)>> {
        if self.entries.iter().any(|(key, _)| is_index_key(key)) { None } else { Some(self.entries.iter().map(|(key, value)| (key, value)).collect()) }
    }
}

impl Value {
    /// 🧱️ The object, when the value is one.
    pub fn dict(&self) -> Option<&Dict> { if let Value::Obj(dict) = self { Some(dict) } else { None } }
    /// 🔤️ The string, when the value is one.
    pub fn string(&self) -> Option<&str> { if let Value::Str(text) = self { Some(text) } else { None } }
    /// 📚️ The array, when the value is one.
    pub fn array(&self) -> Option<&[Value]> { if let Value::Arr(items) = self { Some(items) } else { None } }
    /// 🔢️ The double of a plain number (not of a `bigint`).
    pub fn number(&self) -> Option<f64> { if let Value::Num(Num { value, big: None }) = self { Some(*value) } else { None } }
    /// 🪙️ True for a string equal to `text`.
    pub fn is_str(&self, text: &str) -> bool { self.string() == Some(text) }
}

/// 🧾️ A map that iterates in insertion order, as a JavaScript `Map` does; setting an existing key keeps its position.
#[derive(Debug, Clone)]
pub struct Ordered<V> { rows: Vec<(String, V)>, at: HashMap<String, usize> }

impl<V> Default for Ordered<V> { fn default() -> Self { Ordered { rows: Vec::new(), at: HashMap::new() } } }

impl<V> Ordered<V> {
    /// 🆕️ An empty map.
    pub fn new() -> Self { Self::default() }
    /// ✍️ Sets a key, keeping the position of an existing one.
    pub fn insert(&mut self, key: &str, value: V) {
        match self.at.get(key) { Some(index) => self.rows[*index].1 = value, None => { self.at.insert(key.to_owned(), self.rows.len()); self.rows.push((key.to_owned(), value)); } }
    }
    /// 🔎️ The value of a key.
    pub fn get(&self, key: &str) -> Option<&V> { self.at.get(key).map(|index| &self.rows[*index].1) }
    /// 🔧️ The value of a key, mutably.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut V> { self.at.get(key).copied().map(|index| &mut self.rows[index].1) }
    /// ❓️ True when the key is present.
    pub fn contains(&self, key: &str) -> bool { self.at.contains_key(key) }
    /// 📋️ The rows in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &V)> { self.rows.iter().map(|(key, value)| (key, value)) }
    /// 🔑️ The keys in insertion order.
    pub fn keys(&self) -> impl Iterator<Item = &String> { self.rows.iter().map(|(key, _)| key) }
    /// 🔢️ The number of rows.
    pub fn len(&self) -> usize { self.rows.len() }
    /// 🪫️ True without rows.
    pub fn is_empty(&self) -> bool { self.rows.is_empty() }
    /// 🧹️ Drops every row.
    pub fn clear(&mut self) { self.rows.clear(); self.at.clear(); }
}

/// 🪫️ The object itself, or an empty object for any other value.
pub fn as_dict(value: Option<&Value>) -> &Dict { value.and_then(Value::dict).unwrap_or(&EMPTY) }

/// 🔣️ The object of a value, when it is one.
pub fn is_dict(value: Option<&Value>) -> Option<&Dict> { value.and_then(Value::dict) }

/// 🧪️ True when the key holds a string equal to `text`.
pub fn str_is(node: &Dict, key: &str, text: &str) -> bool { node.get(key).is_some_and(|value| value.is_str(text)) }

/// 🧬️ Truthiness of a schema value: absent, `null`, `false`, `0`, `""`, `[]` and `{}` are empty.
pub fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Num(Num { value, big: None })) => *value != 0.0,
        Some(Value::Str(text)) => !text.is_empty(),
        Some(Value::Arr(items)) => !items.is_empty(),
        Some(Value::Obj(dict)) => !dict.is_empty(),
        Some(_) => true,
    }
}

/// 📄️ The entries of an object in document order, or `None` when an index-like key makes that order unrecoverable.
pub fn ordered_entries(node: &Dict) -> Option<Vec<(&String, &Value)>> { node.ordered_entries() }

/// 🏷️ An export name: starts with an upper-case letter (and may end in one line feed, as the pattern `^[A-Z][A-Za-z0-9]*\n?$` allows).
pub fn is_export_name(text: &str) -> bool {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let mut chars = body.chars();
    chars.next().is_some_and(|first| first.is_ascii_uppercase()) && chars.all(|c| c.is_ascii_alphanumeric())
}

/// 🪪️ A GraphQL or TypeScript identifier (and may end in one line feed).
pub fn is_identifier_name(text: &str) -> bool {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let mut chars = body.chars();
    chars.next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// 🔤️ A bare PascalCase type name.
pub fn is_bare_type_name(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|first| first.is_ascii_uppercase()) && chars.all(|c| c.is_ascii_alphanumeric())
}

/// 🧯️ Escapes a literal for use inside a regular expression.
pub fn escape_regexp(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 4);
    for c in text.chars() {
        if ".*+?^${}()|[]\\".contains(c) { out.push('\\'); }
        out.push(c);
    }
    out
}

/// 🐍️ `CsvRecordAdded` to `csv_record_added`.
pub fn snake(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (at, c) in name.chars().enumerate() {
        if at > 0 && c.is_ascii_uppercase() { out.push('_'); }
        out.push(c);
    }
    out.to_lowercase()
}

/// 🔑️ The key as it appears in an object literal: bare when it is an identifier, quoted otherwise.
pub fn key_text(field: &str) -> String { if is_identifier_name(field) { field.to_owned() } else { json_string(field, false) } }

/// 🔀️ Orders strings by code point, which is the order of their UTF-8 bytes.
pub fn code_point_order(left: &str, right: &str) -> std::cmp::Ordering { left.as_bytes().cmp(right.as_bytes()) }

/// 🕳️ True for a character the ECMAScript `WhiteSpace` and `LineTerminator` productions name.
pub fn is_js_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

/// ✂️ `String.prototype.trimEnd`.
pub fn trim_end(text: &str) -> &str { text.trim_end_matches(is_js_space) }

/// ✂️ `String.prototype.trim`.
pub fn trim(text: &str) -> &str { text.trim_matches(is_js_space) }

thread_local! { static REGEXES: RefCell<HashMap<String, Rc<Regex>>> = RefCell::new(HashMap::new()); }

/// 🧩️ A compiled JavaScript regular expression, compiled once per pattern and flag set.
pub fn regex(pattern: &str, flags: &str) -> Rc<Regex> {
    let key = format!("{flags}/{pattern}");
    REGEXES.with(|cache| {
        if let Some(found) = cache.borrow().get(&key) { return found.clone(); }
        let compiled = Rc::new(Regex::new(pattern, flags).unwrap_or_else(|error| panic!("invalid pattern {pattern}: {error}")));
        cache.borrow_mut().insert(key, compiled.clone());
        compiled
    })
}

/// 📝️ A JSON string literal; with `ensure_ascii` every non-ASCII code unit becomes a lower-case `\uXXXX` escape.
pub fn json_string(value: &str, ensure_ascii: bool) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c if ensure_ascii && !(' '..='~').contains(&c) => { let mut units = [0u16; 2]; for unit in c.encode_utf16(&mut units) { out.push_str(&format!("\\u{unit:04x}")); } }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// 🔢️ The text `Number.prototype.toString` gives a finite double.
pub fn js_number(value: f64) -> String {
    if value == 0.0 { return "0".to_owned(); }
    if !value.is_finite() { return if value.is_nan() { "NaN".to_owned() } else if value > 0.0 { "Infinity".to_owned() } else { "-Infinity".to_owned() }; }
    let shown = format!("{:e}", value.abs());
    let (mantissa, exponent) = shown.split_once('e').unwrap_or((&shown, "0"));
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let k = digits.len() as i32;
    let n = exponent.parse::<i32>().unwrap_or(0) + 1;
    let body = if k <= n && n <= 21 { format!("{digits}{}", "0".repeat((n - k) as usize)) }
        else if 0 < n && n <= 21 { format!("{}.{}", &digits[..n as usize], &digits[n as usize..]) }
        else if -6 < n && n <= 0 { format!("0.{}{digits}", "0".repeat((-n) as usize)) }
        else {
            let sign = if n - 1 < 0 { '-' } else { '+' };
            if k == 1 { format!("{digits}e{sign}{}", (n - 1).abs()) } else { format!("{}.{}e{sign}{}", &digits[..1], &digits[1..], (n - 1).abs()) }
        };
    if value < 0.0 { format!("-{body}") } else { body }
}

/// 💎️ A JSON value in Python's `json.dumps` layout (`", "` and `": "` separators).
pub fn json_value(value: &Value, ensure_ascii: bool) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(flag) => flag.to_string(),
        Value::Num(Num { big: Some(text), .. }) => text.clone(),
        Value::Num(Num { value, .. }) => js_number(*value),
        Value::Str(text) => json_string(text, ensure_ascii),
        Value::Arr(items) => format!("[{}]", items.iter().map(|item| json_value(item, ensure_ascii)).collect::<Vec<_>>().join(", ")),
        Value::Obj(dict) => format!("{{{}}}", dict.js_entries().into_iter().map(|(key, item)| format!("{}: {}", json_string(key, ensure_ascii), json_value(item, ensure_ascii))).collect::<Vec<_>>().join(", ")),
    }
}

struct Reader<'a> { bytes: &'a [u8], text: &'a str, at: usize }

impl Reader<'_> {
    fn space(&mut self) { while matches!(self.bytes.get(self.at), Some(b' ' | b'\t' | b'\n' | b'\r')) { self.at += 1; } }

    fn expect(&mut self, word: &str) -> Option<()> { if self.text[self.at..].starts_with(word) { self.at += word.len(); Some(()) } else { None } }

    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth > 4000 { return None; }
        self.space();
        match *self.bytes.get(self.at)? {
            b'{' => {
                self.at += 1;
                let mut dict = Dict::new();
                self.space();
                if self.bytes.get(self.at) == Some(&b'}') { self.at += 1; return Some(Value::Obj(dict)); }
                loop {
                    self.space();
                    let key = self.string()?;
                    self.space();
                    self.expect(":")?;
                    let value = self.value(depth + 1)?;
                    dict.set(&key, value);
                    self.space();
                    match *self.bytes.get(self.at)? { b',' => self.at += 1, b'}' => { self.at += 1; return Some(Value::Obj(dict)); } _ => return None }
                }
            }
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                self.space();
                if self.bytes.get(self.at) == Some(&b']') { self.at += 1; return Some(Value::Arr(items)); }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.space();
                    match *self.bytes.get(self.at)? { b',' => self.at += 1, b']' => { self.at += 1; return Some(Value::Arr(items)); } _ => return None }
                }
            }
            b'"' => self.string().map(Value::Str),
            b't' => self.expect("true").map(|()| Value::Bool(true)),
            b'f' => self.expect("false").map(|()| Value::Bool(false)),
            b'n' => self.expect("null").map(|()| Value::Null),
            _ => self.number(),
        }
    }

    fn digits(&mut self) -> Option<()> {
        let start = self.at;
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_digit) { self.at += 1; }
        (self.at > start).then_some(())
    }

    fn number(&mut self) -> Option<Value> {
        let start = self.at;
        if self.bytes.get(self.at) == Some(&b'-') { self.at += 1; }
        match self.bytes.get(self.at)? { b'0' => self.at += 1, b'1'..=b'9' => self.digits()?, _ => return None }
        let mut plain = true;
        if self.bytes.get(self.at) == Some(&b'.') { plain = false; self.at += 1; self.digits()?; }
        if matches!(self.bytes.get(self.at), Some(b'e' | b'E')) {
            plain = false;
            self.at += 1;
            if matches!(self.bytes.get(self.at), Some(b'+' | b'-')) { self.at += 1; }
            self.digits()?;
        }
        let text = &self.text[start..self.at];
        let value: f64 = text.parse().ok()?;
        let exact = plain && value.is_finite() && value.fract() == 0.0 && value.abs() > 9_007_199_254_740_991.0;
        Some(Value::Num(Num { value, big: exact.then(|| text.to_owned()) }))
    }

    fn hex4(&mut self) -> Option<u32> {
        let piece = self.text.get(self.at..self.at + 4)?;
        if !piece.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
        self.at += 4;
        u32::from_str_radix(piece, 16).ok()
    }

    fn string(&mut self) -> Option<String> {
        if self.bytes.get(self.at) != Some(&b'"') { return None; }
        self.at += 1;
        let mut out = String::new();
        loop {
            let run = self.at;
            while self.bytes.get(self.at).is_some_and(|b| *b != b'"' && *b != b'\\' && *b >= 0x20) { self.at += 1; }
            out.push_str(&self.text[run..self.at]);
            match *self.bytes.get(self.at)? {
                b'"' => { self.at += 1; return Some(out); }
                b'\\' => {
                    self.at += 1;
                    let escape = *self.bytes.get(self.at)?;
                    self.at += 1;
                    match escape {
                        b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'), b'b' => out.push('\u{8}'), b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'), b'r' => out.push('\r'), b't' => out.push('\t'),
                        b'u' => {
                            let first = self.hex4()?;
                            let point = if (0xd800..0xdc00).contains(&first) && self.text[self.at..].starts_with("\\u") {
                                let saved = self.at;
                                self.at += 2;
                                match self.hex4() { Some(second) if (0xdc00..0xe000).contains(&second) => 0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00), _ => { self.at = saved; first } }
                            } else { first };
                            out.push(char::from_u32(point).unwrap_or('\u{fffd}'));
                        }
                        _ => return None,
                    }
                }
                _ => return None,
            }
        }
    }
}

/// 📥️ Parses JSON text like `JSON.parse`, keeping key order and integers beyond 2^53 exact; `None` when the text is no JSON.
pub fn parse_json(text: &str) -> Option<Value> {
    let mut reader = Reader { bytes: text.as_bytes(), text, at: 0 };
    let value = reader.value(0)?;
    reader.space();
    (reader.at == text.len()).then_some(value)
}

/// 🛑️ Why a projection stopped, in both supported languages; `cancelled` marks an interrupt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure { pub en: String, pub de: String, pub cancelled: bool }

impl Failure {
    /// 🆕️ A failure with both wordings.
    pub fn new(en: impl Into<String>, de: impl Into<String>) -> Failure { Failure { en: en.into(), de: de.into(), cancelled: false } }
    /// 🛑️ The interrupt of a run.
    pub fn cancelled() -> Failure { Failure { en: "cancelled.".to_owned(), de: "abgebrochen.".to_owned(), cancelled: true } }
}
