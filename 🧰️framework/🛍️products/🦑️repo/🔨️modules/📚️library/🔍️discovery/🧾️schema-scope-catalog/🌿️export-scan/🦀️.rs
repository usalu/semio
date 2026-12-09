//! 🌿️ Whether one non-JSON format leaf declares a named export, by the declaration keywords of that language: the exact scans of the TypeScript
//! regular expressions, written as direct text searches (every pattern embeds the literal export name, so only its occurrences are examined).
//! Rust list-delta macros are read from the compiler syntax tokens, so a name in a comment or a string is never a declaration.
//! @see ../../🧾️schema-scope-catalog/🟦️.ts (`schemaFormatDeclaresExport`, `rustMacroDeclaredNames`)

use semio_framework_repo_js_regex::Regex;
use semio_framework_rust_syntax::tokens::{token_pairs, tokens, Kind};
use std::cell::OnceCell;
use std::collections::HashSet;

const DELTA_MACROS: [&str; 3] = ["list_delta", "plain_list_delta", "row_patch"];
const DELTA_MEMBERS: [&str; 4] = ["removal", "insertion", "relocation", "modification"];

const RUST: &str = "🦀️rust";
const TYPESCRIPT: &str = "🟦️typescript";

fn keywords(format_id: &str) -> Option<&'static [&'static str]> {
    match format_id {
        "🦀️rust" => Some(&["struct", "enum", "type", "trait", "fn"]),
        "🟦️typescript" => Some(&["interface", "type", "class", "enum", "const", "function"]),
        "🔗️graphql" => Some(&["type", "input", "enum", "union", "scalar", "interface"]),
        "🛰️protobuf" => Some(&["message", "enum", "service"]),
        _ => None,
    }
}

fn is_word(byte: u8) -> bool { byte.is_ascii_alphanumeric() || byte == b'_' }

fn is_space(character: char) -> bool { matches!(character, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}') }

fn word_before(text: &str, at: usize) -> bool { at > 0 && is_word(text.as_bytes()[at - 1]) }

fn word_at(text: &str, at: usize) -> bool { text.as_bytes().get(at).is_some_and(|byte| is_word(*byte)) }

fn occurrences<'a>(text: &'a str, needle: &'a str) -> impl Iterator<Item = usize> + 'a {
    let mut from = 0;
    std::iter::from_fn(move || {
        let found = text.get(from..)?.find(needle)? + from;
        from = found + 1;
        Some(found)
    })
}

fn whole_word_in(text: &str, name: &str, from: usize, to: usize) -> bool {
    occurrences(&text[from..to], name).any(|relative| {
        let at = from + relative;
        !word_before(text, at) && !word_at(text, at + name.len()) && at + name.len() <= to
    })
}

fn keyword_declaration(text: &str, words: &[&str], name: &str) -> bool {
    occurrences(text, name).any(|at| {
        if word_at(text, at + name.len()) { return false; }
        let before = &text[..at];
        let trimmed = before.trim_end_matches(is_space);
        if trimmed.len() == before.len() { return false; }
        words.iter().any(|word| trimmed.ends_with(word) && !word_before(trimmed, trimmed.len() - word.len()))
    })
}

fn after_space(text: &str, from: usize) -> usize { from + (text[from..].len() - text[from..].trim_start_matches(is_space).len()) }

fn public_use(text: &str, name: &str) -> bool {
    occurrences(text, "pub").any(|at| {
        if word_before(text, at) { return false; }
        let spaced = after_space(text, at + 3);
        if spaced == at + 3 || !text[spaced..].starts_with("use") || word_at(text, spaced + 3) { return false; }
        let from = spaced + 3;
        let to = text[from..].find(';').map_or(text.len(), |offset| from + offset);
        whole_word_in(text, name, from, to)
    })
}

fn braced_export(text: &str, name: &str) -> bool {
    occurrences(text, "export").any(|at| {
        if word_before(text, at) || word_at(text, at + 6) { return false; }
        let mut starts = vec![at + 6];
        let spaced = after_space(text, at + 6);
        if spaced > at + 6 && text[spaced..].starts_with("type") { starts.push(spaced + 4); }
        starts.into_iter().any(|start| {
            let brace = after_space(text, start);
            if !text[brace..].starts_with('{') { return false; }
            let from = brace + 1;
            text[from..].find('}').is_some_and(|offset| whole_word_in(text, name, from, from + offset))
        })
    })
}

fn delta_names(source: &str) -> HashSet<String> {
    let all = tokens(source);
    let pairs = token_pairs(&all);
    let mut names = HashSet::new();
    let mut index = 0;
    while index + 2 < all.len() {
        let head = &all[index];
        if head.kind == Kind::Identifier && DELTA_MACROS.contains(&head.text) && all[index + 1].text == "!" {
            if let Some(close) = pairs[index + 2].filter(|close| *close >= index + 2) {
                let mut headed = false;
                let mut at = index + 3;
                while at < close {
                    let token = &all[at];
                    let next = all.get(at + 1);
                    if token.text == "#" && next.is_some_and(|candidate| candidate.text == "[") {
                        at = pairs[at + 1].unwrap_or(at) + 1;
                        continue;
                    }
                    if token.kind == Kind::Identifier {
                        if !headed && token.text != "pub" && next.is_some_and(|candidate| candidate.text == "{" || candidate.text == "of") { headed = true; names.insert(token.text.to_owned()); }
                        if DELTA_MEMBERS.contains(&token.text) && next.is_some_and(|candidate| candidate.text == ":") {
                            if let Some(member) = all.get(at + 2).filter(|candidate| candidate.kind == Kind::Identifier) { names.insert(member.text.to_owned()); }
                        }
                    }
                    at += 1;
                }
            }
        }
        index += 1;
    }
    names
}

fn escape(name: &str) -> String {
    let mut out = String::new();
    for character in name.chars() {
        if "\\^$.*+?()[]{}|".contains(character) { out.push('\\'); }
        out.push(character);
    }
    out
}

fn by_pattern(format_id: &str, text: &str, name: &str, macros: &HashSet<String>) -> bool {
    let Some(words) = keywords(format_id) else { return false };
    let escaped = escape(name);
    let test = |pattern: String| Regex::new(&pattern, "u").is_ok_and(|expression| expression.is_match(text));
    if test(format!(r"\b(?:{})\s+{escaped}\b", words.join("|"))) { return true; }
    if format_id == RUST { return macros.contains(name) || test(format!(r"\bpub\s+use\b[^;]*\b{escaped}\b")); }
    format_id == TYPESCRIPT && (test(format!(r"\bparse{escaped}\b")) || test(format!(r"\bexport\b(?:\s+type)?\s*\{{[^}}]*\b{escaped}\b[^}}]*\}}")))
}

/// 📄️ One format leaf read once; its macro names are tokenized at most once.
pub struct Source {
    text: String,
    macros: OnceCell<HashSet<String>>,
}

impl Source {
    /// 📥️ Wraps the text of one leaf.
    pub fn new(text: String) -> Self { Self { text, macros: OnceCell::new() } }

    /// 🔬️ The same answer through the JavaScript-compatible regular expressions of the specification; the oracle the fast scanners are checked against.
    pub fn declares_by_regex(&self, format_id: &str, export_id: &str) -> bool {
        let macros = if format_id == RUST { delta_names(&self.text) } else { HashSet::new() };
        by_pattern(format_id, &self.text, export_id, &macros)
    }

    /// 🔎️ Whether the leaf declares `export_id` in the language `format_id`.
    pub fn declares(&self, format_id: &str, export_id: &str) -> bool {
        let Some(words) = keywords(format_id) else { return false };
        let text = self.text.as_str();
        if !export_id.bytes().all(is_word) {
            let macros = if format_id == RUST { self.macros.get_or_init(|| delta_names(text)).clone() } else { HashSet::new() };
            return by_pattern(format_id, text, export_id, &macros);
        }
        if !text.contains(export_id) { return false; }
        if keyword_declaration(text, words, export_id) { return true; }
        match format_id {
            RUST => self.macros.get_or_init(|| delta_names(text)).contains(export_id) || public_use(text, export_id),
            TYPESCRIPT => {
                let parser = format!("parse{export_id}");
                occurrences(text, &parser).any(|at| !word_before(text, at) && !word_at(text, at + parser.len())) || braced_export(text, export_id)
            }
            _ => false,
        }
    }
}
