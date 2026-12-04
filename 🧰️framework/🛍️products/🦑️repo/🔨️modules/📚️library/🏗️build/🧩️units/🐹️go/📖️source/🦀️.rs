//! 📖️ Observes module directives and the import headers of Go compilation inputs.

use super::{Context, POLICY};
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Module {
    pub path: String,
    pub version: String,
    pub requires: Vec<(String, String)>,
    pub replaces: Vec<(String, String, String)>,
}

fn unquote(text: &str) -> &str {
    text.strip_prefix('"').and_then(|part| part.strip_suffix('"'))
        .or_else(|| text.strip_prefix('`').and_then(|part| part.strip_suffix('`'))).unwrap_or(text)
}

pub(super) fn module(text: &str) -> Module {
    let mut module = Module::default();
    let mut block = None;
    for line in text.lines().map(|line| line.split("//").next().unwrap().trim()) {
        if line.is_empty() { continue; }
        if line == ")" && block.is_some() { block = None; continue; }
        let (directive, body) = if let Some(directive) = block { (directive, line) } else {
            if let Some(head) = line.strip_suffix('(') {
                let head = head.trim_end();
                if matches!(head, "require" | "replace" | "exclude" | "retract" | "tool" | "godebug" | "ignore") {
                    block = Some(head);
                    continue;
                }
            }
            let Some((directive, body)) = line.split_once(char::is_whitespace) else { continue; };
            (directive, body)
        };
        let fields: Vec<_> = body.split_whitespace().map(unquote).collect();
        match (directive, fields.as_slice()) {
            ("module", fields) => module.path = fields.first().copied().unwrap_or("").into(),
            ("go", fields) => module.version = fields.first().copied().unwrap_or("").into(),
            ("require", [path, version, ..]) => module.requires.push(((*path).into(), (*version).into())),
            ("replace", [from, ..]) => {
                if let Some(arrow) = fields.iter().position(|part| *part == "=>").filter(|position| *position > 0) {
                    if let [to, version, ..] = &fields[arrow+1..] {
                        if !to.is_empty() { module.replaces.push(((*from).into(), (*to).into(), (*version).into())); }
                    }
                }
            }
            _ => {}
        }
    }
    module
}

fn trivia(text: &str) -> &str {
    let mut text = text;
    loop {
        text = text.trim_start_matches(|character: char| character.is_whitespace() || character == '\u{feff}');
        if let Some(comment) = text.strip_prefix("//") { text = comment.split_once('\n').map_or("", |(_, rest)| rest); }
        else if let Some(comment) = text.strip_prefix("/*") { text = comment.split_once("*/").map_or("", |(_, rest)| rest); }
        else { return text; }
    }
}

fn identifier(character: char) -> bool { character == '_' || character.is_alphanumeric() }

fn keyword<'a>(text: &'a str, expected: &str) -> Option<&'a str> {
    text.strip_prefix(expected).filter(|rest| !rest.starts_with(identifier))
}

pub(super) fn package_name(text:&str)->Option<&str> {
    let rest=trivia(text).strip_prefix("package")?;
    if !rest.starts_with(char::is_whitespace) { return None; }
    let rest=rest.trim_start();
    if !rest.starts_with(|character:char|character=='_' || character.is_alphabetic()) { return None; }
    let end=rest.find(|character|!identifier(character)).unwrap_or(rest.len());
    Some(&rest[..end])
}

fn literal(text: &str) -> Option<(String, &str)> {
    if let Some(text) = text.strip_prefix('`') {
        return text.split_once('`').map(|(value, rest)| (value.to_owned(), rest));
    }
    let text = text.strip_prefix('"')?;
    let mut value = String::new();
    let mut characters = text.char_indices();
    while let Some((index, character)) = characters.next() {
        match character {
            '"' => return Some((value, &text[index+1..])),
            '\n' => return None,
            '\\' => value.push(match characters.next()?.1 { 'n' => '\n', 't' => '\t', value => value }),
            value_char => value.push(value_char),
        }
    }
    None
}

fn import(text: &str) -> Option<(String, &str)> {
    let mut text = trivia(text);
    if text.starts_with(['.', '_']) { text = &text[1..]; }
    else if text.starts_with(char::is_alphabetic) { text = text.trim_start_matches(identifier); }
    literal(trivia(text))
}

pub(super) struct FileFacts<'a> {
    pub package: &'a str,
    pub imports: BTreeSet<String>,
    pub permitted: bool,
    pub embeds: Vec<String>,
}

pub(super) fn file<'a>(text: &'a str, context: &Context) -> FileFacts<'a> {
    let mut remaining = trivia(text);
    let constraint = text[..text.len()-remaining.len()].lines().find_map(|line| {
        let directive = line.trim().strip_prefix("//go:build")?;
        (directive.starts_with(char::is_whitespace) && !directive.trim().is_empty()).then_some(directive.trim())
    });
    let permitted = constraint.is_none_or(|constraint| holds(constraint, context));
    let mut package = "";
    if let Some(rest) = keyword(remaining, "package") {
        remaining = trivia(rest);
        let after = remaining.trim_start_matches(identifier);
        package = &remaining[..remaining.len()-after.len()];
        remaining = after;
    }
    let mut imports = BTreeSet::new();
    while let Some(rest) = keyword(after_statements(remaining), "import") {
        remaining = trivia(rest);
        if let Some(rest) = remaining.strip_prefix('(') {
            remaining = rest;
            loop {
                remaining = after_statements(remaining);
                if let Some(after) = remaining.strip_prefix(')') { remaining = after; break; }
                if remaining.is_empty() { break; }
                if let Some((value, after)) = import(remaining) { imports.insert(value); remaining = after; }
                else {
                    let end = remaining.find(['\n', ')']).unwrap_or(remaining.len());
                    remaining = &remaining[end..];
                }
            }
        } else if let Some((value, after)) = import(remaining) {
            imports.insert(value);
            remaining = after;
        } else { break; }
    }
    let mut embeds = Vec::new();
    if imports.contains("embed") {
        for line in text.lines() {
            let Some(directive) = line.strip_prefix("//go:embed").filter(|rest| rest.starts_with([' ', '\t'])) else { continue; };
            let mut remaining = directive.trim();
            while !remaining.is_empty() {
                if let Some((value, after)) = literal(remaining) { embeds.push(value); remaining = after.trim_start(); }
                else {
                    let end = remaining.find(char::is_whitespace).unwrap_or(remaining.len());
                    embeds.push(remaining[..end].into());
                    remaining = remaining[end..].trim_start();
                }
            }
        }
    }
    FileFacts { package, imports, permitted, embeds }
}

fn after_statements(mut text: &str) -> &str {
    text = trivia(text);
    while let Some(rest) = text.strip_prefix(';') { text = trivia(rest); }
    text
}

fn member(field: &str, value: &str) -> bool {
    POLICY["go"][field].as_array().unwrap().iter().any(|entry| entry == value)
}

pub(super) fn tag(name: &str, context: &Context) -> bool {
    match (context.goos.as_str(), name) {
        ("android", "linux") | ("illumos", "solaris") | ("ios", "darwin") | (_, "gc") => true,
        (_, "cgo") if context.cgo => true,
        (_, "unix") if member("unix", &context.goos) => true,
        _ if name == context.goos || name == context.goarch => true,
        _ => {
            if let Some(release) = name.strip_prefix("go1.").filter(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())) {
                return release.parse::<usize>().is_ok_and(|minor| minor <= context.go_minor);
            }
            context.tags.iter().any(|entry| entry == name)
        }
    }
}

fn holds(mut text: &str, context: &Context) -> bool {
    let mut tokens = Vec::new();
    while let Some(character) = text.chars().next() {
        if let Some(operator) = ["&&","||","!","(",")"].into_iter().find(|operator| text.starts_with(operator)) {
            tokens.push(operator);
            text = &text[operator.len()..];
        } else if identifier(character) || character == '.' {
            let rest = text.trim_start_matches(|character| identifier(character) || character == '.');
            tokens.push(&text[..text.len()-rest.len()]);
            text = rest;
        } else { text = &text[character.len_utf8()..]; }
    }
    let mut operands = Vec::new();
    let mut operators = Vec::new();
    let mut expect_operand = true;
    for token in tokens {
        match token {
            "(" | "!" if expect_operand => operators.push(token),
            ")" if !expect_operand => {
                while operators.last().is_some_and(|op| *op != "(") {
                    if !apply_operator(&mut operands, operators.pop().unwrap()) { return false; }
                }
                if operators.pop() != Some("(") { return false; }
            }
            "&&" | "||" if !expect_operand => {
                while operators.last().is_some_and(|op| *op == "!" || *op == "&&" || *op == token) {
                    if !apply_operator(&mut operands, operators.pop().unwrap()) { return false; }
                }
                operators.push(token);
                expect_operand = true;
            }
            "(" | ")" | "!" | "&&" | "||" => return false,
            name if expect_operand => { operands.push(tag(name, context)); expect_operand = false; }
            _ => return false,
        }
    }
    if expect_operand { return false; }
    while let Some(operator) = operators.pop() {
        if !apply_operator(&mut operands, operator) { return false; }
    }
    operands.as_slice() == [true]
}

fn apply_operator(operands: &mut Vec<bool>, operator: &str) -> bool {
    let Some(right) = operands.pop() else { return false; };
    match operator {
        "!" => operands.push(!right),
        "&&" | "||" => {
            let Some(left) = operands.pop() else { return false; };
            operands.push(if operator == "&&" { left && right } else { left || right });
        }
        _ => return false,
    }
    true
}

pub(super) fn filename(name: &str, context: &Context) -> bool {
    let name = name.split('.').next().unwrap();
    let Some((_, suffix)) = name.split_once('_') else { return true; };
    let parts: Vec<_> = suffix.split('_').collect();
    let parts = parts.strip_suffix(&["test"]).unwrap_or(&parts);
    match parts {
        [.., os, arch] if member("goos", os) && member("goarch", arch) => tag(os, context) && tag(arch, context),
        [.., last] if member("goos", last) || member("goarch", last) => tag(last, context),
        _ => true,
    }
}
