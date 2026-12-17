//! 🟨️ Raw ECMAScript process calls under the authored import and funnel policy.

use super::{
    ecma_source::{argument, Source}, ensure_open, resolve, scope,
    source_text::{commands, literal, shell_body, shell_literal, whitespace},
    utf16::array_command, values, words,
    Allowlist, Cancelled, Form, Language, Observation, Registry,
};
use semio_framework_ecma_syntax::program::{self, Kind, Token};
use std::collections::HashMap;

#[derive(Default)]
struct Imports {
    names: HashMap<String, String>,
    dynamic: bool,
    bare_template: bool,
}

fn imports(source: &Source, tokens: &[Token], allowlist: &Allowlist, cancelled: &dyn Fn() -> bool) -> Result<Imports, Cancelled> {
    let owned = |name: &str| allowlist.process_modules.iter().any(|module| module == name);
    let mut result = Imports::default();
    for (index, token) in tokens.iter().enumerate() {
        ensure_open(cancelled)?;
        if token.text != "import" {
            continue;
        }
        let mut tail = &tokens[index + 1..];
        if tail.first().is_none_or(|next| matches!(next.text.as_str(), "(" | ".") || next.kind == Kind::String) {
            continue;
        }
        if tail.first().is_some_and(|next| next.text == "type") {
            tail = &tail[1..];
        }
        let Some(from) = tail.iter().position(|next| matches!(next.text.as_str(), "from" | ";")) else { continue };
        let Some(specifier) = tail.get(from + 1).filter(|next| tail[from].text == "from" && next.kind == Kind::String) else { continue };
        let Some(module) = literal(&specifier.text) else { continue };
        let clause = &tail[..from];
        let named = clause.iter().position(|part| part.text == "{").and_then(|open|
            clause[open + 1..].iter().position(|part| part.text == "}").map(|count| &clause[open + 1..open + count + 1]));
        if module == "bun" && named.is_some_and(|parts| parts.iter().any(|part| part.text == "$")) {
            result.bare_template = true;
        }
        if !owned(module) || !source.chars.get(token.end).is_some_and(|part| whitespace(*part))
            || !tail[from].start.checked_sub(1).and_then(|at| source.chars.get(at)).is_some_and(|part| whitespace(*part))
            || !source.chars.get(tail[from].end).is_some_and(|part| whitespace(*part))
        {
            continue;
        }
        if let Some(first) = clause.first().filter(|first| first.kind == Kind::Identifier &&
            (clause.len() == 1 || clause.get(1).is_some_and(|next| next.text == ",")))
        {
            result.names.insert(first.text.clone(), "*".to_owned());
        }
        for namespace in clause.windows(3).filter(|parts| parts[0].text == "*" && parts[1].text == "as" && parts[2].kind == Kind::Identifier) {
            result.names.insert(namespace[2].text.clone(), "*".to_owned());
        }
        for field in named.into_iter().flat_map(|parts| parts.split(|part| part.text == ",")) {
            match field {
                [original] => { result.names.insert(original.text.clone(), original.text.clone()); }
                [original, cast, local] if cast.text == "as" => { result.names.insert(local.text.clone(), original.text.clone()); }
                _ => {}
            }
        }
    }
    for (at, tail) in tokens.windows(4).enumerate() {
        ensure_open(cancelled)?;
        if tail[1].text != "(" || tail[0].end != tail[1].start || tail[3].text != ")"
            || tail[2].kind != Kind::String || !literal(&tail[2].text).is_some_and(owned)
        {
            continue;
        }
        if tail[0].text == "import" && at > 0 && tokens[at - 1].text == "await"
            && source.chars.get(tokens[at - 1].end).is_some_and(|part| whitespace(*part))
        {
            result.dynamic = true;
        }
        if tail[0].text != "require" || at < 3 || tokens[at - 1].text != "=" {
            continue;
        }
        let target = &tokens[at - 2];
        if target.kind == Kind::Identifier && matches!(tokens[at - 3].text.as_str(), "const" | "let" | "var") {
            result.names.insert(target.text.clone(), "*".to_owned());
        } else if target.text == "}" {
            let Some(open) = tokens[..at - 2].iter().rposition(|token| token.text == "{") else { continue };
            if open == 0 || !matches!(tokens[open - 1].text.as_str(), "const" | "let" | "var") { continue; }
            for field in tokens[open + 1..at - 2].split(|token| token.text == ",") {
                if let (Some(original), Some(local)) = (field.first(), field.last()) {
                    result.names.insert(local.text.clone(), original.text.clone());
                }
            }
        }
    }
    Ok(result)
}

fn aliases<'a>(source: &Source, tokens: &'a [Token], cancelled: &dyn Fn() -> bool) -> Result<HashMap<&'a str, String>, Cancelled> {
    let mut declarations = HashMap::new();
    for (at, slice) in tokens.windows(3).enumerate() {
        ensure_open(cancelled)?;
        if !matches!(slice[0].text.as_str(), "const" | "let" | "var") || slice[1].kind != Kind::Identifier {
            continue;
        }
        let equals = match slice[2].text.as_str() {
            "=" => Some(&slice[2]),
            ":" => tokens[at + 3..].iter().find(|token| matches!(token.text.as_str(), "=" | ";")).filter(|token| token.text == "="),
            _ => None,
        };
        let Some(equals) = equals else { continue };
        let start = equals.end + source.chars[equals.end..].iter().take_while(|part| whitespace(**part)).count();
        let limit = source.chars[start..].iter().position(|part| matches!(part, '\n' | ';')).map_or(source.chars.len(), |width| start + width);
        declarations.entry(slice[1].text.as_str()).or_insert_with(|| source.masked(start, limit));
    }
    Ok(declarations)
}

fn qualifier(tokens: &[Token], at: usize) -> Option<&str> {
    (at >= 2 && tokens[at - 1].text == "." && tokens[at - 2].kind == Kind::Identifier
        && tokens[at - 2].end == tokens[at - 1].start && tokens[at - 1].end == tokens[at].start)
        .then(|| tokens[at - 2].text.as_str())
}

fn selected(name: &str, word: &str, qualifier: Option<&str>, member: bool, imports: &Imports, imported: bool) -> bool {
    if let Some((namespace, leaf)) = name.split_once('.') {
        return qualifier == Some(namespace) && word == leaf;
    }
    if !imported {
        return !member && name == word;
    }
    if let Some(namespace) = qualifier {
        return name == word && (imports.dynamic || imports.names.get(namespace).is_some_and(|name| name == "*"));
    }
    !member && imports.names.get(word).is_some_and(|original| original == name)
}

struct Callee<'a> {
    name: &'a str,
    shape: &'a str,
    imported: bool,
    position: Option<usize>,
}

fn shell(body: &str, add: &mut impl FnMut(Form, String), cancelled: &dyn Fn() -> bool) -> Result<bool, Cancelled> {
    let mut found = false;
    for command in commands(body) {
        ensure_open(cancelled)?;
        add(Form::Shell, command.to_owned());
        found = true;
    }
    Ok(found)
}

fn nth_argument(source: &Source, tokens: &[Token], open: usize, position: usize) -> (String, usize) {
    let mut open = open;
    for _ in 0..position {
        let (_, end) = argument(source, tokens, open);
        let Some(next) = tokens[open + 1..].iter().position(|token| token.start == end && token.text == ",") else {
            return (String::new(), end);
        };
        open += next + 1;
    }
    argument(source, tokens, open)
}

/// 🔎️ Observes imported process primitives, explicit syntax and configured funnels.
pub fn scan<'a>(path: &'a str, text: &str, registry: &'a Registry<'_>, allowlist: &'a Allowlist, cancelled: &dyn Fn() -> bool) -> Result<Vec<Observation<'a>>, Cancelled> {
    ensure_open(cancelled)?;
    let name = path.rsplit('/').next().unwrap_or_default();
    if !words(&registry.scan["extensions"]["ts"]).any(|suffix| name.ends_with(suffix)) {
        return Ok(Vec::new());
    }
    let tokens = program::tokens(text, cancelled).ok_or(Cancelled)?;
    let source = Source::new(text, &tokens, cancelled)?;
    let imports = imports(&source, &tokens, allowlist, cancelled)?;
    let aliases = aliases(&source, &tokens, cancelled)?;
    let callees: Vec<_> = values(&registry.scan["callees"]).filter_map(|row| {
        if row["language"] != "ts" { return None; }
        Some(Callee { name: row["name"].as_str()?, shape: row["shape"].as_str()?, imported: row["imported"].as_bool().unwrap_or(true), position: None })
    }).chain(allowlist.extra_callees.iter().filter(|row| row.language == Language::Ts).map(|row|
        Callee { name: &row.name, shape: &row.shape, imported: row.imported.unwrap_or(true), position: None }))
      .chain(allowlist.funnels.iter().filter(|row| row.language == Language::Ts).map(|row|
        Callee { name: &row.name, shape: "command", imported: false, position: Some(row.argument) }))
      .collect();
    let mut output = Vec::new();
    let scope = scope(path, registry);
    let mut scan = |tokens: &[Token]| -> Result<(), Cancelled> {
        for (index, window) in tokens.windows(2).enumerate() {
            ensure_open(cancelled)?;
            if window[0].kind != Kind::Identifier {
                continue;
            }
            let word = window[0].text.as_str();
            let qualifier = qualifier(tokens, index);
            let member = index > 0 && tokens[index - 1].text == "." && tokens[index - 1].end == window[0].start;
            let definition = index > 0 && tokens[index - 1].text == "function";
            let generator = index > 1 && tokens[index - 1].text == "*" && tokens[index - 2].text == "function";
            let template = word == "$" && window[1].kind == Kind::Template && window[0].end == window[1].start;
            let line = source.line(window[0].start);
            for callee in &callees {
                let mut add = |form, program| output.push(Observation { path, line, language: Language::Ts, callee: callee.name, form, program, scope });
                if callee.shape == "template" {
                    if template && (qualifier == Some("Bun") || imports.bare_template) {
                        let body = &window[1].text[1..];
                        if !shell(body.split('`').next().unwrap_or(body), &mut add, cancelled)? {
                            add(Form::Shell, "<dynamic>".to_owned());
                        }
                    }
                    continue;
                }
                if definition || generator || window[1].text != "(" || !selected(callee.name, word, qualifier, member, &imports, callee.imported) {
                    continue;
                }
                let (first, end) = nth_argument(&source, tokens, index + 1, callee.position.unwrap_or(0));
                if callee.shape == "shell-string" {
                    if !shell(shell_literal(&first).unwrap_or_default(), &mut add, cancelled)? {
                        add(Form::Shell, "<dynamic>".to_owned());
                    }
                    continue;
                }
                let expression = if matches!(callee.shape, "array" | "optionsCmd") {
                    let Some((value, _)) = array_command(&first, cancelled)? else {
                        add(Form::Spawn, "<dynamic>".to_owned());
                        continue;
                    };
                    value
                } else {
                    first
                };
                let program = resolve(&expression, registry, |name| Ok(aliases.get(name).map(|value| value.as_str().into())))?;
                if callee.position.is_some() {
                    add(Form::Funnel, program);
                    continue;
                }
                let base = program.rsplit(['/', '\\']).next().unwrap_or_default();
                if words(&registry.scan["shellWrappers"]).any(|name| name == base) {
                    let rest = source.masked(end, end.saturating_add(400));
                    let rest = String::from_utf16_lossy(&rest.encode_utf16().take(400).collect::<Vec<_>>());
                    if let Some(body) = shell_body(&rest, cancelled).ok_or(Cancelled)? {
                        if shell(&body, &mut add, cancelled)? {
                            continue;
                        }
                    }
                }
                add(Form::Spawn, program);
            }
        }
        Ok(())
    };
    scan(&tokens)?;
    for token in tokens.iter().filter(|token| token.kind == Kind::Regex) {
        let Some((body, _)) = token.text.get(1..).and_then(|part| part.rsplit_once('/')) else { continue };
        let mut inner = program::tokens(body, cancelled).ok_or(Cancelled)?;
        for part in &mut inner {
            part.start += token.start + 1;
            part.end += token.start + 1;
        }
        scan(&inner)?;
    }
    output.sort_by(|left, right| left.line.cmp(&right.line)
        .then_with(|| left.callee.encode_utf16().cmp(right.callee.encode_utf16())));
    Ok(output)
}
