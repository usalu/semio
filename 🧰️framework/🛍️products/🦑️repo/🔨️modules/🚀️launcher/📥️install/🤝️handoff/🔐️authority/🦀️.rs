//! 🔐️ The slice of the runtime registry a standalone seed was built for, as one canonical text: [launcher README](../../../README.md), vectors in `🧪️tests/🔣️.json`.
//!
//! Only what decides what the seed starts is authority: `contract`, `selected`, `runtimes` and `implementation.entries`. Texts, languages, restart policy and cache layout are not, so editing them never invalidates an installed seed.
//! Canonical form: compact, object keys sorted by their UTF-8 bytes, integers only, `"` `\` and control characters escaped (`\u00xx`, lower-case hex), every other character raw.
//! The same function exists in `📥️install/🟨️.mjs`; both are judged by the shared vectors and by an independent Python oracle.

const DEPTH: usize = 32;

enum Value {
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    List(Vec<Value>),
    Map(Vec<(String, Value)>),
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn blank(&mut self) {
        while self.bytes.get(self.at).is_some_and(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r')) { self.at += 1; }
    }

    fn eat(&mut self, byte: u8) -> Option<()> {
        (self.bytes.get(self.at) == Some(&byte)).then(|| self.at += 1)
    }

    fn word(&mut self, word: &str) -> Option<()> {
        self.bytes[self.at..].starts_with(word.as_bytes()).then(|| self.at += word.len())
    }

    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth > DEPTH { return None; }
        self.blank();
        match *self.bytes.get(self.at)? {
            b'n' => self.word("null").map(|()| Value::Null),
            b't' => self.word("true").map(|()| Value::Bool(true)),
            b'f' => self.word("false").map(|()| Value::Bool(false)),
            b'"' => self.text().map(Value::Text),
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                self.blank();
                if self.eat(b']').is_some() { return Some(Value::List(items)); }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.blank();
                    if self.eat(b',').is_some() { continue; }
                    self.eat(b']')?;
                    return Some(Value::List(items));
                }
            }
            b'{' => {
                self.at += 1;
                let mut fields: Vec<(String, Value)> = Vec::new();
                self.blank();
                if self.eat(b'}').is_some() { return Some(Value::Map(fields)); }
                loop {
                    self.blank();
                    let key = self.text()?;
                    if fields.iter().any(|(known, _)| *known == key) { return None; }
                    self.blank();
                    self.eat(b':')?;
                    fields.push((key, self.value(depth + 1)?));
                    self.blank();
                    if self.eat(b',').is_some() { continue; }
                    self.eat(b'}')?;
                    return Some(Value::Map(fields));
                }
            }
            b'-' | b'0'..=b'9' => self.number().map(Value::Number),
            _ => None,
        }
    }

    fn digits(&mut self) -> Option<()> {
        let start = self.at;
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_digit) { self.at += 1; }
        (self.at > start).then_some(())
    }

    fn number(&mut self) -> Option<String> {
        let start = self.at;
        self.eat(b'-');
        if self.eat(b'0').is_none() { self.digits()?; }
        if self.eat(b'.').is_some() { self.digits()?; }
        if self.eat(b'e').or_else(|| self.eat(b'E')).is_some() {
            self.eat(b'+').or_else(|| self.eat(b'-'));
            self.digits()?;
        }
        std::str::from_utf8(&self.bytes[start..self.at]).ok().map(str::to_owned)
    }

    fn unit(&mut self) -> Option<u32> {
        let digits = self.bytes.get(self.at..self.at + 4)?;
        let mut unit = 0;
        for digit in digits { unit = unit * 16 + (*digit as char).to_digit(16)?; }
        self.at += 4;
        Some(unit)
    }

    fn text(&mut self) -> Option<String> {
        self.eat(b'"')?;
        let mut out = Vec::new();
        loop {
            let byte = *self.bytes.get(self.at)?;
            self.at += 1;
            match byte {
                b'"' => return String::from_utf8(out).ok(),
                0..=0x1f => return None,
                b'\\' => {
                    let escape = *self.bytes.get(self.at)?;
                    self.at += 1;
                    let character = match escape {
                        b'"' => '"', b'\\' => '\\', b'/' => '/', b'b' => '\u{8}', b'f' => '\u{c}',
                        b'n' => '\n', b'r' => '\r', b't' => '\t',
                        b'u' => {
                            let first = self.unit()?;
                            let code = if (0xd800..0xdc00).contains(&first) {
                                self.eat(b'\\')?;
                                self.eat(b'u')?;
                                let second = self.unit()?;
                                if !(0xdc00..0xe000).contains(&second) { return None; }
                                0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)
                            } else { first };
                            char::from_u32(code)?
                        }
                        _ => return None,
                    };
                    let mut buffer = [0; 4];
                    out.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
                }
                _ => out.push(byte),
            }
        }
    }
}

fn quote(out: &mut String, text: &str) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\0'..='\u{1f}' => out.push_str(&format!("\\u{:04x}", character as u32)),
            _ => out.push(character),
        }
    }
    out.push('"');
}

fn integer(token: &str) -> bool {
    let digits = token.strip_prefix('-').unwrap_or(token);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()) && (digits == "0" && token == "0" || !digits.starts_with('0'))
}

fn emit(out: &mut String, value: &Value) -> Option<()> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Value::Number(token) => {
            if !integer(token) { return None; }
            out.push_str(token);
        }
        Value::Text(text) => quote(out, text),
        Value::List(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 { out.push(','); }
                emit(out, item)?;
            }
            out.push(']');
        }
        Value::Map(fields) => {
            let mut order: Vec<&(String, Value)> = fields.iter().collect();
            order.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
            out.push('{');
            for (index, (key, item)) in order.into_iter().enumerate() {
                if index > 0 { out.push(','); }
                quote(out, key);
                out.push(':');
                emit(out, item)?;
            }
            out.push('}');
        }
    }
    Some(())
}

fn field<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    let Value::Map(fields) = value else { return None };
    fields.iter().find(|(key, _)| key == name).map(|(_, item)| item)
}

/// 🔐️ Returns the canonical authority text of registry bytes, or nothing when they are not a well-formed registry document.
pub fn canonical(bytes: &[u8]) -> Option<String> {
    let mut reader = Reader { bytes, at: 0 };
    std::str::from_utf8(bytes).ok()?;
    let root = reader.value(0)?;
    reader.blank();
    if reader.at != bytes.len() { return None; }
    let entries = field(field(&root, "implementation")?, "entries")?;
    let mut out = String::new();
    out.push_str("{\"contract\":");
    emit(&mut out, field(&root, "contract")?)?;
    out.push_str(",\"entries\":");
    emit(&mut out, entries)?;
    out.push_str(",\"runtimes\":");
    emit(&mut out, field(&root, "runtimes")?)?;
    out.push_str(",\"selected\":");
    emit(&mut out, field(&root, "selected")?)?;
    out.push('}');
    Some(out)
}

#[cfg(test)]
mod tests {
    const VECTORS: &str = include_str!("🧪️tests/🔣️.json");

    fn string_at(row: &str, key: &str) -> Option<String> {
        let marker = format!("\"{key}\": ");
        let start = row.find(&marker)? + marker.len();
        if row[start..].starts_with("null") { return None; }
        let mut out = String::new();
        let mut chars = row[start + 1..].chars();
        while let Some(character) = chars.next() {
            match character {
                '"' => return Some(out),
                '\\' => match chars.next()? {
                    'n' => out.push('\n'),
                    'u' => {
                        let code: String = chars.by_ref().take(4).collect();
                        out.push(char::from_u32(u32::from_str_radix(&code, 16).ok()?)?);
                    }
                    other => out.push(other),
                },
                other => out.push(other),
            }
        }
        None
    }

    #[test]
    fn shared_vectors() {
        let mut checked = 0;
        for row in VECTORS.split("\n  {").skip(1) {
            let registry = string_at(row, "registry").expect("vector registry");
            assert_eq!(super::canonical(registry.as_bytes()), string_at(row, "canonical"), "{}", string_at(row, "name").unwrap());
            checked += 1;
        }
        assert!(checked >= 12, "{checked}");
    }
}
