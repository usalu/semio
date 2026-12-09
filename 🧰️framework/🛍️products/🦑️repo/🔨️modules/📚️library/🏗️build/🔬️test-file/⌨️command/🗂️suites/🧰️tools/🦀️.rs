//! 🧰️ Follows the test tool protocol's bounded helper import closure.

use super::super::{metadata, Value, Workspace};
use std::collections::HashSet;
use semio_framework_hash::sha256_hex;
use std::sync::LazyLock;

const PROTOCOL_PATH: &str = "🧰️framework/🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🔣️.json";
const REGISTRY_PATH: &str = "🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json";
const PROTOCOL_SOURCE: &str = include_str!("../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🔣️.json");
const REGISTRY_RUNTIME: &str = include_str!("../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🗜️runtime/🔣️.json");
static USAGE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(PROTOCOL_SOURCE).expect("test tool policy"));
static REGISTRY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(REGISTRY_RUNTIME).expect("tool registry runtime form"));
static PYTHON_REGISTERED: LazyLock<bool> = LazyLock::new(|| REGISTRY["tools"].as_array().is_some_and(|tools| tools.iter().any(|tool| tool == "python")));

pub(super) fn current(workspace: &Workspace, cancelled: &dyn Fn() -> bool) -> Option<()> {
    if metadata(workspace, PROTOCOL_PATH, cancelled)?? != PROTOCOL_SOURCE {
        return None;
    }
    let registry = metadata(workspace, REGISTRY_PATH, cancelled)??;
    (registry.len() as u64 == REGISTRY["bytes"].as_u64()? && REGISTRY["sha256"] == sha256_hex(registry.as_bytes()).as_str()).then_some(())
}

fn space(ch: char) -> bool {
    ch == '\u{feff}' || ch.is_whitespace() && ch != '\u{85}'
}

fn helpers(mut text: &str, mut found: impl FnMut(&str) -> Option<()>) -> Option<()> {
    while let Some(at) = text.find(['f', 'i']) {
        text = &text[at..];
        let tail = text.strip_prefix("from").or_else(|| text.strip_prefix("import"));
        let Some(tail) = tail else {
            text = &text[1..];
            continue;
        };
        text = tail;
        let tail = tail.trim_start_matches(space);
        let tail = tail.strip_prefix('(').unwrap_or(tail).trim_start_matches(space);
        let Some(body) = tail.strip_prefix(['\'', '"']) else { continue };
        let Some(rest) = body.strip_prefix("../").or_else(|| body.strip_prefix("./")) else { continue };
        let Some(end) = rest.find(['\'', '"']) else { break };
        let spec = &rest[..end];
        if spec.len() > 3 && spec.ends_with(".ts") {
            let reference = &body[..body.len() - rest.len() + end];
            found(reference)?;
            text = &rest[end + 1..];
        }
    }
    Some(())
}

fn resolve(file: &str, reference: &str) -> Option<String> {
    if reference.contains(['\\', '\0']) {
        return None;
    }
    let mut path: Vec<_> = file.split('/').collect();
    path.pop();
    for piece in reference.split('/') {
        match piece {
            "" | "." => {}
            ".." => {
                path.pop()?;
            }
            _ => path.push(piece),
        }
    }
    Some(path.join("/"))
}

pub(super) fn python(root: &std::path::Path, file: &str, source: &str, mut read: impl FnMut(&str) -> Option<Option<String>>, cancelled: &dyn Fn() -> bool) -> Option<bool> {
    let usage = &USAGE["usage"];
    let directory = usage["closure"]["directory"].as_str()?;
    let root_in_closure = root.iter().any(|entry| entry == std::ffi::OsStr::new(directory));
    let limit = usize::try_from(usage["closure"]["maximumFiles"].as_u64()?).ok()?;
    let hints = usage["hints"]["python"].as_array()?;
    let mut seen = HashSet::new();
    let mut pending = vec![file.to_owned()];
    while let Some(path) = pending.pop() {
        if cancelled() {
            return None;
        }
        if seen.len() >= limit {
            break;
        }
        if !seen.insert(path.clone()) {
            continue;
        }
        let held;
        let text = if path == file {
            source
        } else {
            held = read(&path)?;
            let Some(text) = held.as_deref() else { continue };
            text
        };
        if hints.iter().filter_map(Value::as_str).any(|hint| text.contains(hint)) {
            return Some(*PYTHON_REGISTERED);
        }
        helpers(text, |reference| {
            let next = resolve(&path, reference)?;
            if (root_in_closure || next.rsplit_once('/').is_some_and(|(parent, _)| parent.split('/').any(|entry| entry == directory))) && !seen.contains(&next) {
                pending.push(next);
            }
            Some(())
        })?;
    }
    Some(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn python_matches_the_shared_helper_closure() {
        let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/native-table-ownership.json")).unwrap();
        let data = &fixture["suiteTools"];
        for row in data["cases"].as_array().unwrap() {
            let file = row["file"].as_str().unwrap();
            let read = |path: &str| Some(data["files"][path].as_str().map(str::to_owned));
            assert_eq!(python(std::path::Path::new("workspace"), file, data["files"][file].as_str().unwrap(), read, &|| false), row["python"].as_bool(), "{file}");
        }
    }
}
