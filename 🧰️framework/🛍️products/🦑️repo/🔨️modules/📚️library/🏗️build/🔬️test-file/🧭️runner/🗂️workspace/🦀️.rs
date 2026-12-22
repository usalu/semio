//! 🗂️ Resolves Cargo workspace test ownership from bounded checkout observations.

#[path = "📜️manifest/🦀️.rs"]
mod manifest;
#[path = "🧩️modules/🦀️.rs"]
mod modules;
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

use super::{ancestors, join, quoted_field, Read, Selection};
use manifest::{contains, directory, resolve, Scope, Target};
use modules::{Condition, Edge};
use semio_framework_toml_syntax::{parse, Value as Toml};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::{HashMap, HashSet}, rc::Rc, sync::LazyLock};

pub(crate) type List<'a> = dyn FnMut(&str) -> Option<Vec<(String, bool)>> + 'a;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Bounds { manifests: usize, sources: usize, bytes: usize, module_depth: usize, modules_per_target: usize }

static BOUNDS: LazyLock<Bounds> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("Cargo evidence schema");
    serde_json::from_value(schema["definitions"]["EvidenceBounds"]["const"].clone()).expect("Cargo evidence bounds")
});

/// 🧮️ Bounds the distinct manifest paths one plan observes.
pub(super) fn manifest_path_limit() -> usize { BOUNDS.manifests }

/// 🔭️ Retains one parsed manifest and whether its routing names are plain quoted spellings in the observed source.
pub(crate) struct ManifestObservation {
    pub(super) document: Rc<Toml>,
    pub(super) package_name_quoted: bool,
    pub(super) test_name_quoted: bool,
    pub(super) test_path_quoted: bool,
}

impl ManifestObservation {
    fn new(source: &str, document: Toml) -> Self {
        let quoted = |header: &str, key: &str, value: &Toml| value.text().is_some_and(|text| quoted_field(source, header, key) == Some(text));
        let test = document.get("test").items().first();
        let package_name_quoted = quoted("[package]", "name", document.get("package").get("name"));
        let test_name_quoted = test.is_some_and(|row| quoted("[[test]]", "name", row.get("name")));
        let test_path_quoted = test.is_some_and(|row| quoted("[[test]]", "path", row.get("path")));
        Self { document: Rc::new(document), package_name_quoted, test_name_quoted, test_path_quoted }
    }
}

pub(crate) enum Ownership {
    Selected(Selection),
    Refused { code: &'static str, targets: String },
}

#[derive(Default)]
pub(crate) struct Evidence {
    manifests: HashMap<String, Option<Rc<ManifestObservation>>>,
    scopes: HashMap<String, Rc<Scope>>,
    targets: HashMap<String, Rc<[Target]>>,
    sources: HashMap<String, Option<Rc<[Edge]>>>,
    bytes: usize,
}

impl Evidence {
    fn charge(&mut self, amount: usize) -> Option<()> {
        let next = self.bytes.checked_add(amount)?;
        if next > BOUNDS.bytes { return None; }
        self.bytes = next;
        Some(())
    }

    pub(super) fn manifest_observation(&mut self, path: &str, read: &mut Read<'_>, cancelled: &dyn Fn() -> bool) -> Option<Option<Rc<ManifestObservation>>> {
        if let Some(value) = self.manifests.get(path) { return Some(value.clone()); }
        if self.manifests.len() >= manifest_path_limit() || cancelled() { return None; }
        let observation = match read(path)? {
            Some(source) => {
                self.charge(source.len())?;
                Some(Rc::new(ManifestObservation::new(&source, parse(&source, cancelled).ok()?)))
            }
            None => None,
        };
        self.manifests.insert(path.to_owned(), observation.clone());
        Some(observation)
    }

    fn manifest(&mut self, path: &str, read: &mut Read<'_>, cancelled: &dyn Fn() -> bool) -> Option<Option<Rc<Toml>>> {
        Some(self.manifest_observation(path, read, cancelled)?.map(|row| row.document.clone()))
    }

    fn source(&mut self, path: &str, read: &mut Read<'_>, cancelled: &dyn Fn() -> bool) -> Option<Option<Rc<[Edge]>>> {
        if let Some(value) = self.sources.get(path) { return Some(value.clone()); }
        if self.sources.len() >= BOUNDS.sources || cancelled() { return None; }
        let edges = match read(path)? {
            Some(source) => {
                self.charge(source.len())?;
                Some(Rc::from(modules::edges(&source, cancelled)?))
            }
            None => None,
        };
        self.sources.insert(path.to_owned(), edges.clone());
        Some(edges)
    }

    fn scope(&mut self, path: &str, read: &mut Read<'_>, cancelled: &dyn Fn() -> bool) -> Option<Rc<Scope>> {
        if let Some(scope) = self.scopes.get(path) { return Some(scope.clone()); }
        let scope = Rc::new(manifest::scope(path, self, read, cancelled)?);
        self.scopes.insert(path.to_owned(), scope.clone());
        Some(scope)
    }

    fn targets(&mut self, path: &str, workspace: &Toml, package: &Toml, read: &mut Read<'_>, list: &mut List<'_>, cancelled: &dyn Fn() -> bool) -> Option<Rc<[Target]>> {
        if let Some(targets) = self.targets.get(path) { return Some(targets.clone()); }
        let targets = Rc::<[Target]>::from(manifest::targets(path, package, workspace.get("workspace"), read, list, cancelled)?);
        self.targets.insert(path.to_owned(), targets.clone());
        Some(targets)
    }

    pub(crate) fn select(&mut self, file: &str, rules: &Value, read: &mut Read<'_>, list: &mut List<'_>, cancelled: &dyn Fn() -> bool) -> Option<Ownership> {
        if rules["manifest"] != "Cargo.toml" { return None; }
        let mut anchors = Vec::new();
        let mut domains = Vec::new();
        for directory in ancestors(file) {
            for location in rules["manifestLocations"].as_array()? {
                let path = join(&resolve(directory, location.as_str()?)?, "Cargo.toml");
                if let Some(package) = self.manifest(&path, read, cancelled)?.filter(|row| row.get("package").get("name").text().is_some()) {
                    if domains.last().is_none_or(|last| *last != directory) { domains.push(directory); }
                    anchors.push((path, package));
                }
            }
        }
        let (first, package) = anchors.first()?;
        let owner = manifest::workspace_of(first, package, self, read, cancelled)?;
        let scope = self.scope(&owner, read, cancelled)?;
        if scope.packages.is_empty() { return None; }
        let mut candidates: Vec<_> = anchors.iter().map(|(manifest, _)| manifest.as_str()).collect();
        let anchored = candidates.iter().copied().collect::<HashSet<_>>();
        let mut fallback = Vec::new();
        let allow_fallback = package.get("package").get("workspace").text().is_some() && scope.root != "." && contains(&scope.root, file);
        for candidate in scope.packages.keys() {
            if anchored.contains(candidate.as_str()) { continue; }
            if domains.iter().take(2).any(|domain| contains(domain, candidate)) {
                if scope.admits(candidate)? { candidates.push(candidate); }
            } else if allow_fallback {
                fallback.push(candidate.as_str());
            }
        }
        let mut selected = Vec::new();
        let mut uncertain = Vec::new();
        for phase in 0..2 {
            if phase == 1 && (!selected.is_empty() || !uncertain.is_empty()) { break; }
            for &candidate in if phase == 0 { &candidates } else { &fallback } {
                if phase == 1 && !scope.admits(candidate)? { continue; }
                let member = scope.packages.get(candidate);
                let (package, workspace) = if let Some(package) = member {
                    (package, scope.document.clone())
                } else {
                    let (_, package) = anchors.iter().find(|(path, _)| path == candidate)?;
                    let authority = manifest::workspace_of(candidate, package, self, read, cancelled)?;
                    (package, self.manifest(&authority, read, cancelled)??)
                };
                let name = package.get("package").get("name").text()?;
                for target in self.targets(candidate, &workspace, package, read, list, cancelled)?.iter() {
                    let mut trace = Trace { evidence: self, read, requested: file, cancelled, seen: HashSet::new(), certain: false, uncertain: false };
                    let condition = if target.required_features { Condition::Unknown } else { Condition::Always };
                    if target.path == file {
                        trace.mark(condition);
                    } else {
                        trace.file(&target.path, directory(&target.path), target.name.is_some(), condition, 0)?;
                    }
                    if trace.uncertain || trace.certain {
                        if member.is_none() { return None; }
                        let row = (candidate, name, target.name.clone());
                        if trace.uncertain { uncertain.push(row); } else { selected.push(row); }
                    }
                }
            }
        }
        if cancelled() { return None; }
        let label = |rows: &[(&str, &str, Option<String>)]| rows.iter().map(|(_, name, target)| format!("{name}:{}", target.as_deref().unwrap_or("null"))).collect::<Vec<_>>().join(", ");
        if !uncertain.is_empty() { return Some(Ownership::Refused { code: "runner.cargo-conditional", targets: label(&uncertain) }); }
        if selected.len() > 1 { return Some(Ownership::Refused { code: "runner.cargo-ambiguous", targets: label(&selected) }); }
        let Some((manifest, name, target)) = selected.pop() else {
            return Some(Ownership::Refused { code: "runner.cargo-target", targets: String::new() });
        };
        let mut arguments = rules["arguments"].as_array()?.iter().map(|value| value.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?;
        arguments.extend(["test".into(), "--manifest-path".into(), manifest.into(), "-p".into(), name.into()]);
        let kind = if let Some(target) = &target { arguments.extend(["--test".into(), target.clone()]); "test" }
            else { arguments.push("--lib".into()); "lib" };
        Some(Ownership::Selected(Selection::Cargo { crate_: name.into(), kind, target, manifest: manifest.into(), program: "repo", arguments }))
    }
}

struct Trace<'a, 'r> {
    evidence: &'a mut Evidence,
    read: &'a mut Read<'r>,
    requested: &'a str,
    cancelled: &'a dyn Fn() -> bool,
    seen: HashSet<(String, String, bool, u8)>,
    certain: bool,
    uncertain: bool,
}

impl Trace<'_, '_> {
    fn mark(&mut self, condition: Condition) {
        self.certain |= condition == Condition::Always;
        self.uncertain |= condition == Condition::Unknown;
    }

    fn file(&mut self, path: &str, module: &str, test: bool, condition: Condition, depth: usize) -> Option<()> {
        if (self.cancelled)() || depth > BOUNDS.module_depth { return None; }
        if !self.seen.insert((path.into(), module.into(), test, condition as u8)) { return Some(()); }
        if self.seen.len() > BOUNDS.modules_per_target { return None; }
        let Some(edges) = self.evidence.source(path, self.read, self.cancelled)? else { return Some(()) };
        self.visit(&edges, directory(path), directory(path), module, test, condition, depth)
    }

    fn visit(&mut self, edges: &[Edge], base: &str, source: &str, module: &str, test: bool, condition: Condition, depth: usize) -> Option<()> {
        if (self.cancelled)() || depth > BOUNDS.module_depth { return None; }
        for edge in edges {
            let condition = condition.and(edge.condition);
            if condition == Condition::Never { continue; }
            let test = test || edge.test_only;
            if let Some(children) = &edge.body {
                let paths = edge.paths.iter().chain(edge.conventional.then_some(&edge.name));
                for path in paths {
                    let (Some(next), Some(module)) = (resolve(base, path), resolve(module, path)) else { continue; };
                    self.visit(children, &next, source, &module, test, condition, depth + 1)?;
                }
                continue;
            }
            if !edge.paths.is_empty() {
                for path in &edge.paths {
                    let Some(path) = resolve(if edge.include { source } else { base }, path) else { continue; };
                    if path == self.requested && (test || condition == Condition::Unknown) {
                        self.mark(condition);
                    } else {
                        self.file(&path, directory(&path), test, condition, depth + 1)?;
                    }
                }
            }
            if edge.conventional {
                let nested = join(module, &edge.name);
                let flat = format!("{nested}.rs");
                if self.requested != flat && !contains(&nested, self.requested) { continue; }
                let directory = join(&nested, "mod.rs");
                let targets = [flat, directory];
                let mut present = Vec::new();
                for target in &targets {
                    if self.evidence.source(target, self.read, self.cancelled)?.is_some() { present.push(target); }
                }
                if let [path] = present.as_slice() {
                    if *path == self.requested { self.mark(condition); }
                    else { self.file(path, &nested, test, condition, depth + 1)?; }
                }
                if present.len() > 1 { return None; }
            }
        }
        Some(())
    }
}
