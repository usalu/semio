//! 🔖️ Hashes the graph host source and its reachable policy files in wire order.

use super::machine_state;
use semio_framework_hash::{hex_lower, Sha256};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

fn relative(path: &Path, base: &Path) -> Option<String> {
    let matched = path.components().zip(base.components()).take_while(|(left, right)| left == right).count();
    let mut parts = vec![".."; base.components().count() - matched];
    for part in path.components().skip(matched) { parts.push(part.as_os_str().to_str()?); }
    Some(parts.join("/"))
}

fn imports(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        while let Some(at) = rest.find(['"', '\'']) {
            let prefix = rest[..at].trim_end();
            let quote = rest.as_bytes()[at];
            rest = &rest[at + 1..];
            let ends = |prefix: &str, word| prefix.strip_suffix(word).is_some_and(|before| {
                !before.as_bytes().last().is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            });
            let import = ends(prefix, "from")
                || (prefix.len() < at && ends(prefix, "import"))
                || prefix.strip_suffix('(').is_some_and(|before| ends(before.trim_end(), "import"));
            if !import || !(rest.starts_with("./") || rest.starts_with("../")) { continue; }
            let Some(end) = rest.find(['"', '\'', '\n']) else { continue; };
            if rest.as_bytes()[end] == quote && !matches!(&rest[..end], "./" | "../") {
                let path = &rest[..end];
                rest = &rest[end + 1..];
                return Some(path);
            }
        }
        None
    })
}

fn append_imports(path: &Path, bytes: &[u8], stack: &mut Vec<PathBuf>) {
    if !matches!(path.extension().and_then(|value| value.to_str()), Some("mjs" | "ts")) { return; }
    if let Some(parent) = path.parent() {
        let text = String::from_utf8_lossy(bytes);
        stack.extend(imports(&text).map(|name| machine_state::normalize(&parent.join(name))));
    }
}

fn hash_source(hash: &mut Sha256, name: &str, bytes: &[u8]) {
    hash.update(name.as_bytes());
    hash.update(b"\0");
    hash.update(bytes);
}

pub(super) fn revision_from(library: &Path, names: &Value, mut read: impl FnMut(&Path) -> std::io::Result<Vec<u8>>) -> Option<String> {
    let (directories, files): (Vec<_>, Vec<_>) = names.as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?
        .into_iter().partition(|path| path.ends_with('/'));
    let boundaries: Vec<_> = directories.iter().map(|directory| machine_state::normalize(&library.join(directory))).collect();
    let mut hash = Sha256::new();
    let mut stack = Vec::new();
    let mut seen = HashSet::new();
    for file in files {
        let path = machine_state::normalize(&library.join(file));
        seen.insert(path.clone());
        match read(&path) {
            Ok(bytes) => {
                append_imports(&path, &bytes, &mut stack);
                hash_source(&mut hash, file, &bytes);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => hash_source(&mut hash, file, b"absent"),
            Err(_) => return None,
        }
    }
    let mut closure = BTreeMap::new();
    while let Some(path) = stack.pop() {
        if !seen.insert(path.clone()) || !boundaries.iter().any(|bound| path.starts_with(bound) && path != *bound)
            || path.components().any(|part| matches!(part.as_os_str().to_str(), Some("🧪️tests" | "📖️texts")))
            || !matches!(path.extension().and_then(|value| value.to_str()), Some("mjs" | "ts" | "json")) || !path.is_file() { continue; }
        let bytes = read(&path).ok()?;
        append_imports(&path, &bytes, &mut stack);
        closure.insert(relative(&path, library)?, bytes);
    }
    for (name, bytes) in closure { hash_source(&mut hash, &name, &bytes); }
    Some(hex_lower(&hash.finalize()))
}

#[cfg(test)]
#[path = "../../../🧪️tests/🩺️status-native/revision.rs"]
mod tests;
