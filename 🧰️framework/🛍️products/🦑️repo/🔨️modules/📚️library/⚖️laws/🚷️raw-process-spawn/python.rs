//! 🐍️ Python raw subprocess and shell sites observed by the authored allowlist.

use super::{
    ensure_open, python_source::Source, resolve, scope,
    source_text::{commands, literal, shell_body, whitespace},
    utf16::{argument, array_command, ascii_space, word},
    values, words, Allowlist, Cancelled, Form, Language, Observation, Registry,
};

fn assignment<'a>(name: &str, text: &'a str, cancelled: &dyn Fn() -> bool) -> Result<Option<&'a str>, Cancelled> {
    for line in text.split('\n') {
        ensure_open(cancelled)?;
        if let Some(value) = line.trim_start_matches(whitespace).strip_prefix(name)
            .and_then(|tail| tail.trim_start_matches(whitespace).strip_prefix('='))
            .map(|value| value.trim_start_matches(whitespace)).filter(|value| !value.is_empty())
        {
            return Ok(Some(value));
        }
    }
    Ok(None)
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

/// 🔎️ Observes subprocess and shell calls in Python, including unknown program names.
pub fn scan<'a>(path: &'a str, text: &str, registry: &'a Registry<'_>, allowlist: &'a Allowlist, cancelled: &dyn Fn() -> bool) -> Result<Vec<Observation<'a>>, Cancelled> {
    ensure_open(cancelled)?;
    let name = path.rsplit('/').next().unwrap_or_default();
    if !words(&registry.scan["extensions"]["python"]).any(|suffix| name.ends_with(suffix)) {
        return Ok(Vec::new());
    }
    let source = Source::new(text, cancelled)?;
    let masked = String::from_utf16_lossy(&source.masked);
    let mut rows = Vec::new();
    let scope = scope(path, registry);
    let callees = values(&registry.scan["callees"]).filter_map(|row| {
        if row["language"] != "python" { return None; }
        Some((row["name"].as_str()?, row["shape"].as_str()?))
    }).chain(allowlist.extra_callees.iter().filter(|row| row.language == Language::Python)
        .map(|row| (row.name.as_str(), row.shape.as_str())));
    for (callee, shape) in callees {
        let name: Vec<_> = callee.encode_utf16().collect();
        for (offset, candidate) in source.code.windows(name.len()).enumerate() {
            ensure_open(cancelled)?;
            if candidate != name || offset > 0 && word(source.code[offset - 1]) {
                continue;
            }
            let start = offset + name.len();
            let open = start + source.code[start..].iter().take_while(|part| ascii_space(**part)).count();
            if source.code.get(open) != Some(&u16::from(b'(')) {
                continue;
            }
            let (first, end) = argument(&source.masked, open + 1, cancelled)?;
            let mut add = |form, program| rows.push(Observation { path, line: source.line(offset), language: Language::Python, callee, form, program, scope });
            if shape == "shell-string" {
                let body = literal(&first).or_else(|| {
                    let body = first.strip_prefix('`')?;
                    body.split_once("${").map(|(command, _)| command).or_else(|| body.strip_suffix('`'))
                });
                if !shell(body.unwrap_or_default(), &mut add, cancelled)? {
                    add(Form::Shell, "<dynamic>".to_owned());
                }
                continue;
            }
            let expression = if matches!(shape, "array" | "optionsCmd") {
                if let Some(body) = literal(&first) {
                    shell(body, &mut add, cancelled)?;
                    continue;
                }
                let Some((expression, _)) = array_command(&first, cancelled)? else {
                    add(Form::Spawn, "<dynamic>".to_owned());
                    continue;
                };
                expression
            } else {
                first
            };
            let program = resolve(&expression, registry, |name| assignment(name, &masked, cancelled).map(|value| value.map(Into::into)))?;
            let base = program.rsplit(['/', '\\']).next().unwrap_or_default();
            if words(&registry.scan["shellWrappers"]).any(|name| name == base) {
                let rest = String::from_utf16_lossy(&source.masked[end..(end + 400).min(source.masked.len())]);
                if let Some(body) = shell_body(&rest, cancelled).ok_or(Cancelled)? {
                    if shell(&body, &mut add, cancelled)? {
                        continue;
                    }
                }
            }
            add(Form::Spawn, program);
        }
    }
    rows.sort_by(|left, right| left.line.cmp(&right.line)
        .then_with(|| left.callee.encode_utf16().cmp(right.callee.encode_utf16())));
    Ok(rows)
}
