//! 🧬️ The digest of the code of a module: the sha256 over the module sources and the files they import, as `codeDigestV1` of the TypeScript twin spells it, so that a fleet that admits code by this digest accepts the Rust daemon of the same worktree.
//! @see ../🟦️.ts `codeDigestV1`
//! @see ../../🛡️resilience/🧱️attestation-support/🟦️.ts `moduleSourcesV1` `importClosureV1`

use semio_framework_hash::{hex_lower, Sha256};
use std::{collections::BTreeSet, fs, io, path::{Component, Path, PathBuf}, time::{Duration, Instant}};

const SOURCE_NAMES: [&str; 2] = ["🟦️.ts", "📜️script.ts"];
const TESTS: &str = "🧪️tests";

/// 📌️ The module directory of the code of the worktree: `<worktree>/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree`.
pub fn code_root(worktree: &Path) -> PathBuf { ["🧰️framework", "🛍️products", "🦑️repo", "🔨️modules", "🤝️shared-worktree"].iter().fold(worktree.to_owned(), |base, part| base.join(part)) }

fn walk(directory: &Path, prefix: &str, into: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == TESTS || name == "node_modules" { continue; }
        let path = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
        let kind = entry.file_type()?;
        if kind.is_dir() { walk(&entry.path(), &path, into)?; } else if kind.is_file() && SOURCE_NAMES.contains(&name.as_str()) { into.push(path); }
    }
    Ok(())
}

/// 📍️ The path of the module below a worktree: the topology names the scripts of its sidecars relative to the worktree.
pub const MODULE_WORKTREE_PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree";

/// 🧷️ The scripts of the sidecars that run from the code the daemon runs (`root: "code"` in `🗺️topology/🔣️.json` of `root`) and lie in the module, as `/` paths relative to `root`.
pub fn code_sidecar_scripts(root: &Path) -> io::Result<Vec<String>> {
    let text = match fs::read_to_string(root.join("🗺️topology").join("🔣️.json")) { Ok(text) => text, Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()), Err(error) => return Err(error) };
    let topology: serde_json::Value = serde_json::from_str(&text).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let prefix = format!("{MODULE_WORKTREE_PATH}/");
    Ok(topology["sidecars"]["children"].as_array().into_iter().flatten()
        .filter(|child| child["root"].as_str() == Some("code"))
        .filter_map(|child| child["script"].as_str()?.strip_prefix(prefix.as_str()).map(str::to_owned))
        .filter(|path| path.split('/').fold(root.to_owned(), |base, part| base.join(part)).is_file())
        .collect())
}

/// 🧬️ The source files of the module: every `🟦️.ts` and `📜️script.ts` below `root`, tests excluded, and the scripts of its code sidecars, as sorted `/` paths relative to `root`.
pub fn module_sources(root: &Path) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    walk(root, "", &mut found)?;
    found.extend(code_sidecar_scripts(root)?);
    found.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    found.dedup();
    Ok(found)
}

fn word(letter: char) -> bool { letter.is_ascii_alphanumeric() || letter == '_' }

fn space(letter: char) -> bool { matches!(letter, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}') }

fn skip_space(text: &[char], mut at: usize) -> usize { while at < text.len() && space(text[at]) { at += 1; } at }

fn quoted(text: &[char], at: usize) -> Option<(String, usize)> {
    if !matches!(text.get(at), Some('"' | '\'')) { return None; }
    let mut end = at + 1;
    while end < text.len() && !matches!(text[end], '"' | '\'') { end += 1; }
    (end > at + 1 && end < text.len()).then(|| (text[at + 1..end].iter().collect(), end + 1))
}

fn starts(text: &[char], at: usize, name: &str) -> bool { name.chars().enumerate().all(|(offset, letter)| text.get(at + offset) == Some(&letter)) }

/// 🕸️ The specifiers of the `from "x"`, `import("x")` and `import "x"` forms of a source, in order, as the regular expression of the twin finds them.
pub fn specifiers(source: &str) -> Vec<String> {
    let text: Vec<char> = source.chars().collect();
    let (mut found, mut at) = (Vec::new(), 0);
    while at < text.len() {
        let boundary = at == 0 || !word(text[at - 1]);
        let matched = if !boundary { None } else if starts(&text, at, "from") { quoted(&text, skip_space(&text, at + 4)) } else if starts(&text, at, "import") {
            let after = skip_space(&text, at + 6);
            if text.get(after) == Some(&'(') { quoted(&text, skip_space(&text, after + 1)) } else { quoted(&text, after) }
        } else { None };
        match matched { Some((name, end)) => { found.push(name); at = end; } None => at += 1 }
    }
    found
}

fn resolve(base: &Path, name: &str) -> PathBuf {
    let joined = base.join(name);
    let mut parts: Vec<Component> = Vec::new();
    for component in joined.components() {
        match component { Component::CurDir => {} Component::ParentDir => { if matches!(parts.last(), Some(Component::Normal(_))) { parts.pop(); } } other => parts.push(other) }
    }
    parts.iter().collect()
}

fn relative(root: &Path, file: &Path) -> String {
    let (from, to): (Vec<Component>, Vec<Component>) = (root.components().collect(), file.components().collect());
    let common = from.iter().zip(&to).take_while(|(left, right)| left == right).count();
    let mut parts: Vec<String> = vec!["..".to_owned(); from.len() - common];
    parts.extend(to[common..].iter().map(|part| part.as_os_str().to_string_lossy().into_owned()));
    parts.join("/")
}

/// 🕸️ The files the module sources import beyond themselves, directly or through each other, as sorted `/` paths relative to `root` (outside the module they start with `..`).
pub fn import_closure(root: &Path, sources: &[String]) -> io::Result<Vec<String>> {
    let root = resolve(root, "");
    let own: BTreeSet<&str> = sources.iter().map(String::as_str).collect();
    let mut queue: Vec<PathBuf> = sources.iter().map(|path| resolve(&root, path)).collect();
    let mut scheduled: BTreeSet<PathBuf> = queue.iter().cloned().collect();
    let mut extra: Vec<String> = Vec::new();
    let mut index = 0;
    while index < queue.len() {
        let file = queue[index].clone();
        index += 1;
        let path = relative(&root, &file);
        if !own.contains(path.as_str()) { extra.push(path.clone()); }
        let name = file.to_string_lossy();
        if !(name.ends_with(".ts") || name.ends_with(".js") || name.ends_with(".mjs")) { continue; }
        let bytes = match fs::read(&file) { Ok(bytes) => bytes, Err(error) if error.kind() == io::ErrorKind::NotFound => { if !own.contains(path.as_str()) { extra.pop(); } continue; } Err(error) => return Err(error) };
        for name in specifiers(&String::from_utf8_lossy(&bytes)) {
            if !name.starts_with('.') { continue; }
            let target = resolve(file.parent().unwrap_or(&root), &name);
            if scheduled.contains(&target) { continue; }
            if fs::metadata(&target).is_ok_and(|info| info.is_file()) { scheduled.insert(target.clone()); queue.push(target); }
        }
    }
    extra.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    Ok(extra)
}

/// 🧬️ The sha256 over the module sources and the files they import: first every source (sorted by relative path), then every other file those sources import (sorted by the path relative to the module directory); each file contributes `path\0length\0bytes`.
pub fn code_digest(root: &Path) -> io::Result<String> {
    let own = module_sources(root)?;
    let extra = import_closure(root, &own)?;
    let mut hash = Sha256::new();
    for path in own.iter().chain(&extra) {
        let data = fs::read(path.split('/').fold(root.to_owned(), |base, part| base.join(part)))?;
        hash.update(format!("{path}\0{}\0", data.len()).as_bytes());
        hash.update(&data);
    }
    Ok(hex_lower(&hash.finalize()))
}

/// 🔭️ A cached reader of the code digest: it rereads the sources only when a size or modification time of a source or of a file they import changed.
pub struct Probe { root: PathBuf, signature: String, digest: String, closure: Vec<String> }

impl Probe {
    /// 🏭️ A probe of the code below `root`.
    pub fn new(root: PathBuf) -> Self { Self { root, signature: String::new(), digest: String::new(), closure: Vec::new() } }

    fn stamp(&self, paths: &[String]) -> String {
        paths.iter().map(|path| match fs::metadata(path.split('/').fold(self.root.clone(), |base, part| base.join(part))) {
            Ok(info) => format!("{path}:{}:{:?}", info.len(), info.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map(|elapsed| elapsed.as_nanos())),
            Err(_) => format!("{path}:-"),
        }).collect::<Vec<_>>().join("\n")
    }

    /// 🧬️ The current digest, `None` while the sources cannot be read.
    pub fn digest(&mut self) -> Option<String> {
        let own = module_sources(&self.root).ok()?;
        let next = format!("{}\n--\n{}", self.stamp(&own), self.stamp(&self.closure));
        if next != self.signature || self.digest.is_empty() {
            self.closure = import_closure(&self.root, &own).ok()?;
            self.digest = code_digest(&self.root).ok()?;
            self.signature = format!("{}\n--\n{}", self.stamp(&own), self.stamp(&self.closure));
        }
        Some(self.digest.clone())
    }
}

const NATIVE_ROOT: &str = "🧰️framework";
const NATIVE_FILES: [&str; 4] = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml"];
const NATIVE_SKIPPED: [&str; 7] = [TESTS, "🧫️fixtures", "target", "node_modules", "🗑️generated", ".cache", ".git"];
const NATIVE_FOREIGN: [&str; 4] = ["📋️project.json", "📋️build-owners.json", "🔒️dependencies.json", "package.json"];

fn native_walk(directory: &Path, prefix: &str, into: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if NATIVE_SKIPPED.contains(&name.as_str()) { continue; }
        let path = format!("{prefix}/{name}");
        let kind = entry.file_type()?;
        if kind.is_dir() { native_walk(&entry.path(), &path, into)?; }
        else if kind.is_file() && (name.ends_with(".rs") || name == "Cargo.toml" || (name.ends_with(".json") && !NATIVE_FOREIGN.contains(&name.as_str()) && !name.starts_with("tsconfig"))) { into.push(path); }
    }
    Ok(())
}

/// 🦀️ The files the native `repo` binary is built from: the workspace manifests and toolchain files of the worktree, then every `.rs`, `Cargo.toml` and `.json` below `🧰️framework` (tests, fixtures, build output and project metadata excluded), as sorted `/` paths relative to the worktree.
pub fn native_sources(worktree: &Path) -> io::Result<Vec<String>> {
    let mut found: Vec<String> = NATIVE_FILES.iter().filter(|name| name.split('/').fold(worktree.to_owned(), |base, part| base.join(part)).is_file()).map(|name| (*name).to_owned()).collect();
    native_walk(&worktree.join(NATIVE_ROOT), NATIVE_ROOT, &mut found)?;
    found.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    Ok(found)
}

/// 🦀️ The sha256 of the native sources: each file contributes `path\0length\0bytes` in byte order of the path. TypeScript edits do not move it, so a fleet that works on TypeScript builds the binary only when Rust, schemas or manifests change.
pub fn native_digest(worktree: &Path) -> io::Result<String> {
    let mut hash = Sha256::new();
    for path in native_sources(worktree)? {
        let data = fs::read(path.split('/').fold(worktree.to_owned(), |base, part| base.join(part)))?;
        hash.update(format!("{path}\0{}\0", data.len()).as_bytes());
        hash.update(&data);
    }
    Ok(hex_lower(&hash.finalize()))
}

/// 🔁️ The paths whose change makes the native digest stale: the manifests and toolchain files of the worktree that exist and the directory of the sources, so a cached run of the build script that embeds the digest is never reused for other sources.
pub fn native_watched(worktree: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = NATIVE_FILES.iter().map(|name| name.split('/').fold(worktree.to_owned(), |base, part| base.join(part))).filter(|path| path.is_file()).collect();
    found.push(worktree.join(NATIVE_ROOT));
    found
}

/// 🔭️ A cached reader of the native digest: the sources are walked at most once per `every`, since the walk touches every Rust file of the worktree.
pub struct NativeProbe { worktree: PathBuf, every: Duration, at: Option<Instant>, digest: Option<String> }

impl NativeProbe {
    /// 🏭️ A probe of the worktree that rereads at most every `every`.
    pub fn new(worktree: PathBuf, every: Duration) -> Self { Self { worktree, every, at: None, digest: None } }

    /// 🦀️ The current native digest; the last known one while a read fails, `None` before the first success.
    pub fn digest(&mut self) -> Option<String> {
        if self.at.is_none_or(|at| at.elapsed() >= self.every) {
            self.at = Some(Instant::now());
            if let Ok(fresh) = native_digest(&self.worktree) { self.digest = Some(fresh); }
        }
        self.digest.clone()
    }
}
