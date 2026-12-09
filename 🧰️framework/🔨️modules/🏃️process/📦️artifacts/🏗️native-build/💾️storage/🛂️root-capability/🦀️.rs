//! 🛂️ The authority to destroy storage below one root: issued by `issue` only, so every destructive operation names the root it may touch and, under a test runner, only a sandbox or temporary directory ever gets one. The live checkout, its `.cache/b` partitions and the fleet store are refused whatever the caller passes. Declarations come from the schema; the environment is an explicit value so the rule is testable without touching the process.
//! @see 🧬️schema/🔣️.json

use serde_json::Value;
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("root capability schema"));

fn names(value: &Value) -> Vec<String> { value.as_array().map_or_else(Vec::new, |rows| rows.iter().filter_map(|row| row.as_str().map(str::to_owned)).collect()) }

/// 🌍️ What the capability rule reads from its process: environment, working directory, the directory of this very source and the system temporary directory.
#[derive(Debug, Clone, Default)]
pub struct Host { pub env: HashMap<String, String>, pub cwd: PathBuf, pub source: PathBuf, pub temporary: PathBuf }

/// 🪪️ The granted authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capability { pub root: PathBuf, pub operation: String, pub kind: Kind }

/// 🏷️ How the root was admitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Production, Sandbox, Unmaterialized }

/// 🚫️ A refused destruction: the root is live or outside every sandbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal { pub operation: String, pub root: PathBuf, pub reason: &'static str }

fn lexical(path: &Path) -> PathBuf {
    let mut parts = PathBuf::new();
    for component in path.components() { match component { Component::ParentDir => { parts.pop(); } Component::CurDir => {} other => parts.push(other.as_os_str()) } }
    parts
}

fn variants(path: &Path) -> Vec<PathBuf> {
    let absolute = lexical(path);
    let mut rows = vec![absolute.clone()];
    let (mut probe, mut tail) = (absolute.clone(), PathBuf::new());
    loop {
        if let Ok(real) = std::fs::canonicalize(&probe) { let joined = real.join(&tail); if joined != absolute { rows.push(joined); } break; }
        let Some(parent) = probe.parent().map(Path::to_path_buf) else { break };
        let Some(name) = probe.file_name().map(|name| name.to_owned()) else { break };
        tail = PathBuf::from(name).join(&tail);
        probe = parent;
    }
    rows.dedup();
    rows
}

fn inside(root: &Path, path: &Path) -> bool { path.starts_with(root) }

fn marker_ancestor(start: &Path) -> Option<PathBuf> {
    let markers = names(&SCHEMA["live"]["markers"]);
    start.ancestors().find(|directory| markers.iter().any(|marker| directory.join(marker).exists())).map(Path::to_path_buf)
}

fn env_value<'a>(host: &'a Host, name: &str) -> Option<&'a String> { host.env.get(name).filter(|value| !value.is_empty()) }

/// 🔎️ Whether the process is a test run: `NODE_ENV=test`, or any process born with a test sandbox or artifact directory.
pub fn under_test_runner(host: &Host) -> bool {
    host.env.get("NODE_ENV").is_some_and(|value| Some(value.as_str()) == SCHEMA["runner"]["nodeEnvironment"].as_str()) || names(&SCHEMA["runner"]["environment"]).iter().any(|name| env_value(host, name).is_some())
}

/// 🏠️ Every root that is live for this process: the declared checkouts, the checkouts of the source and the working directory, and the fleet store.
pub fn live_roots(host: &Host) -> Vec<PathBuf> {
    let given = names(&SCHEMA["live"]["checkoutEnvironment"]).into_iter().filter_map(|name| env_value(host, &name).map(PathBuf::from));
    let found = [marker_ancestor(&host.source), marker_ancestor(&host.cwd)].into_iter().flatten();
    let stores = names(&SCHEMA["live"]["storeRoots"]).into_iter().map(PathBuf::from);
    let mut rows: Vec<PathBuf> = given.chain(found).chain(stores).flat_map(|row| variants(&row)).collect();
    let mut seen = Vec::new();
    rows.retain(|row| if seen.contains(row) { false } else { seen.push(row.clone()); true });
    rows
}

fn storage_root(directory: &Path) -> PathBuf {
    let parent = names(&SCHEMA["live"]["partitionParent"]);
    let path = lexical(directory);
    let parts: Vec<_> = path.components().collect();
    for index in (1..=parts.len().saturating_sub(parent.len())).rev() {
        if parent.iter().enumerate().all(|(offset, name)| parts.get(index + offset).is_some_and(|part| part.as_os_str().to_string_lossy() == name.as_str())) { return parts[..index].iter().collect::<PathBuf>(); }
    }
    path
}

/// 🪪️ Issues the capability to destroy `operation` on the storage below `directory`. Outside a test runner every root is admitted. Under one, only a root inside the sandbox of that run or a temporary directory is; a directory that does not exist yet holds nothing to destroy and is only checked against the live roots.
pub fn issue(directory: &Path, operation: &str, host: &Host) -> Result<Capability, Refusal> {
    let root = storage_root(directory);
    let grant = |kind| Ok(Capability { root: root.clone(), operation: operation.to_owned(), kind });
    if !under_test_runner(host) { return grant(Kind::Production); }
    let (paths, live) = (variants(directory), live_roots(host));
    let sandbox: Vec<PathBuf> = names(&SCHEMA["sandbox"]["environment"]).iter().filter_map(|name| env_value(host, name)).flat_map(|value| variants(Path::new(value))).collect();
    let checkout_sandboxes: Vec<PathBuf> = live.iter().flat_map(|row| SCHEMA["sandbox"]["checkoutSandboxRoots"].as_array().into_iter().flatten().map(move |names_| names_.as_array().map_or_else(PathBuf::new, |parts| parts.iter().filter_map(Value::as_str).fold(row.clone(), |path, part| path.join(part))))).collect();
    let temporary: Vec<PathBuf> = variants(&host.temporary).into_iter().chain(names(&SCHEMA["sandbox"]["temporaryRoots"]).iter().flat_map(|row| variants(Path::new(row)))).chain(checkout_sandboxes).collect();
    let within = |roots: &[PathBuf]| paths.iter().all(|path| roots.iter().any(|row| inside(row, path)));
    let refuse = |reason| Err(Refusal { operation: operation.to_owned(), root: root.clone(), reason });
    let partition = names(&SCHEMA["live"]["partitionParent"]);
    let partitions: Vec<PathBuf> = live.iter().map(|row| partition.iter().fold(row.clone(), |path, part| path.join(part))).collect();
    if paths.iter().any(|path| partitions.iter().any(|row| inside(row, path))) { return refuse("live"); }
    if within(&sandbox) || within(&temporary) { return grant(if directory.symlink_metadata().is_ok() { Kind::Sandbox } else { Kind::Unmaterialized }); }
    if paths.iter().any(|path| live.iter().any(|row| inside(row, path))) { return refuse("live"); }
    if directory.symlink_metadata().is_err() { return grant(Kind::Unmaterialized); }
    refuse("outside")
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
