//! 🧵️ Source spellings and shell words shared by the process-spawn laws.

use semio_framework_ecma_syntax::program::{self, Kind};

pub(super) fn whitespace(part: char) -> bool {
    matches!(part, '\t'..='\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
        | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

pub(super) fn literal(text: &str) -> Option<&str> {
    let quote = text.chars().next()?;
    if !matches!(quote, '\'' | '"' | '\x60') {
        return None;
    }
    let body = text.strip_prefix(quote)?.strip_suffix(quote)?;
    if quote == '\x60' {
        return (!body.contains(['\x60', '$'])).then_some(body);
    }
    let mut parts = body.chars();
    while let Some(part) = parts.next() {
        if part == quote || part == '\n' {
            return None;
        }
        if part == '\\' && parts.next().is_none_or(|next| matches!(next, '\r' | '\n' | '\u{2028}' | '\u{2029}')) {
            return None;
        }
    }
    Some(body)
}

pub(super) fn shell_body(rest: &str, cancelled: &dyn Fn() -> bool) -> Option<Option<String>> {
    let tokens = program::tokens(rest, cancelled)?;
    Some(tokens.windows(3).find_map(|window| {
        let flag = literal(&window[0].text)?;
        if window[0].kind != Kind::String || window[1].text != "," || !matches!(flag, "-c" | "-lc" | "/c" | "/k" | "-Command" | "-command") {
            return None;
        }
        if window[2].kind == Kind::Template {
            return window[2].text.strip_prefix('\x60')?.strip_suffix('\x60').map(str::to_owned);
        }
        literal(&window[2].text).map(str::to_owned)
    }))
}

fn wrapper(word: &str) -> bool {
    matches!(word, "sudo" | "exec" | "env" | "time" | "nice" | "command" | "nohup" | "xargs" | "then" | "do" | "else" | "!")
}

fn assignment(word: &str) -> bool {
    let Some((key, _)) = word.split_once('=') else { return false };
    let mut chars = key.chars();
    chars.next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_') && chars.all(word_char)
}

fn segments(mut rest: Option<&str>) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        let line = rest.take()?;
        for (index, part) in line.char_indices() {
            let suffix = &line[index..];
            let width = match part {
                '&' if suffix.starts_with("&&") => 2,
                '$' if suffix.starts_with("$(") => 2,
                ';' | '|' | '\x60' | '(' | ')' | '\n' => 1,
                _ => continue,
            };
            rest = Some(&suffix[width..]);
            return Some(&line[..index]);
        }
        Some(line)
    })
}

pub(super) fn commands(body: &str) -> impl Iterator<Item = &str> {
    segments(Some(body)).filter_map(|segment| {
        let words: Vec<_> = segment.split(whitespace).filter(|word| !word.is_empty()).collect();
        let mut at = 0;
        while let Some(&word) = words.get(at) {
            if wrapper(word) || assignment(word) {
                at += 1;
            } else if word.starts_with('-') && at > 0 && (wrapper(words[at - 1]) || at > 1 && words[at - 2] == "nice") {
                at += if word == "-n" && words[at - 1] == "nice" { 2 } else { 1 };
            } else {
                let word = word.strip_prefix(['\'', '"']).unwrap_or(word);
                let word = word.strip_suffix(['\'', '"']).unwrap_or(word);
                return Some(word.strip_prefix("./").filter(|tail| !tail.contains('/')).unwrap_or(word));
            }
        }
        None
    })
}

pub(super) fn word_char(part: char) -> bool {
    part.is_ascii_alphanumeric() || part == '_'
}

pub(super) fn shell_literal(expression: &str) -> Option<&str> {
    literal(expression).or_else(|| {
        let body = expression.strip_prefix('`')?;
        body.split_once("${").map(|(command, _)| command).or_else(|| body.strip_suffix('`'))
    })
}
