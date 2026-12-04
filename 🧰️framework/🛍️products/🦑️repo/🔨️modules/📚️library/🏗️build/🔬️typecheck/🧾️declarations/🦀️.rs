//! 🧾️ Compares the runtime exports and callable arities of a script and its declaration.

use super::planner::{self, Refusal};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Clone, Copy, PartialEq)]
struct Arity(usize, bool);

struct Export {
    runtime: bool,
    arities: Vec<Arity>,
}

#[derive(Default)]
struct Exports<'a> {
    rows: BTreeMap<&'a str, Export>,
    star: bool,
}

impl<'a> Exports<'a> {
    fn add(&mut self, name: &'a str, runtime: bool, arity: Option<Arity>) {
        let row = self.rows.entry(name).or_insert(Export { runtime: false, arities: Vec::new() });
        row.runtime |= runtime;
        row.arities.extend(arity);
    }
}

fn quote(byte: u8) -> bool { matches!(byte, b'\'' | b'"' | b'`') }

fn quoted_end(bytes: &[u8], start: usize, line_bound: bool) -> usize {
    let ending = bytes[start];
    let mut at = start + 1;
    while let Some(&next) = bytes.get(at) {
        at += 1;
        if next == ending || line_bound && ending != b'`' && next == b'\n' { break; }
        if next == b'\\' { at = (at + 1).min(bytes.len()); }
    }
    at
}

fn without_comments(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut at = 0;
    let mut result = Vec::with_capacity(bytes.len());
    let mut prior = b'\0';
    while at < bytes.len() {
        let byte = bytes[at];
        if bytes[at..].starts_with(b"/*") {
            let start = at;
            at += 2;
            while at < bytes.len() && !bytes[at..].starts_with(b"*/") { at += 1; }
            at = (at + 2).min(bytes.len());
            result.extend(bytes[start..at].iter().copied().filter(|value| *value == b'\n'));
        } else if bytes[at..].starts_with(b"//") {
            at += 2;
            while at < bytes.len() && bytes[at] != b'\n' { at += 1; }
        } else if quote(byte) {
            let end = quoted_end(bytes, at, true);
            result.extend_from_slice(&bytes[at..end]);
            at = end;
            prior = b'x';
        } else if byte == b'/' && (prior == 0 || b"(,=:[!&|?{};+-*%<>~^".contains(&prior)) {
            let start = at;
            let mut in_class = false;
            at += 1;
            while let Some(&value) = bytes.get(at) {
                at += 1;
                match value {
                    b'\\' => at = (at + 1).min(bytes.len()),
                    b'[' => in_class = true,
                    b']' => in_class = false,
                    b'/' if !in_class => break,
                    b'\n' => break,
                    _ => (),
                }
            }
            result.extend_from_slice(&bytes[start..at]);
            prior = b'x';
        } else {
            result.push(byte);
            if !byte.is_ascii_whitespace() { prior = byte; }
            at += 1;
        }
    }
    String::from_utf8_lossy(&result).into_owned()
}

fn word(byte: u8) -> bool { byte.is_ascii_alphanumeric() || matches!(byte, b'$' | b'_') }

fn name(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    let end = text.as_bytes().iter().take_while(|byte| word(**byte)).count();
    (end > 0).then(|| text.split_at(end))
}

fn keyword<'a>(text: &'a str, token: &str) -> Option<&'a str> {
    let tail = text.strip_prefix(token)?;
    tail.as_bytes().first().is_none_or(|byte| !word(*byte)).then(|| tail.trim_start())
}

fn consume<'a>(text: &'a str, token: &str) -> &'a str { keyword(text, token).unwrap_or(text) }

fn closer(byte: u8) -> Option<u8> {
    match byte { b'(' => Some(b')'), b'[' => Some(b']'), b'{' => Some(b'}'), _ => None }
}

fn closing(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut stack = Vec::new();
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if quote(byte) { at = quoted_end(bytes, at, false); continue; }
        if let Some(close) = closer(byte) { stack.push(close); }
        else if stack.last() == Some(&byte) {
            stack.pop();
            if stack.is_empty() { return Some(at); }
        }
        at += 1;
    }
    None
}

fn generic(text: &str) -> Option<&str> {
    let text = text.trim_start();
    if !text.starts_with('<') { return Some(text); }
    let mut depth = 0;
    for (index, byte) in text.bytes().enumerate() {
        match byte {
            b'<' => depth += 1,
            b'>' if index == 0 || !matches!(text.as_bytes()[index - 1], b'=' | b'-') => {
                depth -= 1;
                if depth == 0 { return Some(text[index + 1..].trim_start()); }
            }
            _ => (),
        }
    }
    None
}

fn arity(text: &str, typed: bool) -> Arity {
    let mut depth = 0;
    let mut angle = 0;
    let mut at = 0;
    let mut start = 0;
    let mut arity = Arity(0, false);
    let bytes = text.as_bytes();
    let mut record = |item: &str| {
        let item = item.trim();
        if item.is_empty() || item.strip_prefix("this").is_some_and(|tail| tail.trim_start().starts_with([':', '?'])) { return; }
        if item.starts_with("...") { arity.1 = true; } else { arity.0 += 1; }
    };
    while let Some(&byte) = bytes.get(at) {
        if quote(byte) { at = quoted_end(bytes, at, false); continue; }
        match byte {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b'<' if typed && at > 0 && word(bytes[at - 1]) => angle += 1,
            b'>' if angle > 0 && at > 0 && !matches!(bytes[at - 1], b'=' | b'-') => angle -= 1,
            b',' if depth == 0 && angle == 0 => { record(&text[start..at]); start = at + 1; }
            _ => (),
        }
        at += 1;
    }
    record(&text[start..]);
    arity
}

fn parameters(text: &str, typed: bool) -> Option<(Arity, &str)> {
    let text = text.trim_start();
    if !text.starts_with('(') { return None; }
    let end = closing(text)?;
    Some((arity(&text[1..end], typed), text[end + 1..].trim_start()))
}

fn callable(text: &str, typed: bool) -> Option<Arity> {
    let text = if typed { text.trim_start() } else { consume(text.trim_start(), "async") };
    let fun = if typed { None } else { keyword(text, "function") };
    let text = fun.map_or(text, |tail| {
        let tail = tail.strip_prefix('*').unwrap_or(tail).trim_start();
        name(tail).map_or(tail, |(_, tail)| tail.trim_start())
    });
    let text = generic(text)?;
    if let Some((arity, following)) = parameters(text, typed) {
        let following = if !typed && following.starts_with(':') {
            following.split_once("=>").map_or(following, |_| "=>")
        } else { following };
        return (fun.is_some() || following.starts_with("=>")).then_some(arity);
    }
    if typed { return None; }
    let (_, tail) = name(text)?;
    tail.trim_start().starts_with("=>").then_some(Arity(1, false))
}

fn variable<'a>(exports: &mut Exports<'a>, text: &'a str, typed: bool) {
    let Some((key, tail)) = name(text) else { return; };
    let tail = tail.trim_start();
    if typed {
        let value = tail.strip_prefix(':').and_then(|value| callable(value, true));
        exports.add(key, true, value);
        return;
    }
    if !tail.is_empty() && !tail.starts_with(['=', ';', ',']) { return; }
    exports.add(key, true, tail.strip_prefix('=').and_then(|value| callable(value, false)));
    let bytes = tail.as_bytes();
    let mut depth = 0;
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if quote(byte) { at = quoted_end(bytes, at, false); continue; }
        match byte {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b';' if depth <= 0 => break,
            b'\n' if depth <= 0 && ["export", "function", "const", "let", "var", "import", "class", "async"]
                .iter().any(|token| tail[at + 1..].starts_with(token)) => break,
            b',' if depth == 0 => {
                if let Some((key, rest)) = name(&tail[at + 1..]) {
                    let rest = rest.trim_start();
                    if rest.is_empty() || rest.starts_with(['=', ',', ';']) {
                        exports.add(key, true, rest.strip_prefix('=').and_then(|value| callable(value, false)));
                    }
                }
            }
            _ => (),
        }
        at += 1;
    }
}

fn exports(text: &str, typed: bool) -> Exports<'_> {
    let mut out = Exports::default();
    let starts = std::iter::once(0).chain(text.match_indices('\n').map(|(index, _)| index + 1));
    for start in starts {
        let Some(mut tail) = keyword(&text[start..], "export") else { continue; };
        let default = keyword(tail, "default");
        if let Some(rest) = default { tail = rest; }
        if typed { tail = consume(tail, "declare"); }
        let fun = consume(tail, "async");
        if let Some(body) = keyword(fun, "function") {
            let body = body.strip_prefix('*').unwrap_or(body).trim_start();
            let (key, args) = if default.is_some() { ("default", name(body).map_or(body, |(_, rest)| rest)) }
                else if let Some(pair) = name(body) { pair } else { continue; };
            let arity = generic(args).and_then(|args| parameters(args, typed)).map(|(arity, _)| arity);
            if arity.is_some() || default.is_some() { out.add(key, true, arity); }
        } else if default.is_some() {
            if !out.rows.contains_key("default") { out.add("default", true, None); }
        } else if let Some(rest) = keyword(if typed { consume(tail, "abstract") } else { tail }, "class") {
            if let Some((key, _)) = name(rest) { out.add(key, true, None); }
        } else if let Some(rest) = ["const", "let", "var"].iter().find_map(|token| keyword(tail, token)) {
            variable(&mut out, rest, typed);
        } else {
            let members = if typed { consume(tail, "type") } else { tail };
            if let Some(list) = members.strip_prefix('{').and_then(|tail| tail.split_once('}').map(|(body, _)| body)) {
                for part in list.split(',') {
                    let item = consume(part.trim(), "type");
                    let exported = item.split_whitespace().next_back().unwrap_or("");
                    if !exported.is_empty() { out.add(exported, false, None); }
                }
            } else if let Some(star) = members.strip_prefix('*') {
                let star = star.trim_start();
                if let Some((key, _)) = keyword(star, "as").and_then(name) { out.add(key, false, None); }
                else if star.starts_with("from") { out.star = true; }
            }
        }
        if typed {
            let types = consume(tail, "const");
            if let Some((key, _)) = ["enum","namespace","interface","type","module"].iter().find_map(|token| keyword(types,token).and_then(name)) {
                out.add(key, false, None);
            }
        }
    }
    out
}

fn arity_text(arity: Arity) -> String { format!("{}{}", arity.0, if arity.1 { "+" } else { "" }) }

fn drift(script: &str, declaration: &str) -> Vec<Value> {
    let script = without_comments(script);
    let declaration = without_comments(declaration);
    let actual = exports(&script, false);
    let promised = exports(&declaration, true);
    let mut rows = Vec::new();
    for (&name, row) in &actual.rows {
        if let Some(other) = promised.rows.get(name) {
            if let Some(want) = row.arities.first().filter(|want| !other.arities.is_empty() && !other.arities.contains(want)) {
                let found = other.arities.iter().copied().map(arity_text).collect::<Vec<_>>().join("|");
                rows.push(json!({"kind":"arity","name":name,"expected":arity_text(*want),"found":found}));
            }
        } else { rows.push(json!({"kind":"undeclared","name":name})); }
    }
    if !actual.star {
        for (&name, row) in &promised.rows {
            if row.runtime && !actual.rows.contains_key(name) { rows.push(json!({"kind":"phantom","name":name})); }
        }
    }
    rows.sort_by(|left,right| left["name"].as_str().unwrap().encode_utf16().cmp(right["name"].as_str().unwrap().encode_utf16()));
    rows
}

/// 🔍️ Checks every declaration pair from the same source inventory as the typecheck plan.
pub(super) fn check(root: &Path, policy: &Value, cancelled: &dyn Fn() -> bool) -> Result<Vec<Value>, Refusal> {
    let mut pairs = BTreeSet::new();
    let declaration_extensions = policy["declarationExtensions"].as_array().unwrap();
    let script_extension = policy["scriptExtensions"][0].as_str().unwrap();
    for scan in policy["scanRoots"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let path = root.join(scan);
        if !path.is_dir() { continue; }
        let container = path.canonicalize().map_err(|_| Refusal::new("path.read", json!({"path": scan})))?;
        if !container.starts_with(root) { return Err(Refusal::new("path.outside", json!({"path": scan}))); }
        planner::walk(&container, policy, cancelled, &mut |path| {
            let declaration = planner::slash(path.strip_prefix(root).unwrap_or(&path));
            let stem = declaration_extensions.iter().filter_map(Value::as_str).find_map(|extension| declaration.strip_suffix(extension));
            let Some(stem) = stem else { return Ok(()); };
            let script = format!("{stem}{script_extension}");
            if let Ok(actual) = root.join(&script).canonicalize() {
                if !actual.starts_with(root) { return Err(Refusal::new("path.outside", json!({"path":script}))); }
                if actual.is_file() { pairs.insert((declaration, script)); }
            }
            Ok(())
        })?;
    }
    let mut pairs = pairs.into_iter().collect::<Vec<_>>();
    pairs.sort_by(|a,b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
    check_pairs(root, pairs, policy, cancelled)
}

pub(super) fn check_pairs(
    root: &Path, pairs: impl IntoIterator<Item = (String, String)>, policy: &Value, cancelled: &dyn Fn() -> bool,
) -> Result<Vec<Value>, Refusal> {
    let maximum = policy["limits"]["maximumSourceBytes"].as_u64().unwrap() as usize;
    let mut rows = Vec::new();
    for (declaration, script) in pairs {
        for file in [&declaration, &script] {
            let actual = root.join(file).canonicalize().map_err(|_| Refusal::new("path.read", json!({"path":file})))?;
            if !actual.starts_with(root) { return Err(Refusal::new("path.outside", json!({"path":file}))); }
        }
        let code = planner::read_bounded(&root.join(&script), maximum, cancelled)?;
        let types = planner::read_bounded(&root.join(&declaration), maximum, cancelled)?;
        for mut row in drift(&String::from_utf8_lossy(&code), &String::from_utf8_lossy(&types)) {
            row["declaration"] = json!(declaration);
            row["script"] = json!(script);
            rows.push(row);
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_declaration_vectors_match_the_existing_export_law() {
        let input: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for case in input["pairs"].as_array().unwrap() {
            let actual = drift(case["script"].as_str().unwrap(), case["declaration"].as_str().unwrap());
            let actual = actual.iter().map(|row| match row["kind"].as_str() {
                Some("arity") => json!([row["name"],row["kind"],row["expected"],row["found"]]),
                _ => json!([row["name"],row["kind"]]),
            }).collect::<Vec<_>>();
            assert_eq!(json!(actual), case["drift"], "{}", case["id"]);
        }
    }
}
