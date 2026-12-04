//! 🧩️ Reads module and include edges from the owned Rust token stream.

use semio_framework_rust_syntax::tokens::{string_value, token_pairs, tokens, Kind, Token};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Condition { Always, Unknown, Never }

impl Condition {
    pub(super) fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Never, _) | (_, Self::Never) => Self::Never,
            (Self::Unknown, _) | (_, Self::Unknown) => Self::Unknown,
            _ => Self::Always,
        }
    }

    fn negate(self) -> Self {
        match self { Self::Always => Self::Never, Self::Unknown => Self::Unknown, Self::Never => Self::Always }
    }
}

pub(super) struct Edge {
    pub(super) condition: Condition,
    pub(super) test_only: bool,
    pub(super) paths: Vec<String>,
    pub(super) conventional: bool,
    pub(super) include: bool,
    pub(super) name: String,
    pub(super) body: Option<Vec<Edge>>,
}

fn string(token: &Token<'_>) -> Option<String> {
    (token.kind == Kind::String && !token.text.starts_with('b')).then(|| string_value(token)).flatten()
}

fn predicate(input: &[Token<'_>], at: &mut usize, test: bool, depth: u8) -> Option<Condition> {
    use Condition::*;
    if depth > 24 { return None; }
    let name = input.get(*at)?.text;
    *at += 1;
    if input.get(*at).is_some_and(|token| token.text == "=") {
        let value = string(input.get(*at + 1)?)?;
        *at += 2;
        return Some(if name == "target_arch" && value == "wasm32" { Never } else { Unknown });
    }
    if input.get(*at).is_some_and(|token| token.text == "(") {
        *at += 1;
        let mut result = if name == "all" { Always } else { Never };
        let mut count = 0;
        while input.get(*at)?.text != ")" {
            let value = predicate(input, at, test, depth + 1)?;
            result = match name {
                "all" => result.and(value),
                "any" => result.negate().and(value.negate()).negate(),
                "not" => value.negate(),
                _ => Unknown,
            };
            count += 1;
            if input.get(*at)?.text != "," { break; }
            *at += 1;
        }
        if input.get(*at)?.text != ")" { return None; }
        *at += 1;
        return (name != "not" || count == 1).then_some(result);
    }
    Some(match name { "test" if test => Always, "test" => Never, _ => Unknown })
}

fn conditional(input: &[Token<'_>], test: bool) -> Condition {
    let Some(input) = input.get(2..input.len().saturating_sub(1)) else { return Condition::Unknown };
    let mut at = 0;
    match predicate(input, &mut at, test, 0) {
        Some(value) if at == input.len() => value,
        _ => Condition::Unknown,
    }
}

fn body(input: &[Token<'_>], pairs: &[Option<usize>], mut at: usize, end: usize, depth: u8, cancelled: &dyn Fn() -> bool) -> Option<Vec<Edge>> {
    if depth > 32 { return None; }
    let mut result = Vec::new();
    let mut condition = Condition::Always;
    let mut test_only = false;
    let mut paths = Vec::new();
    let mut conventional = true;
    while at < end {
        if cancelled() { return None; }
        let token = input[at].text;
        if token == "#" && input.get(at + 1).is_some_and(|token| token.text == "[") {
            let close = pairs[at + 1]?;
            let attr = &input[at + 2..close];
            match attr.first().map(|token| token.text) {
                Some("cfg") => {
                    condition = condition.and(conditional(attr, true));
                    test_only |= conditional(attr, false) == Condition::Never;
                }
                Some("cfg_attr") => {
                    condition = condition.and(Condition::Unknown);
                    for part in attr.windows(3).filter(|part| part[0].text == "path" && part[1].text == "=") {
                        paths.push(string(&part[2])?);
                    }
                }
                Some("path") if attr.len() == 3 && attr[1].text == "=" => {
                    paths.push(string(&attr[2])?);
                    conventional = false;
                }
                _ => {}
            }
            at = close + 1;
            continue;
        }
        if token == "pub" {
            at += 1;
            if input.get(at).is_some_and(|token| token.text == "(") { at = pairs[at]? + 1; }
            continue;
        }
        if token == "mod" && input.get(at + 1).is_some_and(|name| name.kind == Kind::Identifier) {
            let name = input[at + 1].text.trim_start_matches("r#").to_owned();
            let marker = input.get(at + 2)?.text;
            if matches!(marker, ";" | "{") {
                let mut next = at + 3;
                let children = if marker == "{" {
                    let close = pairs[at + 2]?;
                    let children = body(input, pairs, next, close, depth + 1, cancelled)?;
                    next = close + 1;
                    Some(children)
                } else { None };
                result.push(Edge { condition, test_only, paths: std::mem::take(&mut paths), conventional, include: false, name, body: children });
                at = next;
                condition = Condition::Always;
                test_only = false;
                conventional = true;
                continue;
            }
        }
        if token == "include" && input.get(at + 1).is_some_and(|token| token.text == "!") && input.get(at + 2).is_some_and(|token| matches!(token.text, "(" | "{" | "[")) {
            let close = pairs[at + 2]?;
            if close == at + 4 {
                if let Some(path) = string(&input[at + 3]) {
                    result.push(Edge { condition, test_only, paths: vec![path], conventional: false, include: true, name: String::new(), body: None });
                }
            }
            at = close + 1;
        } else {
            at = if matches!(token, "{" | "(" | "[") { pairs[at]? + 1 } else { at + 1 };
        }
        condition = Condition::Always;
        test_only = false;
        conventional = true;
        paths.clear();
    }
    Some(result)
}

pub(super) fn edges(source: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<Edge>> {
    if !source.contains("mod") && !source.contains("include") { return Some(Vec::new()); }
    if cancelled() { return None; }
    let input = tokens(source);
    if !input.windows(3).any(|part| {
        part[0].text == "mod" && part[1].kind == Kind::Identifier && matches!(part[2].text, ";" | "{")
            || part[0].text == "include" && part[1].text == "!" && matches!(part[2].text, "(" | "{" | "[")
    }) { return Some(Vec::new()); }
    let pairs = token_pairs(&input);
    body(&input, &pairs, 0, input.len(), 0, cancelled)
}
