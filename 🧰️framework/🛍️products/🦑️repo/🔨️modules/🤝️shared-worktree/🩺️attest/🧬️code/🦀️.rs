//! 🧬️ The digest of the code of a module: the sha256 over the module sources and the files they import, as `codeDigestV1` of the TypeScript twin spells it, so that a fleet that admits code by this digest accepts the Rust daemon of the same worktree.
//! @see ../🟦️.ts `codeDigestV1`
//! @see ../../🛡️resilience/🧱️attestation-support/🟦️.ts `moduleSourcesV1` `importClosureV1`

use semio_framework_hash::{hex_lower, Sha256};
use std::{collections::{BTreeMap, BTreeSet}, fs, io, path::{Component, Path, PathBuf}, rc::Rc, time::{Duration, Instant}};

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

/// 🕳️ One file that the code of a role needs and the tree does not hold: `path` is the file that names it (empty for an entry), `target` the missing file, both relative to the root, `kind` is `import` for a static import (or an entry) and `read` for a literal `new URL("./x.json", …)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hole { pub path: String, pub target: String, pub kind: &'static str }

fn line_start(text: &[char], at: usize) -> bool { at == 0 || matches!(text[at - 1], '\n' | '\r') }

fn skip_blanks(text: &[char], mut at: usize) -> usize { while matches!(text.get(at), Some(' ' | '\t')) { at += 1; } at }

fn find_from(text: &[char], from: usize, needle: &str) -> Option<usize> { let width = needle.chars().count(); (from..text.len().saturating_sub(width - 1)).find(|&at| starts(text, at, needle)) }

/// 🧹️ The text without the block comments that start a line and without the whole-line `//` comments (the twin of the two expressions of `roleClosureV1`): a mention of an import or a read in a comment is no import and no read.
pub fn without_comments(source: &str) -> Vec<char> {
    let text: Vec<char> = source.chars().collect();
    let (mut blocks, mut at) = (Vec::with_capacity(text.len()), 0);
    while at < text.len() {
        if line_start(&text, at) {
            let open = skip_blanks(&text, at);
            if starts(&text, open, "/*") { if let Some(close) = find_from(&text, open + 2, "*/") { at = close + 2; continue; } }
        }
        blocks.push(text[at]);
        at += 1;
    }
    let (mut lines, mut at) = (Vec::with_capacity(blocks.len()), 0);
    while at < blocks.len() {
        if line_start(&blocks, at) && starts(&blocks, skip_blanks(&blocks, at), "//") { while at < blocks.len() && !matches!(blocks[at], '\n' | '\r') { at += 1; } continue; }
        lines.push(blocks[at]);
        at += 1;
    }
    lines
}

fn static_from(text: &[char], keyword: usize) -> Option<(String, usize)> {
    let after = keyword + 6;
    let begin = match text.get(after) {
        Some(letter) if space(*letter) => { let next = skip_space(text, after); if starts(text, next, "type") && !text.get(next + 4).is_some_and(|letter| word(*letter)) { return None; } after }
        Some('{' | '*') => after,
        _ => return None,
    };
    let mut at = begin;
    while at < text.len() {
        if (at == 0 || !word(text[at - 1])) && starts(text, at, "from") { if let Some(found) = quoted(text, skip_space(text, at + 4)) { return Some(found); } }
        if matches!(text[at], '"' | '\'' | ';') { return None; }
        at += 1;
    }
    None
}

/// 📌️ The specifiers of the static imports of a source (`import x from "./a"`, `export * from "./b"`, `import "./c"`, also written without a space as `import{x}from"./a"`; never `import type` or `export type`, never a dynamic import), in order, as the expression of `missingStaticImportsV1` finds them: the keyword starts a line.
pub fn static_specifiers(text: &[char]) -> Vec<String> {
    let (mut found, mut at) = (Vec::new(), 0);
    while at < text.len() {
        if !line_start(text, at) { at += 1; continue; }
        let keyword = skip_blanks(text, at);
        let matched = if starts(text, keyword, "import") || starts(text, keyword, "export") { static_from(text, keyword).or_else(|| if starts(text, keyword, "import") { quoted(text, skip_space(text, keyword + 6)) } else { None }) } else { None };
        match matched { Some((name, end)) => { found.push(name); at = end; } None => at += 1 }
    }
    found
}

/// 📖️ The literal relative addresses of `new URL("./x.json", …)` in a source, the files a module reads at run time, in order: a literal that starts with `./` or `../`, holds no `$` and no backtick and is followed by `,` or `)`.
pub fn url_reads(text: &[char]) -> Vec<String> {
    let mut found = Vec::new();
    for at in 0..text.len() {
        if !starts(text, at, "new") || (at > 0 && word(text[at - 1])) || !text.get(at + 3).is_some_and(|letter| space(*letter)) { continue; }
        let call = skip_space(text, at + 3);
        if !starts(text, call, "URL(") { continue; }
        let quote = skip_space(text, call + 4);
        if !matches!(text.get(quote), Some('"' | '\'')) { continue; }
        let begin = quote + 1;
        let dots = if starts(text, begin, "../") { 3 } else if starts(text, begin, "./") { 2 } else { continue };
        let mut end = begin + dots;
        while end < text.len() && !matches!(text[end], '"' | '\'' | '`' | '$') { end += 1; }
        if end == begin + dots || !matches!(text.get(end), Some('"' | '\'')) || !matches!(text.get(skip_space(text, end + 1)), Some(',' | ')')) { continue; }
        found.push(text[begin..end].iter().collect());
    }
    found
}

type Scan = (BTreeSet<PathBuf>, BTreeSet<PathBuf>, BTreeSet<PathBuf>);

fn scan(cache: &mut BTreeMap<PathBuf, Option<Rc<Scan>>>, file: &Path, extensions: &[String]) -> Option<Rc<Scan>> {
    if let Some(known) = cache.get(file) { return known.clone(); }
    let name = file.to_string_lossy();
    let code = name.ends_with(".ts") || name.ends_with(".js") || name.ends_with(".mjs");
    let found = if !fs::metadata(file).is_ok_and(|info| info.is_file()) { None } else if !code { Some(Rc::new((BTreeSet::new(), BTreeSet::new(), BTreeSet::new()))) } else {
        fs::read(file).ok().map(|bytes| {
            let text = without_comments(&String::from_utf8_lossy(&bytes));
            let base = file.parent().unwrap_or(Path::new(""));
            let to = |list: Vec<String>| list.into_iter().filter(|name| name.starts_with('.')).map(|name| resolve(base, &name)).collect::<BTreeSet<_>>();
            let reads = url_reads(&text).into_iter().filter(|name| extensions.iter().any(|extension| name.ends_with(extension.as_str()))).map(|name| resolve(base, &name)).collect();
            let rest: String = text.iter().collect();
            Rc::new((to(static_specifiers(&text)), reads, to(specifiers(&rest))))
        })
    };
    cache.insert(file.to_owned(), found.clone());
    found
}

/// 🧭️ The closure of the code that a sidecar role runs (`entries`, `/` paths relative to `root`): every relative import that exists (static, dynamic and type-only) and every literal relative `new URL("./x.json", …)` read with one of `extensions` that exists, followed through the code files among them, as sorted `/` paths relative to `root`, with the holes: the static imports and literal reads of files that a static import or read reaches and the tree lacks, and the entries it lacks. A lazy import of an absent file is no hole, and neither is a hole behind one; comments are not read and the tests directories are not entered. Twin of `roleClosureV1`.
/// @see ../../🛡️resilience/🧱️attestation-support/🟦️.ts `roleClosureV1`
pub fn role_closure(root: &Path, entries: &[String], extensions: &[String]) -> (Vec<String>, Vec<Hole>) {
    let root = resolve(root, "");
    let (mut cache, mut holes, mut needed, mut seen) = (BTreeMap::new(), Vec::new(), Vec::<PathBuf>::new(), BTreeSet::<PathBuf>::new());
    let skipped = |file: &Path| relative(&root, file).split('/').any(|part| part == TESTS);
    let mut queue: Vec<(PathBuf, String)> = entries.iter().map(|path| (resolve(&root, path), String::new())).collect();
    let mut index = 0;
    while index < queue.len() {
        let (file, from) = queue[index].clone();
        index += 1;
        if seen.contains(&file) { continue; }
        let Some(found) = scan(&mut cache, &file, extensions) else { holes.push(Hole { path: from, target: relative(&root, &file), kind: "import" }); continue };
        seen.insert(file.clone());
        needed.push(file.clone());
        let path = relative(&root, &file);
        for target in found.0.union(&found.1) {
            if seen.contains(target) || skipped(target) { continue; }
            if scan(&mut cache, target, extensions).is_some() { queue.push((target.clone(), path.clone())); } else { holes.push(Hole { path: path.clone(), target: relative(&root, target), kind: if found.0.contains(target) { "import" } else { "read" } }); }
        }
    }
    let mut carried: BTreeSet<PathBuf> = needed.iter().cloned().collect();
    let mut more = needed;
    let mut index = 0;
    while index < more.len() {
        let file = more[index].clone();
        index += 1;
        let Some(found) = scan(&mut cache, &file, extensions) else { continue };
        for target in found.0.iter().chain(&found.1).chain(&found.2) {
            if carried.contains(target) || skipped(target) || scan(&mut cache, target, extensions).is_none() { continue; }
            carried.insert(target.clone());
            more.push(target.clone());
        }
    }
    let mut files: Vec<String> = carried.iter().map(|file| relative(&root, file)).collect();
    files.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    holes.sort_by(|left, right| left.path.as_bytes().cmp(right.path.as_bytes()).then_with(|| left.target.as_bytes().cmp(right.target.as_bytes())));
    (files, holes)
}

/// 🕳️ The files that the static imports from `entries` (`/` paths relative to `root`) name and the tree lacks, as `{path, target}` rows relative to `root`: a tree with such a hole fails at its first import on every machine that runs it. Twin of `missingStaticImportsV1`.
pub fn missing_static_imports(root: &Path, entries: &[String]) -> Vec<Hole> {
    let root = resolve(root, "");
    let (mut seen, mut queue, mut missing) = (BTreeSet::<PathBuf>::new(), entries.iter().map(|path| resolve(&root, path)).collect::<Vec<_>>(), Vec::new());
    while let Some(file) = queue.pop() {
        if !seen.insert(file.clone()) { continue; }
        let name = file.to_string_lossy();
        if !(name.ends_with(".ts") || name.ends_with(".js") || name.ends_with(".mjs")) { continue; }
        let Ok(bytes) = fs::read(&file) else { continue };
        let text: Vec<char> = String::from_utf8_lossy(&bytes).chars().collect();
        for specifier in static_specifiers(&text).into_iter().filter(|name| name.starts_with('.')) {
            let target = resolve(file.parent().unwrap_or(&root), &specifier);
            if fs::metadata(&target).is_ok_and(|info| info.is_file()) { queue.push(target); } else { missing.push(Hole { path: relative(&root, &file), target: relative(&root, &target), kind: "import" }); }
        }
    }
    missing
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
