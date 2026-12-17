//! 🟨️ ECMAScript process call and argument spans shared by the process-spawn laws.

use super::{ensure_open, whitespace, Cancelled};
use semio_framework_ecma_syntax::program::Token;

pub(super) struct Source {
    pub(super) chars: Vec<char>,
    comments: Vec<bool>,
    lines: Vec<usize>,
}

impl Source {
    pub(super) fn new(text: &str, tokens: &[Token], cancelled: &dyn Fn() -> bool) -> Result<Self, Cancelled> {
        let chars: Vec<_> = text.chars().collect();
        let mut comments = vec![false; chars.len()];
        let mut previous = 0;
        for token in tokens {
            ensure_open(cancelled)?;
            let mut at = previous;
            let gap = token.start;
            while at < gap {
                let start = at;
                if chars[at..gap].starts_with(&['/', '/']) {
                    at += 2;
                    while at < gap && chars[at] != '\n' {
                        at += 1;
                    }
                } else if chars[at..gap].starts_with(&['/', '*']) {
                    at += 2;
                    while at < gap && !chars[at..gap].starts_with(&['*', '/']) {
                        at += 1;
                    }
                    at = (at + 2).min(gap);
                } else {
                    at += 1;
                    continue;
                }
                comments[start..at].fill(true);
            }
            previous = token.end;
        }
        let lines = chars.iter().enumerate().filter_map(|(at, part)| (*part == '\n').then_some(at)).collect();
        Ok(Self { chars, comments, lines })
    }

    pub(super) fn masked(&self, start: usize, end: usize) -> String {
        let mut result = String::new();
        for at in start..end.min(self.chars.len()) {
            let part = self.chars[at];
            if self.comments[at] && part != '\n' {
                result.extend(std::iter::repeat_n(' ', part.len_utf16()));
            } else {
                result.push(part);
            }
        }
        result
    }

    pub(super) fn line(&self, at: usize) -> usize {
        self.lines.partition_point(|offset| *offset < at) + 1
    }
}

pub(super) fn argument(source: &Source, tokens: &[Token], open: usize) -> (String, usize) {
    let mut depth = 0usize;
    for token in &tokens[open + 1..] {
        match token.text.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" if depth > 0 => depth -= 1,
            ")" | "]" | "}" | "," | "" if depth == 0 => {
                return (source.masked(tokens[open].end, token.start).trim_matches(whitespace).to_owned(), token.start);
            }
            _ => {}
        }
    }
    (source.masked(tokens[open].end, source.chars.len()).trim_matches(whitespace).to_owned(), source.chars.len())
}
