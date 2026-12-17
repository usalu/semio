//! 🐍️ Registered subprocess observations from Python source text.

use super::python_source::Source;
use super::utf16::{argument, array_command, ascii_space, word};
use super::{
    classify,
    ecma::{following, literal, shell_body},
    ensure_open, excerpt,
    registry::RegistryRules,
    shell, whitespace, Cancelled, Form, Runtime, Spawn,
};

fn push_shell<'a>(add: &mut impl FnMut(&'a str, Form, String), registry: &RegistryRules<'a>, runtime: &Runtime<'_>, body: &str) {
    let next = body.split(whitespace).filter(|part| !part.is_empty()).nth(1);
    let excerpt = excerpt(body, 80);
    for command in shell::commands(body) {
        if let Some(tool) = classify(registry, runtime, command, next) {
            add(tool, Form::Shell, excerpt.clone());
        }
    }
}

fn observe<'a>(add: &mut impl FnMut(&'a str, Form, String), registry: &RegistryRules<'a>, runtime: &Runtime<'_>, first: &str, cancelled: &dyn Fn() -> bool) -> Result<(), Cancelled> {
    if let Some(body) = literal(first) {
        push_shell(add, registry, runtime, body);
        return Ok(());
    }
    let Some((expression, rest)) = array_command(first, cancelled)? else { return Ok(()) };
    let value = expression.strip_prefix('&').unwrap_or(&expression);
    let value = value.strip_suffix(".to_string()").or_else(|| value.strip_suffix(".as_str()")).unwrap_or(value);
    let Some(command) = literal(value).or_else(|| registry.self_expression(value).then_some(runtime.executable)) else { return Ok(()) };
    if registry.shell_wrapper(command.rsplit(['/', '\\']).next().unwrap_or(command)) {
        if let Some(body) = shell_body(&rest, cancelled)? {
            push_shell(add, registry, runtime, &body);
            return Ok(());
        }
    }
    if let Some(tool) = classify(registry, runtime, command, following(&rest)) {
        add(tool, Form::Spawn, excerpt(&expression, 80));
    }
    Ok(())
}

/// 🔍️ Observes authored subprocess callees and their literal commands in registry order.
pub fn scan<'a>(path: &'a str, text: &str, registry: &RegistryRules<'a>, runtime: Runtime<'_>, cancelled: &dyn Fn() -> bool) -> Result<Vec<Spawn<'a>>, Cancelled> {
    ensure_open(cancelled)?;
    if !registry.scan_path(path, "python") {
        return Ok(Vec::new());
    }
    let source = Source::new(text, cancelled)?;
    let scope = registry.scope(path);
    let mut sites = Vec::new();
    for callee in registry.python_callees() {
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
            let (argument, _) = argument(&source.masked, open + 1, cancelled)?;
            let line = source.line(offset);
            let mut add = |tool, form, argument| sites.push(Spawn { path, line, callee: callee.into(), form, tool, argument, scope });
            observe(&mut add, registry, &runtime, &argument, cancelled)?;
        }
    }
    Ok(sites)
}
