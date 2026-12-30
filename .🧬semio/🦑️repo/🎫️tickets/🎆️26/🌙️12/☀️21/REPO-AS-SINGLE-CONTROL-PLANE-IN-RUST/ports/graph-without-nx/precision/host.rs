//! 🌳️ The engine host of the native producer: the tree on disk, the Rust source sets and a relative import closure. It marks itself inexact where only the TypeScript compiler could resolve, so the caller keeps the broad inputs.

use super::{normalize, Host};
use serde_json::{json, Value};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// 🌳️ `source_set` answers the `rust-source-set` document of a crate root with or without tests, `managers` the policy and descriptors of the package managers.
pub struct TreeHost<'a> {
    pub workspace: &'a Path,
    pub taxonomy: &'a Value,
    pub toolchain: &'a Value,
    pub manager_policy: &'a Value,
    pub managers: &'a [&'a Value],
    pub generated: &'a Value,
    pub source_set: &'a dyn Fn(&str, bool) -> Value,
    pub inexact: Cell<bool>,
    pub locks: RefCell<BTreeMap<String, String>>,
    pub manifests: OnceCell<Vec<String>>,
}

impl TreeHost<'_> {
    fn manifest(&self, directory: &str) -> Value {
        let path = self.workspace.join(directory).join("Cargo.toml");
        let text = std::fs::read_to_string(path).unwrap_or_default();
        semio_framework_toml_syntax::parse(&text, &|| false).map(|document| crate::manifest::toml_json(&document)).unwrap_or_default()
    }

    fn inherited(&self, directory: &str, name: &str) -> Option<(String, Value)> {
        let mut at = directory;
        loop {
            let found = self.manifest(at)["workspace"]["dependencies"][name].clone();
            if !found.is_null() { return Some((at.to_owned(), found)); }
            if at.is_empty() { return None; }
            at = at.rsplit_once('/').map_or("", |(head, _)| head);
        }
    }

    fn path_dependencies(&self, directory: &str, sections: &[&str]) -> Vec<String> {
        let manifest = self.manifest(directory);
        let bodies = std::iter::once(&manifest).chain(manifest["target"].as_object().into_iter().flatten().map(|(_, body)| body));
        let mut found = Vec::new();
        for body in bodies {
            for (name, spec) in sections.iter().flat_map(|section| body[*section].as_object().into_iter().flatten()) {
                let (base, spec) = if spec["workspace"] == true { self.inherited(directory, name).unwrap_or_else(|| (directory.to_owned(), spec.clone())) } else { (directory.to_owned(), spec.clone()) };
                if let Some(path) = spec["path"].as_str() { found.push(normalize(&format!("{base}/{path}"))); }
            }
        }
        found
    }

    fn walk_manifests(&self) -> Vec<String> {
        let skipped: Vec<&str> = self.generated.as_array().into_iter().flatten().filter_map(Value::as_str).chain([".🧬semio"]).collect();
        let (mut found, mut pending) = (Vec::new(), vec![String::new()]);
        while let Some(directory) = pending.pop() {
            for entry in std::fs::read_dir(self.workspace.join(&directory)).into_iter().flatten().flatten() {
                let Ok(name) = entry.file_name().into_string() else { continue };
                let path = if directory.is_empty() { name.clone() } else { format!("{directory}/{name}") };
                if self.opaque(&path) || matches!(path.as_str(), "compose" | "temp/compose") || skipped.contains(&name.as_str()) { continue; }
                match entry.file_type() {
                    Ok(kind) if kind.is_dir() => pending.push(path),
                    Ok(kind) if kind.is_file() && name == "Cargo.toml" => found.push(directory.clone()),
                    _ => {}
                }
            }
        }
        found.sort();
        found
    }
    fn file(&self, path: &str) -> bool { self.workspace.join(path).is_file() }

    fn external(&self, specifier: &str) -> bool {
        if ["node:", "bun:"].iter().any(|head| specifier.starts_with(head)) || specifier == "bun" { return true; }
        let parts = if specifier.starts_with('@') { 2 } else { 1 };
        let package = specifier.split('/').take(parts).collect::<Vec<_>>().join("/");
        let installed = std::fs::canonicalize(self.workspace.join("node_modules").join(package));
        installed.is_ok_and(|real| real.components().any(|part| part.as_os_str() == "node_modules"))
    }

    fn resolved(&self, file: &str) -> Vec<String> {
        let base = file.rsplit_once('/').map_or("", |(head, _)| head);
        let mut found = Vec::new();
        for specifier in crate::imports::specifiers(&self.read_text(file).unwrap_or_default()) {
            if !specifier.starts_with('.') {
                if !self.external(&specifier) { self.inexact.set(true); }
                continue;
            }
            let target = normalize(&format!("{base}/{specifier}"));
            let candidates = [target.clone(), format!("{target}.ts"), format!("{target}.tsx"), format!("{target}/🟦️.ts")];
            found.extend(candidates.into_iter().find(|candidate| self.file(candidate)));
        }
        found
    }
}

impl Host for TreeHost<'_> {
    fn opaque(&self, path: &str) -> bool { path.split('/').any(|part| part.starts_with(".output-capsule-") || part.starts_with(".retirement-")) }
    fn exists(&self, path: &str) -> bool { !path.is_empty() && self.workspace.join(path).exists() }
    fn read_text(&self, path: &str) -> Option<String> { std::fs::read_to_string(self.workspace.join(path)).ok() }
    fn list_directory(&self, path: &str) -> Vec<(String, bool)> {
        let entries = std::fs::read_dir(self.workspace.join(path)).into_iter().flatten().flatten();
        let mut found: Vec<(String, bool)> = entries.filter_map(|entry| Some((entry.file_name().into_string().ok()?, entry.file_type().ok()?.is_dir()))).collect();
        found.sort();
        found
    }
    fn kind(&self, id: &str) -> Option<(String, Vec<String>)> {
        let kind = self.taxonomy["fileKinds"].get(id)?;
        let chains = kind["extensionChains"].as_array()?.iter().filter_map(Value::as_str).map(str::to_owned).collect();
        Some((kind["emoji"].as_str()?.to_owned(), chains))
    }
    fn import_closure(&self, entries: &[String]) -> Vec<String> {
        let mut seen = BTreeSet::new();
        let mut pending = entries.to_vec();
        while let Some(file) = pending.pop() {
            if !self.file(&file) || !seen.insert(file.clone()) { continue; }
            pending.extend(self.resolved(&file));
        }
        seen.into_iter().collect()
    }
    fn imports(&self, file: &str, _: &str) -> Vec<String> { self.resolved(file) }
    fn manager_files(&self, ecosystem: &str, role: &str) -> Option<Vec<String>> {
        let selected = std::env::var(format!("SEMIO_PACKAGE_MANAGER_{}", ecosystem.to_uppercase())).ok().filter(|id| !id.is_empty());
        let id = selected.or_else(|| self.manager_policy["selection"][ecosystem].as_str().map(str::to_owned))?;
        let descriptor = self.managers.iter().find(|descriptor| descriptor["id"] == id.as_str())?;
        let names = if role == "locks" { &descriptor["locks"] } else { &descriptor["configurations"][role] };
        Some(names.as_array()?.iter().filter_map(|row| row.as_str().or_else(|| row["name"].as_str())).map(str::to_owned).collect())
    }
    fn cargo_manifests(&self) -> Vec<String> { self.manifests.get_or_init(|| self.walk_manifests()).clone() }
    fn cargo_roots(&self, directory: &str) -> Vec<String> {
        let mut found = vec![directory.to_owned()];
        let mut pending = self.path_dependencies(directory, &["dependencies", "dev-dependencies", "build-dependencies"]);
        while let Some(next) = pending.pop() {
            if found.contains(&next) { continue; }
            pending.extend(self.path_dependencies(&next, &["dependencies", "build-dependencies"]));
            found.push(next);
        }
        found.sort();
        found
    }
    fn cargo_sources(&self, root: &str, named: bool) -> Option<Vec<String>> {
        let document = (self.source_set)(root, named);
        Some(document["files"].as_array()?.iter().filter_map(Value::as_str).map(str::to_owned).collect())
    }
    fn cargo_toolchain(&self) -> Vec<String> { self.toolchain.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect() }
    fn cargo_identity(&self, directory: &str) -> Option<Value> {
        self.manifest(directory).get("package")?;
        let manifest = if directory.is_empty() { "Cargo.toml".to_owned() } else { format!("{directory}/Cargo.toml") };
        let (name, text) = crate::native::lock(&manifest);
        self.locks.borrow_mut().insert(name.clone(), text);
        Some(json!({"env": name}))
    }
}
