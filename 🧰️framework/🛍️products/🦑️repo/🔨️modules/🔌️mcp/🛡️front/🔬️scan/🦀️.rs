//! 🔬️ The front reads only what it must from a JSON-RPC line (the top-level members) and never rebuilds the rest: every other byte is forwarded verbatim, so the front stays independent of the protocol surface the backend serves.

/// 🧩️ The shape of one JSON-RPC line as far as the front cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Request,
    Notification,
    Response,
    Invalid,
}

/// 📨️ One classified line: the raw `id` token (string quotes included), the decoded `method` and the raw `params`, `result` and `error` spans.
#[derive(Debug)]
pub struct Message<'a> {
    pub kind: Kind,
    pub id: Option<&'a str>,
    pub method: Option<String>,
    pub params: Option<&'a str>,
    pub result: Option<&'a str>,
    pub error: Option<&'a str>,
}

fn skip_space(bytes: &[u8], mut at: usize) -> usize {
    while at < bytes.len() && matches!(bytes[at], b' ' | b'\t' | b'\r' | b'\n') { at += 1; }
    at
}

fn skip_string(bytes: &[u8], mut at: usize) -> Option<usize> {
    if bytes.get(at) != Some(&b'"') { return None; }
    at += 1;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 2,
            b'"' => return Some(at + 1),
            _ => at += 1,
        }
    }
    None
}

fn skip_value(bytes: &[u8], at: usize) -> Option<usize> {
    match *bytes.get(at)? {
        b'"' => skip_string(bytes, at),
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut cursor = at;
            while cursor < bytes.len() {
                match bytes[cursor] {
                    b'"' => { cursor = skip_string(bytes, cursor)?; continue; }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => { depth -= 1; if depth == 0 { return Some(cursor + 1); } }
                    _ => {}
                }
                cursor += 1;
            }
            None
        }
        _ => {
            let mut cursor = at;
            while cursor < bytes.len() && !matches!(bytes[cursor], b',' | b'}' | b']' | b' ' | b'\t' | b'\r' | b'\n') { cursor += 1; }
            (cursor > at).then_some(cursor)
        }
    }
}

/// 🔑️ The members of the JSON object `raw` as (raw key without quotes, raw value span) pairs, or nothing when `raw` is not one well-formed object.
pub fn members(raw: &str) -> Option<Vec<(&str, &str)>> {
    let bytes = raw.as_bytes();
    let mut at = skip_space(bytes, 0);
    if bytes.get(at) != Some(&b'{') { return None; }
    at = skip_space(bytes, at + 1);
    let mut found = Vec::new();
    if bytes.get(at) == Some(&b'}') { return (skip_space(bytes, at + 1) == bytes.len()).then_some(found); }
    loop {
        let end = skip_string(bytes, at)?;
        let key = &raw[at + 1..end - 1];
        at = skip_space(bytes, end);
        if bytes.get(at) != Some(&b':') { return None; }
        at = skip_space(bytes, at + 1);
        let stop = skip_value(bytes, at)?;
        found.push((key, &raw[at..stop]));
        at = skip_space(bytes, stop);
        match bytes.get(at)? {
            b',' => at = skip_space(bytes, at + 1),
            b'}' => return (skip_space(bytes, at + 1) == bytes.len()).then_some(found),
            _ => return None,
        }
    }
}

/// 🔎️ The raw value of one member of the object `raw`.
pub fn member<'a>(raw: &'a str, key: &str) -> Option<&'a str> {
    members(raw)?.into_iter().find(|(name, _)| *name == key).map(|(_, value)| value)
}

/// 🔤️ Decodes a raw JSON string token into text.
pub fn decode_string(raw: &str) -> Option<String> {
    let inner = raw.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' { out.push(c); continue; }
        match chars.next()? {
            '"' => out.push('"'),
            '\\' => out.push('\\'),
            '/' => out.push('/'),
            'b' => out.push('\u{8}'),
            'f' => out.push('\u{c}'),
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            'u' => {
                let high = u32::from_str_radix(&chars.by_ref().take(4).collect::<String>(), 16).ok()?;
                if (0xd800..0xdc00).contains(&high) {
                    let mut rest = chars.clone();
                    if rest.next() == Some('\\') && rest.next() == Some('u') {
                        let low = u32::from_str_radix(&rest.by_ref().take(4).collect::<String>(), 16).ok()?;
                        chars = rest;
                        out.push(char::from_u32(0x10000 + ((high - 0xd800) << 10) + (low.wrapping_sub(0xdc00) & 0x3ff))?);
                    } else { return None; }
                } else { out.push(char::from_u32(high)?); }
            }
            _ => return None,
        }
    }
    Some(out)
}

/// 🧷️ Quotes and escapes text as one JSON string token.
pub fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// 🏷️ Classifies one line by its top-level members.
pub fn classify(line: &str) -> Message<'_> {
    let invalid = Message { kind: Kind::Invalid, id: None, method: None, params: None, result: None, error: None };
    let Some(found) = members(line) else { return invalid };
    let pick = |key: &str| found.iter().find(|(name, _)| *name == key).map(|(_, value)| *value);
    let id = pick("id").filter(|raw| *raw != "null");
    let method = pick("method").and_then(decode_string);
    let (params, result, error) = (pick("params"), pick("result"), pick("error"));
    let kind = match (&method, id) {
        (Some(_), Some(_)) => Kind::Request,
        (Some(_), None) => Kind::Notification,
        (None, _) if result.is_some() || error.is_some() => Kind::Response,
        _ => Kind::Invalid,
    };
    Message { kind, id, method, params, result, error }
}

/// 🔢️ The number of elements of the JSON array `raw`.
pub fn array_len(raw: &str) -> Option<usize> {
    let bytes = raw.as_bytes();
    let mut at = skip_space(bytes, 0);
    if bytes.get(at) != Some(&b'[') { return None; }
    at = skip_space(bytes, at + 1);
    if bytes.get(at) == Some(&b']') { return Some(0); }
    let mut count = 0;
    loop {
        at = skip_space(bytes, skip_value(bytes, at)?);
        count += 1;
        match bytes.get(at)? {
            b',' => at = skip_space(bytes, at + 1),
            b']' => return Some(count),
            _ => return None,
        }
    }
}
