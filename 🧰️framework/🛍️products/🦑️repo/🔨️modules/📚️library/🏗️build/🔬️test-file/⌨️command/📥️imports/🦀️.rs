//! 📥️ Identifies runners from static JavaScript and TypeScript import declarations.

use super::POLICY;
use semio_framework_schema_validator::PatternMatcher;
use std::sync::LazyLock;

struct RunnerImports {
    id: &'static str,
    markers: Vec<&'static str>,
    pattern: PatternMatcher,
}

static RUNNERS: LazyLock<Option<Vec<RunnerImports>>> = LazyLock::new(|| {
    let mut runners = Vec::new();
    for row in POLICY["runners"].as_array()? {
        let expressions = row["imports"].as_array()?.iter().map(|value| value.as_str()).collect::<Option<Vec<_>>>()?;
        if expressions.is_empty() {
            continue;
        }
        let markers = match row["markers"].as_array() {
            Some(values) => values.iter().map(|value| value.as_str()).collect::<Option<Vec<_>>>()?,
            None => vec![""],
        };
        runners.push(RunnerImports { id: row["id"].as_str()?, markers, pattern: PatternMatcher::compile(&expressions.join("|")).ok()? });
    }
    Some(runners)
});

fn comment(bytes: &[u8], at: usize) -> Option<usize> {
    let tail = bytes.get(at..)?;
    if tail.starts_with(b"//") {
        return Some(tail.iter().position(|byte| *byte == b'\n').map_or(bytes.len(), |n| at + n));
    }
    tail.starts_with(b"/*").then(|| tail[2..].windows(2).position(|pair| pair == b"*/").map_or(bytes.len(), |n| at + n + 4))
}

fn trivia(text: &str, mut at: usize) -> usize {
    while let Some(&byte) = text.as_bytes().get(at) {
        if let Some(end) = comment(text.as_bytes(), at) {
            at = end;
            continue;
        }
        if byte.is_ascii_whitespace() || byte == 11 {
            at += 1;
            continue;
        }
        if byte >= 128 {
            let space = text.get(at..).and_then(|tail| tail.chars().next()).filter(|ch| *ch == '\u{feff}' || ch.is_whitespace() && *ch != '\u{85}');
            if let Some(ch) = space {
                at += ch.len_utf8();
                continue;
            }
        }
        break;
    }
    at
}

fn quoted(bytes: &[u8], start: usize) -> usize {
    let mut end = start + 1;
    while let Some(&byte) = bytes.get(end) {
        if byte == bytes[start] || byte == b'\n' {
            break;
        }
        end += if byte == b'\\' { 2 } else { 1 };
    }
    end
}

fn template(bytes: &[u8], mut at: usize) -> usize {
    at += 1;
    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'`' => return at + 1,
            b'\\' => at += 2,
            b'$' if bytes.get(at + 1) == Some(&b'{') => {
                let mut depth = 1;
                at += 2;
                while depth > 0 && at < bytes.len() {
                    match bytes[at] {
                        b'{' => depth += 1,
                        b'}' => depth -= 1,
                        _ => {}
                    }
                    at += 1;
                }
            }
            _ => at += 1,
        }
    }
    at
}

fn declaration(text: &str, start: usize) -> (usize, Option<&str>) {
    let bytes = text.as_bytes();
    let mut at = trivia(text, start + 6);
    if matches!(bytes.get(at), Some(b'(' | b'.')) {
        return (at, None);
    }
    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'\'' | b'"' => {
                let end = quoted(bytes, at);
                return (end, (bytes.get(end) == Some(&byte)).then(|| &text[start..=end]));
            }
            b';' | b'`' => break,
            _ => at = trivia(text, at).max(at + 1),
        }
    }
    (at, None)
}

fn identifier(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$')
}

pub(super) fn imported(text: &str, cancelled: &dyn Fn() -> bool) -> Option<&'static str> {
    let runners = RUNNERS.as_ref()?;
    if cancelled() {
        return None;
    }
    if !runners.iter().any(|runner| runner.markers.iter().any(|marker| text.contains(marker) || marker.contains([';', '\n']))) {
        return Some("none");
    }
    let bytes = text.as_bytes();
    let mut at = 0;
    let mut statements = String::new();
    let mut budget = bytes.len().saturating_mul(2);
    while at < bytes.len() {
        if cancelled() {
            return None;
        }
        match bytes[at] {
            b'/' => at = comment(bytes, at).unwrap_or(at + 1),
            b'\'' | b'"' => at = quoted(bytes, at) + 1,
            b'`' => at = template(bytes, at),
            b'i' if bytes[at..].starts_with(b"import") && !at.checked_sub(1).is_some_and(|i| identifier(bytes[i]) || bytes[i] == b'.') && !bytes.get(at + 6).is_some_and(|byte| identifier(*byte)) => {
                let (end, statement) = declaration(text, at);
                budget = budget.checked_sub(end - at)?;
                if let Some(statement) = statement {
                    if statements.len() + statement.len() + 2 > 8192 {
                        return None;
                    }
                    if !statements.is_empty() {
                        statements.push_str(";\n");
                    }
                    statements.push_str(statement);
                }
                at += 6;
            }
            _ => at += 1,
        }
    }
    let mut selected = "none";
    for runner in runners {
        if cancelled() {
            return None;
        }
        if runner.markers.iter().any(|marker| statements.contains(marker)) && runner.pattern.is_match_with_cancellation(&statements, cancelled)? {
            if selected != "none" {
                return Some("both");
            }
            selected = runner.id;
        }
    }
    Some(selected)
}
