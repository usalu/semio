//! 🕸️ The import closure of a producer script, resolved natively: the relative specifiers of its `.ts`/`.mjs`/`.js` files (with the TypeScript `.js` to `.ts` convention and `index` files), the entry and subpaths of the workspace packages of the root `package.json`, and for any other bare specifier only that package's own dependency line and lock entry (rows of the root `package.json` and `bun.lock`); built-in modules are not files. Every resolved file is an input of the producer, so an edit anywhere below the script makes its record stale.
//! @see ../../🧬️schema/generated.json

use super::Files;
use crate::policy;
use semio_framework_repo_cargo_lanes::normalize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn identifier(byte: u8) -> bool { byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$' }

fn blank(bytes: &[u8], mut at: usize) -> usize {
    while bytes.get(at).is_some_and(u8::is_ascii_whitespace) { at += 1; }
    at
}

/// 🔎️ The string operands of `from "x"`, `import "x"`, `import("x")` and `require("x")` of a source text, in order; a mention in a comment or a string counts as well, so the closure may only be larger than the real one.
pub fn specifiers(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let (mut found, mut at) = (Vec::new(), 0);
    while at < bytes.len() {
        if !identifier(bytes[at]) || (at > 0 && (identifier(bytes[at - 1]) || bytes[at - 1] == b'.')) { at += 1; continue; }
        let end = at + bytes[at..].iter().take_while(|byte| identifier(**byte)).count();
        let word = &bytes[at..end];
        if matches!(word, b"from" | b"import" | b"require") {
            let mut next = blank(bytes, end);
            if word != b"from" && bytes.get(next) == Some(&b'(') { next = blank(bytes, next + 1); }
            if let Some(quote) = bytes.get(next).copied().filter(|byte| matches!(byte, b'"' | b'\'')) {
                if let Some(length) = bytes[next + 1..].iter().position(|byte| *byte == quote || *byte == b'\n').filter(|length| bytes[next + 1 + length] == quote) { found.push(source[next + 1..next + 1 + length].to_owned()); }
            }
        }
        at = end;
    }
    found
}

fn listed(name: &str) -> Vec<&'static str> { policy()[name].as_array().expect("policy list").iter().filter_map(|value| value.as_str()).collect() }

fn is_file(path: &Path) -> bool { std::fs::symlink_metadata(path).is_ok_and(|facts| facts.is_file()) }

fn suffixed(path: &Path, extension: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(extension);
    PathBuf::from(name)
}

fn resolve_path(base: &Path) -> Option<PathBuf> {
    let extensions = listed("resolveExtensions");
    let name = base.to_string_lossy();
    let mut options = vec![base.to_owned()];
    options.extend(extensions.iter().map(|extension| suffixed(base, extension)));
    for (from, to) in [(".js", ".ts"), (".mjs", ".mts"), (".cjs", ".cts")] { if let Some(stem) = name.strip_suffix(from) { options.insert(1, PathBuf::from(format!("{stem}{to}"))); } }
    options.extend(extensions.iter().map(|extension| base.join(format!("index{extension}"))));
    options.into_iter().find(|path| is_file(path))
}

struct Packages<'a> { root: &'a Path, index: Option<BTreeMap<String, PathBuf>> }

impl Packages<'_> {
    fn index(&mut self) -> &BTreeMap<String, PathBuf> {
        let root = self.root;
        self.index.get_or_insert_with(|| {
            let manifest: serde_json::Value = std::fs::read(root.join(policy()["workspaceManifest"].as_str().expect("manifest"))).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
            let declared = manifest["workspaces"].as_array().or_else(|| manifest["workspaces"]["packages"].as_array()).cloned().unwrap_or_default();
            let mut directories = Vec::new();
            for entry in declared.iter().filter_map(|value| value.as_str()) {
                match entry.strip_suffix("/*") {
                    Some(parent) => directories.extend(std::fs::read_dir(root.join(parent)).into_iter().flatten().flatten().map(|child| child.path())),
                    None => directories.push(root.join(entry)),
                }
            }
            directories.into_iter().filter_map(|directory| {
                let row: serde_json::Value = serde_json::from_slice(&std::fs::read(directory.join("package.json")).ok()?).ok()?;
                Some((row["name"].as_str()?.to_owned(), normalize(&directory)))
            }).collect()
        })
    }

    fn lookup(&mut self, specifier: &str) -> Option<(PathBuf, Option<PathBuf>)> {
        let parts: Vec<&str> = specifier.splitn(if specifier.starts_with('@') { 3 } else { 2 }, '/').collect();
        let name = parts[..parts.len().min(if specifier.starts_with('@') { 2 } else { 1 })].join("/");
        let directory = self.index().get(&name)?.clone();
        let subpath = specifier.strip_prefix(&name).map(|rest| rest.trim_start_matches('/')).filter(|rest| !rest.is_empty());
        let entry = match subpath {
            Some(rest) => resolve_path(&normalize(&directory.join(rest))),
            None => {
                let row: serde_json::Value = std::fs::read(directory.join("package.json")).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
                let declared = ["module", "main"].iter().find_map(|key| row[*key].as_str()).or_else(|| row["exports"].as_str()).or_else(|| ["import", "default"].iter().find_map(|key| row["exports"]["."][*key].as_str()).or(row["exports"]["."].as_str()));
                declared.and_then(|path| resolve_path(&normalize(&directory.join(path)))).or_else(|| resolve_path(&directory.join("index"))).or_else(|| resolve_path(&directory.join("src/index")))
            }
        };
        Some((directory.join("package.json"), entry))
    }
}

fn inside(root: &Path, path: &Path) -> bool { path.starts_with(root) && !path.components().any(|part| part.as_os_str() == "node_modules") }

pub(super) fn closure(root: &Path, script: &Path, files: &mut Files) -> bool {
    let code = listed("codeExtensions");
    let (mut seen, mut stack) = (BTreeSet::new(), vec![script.to_owned()]);
    let mut packages = Packages { root, index: None };
    while let Some(file) = stack.pop() {
        if !seen.insert(file.clone()) || !is_file(&file) { continue; }
        if !files.insert(file.clone()) { return false; }
        if !file.extension().is_some_and(|extension| code.contains(&format!(".{}", extension.to_string_lossy()).as_str())) { continue; }
        let Ok(bytes) = std::fs::read(&file) else { continue };
        for specifier in specifiers(&String::from_utf8_lossy(&bytes)) {
            let target = if specifier.starts_with('.') { file.parent().and_then(|parent| resolve_path(&normalize(&parent.join(&specifier)))) }
                else if listed("builtinPrefixes").iter().any(|prefix| specifier.starts_with(prefix)) { None }
                else {
                    match packages.lookup(&specifier) {
                        Some((manifest, entry)) => { if is_file(&manifest) && !files.insert(manifest) { return false; } entry }
                        None => { files.externals.insert(package_name(&specifier)); None }
                    }
                };
            if let Some(target) = target.filter(|target| inside(root, target)) { stack.push(target); }
        }
    }
    true
}

/// 🕸️ The files the script and everything it imports resolve to below the root and the names of the external packages it imports; `None` when they exceed the policy.
pub fn imported(root: &Path, script: &Path) -> Option<(BTreeSet<PathBuf>, BTreeSet<String>)> {
    let mut files = Files { found: BTreeSet::new(), budget: policy()["maximumInputFiles"].as_u64().expect("limit") as usize, externals: BTreeSet::new() };
    closure(root, &normalize(script), &mut files).then_some((files.found, files.externals))
}

/// 📦️ The package a bare specifier names: the first segment, or the first two of a scoped one.
fn package_name(specifier: &str) -> String { specifier.splitn(if specifier.starts_with('@') { 3 } else { 2 }, '/').take(if specifier.starts_with('@') { 2 } else { 1 }).collect::<Vec<_>>().join("/") }

fn quoted(line: &str) -> Vec<&str> { line.split('"').skip(1).step_by(2).collect() }

/// 🔒️ The rows an external package stamps: the digest of its dependency line in the root `package.json` (`section name range`, or `-`) under `package.json#<name>` and of its own entry of the lock file (name, resolved version and integrity, or `-`) under `bun.lock#<name>`; no other line of either file counts.
pub(super) fn rows(root: &Path, names: &BTreeSet<String>) -> BTreeMap<String, String> {
    let manifest_name = policy()["workspaceManifest"].as_str().expect("manifest");
    let lock_name = policy()["lockFile"].as_str().expect("lock");
    let manifest: serde_json::Value = std::fs::read(root.join(manifest_name)).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
    let lock = std::fs::read_to_string(root.join(lock_name)).unwrap_or_default();
    let sum = |text: Option<String>| text.map_or_else(|| "-".to_owned(), |text| semio_framework_hash::sha256_hex(text.as_bytes()));
    names.iter().flat_map(|name| {
        let declared = listed("dependencySections").into_iter().find_map(|section| manifest[section][name.as_str()].as_str().map(|range| format!("{section}\t{name}\t{range}")));
        let prefix = format!("\"{name}\": [");
        let entry = lock.lines().map(str::trim_start).find(|line| line.starts_with(&prefix)).map(|line| {
            let strings = quoted(&line[prefix.len() - 1..]);
            format!("{name}\t{}\t{}", strings.first().copied().unwrap_or("-"), strings.iter().rev().find(|text| text.starts_with("sha")).copied().unwrap_or("-"))
        });
        [(format!("{manifest_name}#{name}"), sum(declared)), (format!("{lock_name}#{name}"), sum(entry))]
    }).collect()
}
