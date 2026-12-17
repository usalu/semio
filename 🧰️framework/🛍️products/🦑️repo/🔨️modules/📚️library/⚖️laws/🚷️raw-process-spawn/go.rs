//! 🐹️ Authored Go raw process primitives and process funnels.

use super::{
    ensure_open, go_source::Source, resolve, scope, source_text::{commands, shell_body, whitespace},
    utf16::{argument, ascii_space, word, NEWLINE},
    values, words, Allowlist, Cancelled, Form, Language, Observation, Registry,
};

fn alias(name: &str, text: &[u16], cancelled: &dyn Fn() -> bool) -> Result<Option<String>, Cancelled> {
    let name: Vec<_> = name.encode_utf16().collect();
    for (offset, candidate) in text.windows(name.len()).enumerate() {
        ensure_open(cancelled)?;
        if candidate != name || offset > 0 && word(text[offset - 1]) && text[offset - 1] != u16::from(b'$') {
            continue;
        }
        let tail = &text[offset + name.len()..];
        let tail = &tail[tail.iter().take_while(|part| ascii_space(**part)).count()..];
        let tail = if let Some(after) = tail.strip_prefix(&[u16::from(b':'), u16::from(b'=')]) { after }
            else if let Some(after) = tail.strip_prefix(&[u16::from(b'=')]) { after } else { continue };
        let tail = &tail[tail.iter().take_while(|part| ascii_space(**part)).count()..];
        let end = tail.iter().position(|part| *part == NEWLINE).unwrap_or(tail.len());
        if end > 0 {
            return Ok(Some(String::from_utf16_lossy(&tail[..end])));
        }
    }
    Ok(None)
}

fn definition(text: &[u16], offset: usize) -> bool {
    let previous = String::from_utf16_lossy(&text[offset.saturating_sub(16)..offset]);
    let trimmed = previous.trim_end_matches(whitespace);
    previous.len() > trimmed.len() && ["function", "function*", "func", "fn", "def"].iter().any(|keyword| {
        trimmed.strip_suffix(keyword).is_some_and(|head| !head.ends_with(|part: char| part.is_ascii_alphanumeric() || part == '_'))
    })
}

/// 🔎️ Observes raw Go command and funnel calls while retaining unresolved programs.
pub fn scan<'a>(path: &'a str, text: &str, registry: &'a Registry<'_>, allowlist: &'a Allowlist, cancelled: &dyn Fn() -> bool) -> Result<Vec<Observation<'a>>, Cancelled> {
    ensure_open(cancelled)?;
    let name = path.rsplit('/').next().unwrap_or_default();
    if !words(&registry.scan["extensions"]["go"]).any(|suffix| name.ends_with(suffix)) {
        return Ok(Vec::new());
    }
    let source = Source::new(text, cancelled)?;
    let mut output = Vec::new();
    let scope = scope(path, registry);
    let callees = values(&registry.scan["callees"]).filter_map(|row| {
        if row["language"] != "go" || row["shape"] != "command" { return None; }
        row["name"].as_str()
    }).chain(allowlist.extra_callees.iter().filter(|row| row.language == Language::Go && row.shape == "command").map(|row| row.name.as_str()))
        .map(|name| (name, None)).chain(allowlist.funnels.iter().filter(|row| row.language == Language::Go).map(|row| (row.name.as_str(), Some(row.argument))));
    for (callee, funnel) in callees {
        let name: Vec<_> = callee.encode_utf16().collect();
        for (offset, candidate) in source.code.windows(name.len()).enumerate() {
            ensure_open(cancelled)?;
            if candidate != name || offset > 0 && (word(source.code[offset - 1]) || (funnel.is_some() && source.code[offset - 1] == u16::from(b'.')))
                || definition(&source.code, offset)
            {
                continue;
            }
            let start = offset + name.len();
            let open = start + source.code[start..].iter().take_while(|part| ascii_space(**part)).count();
            if source.code.get(open) != Some(&u16::from(b'(')) {
                continue;
            }
            let mut start = open + 1;
            let position = funnel.unwrap_or(usize::from(callee == "exec.CommandContext"));
            for _ in 0..position {
                let (_, end) = argument(&source.masked, start, cancelled)?;
                start = (end + 1).min(source.masked.len());
            }
            let (expression, end) = argument(&source.masked, start, cancelled)?;
            let program = resolve(&expression, registry, |name| alias(name, &source.masked, cancelled).map(|right| right.map(Into::into)))?;
            let mut add = |form, program| output.push(Observation { path, line: source.line(offset), language: Language::Go, callee, form, program, scope });
            if funnel.is_some() {
                add(Form::Funnel, program);
                continue;
            }
            let base = program.rsplit(['/', '\\']).next().unwrap_or_default();
            if words(&registry.scan["shellWrappers"]).any(|name| name == base) {
                let rest = String::from_utf16_lossy(&source.masked[end..(end + 400).min(source.masked.len())]);
                if let Some(body) = shell_body(&rest, cancelled).ok_or(Cancelled)? {
                    let mut words = commands(&body).peekable();
                    if words.peek().is_some() {
                        for word in words {
                            ensure_open(cancelled)?;
                            add(Form::Shell, word.to_owned());
                        }
                        continue;
                    }
                }
            }
            add(Form::Spawn, program);
        }
    }
    output.sort_by(|left, right| left.line.cmp(&right.line)
        .then_with(|| left.callee.encode_utf16().cmp(right.callee.encode_utf16())));
    Ok(output)
}
