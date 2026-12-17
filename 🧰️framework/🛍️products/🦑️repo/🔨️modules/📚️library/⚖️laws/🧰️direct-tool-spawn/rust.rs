//! 🔍️ Registered Rust process observations from source tokens and authored command rules.

use super::{
    classify,
    ecma::{literal, shell_body},
    ensure_open, excerpt,
    registry::RegistryRules,
    shell, whitespace, Cancelled, Form, Runtime, Scope, Spawn,
};
use semio_framework_rust_syntax::tokens::{self, Kind};
#[path = "../rust_spawn_source.rs"]
mod rust_source;
use rust_source::{declarations, single_argument, Source};

fn first_literal(text: &str) -> Option<&str> {
    let start = text.find(['"', '\''])?;
    if text[..start].contains('(') {
        return None;
    }
    let quote = text.as_bytes()[start];
    let mut escaped = false;
    for (offset, part) in text.as_bytes()[start + 1..].iter().enumerate() {
        if *part == quote && !escaped {
            return literal(&text[start..start + offset + 2]);
        }
        escaped = *part == b'\\' && !escaped;
    }
    None
}

/// 🔎️ Observes authored Rust Command::new call candidates, including macro token bodies.
pub fn scan<'a>(path: &'a str, text: &str, registry: &RegistryRules<'a>, runtime: Runtime<'_>, cancelled: &dyn Fn() -> bool) -> Result<Vec<Spawn<'a>>, Cancelled> {
    ensure_open(cancelled)?;
    if !registry.scan_path(path, "rust") {
        return Ok(Vec::new());
    }
    let tokens = tokens::tokens(text);
    let source = Source::new(text, &tokens, cancelled).ok_or(Cancelled)?;
    let pairs = tokens::token_pairs(&tokens);
    let aliases = declarations(&source, &tokens, cancelled).ok_or(Cancelled)?;
    let test_at = text.find("#[cfg(test)]");
    let file_scope = registry.scope(path);
    let mut sites = Vec::new();
    for (at, window) in tokens.windows(4).enumerate() {
        ensure_open(cancelled)?;
        let [command, separator, method, opening] = [&window[0], &window[1], &window[2], &window[3]];
        if command.kind != Kind::Identifier || command.text != "Command" || separator.text != "::" || method.text != "new" || opening.text != "(" || &text[command.byte_start..method.byte_end] != "Command::new" {
            continue;
        }
        let Some(close) = single_argument(&tokens, &pairs, at + 3) else { continue };
        let closing = &tokens[close];
        let expression = source.masked(opening.byte_end, closing.byte_start);
        let expression = expression.trim_matches(whitespace);
        let value = expression.strip_prefix('&').unwrap_or(expression);
        let value = value.strip_suffix(".to_string()").or_else(|| value.strip_suffix(".as_str()")).unwrap_or(value);
        let command_name = literal(value).or_else(|| registry.self_expression(value).then_some(runtime.executable)).or_else(|| aliases.get(value).and_then(|right| if registry.self_expression(right.trim_matches(whitespace)) { Some(runtime.executable) } else { first_literal(right) }));
        let Some(command_name) = command_name else { continue };
        let scope = if test_at.is_some_and(|marker| command.byte_start >= marker) { Scope::Test } else { file_scope };
        let mut add = |tool, form, argument| sites.push(Spawn { path, line: command.line, callee: "Command::new".into(), form, tool, argument, scope });
        if registry.shell_wrapper(command_name.rsplit(['/', '\\']).next().unwrap_or(command_name)) {
            let rest_end = text[closing.byte_start..].char_indices().nth(400).map_or(text.len(), |(at, _)| closing.byte_start + at);
            let rest = excerpt(&source.masked(closing.byte_start, rest_end), 400);
            if let Some(body) = shell_body(&rest, cancelled)? {
                let next = body.split(whitespace).filter(|word| !word.is_empty()).nth(1);
                for word in shell::commands(&body) {
                    ensure_open(cancelled)?;
                    if let Some(tool) = classify(registry, &runtime, word, next) {
                        add(tool, Form::Shell, excerpt(&body, 80));
                    }
                }
                continue;
            }
        }
        if let Some(tool) = classify(registry, &runtime, command_name, None) {
            add(tool, Form::Spawn, excerpt(expression, 80));
        }
    }
    Ok(sites)
}
