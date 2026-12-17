//! 🔍️ Registered Go command observations from source spellings and authored tool rules.

use super::{classify, ecma::{following, literal, shell_body}, ensure_open, excerpt, registry::RegistryRules, shell,
    utf16::{argument, ascii_space, blank, quote, skip_string, word, NEWLINE}, whitespace, Cancelled, Form, Runtime, Spawn};

struct Source {
    masked: Vec<u16>,
    code: Vec<u16>,
    lines: Vec<usize>,
}

fn skip_rune(text: &[u16], start: usize) -> usize {
    let tail = &text[start + 1..];
    if tail.first() == Some(&u16::from(b'\\')) {
        tail.get(..tail.len().min(11)).and_then(|parts| parts.iter().skip(2).position(|part| *part == u16::from(b'\'')).map(|end| start + end + 4))
            .unwrap_or(start + 1)
    } else if tail.get(1) == Some(&u16::from(b'\'')) && tail[0] != u16::from(b'\'') {
        start + 3
    } else {
        start + 1
    }
}

impl Source {
    fn new(text: &str, cancelled: &dyn Fn() -> bool) -> Result<Self, Cancelled> {
        let original: Vec<_> = text.encode_utf16().collect();
        let mut masked = original.clone();
        let mut code = original.clone();
        let mut at = 0;
        while let Some(&part) = original.get(at) {
            ensure_open(cancelled)?;
            let next = original.get(at + 1).copied();
            if part == u16::from(b'/') && next == Some(u16::from(b'/')) {
                let end = original[at..].iter().position(|part| *part == NEWLINE).map_or(original.len(), |width| at + width);
                blank(&mut masked[at..end]);
                blank(&mut code[at..end]);
                at = end;
            } else if part == u16::from(b'/') && next == Some(u16::from(b'*')) {
                let close = [u16::from(b'*'), u16::from(b'/')];
                let end = original[at + 2..].windows(2).position(|parts| parts == close).map_or(original.len(), |width| at + 4 + width);
                blank(&mut masked[at..end]);
                blank(&mut code[at..end]);
                at = end;
            } else if part == u16::from(b'\'') {
                at = skip_rune(&original, at);
            } else if part == u16::from(b'"') || part == u16::from(b'\x60') {
                let end = if part == u16::from(b'\x60') {
                    original[at + 1..].iter().position(|next| *next == part).map_or(original.len(), |width| at + width + 2)
                } else {
                    skip_string(&original, at)
                };
                if end > at + 1 { blank(&mut code[at + 1..end - 1]); }
                at = end;
            } else {
                at += 1;
            }
        }
        let lines = original.iter().enumerate().filter_map(|(offset, part)| (*part == NEWLINE).then_some(offset)).collect();
        Ok(Self { masked, code, lines })
    }

    fn line(&self, offset: usize) -> usize {
        self.lines.partition_point(|line| *line < offset) + 1
    }
}

fn variable(name: &str) -> bool {
    let mut parts = name.bytes();
    parts.next().is_some_and(|first| first.is_ascii_alphabetic() || matches!(first, b'_' | b'$'))
        && parts.all(|part| word(u16::from(part)))
}

fn alias(
    name: &str, source: &[u16], registry: &RegistryRules<'_>, runtime: &Runtime<'_>, cancelled: &dyn Fn() -> bool,
) -> Result<Option<String>, Cancelled> {
    if !variable(name) { return Ok(None); }
    let name: Vec<_> = name.encode_utf16().collect();
    for (offset, candidate) in source.windows(name.len()).enumerate() {
        ensure_open(cancelled)?;
        if candidate != name || offset > 0 && word(source[offset - 1]) && source[offset - 1] != u16::from(b'$') {
            continue;
        }
        let mut tail = &source[offset + name.len()..];
        tail = &tail[tail.iter().take_while(|part| ascii_space(**part)).count()..];
        if tail.starts_with(&[u16::from(b':'), u16::from(b'=')]) {
            tail = &tail[2..];
        } else if tail.starts_with(&[u16::from(b'=')]) {
            tail = &tail[1..];
        } else {
            continue;
        }
        tail = &tail[tail.iter().take_while(|part| ascii_space(**part)).count()..];
        let value = &tail[..tail.iter().position(|part| *part == NEWLINE).unwrap_or(tail.len())];
        if value.is_empty() { continue; }
        if registry.self_expression(String::from_utf16_lossy(value).trim_matches(whitespace)) {
            return Ok(Some(runtime.executable.to_owned()));
        }
        let Some(open) = value.iter().position(|part| quote(*part)) else { return Ok(None); };
        if value[..open].contains(&u16::from(b'(')) { return Ok(None); }
        let end = skip_string(value, open);
        return Ok(literal(&String::from_utf16_lossy(&value[open..end])).map(str::to_owned));
    }
    Ok(None)
}

/// 🔎️ Observes literal or source-resolved Go exec.Command and exec.CommandContext calls.
pub fn scan<'a>(
    path: &'a str, text: &str, registry: &RegistryRules<'a>, runtime: Runtime<'_>, cancelled: &dyn Fn() -> bool,
) -> Result<Vec<Spawn<'a>>, Cancelled> {
    ensure_open(cancelled)?;
    if !registry.scan_path(path, "go") { return Ok(Vec::new()); }
    let source = Source::new(text, cancelled)?;
    let scope = registry.scope(path);
    let mut sites = Vec::new();
    for callee in registry.go_callees() {
        let name: Vec<_> = callee.encode_utf16().collect();
        for (offset, candidate) in source.code.windows(name.len()).enumerate() {
            ensure_open(cancelled)?;
            if candidate != name || offset > 0 && word(source.code[offset - 1]) { continue; }
            let start = offset + name.len();
            let open = start + source.code[start..].iter().take_while(|part| ascii_space(**part)).count();
            if source.code.get(open) != Some(&u16::from(b'(')) { continue; }
            let (mut expression, mut end) = argument(&source.masked, open + 1, cancelled)?;
            if callee == "exec.CommandContext" {
                (expression, end) = argument(&source.masked, (end + 1).min(source.masked.len()), cancelled)?;
            }
            let value = expression.strip_prefix('&').unwrap_or(&expression);
            let value = value.strip_suffix(".to_string()").or_else(|| value.strip_suffix(".as_str()")).unwrap_or(value);
            let resolved;
            let command = if let Some(command) = literal(value) {
                Some(command)
            } else if registry.self_expression(value) {
                Some(runtime.executable)
            } else {
                resolved = alias(value, &source.masked, registry, &runtime, cancelled)?;
                resolved.as_deref()
            };
            let Some(command) = command else { continue; };
            let rest = String::from_utf16_lossy(&source.masked[end..(end + 400).min(source.masked.len())]);
            let line = source.line(offset);
            let mut add = |tool, form, argument| sites.push(Spawn { path, line, callee: callee.into(), form, tool, argument, scope });
            if registry.shell_wrapper(command.rsplit(['/', '\\']).next().unwrap_or(command)) {
                if let Some(body) = shell_body(&rest, cancelled)? {
                    let next = body.split(whitespace).filter(|word| !word.is_empty()).nth(1);
                    for command in shell::commands(&body) {
                        if let Some(tool) = classify(registry, &runtime, command, next) {
                            add(tool, Form::Shell, excerpt(&body, 80));
                        }
                    }
                    continue;
                }
            }
            if let Some(tool) = classify(registry, &runtime, command, following(&rest)) {
                add(tool, Form::Spawn, excerpt(&expression, 80));
            }
        }
    }
    Ok(sites)
}
