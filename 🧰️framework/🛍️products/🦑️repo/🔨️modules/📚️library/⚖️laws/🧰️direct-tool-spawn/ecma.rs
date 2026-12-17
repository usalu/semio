//! 🔍️ Registered ECMAScript command spawns and literal tool-interface calls.

use super::{classify, ensure_open, excerpt, registry::RegistryRules, shell, utf16::array_command, whitespace, Call, Cancelled, Form, Runtime, Spawn};
use semio_framework_ecma_syntax::program::{self, Kind, Token};
use serde::Serialize;
use std::collections::HashMap;
use super::ecma_source::{argument, Source};
use super::source_text::shell_literal;

/// 📞️ A literal interface call preserves its raw source argument.
#[derive(Debug, Serialize)]
pub struct InterfaceCall<'a> {
    pub path: &'a str,
    pub line: usize,
    pub callee: &'static str,
    pub tool: String,
}

impl InterfaceCall<'_> {
    /// 🧾️ Borrows the call for registry consultation.
    pub fn call(&self) -> Call<'_> {
        Call { path: self.path, line: self.line, callee: self.callee, tool: &self.tool }
    }
}

/// 📋️ The selected spawn and interface observations for one ECMAScript source.
#[derive(Debug, Default, Serialize)]
pub struct Scan<'a> {
    pub sites: Vec<Spawn<'a>>,
    pub calls: Vec<InterfaceCall<'a>>,
}

fn name(text: &str) -> bool {
    let mut bytes = text.bytes();
    bytes.next().is_some_and(|first| first.is_ascii_alphabetic() || matches!(first, b'_' | b'$')) && bytes.all(|part| part.is_ascii_alphanumeric() || matches!(part, b'_' | b'$'))
}

fn aliases<'a>(source: &Source, tokens: &'a [Token], registry: &RegistryRules<'_>, runtime: &Runtime<'_>, cancelled: &dyn Fn() -> bool) -> Result<HashMap<&'a str, Option<String>>, Cancelled> {
    let mut found = HashMap::new();
    for (at, window) in tokens.windows(3).enumerate() {
        ensure_open(cancelled)?;
        if !matches!(window[0].text.as_str(), "const" | "let" | "var") || !name(&window[1].text) {
            continue;
        }
        let identifier = window[1].text.as_str();
        let equals = match window[2].text.as_str() {
            "=" => Some(at + 2),
            ":" => tokens.iter().enumerate().skip(at + 3).find(|(_, token)| token.text == "=" || token.text == ";" || token.kind == Kind::Eof).and_then(|(index, token)| (token.text == "=").then_some(index)),
            _ => None,
        };
        let Some(equals) = equals else { continue };
        found.entry(identifier).or_insert_with(|| {
            let start = tokens[equals + 1].start;
            let width = source.chars[start..].iter().take_while(|part| **part != ';' && **part != '\n').count();
            let right = source.masked(start, start + width);
            if registry.self_expression(right.trim_matches(whitespace)) {
                return Some(runtime.executable.to_owned());
            }
            for token in &tokens[equals + 1..] {
                if token.end > start + width || token.text == "(" {
                    break;
                }
                if token.kind == Kind::String {
                    return literal(&token.text).map(str::to_owned);
                }
            }
            None
        });
    }
    Ok(found)
}

pub(super) fn following(rest: &str) -> Option<&str> {
    let mut text = rest.trim_start_matches(whitespace);
    for marker in [',', '[', '&', '['] {
        if let Some(tail) = text.strip_prefix(marker) {
            text = tail.trim_start_matches(whitespace);
        }
    }
    let quote = text.chars().next()?;
    if !matches!(quote, '"' | '\'' | '\x60') {
        return None;
    }
    let tail = &text[quote.len_utf8()..];
    let (value, ending) = tail.split_at(tail.find(['"', '\'', '\x60'])?);
    ending.starts_with(quote).then_some(value)
}

pub(super) use super::source_text::literal;

pub(super) fn shell_body(rest: &str, cancelled: &dyn Fn() -> bool) -> Result<Option<String>, Cancelled> {
    super::source_text::shell_body(rest, cancelled).ok_or(Cancelled)
}

struct Observations<'a> {
    sites: Vec<(usize, usize, Spawn<'a>)>,
    calls: Vec<(usize, InterfaceCall<'a>)>,
}

fn payload<'a>(registry: &RegistryRules<'a>, runtime: &Runtime<'_>, body: &str, add: &mut impl FnMut(&'a str, Form, String)) {
    let next = body.split(whitespace).filter(|word| !word.is_empty()).nth(1);
    for word in shell::commands(body) {
        if let Some(tool) = classify(registry, runtime, word, next) {
            add(tool, Form::Shell, excerpt(body, 80));
        }
    }
}

fn joined_bun(tokens: &[Token], at: usize) -> bool {
    at >= 2 && tokens[at - 2].text == "Bun" && tokens[at - 1].text == "."
        && tokens[at - 2].end == tokens[at - 1].start && tokens[at - 1].end == tokens[at].start
}

fn scan_tokens<'a>(path: &'a str, source: &Source, tokens: &[Token], aliases: &HashMap<&str, Option<String>>, registry: &RegistryRules<'a>, runtime: &Runtime<'_>, output: &mut Observations<'a>, cancelled: &dyn Fn() -> bool) -> Result<(), Cancelled> {
    let scope = registry.scope(path);
    for (at, window) in tokens.windows(2).enumerate() {
        ensure_open(cancelled)?;
        if window[0].kind != Kind::Identifier {
            continue;
        }
        let name = window[0].text.as_str();
        let offset = window[0].start;
        let line = source.line(offset);
        let template = name == "$" && window[1].kind == Kind::Template && window[0].end == window[1].start;
        if !template && window[1].text != "(" {
            continue;
        }
        if matches!(name, "runToolV1" | "runToolSyncV1") {
            let (expression, _) = argument(source, tokens, at + 1);
            if let Some(tool) = literal(&expression) {
                let callee = if name == "runToolV1" { "runToolV1" } else { "runToolSyncV1" };
                output.calls.push((offset, InterfaceCall { path, line, callee, tool: tool.to_owned() }));
            }
            continue;
        }
        let qualified = match (name, joined_bun(tokens, at)) {
            ("spawn", true) => Some("Bun.spawn"),
            ("spawnSync", true) => Some("Bun.spawnSync"),
            _ => None,
        };
        for (rank, callee, shape) in std::iter::once(name).chain(qualified).filter_map(|name| registry.ecma_callee(name)) {
            let mut add = |tool, form, argument| output.sites.push((rank, offset, Spawn { path, line, callee: callee.into(), form, tool, argument, scope }));
            if shape == "template" {
                if template {
                    let body = &window[1].text[1..];
                    payload(registry, runtime, body.split('`').next().unwrap_or(body), &mut add);
                }
                continue;
            }
            let (first, end) = argument(source, tokens, at + 1);
            if shape == "shell-string" {
                if let Some(body) = shell_literal(&first) {
                    payload(registry, runtime, body, &mut add);
                }
                continue;
            }
            let (expression, rest) = if shape == "array" {
                let Some(command) = array_command(&first, cancelled)? else { continue };
                command
            } else {
                (first, excerpt(&source.masked(end, end.saturating_add(400)), 400))
            };
            let expression_value = expression.strip_prefix('&').unwrap_or(&expression);
            let expression_value = expression_value.strip_suffix(".to_string()").or_else(|| expression_value.strip_suffix(".as_str()")).unwrap_or(expression_value);
            let command = literal(expression_value).or_else(|| registry.self_expression(expression_value).then_some(runtime.executable)).or_else(|| aliases.get(expression_value).and_then(Option::as_deref));
            let Some(command) = command else { continue };
            if registry.shell_wrapper(command.rsplit(['/', '\\']).next().unwrap_or(command)) {
                if let Some(body) = shell_body(&rest, cancelled)? {
                    payload(registry, runtime, &body, &mut add);
                    continue;
                }
            }
            if let Some(tool) = classify(registry, runtime, command, following(&rest)) {
                add(tool, Form::Spawn, excerpt(&expression, 80));
            }
        }
    }
    Ok(())
}

/// 🔍️ Scans authored ECMAScript spawn shapes and literal interface calls with the repo tokenizer.
pub fn scan<'a>(path: &'a str, text: &str, registry: &RegistryRules<'a>, runtime: Runtime<'_>, cancelled: &dyn Fn() -> bool) -> Result<Scan<'a>, Cancelled> {
    ensure_open(cancelled)?;
    if !registry.scan_path(path, "ts") {
        return Ok(Scan::default());
    }
    let tokens = program::tokens(text, cancelled).ok_or(Cancelled)?;
    let source = Source::new(text, &tokens, cancelled)?;
    let aliases = aliases(&source, &tokens, registry, &runtime, cancelled)?;
    let mut output = Observations { sites: Vec::new(), calls: Vec::new() };
    scan_tokens(path, &source, &tokens, &aliases, registry, &runtime, &mut output, cancelled)?;
    for token in tokens.iter().filter(|token| token.kind == Kind::Regex) {
        let Some((body, _)) = token.text.get(1..).and_then(|part| part.rsplit_once('/')) else { continue };
        let mut inner = program::tokens(body, cancelled).ok_or(Cancelled)?;
        for part in &mut inner {
            part.start += token.start + 1;
            part.end += token.start + 1;
        }
        scan_tokens(path, &source, &inner, &aliases, registry, &runtime, &mut output, cancelled)?;
    }
    output.sites.sort_by_key(|(rank, offset, _)| (*rank, *offset));
    output.calls.sort_by_key(|(offset, _)| *offset);
    Ok(Scan { sites: output.sites.into_iter().map(|(_, _, site)| site).collect(), calls: output.calls.into_iter().map(|(_, call)| call).collect() })
}
