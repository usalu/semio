//! 🪟 Observes bounded standalone Cargo checkouts for a staged physical overlay.

use super::document::{self, observe};
use semio_framework_filesystem_workspace::{EntryFacts, Workspace};
use semio_framework_hash::sha256_hex;
use semio_framework_toml_syntax::{parse, Value};
use std::{collections::{BTreeMap, BTreeSet}, path::Path, sync::LazyLock};

static LIMITS: LazyLock<serde_json::Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("🧬️schema/native.json")).expect("Stage lock observation limits")
});

pub fn bound(name: &str) -> u64 {
    LIMITS["properties"][name]["const"].as_u64().expect("Stage lock observation limit")
}

pub struct Observation {
    pub files: BTreeMap<String, (EntryFacts, Vec<u8>)>,
    pub directories: BTreeSet<String>,
}

/// 🗂️ Copies only a finite physical directory with no path escapes or hidden Cargo config.
pub fn scan(root: &Path, workspace: &Workspace, checkout: bool, cancelled: &dyn Fn() -> bool) -> Option<Observation> {
    let mut files = BTreeMap::new();
    let mut directories = BTreeSet::new();
    let mut pending = vec![(root.to_owned(), String::new())];
    let mut entries = 0;
    let mut bytes = 0usize;
    let file_limit = bound("maximumFileBytes");
    let count_limit = bound("maximumFiles") as usize;
    let total_limit = bound("maximumBytes") as usize;
    while let Some((directory, prefix)) = pending.pop() {
        for item in std::fs::read_dir(&directory).ok()? {
            if cancelled() || entries >= count_limit { return None; }
            entries += 1;
            let item = item.ok()?;
            let label = item.file_name().into_string().ok()?;
            if checkout && prefix.is_empty() && matches!(label.as_str(), ".git" | ".cache" | "target" | "node_modules") { continue; }
            if label == ".cargo" { return None; }
            let path = if prefix.is_empty() { label } else { format!("{prefix}/{label}") };
            if !document::portable(&path) { return None; }
            let kind = item.file_type().ok()?;
            let facts = workspace.entry_facts(&path, cancelled).ok()??;
            if kind.is_dir() && facts.directory {
                directories.insert(path.clone());
                pending.push((item.path(), path));
            } else if kind.is_file() && !facts.directory {
                let file = observe(workspace, &path, file_limit, cancelled).ok()??;
                bytes = bytes.checked_add(file.1.len())?;
                if bytes > total_limit { return None; }
                files.insert(path, file);
            } else {
                return None;
            }
        }
    }
    Some(Observation { files, directories })
}

impl Observation {
    /// 📌 Binds replacements to existing Rust sources beneath the selected Cargo owner.
    pub fn staged_rust_replacements<'a>(&self, directory: &str, document: &document::Document,
        staged: impl Iterator<Item = (&'a str, &'a [u8])>, cancelled: &dyn Fn() -> bool,
    ) -> Option<BTreeMap<&'a str, &'a [u8]>> {
        let mut replacements = BTreeMap::new();
        let extension = super::ingress::compiler_source_extension();
        for (path, bytes) in staged {
            if cancelled() || !path.ends_with(extension) { return None; }
            let relative = if directory.is_empty() { path } else { path.strip_prefix(directory)?.strip_prefix('/')? };
            let (_, live) = self.files.get(relative)?;
            let expected = document.bases.get(path)?.as_deref()?;
            if sha256_hex(live) != expected { return None; }
            replacements.insert(relative, bytes);
        }
        Some(replacements)
    }

    /// 📌 Admits one physically contained lock owner before Cargo expands its actual member globs.
    pub fn cargo_scope(&self, staged: &[u8], nested: bool, cancelled: &dyn Fn() -> bool) -> Option<()> {
        if self.files.keys().any(|path| path.ends_with("/Cargo.lock")) || self.directories.iter().any(|directory| {
            let prefix = format!("{directory}/");
            self.files.range(prefix.clone()..).next().is_none_or(|(path, _)| !path.starts_with(&prefix))
        }) { return None; }
        let live = &self.files.get("Cargo.toml")?.1;
        let current = cargo_manifest(live, nested, true, cancelled)?;
        let selected = cargo_manifest(staged, nested, true, cancelled)?;
        let members = self.files.iter().filter(|(path, _)| path.ends_with("/Cargo.toml"));
        for (_, (_, bytes)) in members {
            if current.get("workspace").absent() || selected.get("workspace").absent() {
                return None;
            }
            cargo_manifest(bytes, false, false, cancelled)?;
        }
        Some(())
    }

    /// 🧷 Rechecks the original physical roster at the point of publication.
    pub fn still_current(&self, root: &Path, workspace: &Workspace, cancelled: &dyn Fn() -> bool) -> bool {
        scan(root, workspace, true, cancelled).is_some_and(|new| self.files == new.files && self.directories == new.directories)
    }
}

fn cargo_manifest(bytes: &[u8], nested: bool, owner: bool, cancelled: &dyn Fn() -> bool) -> Option<Value> {
    let document = parse(std::str::from_utf8(bytes).ok()?, cancelled).ok()?;
    let workspace = document.get("workspace");
    if (document.get("package").get("name").text().is_none() && (workspace.absent() || !owner))
        || document.get("package").get("workspace").text().is_some()
        || (nested && workspace.absent()) || (!owner && !workspace.absent())
        || !workspace.get("metadata").get("semio").absent()
        || !document.get("patch").absent() || !document.get("replace").absent()
        || !document.get("package").get("metadata").get("semio").get("preparation").absent() {
        return None;
    }
    let contained = |path: &Value| path.text().is_none_or(document::portable);
    if !contained(document.get("package").get("build")) || !contained(document.get("lib").get("path"))
        || ["bin", "test", "example", "bench"].iter().any(|name| {
            document.get(name).items().iter().any(|item| !contained(item.get("path")))
        }) {
        return None;
    }
    let member = |path: &str| !path.is_empty() && !path.contains(['\\', ':'])
        && path.split('/').all(|part| !part.is_empty() && part != ".." && !part.chars().any(char::is_control));
    if ["members", "exclude", "default-members"].into_iter().any(|key| {
        match workspace.get(key) {
            Value::Absent => false,
            Value::Array(values) => values.iter().any(|value| !value.text().is_some_and(member)),
            _ => true,
        }
    }) {
        return None;
    }
    let has_location = |owner: &Value| {
        ["dev_dependencies", "build_dependencies"].iter().any(|name| !owner.get(name).absent())
            || ["dependencies", "dev-dependencies", "build-dependencies"].into_iter().any(|name| {
                owner.get(name).entries().any(|(_, entry)| !entry.get("path").absent() || !entry.get("git").absent())
            })
    };
    if has_location(&document) || has_location(workspace) || document.get("target").entries().any(|(_, target)| has_location(target)) {
        return None;
    }
    Some(document)
}

/// 🧮 Verifies the exact one-package lock without reopening Cargo when there is no resolution graph.
pub fn verify_dependency_free_lock(manifest: &[u8], bytes: &[u8], cancelled: &dyn Fn() -> bool) -> Option<Result<(), String>> {
    let manifest = parse(std::str::from_utf8(manifest).ok()?, cancelled).ok()?;
    let package = manifest.get("package");
    let name = package.get("name").text()?;
    let version = package.get("version").text()?;
    let dependencies = |value: &Value| ["dependencies", "dev-dependencies", "build-dependencies"].iter()
        .any(|key| value.get(key).entries().next().is_some());
    if !manifest.get("workspace").get("members").items().is_empty() || dependencies(&manifest)
        || manifest.get("target").entries().any(|(_, target)| dependencies(target)) { return None; }
    let accepted = || {
        let document = parse(std::str::from_utf8(bytes).ok()?, cancelled).ok()?;
        let [locked] = document.get("package").items() else { return None; };
        (matches!(document.get("version").whole(), Some(3 | 4)) && locked.get("name").text() == Some(name)
            && locked.get("version").text() == Some(version)
            && locked.entries().all(|(key, _)| matches!(key, "version" | "name"))).then_some(())
    };
    Some(accepted().ok_or_else(|| format!("{name} {version}")))
}
