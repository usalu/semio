//! ⚖️ When two renderings of one twin say the same thing: byte equality, or equality after the normalisations that never change meaning (declaration order, import order, unused imports, doc comments, whitespace, redundant parentheses).
//! @see ⚖️equivalence/🟦️.ts

use crate::json::{self, is_line_end, is_space, is_word, trim, trim_start, utf16_prefix};
use crate::model::Facet;
use std::cmp::Ordering;

/// 🚦️ `Identical` is byte equality, `Style` differs only by layout, `Drift` differs in content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Equivalence { Identical, Style, Drift }

/// 📏️ The layout-free reading of a twin.
#[derive(Debug, PartialEq, Eq)]
pub enum Reading { Text(String), Lists(Vec<Vec<String>>) }

const CLASS: &str = "{};,:()=";

fn collapse(text: &str) -> String {
    let mut single = String::with_capacity(text.len());
    let mut in_space = false;
    for character in text.chars() {
        if is_space(character) { if !in_space { single.push(' '); in_space = true; } } else { single.push(character); in_space = false; }
    }
    let chars: Vec<char> = single.chars().collect();
    let mut out = String::with_capacity(chars.len());
    let mut at = 0;
    while at < chars.len() {
        let mut cursor = at;
        if chars[cursor] == ' ' && chars.get(cursor + 1).is_some_and(|next| CLASS.contains(*next)) { cursor += 1; }
        if CLASS.contains(chars[cursor]) {
            out.push(chars[cursor]);
            cursor += 1;
            if chars.get(cursor) == Some(&' ') { cursor += 1; }
            at = cursor;
        } else { out.push(chars[at]); at += 1; }
    }
    trim(&out).to_owned()
}

fn sorted(mut parts: Vec<String>) -> Vec<String> { parts.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes())); parts }

fn strip_block_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("/*") {
        match rest[open + 2..].find("*/") {
            Some(close) => { out.push_str(&rest[..open]); rest = &rest[open + 2 + close + 2..]; }
            None => break,
        }
    }
    out.push_str(rest);
    out
}

fn line_start(chars: &[char], at: usize) -> bool { at == 0 || is_line_end(chars[at - 1]) }

fn strip_line_comments(text: &str, marker: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let marker: Vec<char> = marker.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while at < chars.len() {
        if line_start(&chars, at) {
            let mut cursor = at;
            while cursor < chars.len() && is_space(chars[cursor]) { cursor += 1; }
            if chars[cursor..].starts_with(&marker) {
                cursor += marker.len();
                while cursor < chars.len() && !is_line_end(chars[cursor]) { cursor += 1; }
                at = cursor;
                continue;
            }
        }
        out.push(chars[at]);
        at += 1;
    }
    out
}

fn strip_import_lines(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let marker: Vec<char> = "import ".chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while at < chars.len() {
        if line_start(&chars, at) && chars[at..].starts_with(&marker) {
            while at < chars.len() && !is_line_end(chars[at]) { at += 1; }
            continue;
        }
        out.push(chars[at]);
        at += 1;
    }
    out
}

fn lines_of(text: &str) -> Vec<String> {
    let mut lines = vec![String::new()];
    for character in text.chars() {
        if is_line_end(character) { lines.push(String::new()); } else if let Some(last) = lines.last_mut() { last.push(character); }
    }
    lines
}

fn import_of(line: &str) -> Option<(&str, String)> {
    let body = line.strip_prefix("import { ")?.strip_suffix("\";")?;
    let open = body.rfind('"')?;
    let path = &body[open + 1..];
    if path.is_empty() { return None; }
    let names = body[..open].strip_suffix(" } from ")?;
    Some((names, format!("\"{path}\"")))
}

fn mentions(body: &[char], word: &str) -> bool {
    let needle: Vec<char> = word.chars().collect();
    let edge = |at: usize| (at > 0 && is_word(body[at - 1])) != (at < body.len() && is_word(body[at]));
    (0..=body.len().saturating_sub(needle.len())).any(|at| body.len() >= needle.len() && body[at..at + needle.len()] == needle[..] && edge(at) && edge(at + needle.len()))
}

fn split_before(text: &str, followers: &[&str]) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut from = 0;
    for (at, _) in text.match_indices('\n') {
        if followers.iter().any(|follower| text[at + 1..].starts_with(follower)) { pieces.push(text[from..at].to_owned()); from = at + 1; }
    }
    pieces.push(text[from..].to_owned());
    pieces
}

fn unparenthesised(statement: &str) -> String {
    let chars: Vec<char> = statement.chars().collect();
    let tail: Vec<char> = ") | null".chars().collect();
    let mut out = String::with_capacity(statement.len());
    let mut at = 0;
    while at < chars.len() {
        if chars[at] == '(' {
            let mut end = at + 1;
            while end < chars.len() && (chars[end].is_ascii_alphanumeric() || matches!(chars[end], '_' | '[' | ']')) { end += 1; }
            if end > at + 1 && chars[end..].starts_with(&tail) {
                out.extend(&chars[at + 1..end]);
                out.push_str(" | null");
                at = end + tail.len();
                continue;
            }
        }
        out.push(chars[at]);
        at += 1;
    }
    out
}

fn typescript(text: &str) -> Reading {
    let code = strip_line_comments(&strip_block_comments(text), "//");
    let body = strip_import_lines(&code);
    let body_chars: Vec<char> = body.chars().collect();
    let imports = lines_of(&code).iter().filter_map(|line| import_of(line)).map(|(names, path)| {
        let used: Vec<String> = names.split(", ").filter(|name| mentions(&body_chars, &name.replacen("type ", "", 1))).map(str::to_owned).collect();
        format!("import{{{}}}from {path}", sorted(used).join(","))
    }).collect();
    let statements = split_before(&body, &["export "]).iter().map(|statement| collapse(&unparenthesised(statement))).filter(|statement| !statement.is_empty()).collect();
    Reading::Lists(vec![sorted(imports), sorted(statements)])
}

fn blocks(text: &str, marker: &str) -> Reading {
    let code = strip_line_comments(text, marker);
    let items = split_before(&code, &["message ", "enum ", "type ", "input ", "union ", "scalar ", "interface "]).iter().map(|item| collapse(item)).filter(|item| !item.is_empty()).collect();
    Reading::Lists(vec![sorted(items)])
}

/// 🔤️ `localeCompare(…, "en")` for the attribute lines of a Rust twin: primary weights by the CLDR root order of ASCII (symbols, digits, letters ignoring case), then lower case before upper case; other characters follow by code point.
pub fn locale_compare(left: &str, right: &str) -> Ordering {
    const SYMBOLS: &str = "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";
    let primary = |character: char| -> (u8, u32) {
        if character == ' ' { return (0, 0); }
        if let Some(at) = SYMBOLS.find(character) { return (1, at as u32); }
        if character.is_ascii_digit() { return (2, character as u32); }
        if character.is_ascii_alphabetic() { return (3, character.to_ascii_lowercase() as u32); }
        (4, character as u32)
    };
    let first = left.chars().map(primary).cmp(right.chars().map(primary));
    if first != Ordering::Equal { return first; }
    for (one, other) in left.chars().zip(right.chars()) {
        if one != other { return if one.is_lowercase() && other.is_uppercase() { Ordering::Less } else if one.is_uppercase() && other.is_lowercase() { Ordering::Greater } else { Ordering::Equal }; }
    }
    Ordering::Equal
}

fn rust(text: &str) -> Reading {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut result: Vec<String> = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        if !trim_start(lines[at]).starts_with("#[") { result.push(lines[at].to_owned()); at += 1; continue; }
        let mut run: Vec<&str> = Vec::new();
        while at < lines.len() && trim_start(lines[at]).starts_with("#[") { run.push(trim(lines[at])); at += 1; }
        run.sort_by(|left, right| right.starts_with("#[derive(").cmp(&left.starts_with("#[derive(")).then_with(|| locale_compare(left, right)));
        result.extend(run.into_iter().map(str::to_owned));
    }
    Reading::Text(collapse(&result.join("\n")))
}

/// 📏️ The layout-free reading of a twin, equal for every rendering that says the same thing.
pub fn normalized(language: Facet, text: &str) -> Result<Reading, String> {
    Ok(match language {
        Facet::Json => Reading::Text(json::stringify(&json::parse(text)?, None)),
        Facet::Typescript => typescript(text),
        Facet::Protobuf => blocks(text, "//"),
        Facet::Graphql => blocks(text, "#"),
        Facet::Rust => rust(text),
    })
}

/// ⚖️ How a committed twin relates to the one the schema produces.
pub fn compare(language: Facet, committed: &str, generated: &str) -> Result<Equivalence, String> {
    if committed == generated { return Ok(Equivalence::Identical); }
    Ok(if normalized(language, committed)? == normalized(language, generated)? { Equivalence::Style } else { Equivalence::Drift })
}

fn flat(reading: Reading) -> Vec<String> {
    match reading {
        Reading::Lists(lists) => lists.into_iter().flatten().collect(),
        Reading::Text(text) => {
            let chars: Vec<char> = text.chars().collect();
            let mut pieces = Vec::new();
            let mut current = String::new();
            for (at, character) in chars.iter().enumerate() {
                if at > 0 && matches!(chars[at - 1], '}' | ';') && !is_space(*character) { pieces.push(std::mem::take(&mut current)); }
                current.push(*character);
            }
            pieces.push(current);
            pieces
        }
    }
}

/// 🔎️ The first normalised statement that differs between a committed and a generated twin, for the drift report.
pub fn difference(language: Facet, committed: &str, generated: &str) -> Result<String, String> {
    if language == Facet::Json { return Ok("the JSON Schema document differs in layout only".to_owned()); }
    let left = flat(normalized(language, committed)?);
    let right = flat(normalized(language, generated)?);
    let only = |from: &[String], other: &[String]| from.iter().find(|item| !other.contains(item)).map_or(String::new(), |item| utf16_prefix(item, 300));
    Ok(format!("committed: {} | generated: {}", only(&left, &right), only(&right, &left)))
}
