//! 📄️ Reported command observations from registered JSON manifest names.

#[allow(dead_code)]
#[path = "../ordered_json.rs"]
mod ordered;

use ordered::Value;
use super::{classify, ensure_open, excerpt, registry::RegistryRules, shell, whitespace, Cancelled, Form, Runtime, Spawn};

/// 📦️ Observes package scripts and project command fields in authored JSON member order.
pub fn scan<'a>(path: &'a str, text: &str, registry: &RegistryRules<'a>, runtime: Runtime<'_>, cancelled: &dyn Fn() -> bool) -> Result<Vec<Spawn<'a>>, Cancelled> {
    ensure_open(cancelled)?;
    if !registry.declared_path(path) {
        return Ok(Vec::new());
    }
    let parsed = serde_json::from_str::<Value>(text);
    ensure_open(cancelled)?;
    let Ok(document) = parsed else { return Ok(Vec::new()); };
    let scope = registry.scope(path);
    let package = path.ends_with("package.json");
    let mut pending = vec![("", &document, false)];
    let mut sites = Vec::new();
    while let Some((key, value, scripts)) = pending.pop() {
        ensure_open(cancelled)?;
        match value {
            Value::String(value) if if package { scripts } else { matches!(key, "command" | "commands") } => {
                let next = value.split(whitespace).filter(|word| !word.is_empty()).nth(1);
                for command in shell::commands(value) {
                    ensure_open(cancelled)?;
                    if let Some(tool) = classify(registry, &runtime, command, next) {
                        sites.push(Spawn { path, line: 0, callee: key.to_owned().into(), form: Form::Declared, tool, argument: excerpt(value, 80), scope });
                    }
                }
            }
            Value::Array(values) => pending.extend(values.iter().rev().map(|value| (key, value, scripts))),
            Value::Object(members) => pending.extend(members.iter().rev().map(|(name, child)| (name.as_str(), child, scripts || name == "scripts"))),
            _ => {}
        }
    }
    Ok(sites)
}
