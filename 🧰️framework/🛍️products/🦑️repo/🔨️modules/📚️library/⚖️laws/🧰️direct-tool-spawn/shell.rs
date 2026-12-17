//! 🐚️ Registered tool observations from shell command lines and embedded shell payloads.

use super::{classify, ensure_open, excerpt, registry::RegistryRules, whitespace, Cancelled, Form, Runtime, Spawn};

pub(super) use super::source_text::commands;
use super::source_text::word_char;

fn line_terminator(part: char) -> bool {
    matches!(part, '\r' | '\n' | '\u{2028}' | '\u{2029}')
}

fn without_comment(line: &str) -> &str {
    let last_terminator = line.rfind(line_terminator);
    for (index, _) in line.match_indices('#') {
        if last_terminator.is_none_or(|last| index > last) && (index == 0 || line[..index].chars().next_back().is_some_and(whitespace)) {
            return &line[..index];
        }
    }
    line
}

fn leading<'a>(line: &'a str, words: &[&str]) -> Option<&'a str> {
    words.iter().find_map(|word| line.strip_prefix(word).filter(|tail| tail.starts_with(whitespace)).map(|tail| tail.trim_start_matches(whitespace)))
}

fn batch_comment(line: &str) -> bool {
    let token = if line.starts_with("::") { Some(2) } else { line.get(..3).filter(|head| head.eq_ignore_ascii_case("rem")).map(|_| 3) };
    token.is_some_and(|at| line[at..].starts_with(whitespace) && !line[at..].trim_start_matches(whitespace).chars().any(line_terminator))
}

fn then_command(line: &str) -> bool {
    for (start, _) in line.match_indices("then") {
        let tail = &line[start + 4..];
        if line[..start].chars().next_back().is_some_and(word_char) || tail.starts_with(word_char) {
            continue;
        }
        let mut after_word = false;
        for part in tail.chars() {
            if after_word && whitespace(part) {
                return true;
            }
            if line_terminator(part) {
                break;
            }
            after_word = word_char(part);
        }
    }
    false
}

fn ignored(line: &str) -> bool {
    if line.is_empty() || batch_comment(line) {
        return true;
    }
    if ["echo", "printf", "Write-Host", "Write-Output", "log", "die", "warn"].iter().any(|word| line.strip_prefix(word).is_some_and(|tail| !tail.starts_with(word_char))) {
        return true;
    }
    let Some(operand) = leading(line, &["if", "elif"]) else { return false };
    let operand = leading(operand, &["!"]).unwrap_or(operand);
    let lookup = operand.starts_with('[') || ["test", "type", "which"].iter().any(|word| operand.starts_with(word)) || leading(operand, &["command"]).is_some_and(|tail| tail.starts_with("-v"));
    lookup && !then_command(line)
}

/// 🔎️ Observes registered shell command lines with the authored source and scope policy.
pub fn scan<'a>(path: &'a str, text: &str, registry: &RegistryRules<'a>, runtime: Runtime<'_>, cancelled: &dyn Fn() -> bool) -> Result<Vec<Spawn<'a>>, Cancelled> {
    ensure_open(cancelled)?;
    if !registry.scan_path(path, "shell") {
        return Ok(Vec::new());
    }
    let scope = registry.scope(path);
    let mut sites = Vec::new();
    for (index, raw) in text.split_inclusive('\n').enumerate() {
        ensure_open(cancelled)?;
        let raw = raw.strip_suffix('\n').map_or(raw, |line| line.strip_suffix('\r').unwrap_or(line));
        let body = without_comment(raw).trim_matches(whitespace);
        if ignored(body) {
            continue;
        }
        let next = body.split(whitespace).filter(|part| !part.is_empty()).nth(1);
        let source = leading(body, &["if", "elif", "while", "until"]).unwrap_or(body);
        let argument = excerpt(body, 80);
        for word in commands(source) {
            ensure_open(cancelled)?;
            if word.chars().next().is_some_and(|part| part.is_ascii_alphabetic() || matches!(part, 'ſ' | 'K')) {
                if let Some(tool) = classify(registry, &runtime, word, next) {
                    sites.push(Spawn { path, line: index + 1, callee: "shell".into(), form: Form::Shell, tool, argument: argument.clone(), scope });
                }
            }
        }
    }
    Ok(sites)
}
