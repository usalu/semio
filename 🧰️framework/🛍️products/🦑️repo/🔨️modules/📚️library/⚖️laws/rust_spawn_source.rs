//! 🦀️ Rust token spans and argument boundaries shared by the process-spawn laws.

use semio_framework_rust_syntax::tokens::Token;
use super::whitespace;
use std::collections::HashMap;

pub(super) struct Source<'a> {
    pub(super) text: &'a str,
    comments: Vec<bool>,
}

impl<'a> Source<'a> {
    pub(super) fn new(text: &'a str, tokens: &[Token<'_>], cancelled: &dyn Fn() -> bool) -> Option<Self> {
        let bytes = text.as_bytes();
        let mut comments = vec![false; bytes.len()];
        let mut previous = 0;
        for end in tokens.iter().map(|token| (token.byte_start, token.byte_end)).chain([(bytes.len(), bytes.len())]) {
            if cancelled() { return None; }
            let mut cursor = previous;
            let (limit, end) = end;
            while cursor < limit {
                let start = cursor;
                if bytes[cursor..limit].starts_with(b"//") {
                    cursor = bytes[cursor..limit].iter().position(|byte| *byte == b'\n').map_or(limit, |width| cursor + width);
                } else if bytes[cursor..limit].starts_with(b"/*") {
                    cursor += 2;
                    let mut depth = 1;
                    while cursor < limit && depth > 0 {
                        if bytes[cursor..limit].starts_with(b"/*") {
                            cursor += 2;
                            depth += 1;
                        } else if bytes[cursor..limit].starts_with(b"*/") {
                            cursor += 2;
                            depth -= 1;
                        } else {
                            cursor += 1;
                        }
                    }
                } else {
                    cursor += 1;
                    continue;
                }
                comments[start..cursor].fill(true);
            }
            previous = end;
        }
        Some(Self { text, comments })
    }

    pub(super) fn masked(&self, start: usize, end: usize) -> String {
        let mut result = String::new();
        for (offset, part) in self.text[start..end].char_indices() {
            if part != '\n' && self.comments[start + offset] {
                result.extend(std::iter::repeat_n(' ', part.len_utf16()));
            } else {
                result.push(part);
            }
        }
        result
    }
}

pub(super) fn single_argument(tokens: &[Token<'_>], pairs: &[Option<usize>], open: usize) -> Option<usize> {
    let end = pairs[open]?;
    let mut at = open + 1;
    while at < end {
        if tokens[at].text == "," {
            return None;
        }
        at = if matches!(tokens[at].text, "(" | "{" | "[") { pairs[at]? + 1 } else { at + 1 };
    }
    Some(end)
}

fn name(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|part| part.is_ascii_alphabetic() || part == '_') && chars.all(|part| part.is_ascii_alphanumeric() || part == '_')
}

pub(super) fn declarations<'a>(source: &Source<'a>, tokens: &[Token<'a>], cancelled: &dyn Fn() -> bool) -> Option<HashMap<&'a str, String>> {
    let mut found = HashMap::new();
    for (start, token) in tokens.iter().enumerate() {
        if cancelled() { return None; }
        if !matches!(token.text, "const" | "static" | "let") {
            continue;
        }
        let mut rest = &tokens[start + 1..];
        if rest.first().is_some_and(|token| token.text == "mut") {
            rest = &rest[1..];
        }
        let [key, next, tail @ ..] = rest else { continue };
        if !name(key.text) {
            continue;
        }
        let equals = match next.text {
            "=" => Some(next),
            ":" => tail.iter().find(|token| matches!(token.text, "=" | ";")).filter(|token| token.text == "="),
            _ => None,
        };
        let Some(equals) = equals else { continue };
        found.entry(key.text).or_insert_with(|| {
            let tail = &source.text[equals.byte_end..];
            let after_space = tail.trim_start_matches(whitespace);
            let start = source.text.len() - after_space.len();
            let length = after_space.find([';', '\n']).unwrap_or(after_space.len());
            source.masked(start, start + length)
        });
    }
    Some(found)
}
