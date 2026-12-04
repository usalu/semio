//! 🪪️ Derives the graph host's implementation and endpoint from the authored policy.

use super::{host_policy, Environment, LIBRARY};
use semio_framework_hash::{hex_lower, sha256_hex, Sha256};
use serde_json::Value;
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use super::super::super::machine_state;

static SEALED: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../🏛️sealed/🔣️.json")).expect("sealed door policy"));

pub(super) fn digest(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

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

pub(super) fn revision(library: &Path) -> Option<String> {
    let names = host_policy()["serviceRevisionFiles"].as_array()?;
    let (directories, files): (Vec<_>, Vec<_>) = names.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?
        .into_iter().partition(|path| path.ends_with('/'));
    let boundaries: Vec<_> = directories.iter().map(|directory| machine_state::normalize(&library.join(directory))).collect();
    let imports_of = |path: &Path| {
        if !matches!(path.extension().and_then(|value| value.to_str()), Some("mjs" | "ts")) { return Vec::new(); }
        let Some(parent) = path.parent() else { return Vec::new(); };
        fs::read_to_string(path).map(|text| imports(&text).map(|name| machine_state::normalize(&parent.join(name))).collect()).unwrap_or_default()
    };
    let mut stack: Vec<_> = files.iter().flat_map(|file| imports_of(&library.join(file))).collect();
    let mut seen = HashSet::new();
    let mut closure = BTreeSet::new();
    while let Some(path) = stack.pop() {
        if !seen.insert(path.clone()) || !boundaries.iter().any(|bound| path.starts_with(bound) && path != *bound)
            || path.components().any(|part| matches!(part.as_os_str().to_str(), Some("🧪️tests" | "📖️texts")))
            || !matches!(path.extension().and_then(|value| value.to_str()), Some("mjs" | "ts" | "json")) || !path.is_file() { continue; }
        let file = relative(&path, library)?;
        if !files.contains(&file.as_str()) { closure.insert(file); }
        stack.extend(imports_of(&path));
    }
    let mut hash = Sha256::new();
    for path in files.into_iter().chain(closure.iter().map(String::as_str)) {
        hash.update(path.as_bytes());
        hash.update(b"\0");
        match fs::read(library.join(path)) {
            Ok(bytes) => hash.update(&bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => hash.update(b"absent"),
            Err(_) => return None,
        }
    }
    Some(hex_lower(&hash.finalize()))
}

pub(super) fn implementation(root: &Path, env: Environment<'_>) -> Option<String> {
    let seal = env(SEALED["modeVariable"].as_str()?).unwrap_or_default();
    let mode = if seal.is_empty() { SEALED["defaultMode"].as_str()? } else { &seal };
    if !mode.eq_ignore_ascii_case("live") || env("SEMIO_SOURCE_SNAPSHOT").is_some() { return None; }
    let policy = serde_json::from_slice::<Value>(&fs::read(root.join(LIBRARY).join("🏡️resident/🧬️schema/🔣️.json")).ok()?).ok()?;
    if policy != *super::SCHEMA { return None; }
    if let Some(selected) = env("SEMIO_SEALED_DOOR_DIGEST").filter(|value| digest(value, 64)) { return Some(selected); }
    let revision = revision(&root.join(LIBRARY))?;
    Some(sha256_hex(format!("live\0{}\0{seal}\0{revision}", root.to_str()?).as_bytes()))
}

pub(super) struct Runtime {
    pub(super) directory: PathBuf,
    pub(super) endpoint: PathBuf,
}

pub(super) fn checkout(start: &Path) -> Option<PathBuf> {
    let start = super::super::super::session_store::physical(start);
    if !start.is_absolute() || start.to_str().is_none() { return None; }
    Some(start.ancestors().find(|ancestor| ancestor.join(".git").exists() || ancestor.join(".🧬semio").exists())
        .map_or_else(|| start.clone(), Path::to_owned))
}

pub(super) fn runtime(implementation: &str, checkout: &Path, env: Environment<'_>) -> Option<Runtime> {
    let state = machine_state::declared(env).unwrap_or_default();
    let tag = sha256_hex(format!("semio-repo-host-v2\0{implementation}\0{}\0{}", checkout.to_str()?, state.to_str()?).as_bytes())[..12].to_owned();
    #[cfg(unix)]
    let (directory, endpoint) = {
        let uid = super::super::transport::user_id();
        let base = env("XDG_RUNTIME_DIR").filter(|path| !path.is_empty())
            .or_else(|| env("TMPDIR").filter(|path| !path.is_empty()).map(|path| path.trim_end_matches('/').to_owned()))
            .unwrap_or_else(|| "/tmp".into());
        let base = Path::new(&base);
        let socket = format!("h-{tag}.sock");
        [base.join("semio-repo").join(uid.to_string()), base.join(format!("sr{uid}"))].into_iter()
            .map(|path| { let directory = machine_state::normalize(&path); let endpoint = directory.join(&socket); (directory, endpoint) })
            .find(|(_, endpoint)| endpoint.as_os_str().len() <= 96)?
    };
    #[cfg(windows)]
    let (directory, endpoint) = {
        let base = env("LOCALAPPDATA").filter(|value| !value.is_empty()).map_or_else(std::env::temp_dir, PathBuf::from);
        (machine_state::normalize(&base.join("semio").join("repo").join("host")), PathBuf::from(format!(r"\\.\pipe\semio-repo-host--1-{tag}")))
    };
    Some(Runtime { directory, endpoint })
}
