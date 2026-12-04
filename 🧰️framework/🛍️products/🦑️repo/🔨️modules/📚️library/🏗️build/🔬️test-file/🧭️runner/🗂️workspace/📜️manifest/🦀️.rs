//! 📜️ Binds Cargo member and target evidence to checkout-relative paths.

use super::{Evidence, List, Read, BOUNDS, ancestors, join};
use semio_framework_repo_workspace::Pattern;
use semio_framework_toml_syntax::Value as Toml;
use std::{collections::{BTreeMap, HashSet, VecDeque}, rc::Rc};

pub(super) fn directory(path: &str) -> &str { path.rsplit_once('/').map_or(".", |(parent, _)| parent) }

pub(super) fn resolve(base: &str, path: &str) -> Option<String> {
    if path.is_empty() || path.starts_with('/') || path.contains(['\\', ':', '\0']) { return None; }
    let mut parts = base.split('/').filter(|part| *part != ".").collect::<Vec<_>>();
    for part in path.split('/') {
        match part {
            ".." => { parts.pop()?; }
            "." | "" => {}
            _ => parts.push(part),
        }
    }
    Some(if parts.is_empty() { ".".into() } else { parts.join("/") })
}

pub(super) fn contains(base: &str, path: &str) -> bool {
    base == "." || path == base || path.strip_prefix(base).is_some_and(|tail| tail.starts_with('/'))
}

struct Excludes { literal: HashSet<String>, patterns: Vec<Pattern> }

impl Excludes {
    fn new(rows: Vec<String>) -> Option<Self> {
        let mut literal = HashSet::new();
        let mut patterns = Vec::new();
        for row in rows {
            if row.contains(['*', '?', '[', '{']) { patterns.push(Pattern::compile(&row).ok()?); }
            else { literal.insert(resolve(".", &row)?); }
        }
        Some(Self { literal, patterns })
    }

    fn contains(&self, relative: &str) -> bool {
        self.literal.contains(relative) || self.patterns.iter().any(|pattern| pattern.matches(relative))
    }
}

fn list(row: &Toml) -> Option<Vec<String>> {
    match row {
        Toml::Absent => Some(Vec::new()),
        Toml::Array(items) => items.iter().map(|value| value.text().map(str::to_owned)).collect(),
        _ => None,
    }
}

fn dependency_paths(document: &Toml, workspace: &Toml, owner: &str, root: &str) -> Option<Vec<String>> {
    let mut result = Vec::new();
    for section in std::iter::once(document).chain(document.get("target").entries().map(|(_, value)| value)) {
        for field in ["dependencies", "dev-dependencies", "build-dependencies"] {
            for (name, value) in section.get(field).entries() {
                let inherited = value.get("workspace").flag();
                let declaration = if inherited { workspace.get("dependencies").get(name) } else { value };
                if let Some(path) = declaration.get("path").text() {
                    if let Some(resolved) = resolve(if inherited { root } else { owner }, path) {
                        if contains(root, &resolved) { result.push(resolved); }
                    }
                }
            }
        }
    }
    Some(result)
}

pub(super) struct Scope {
    pub(super) root: String,
    pub(super) document: Rc<Toml>,
    pub(super) packages: BTreeMap<String, Rc<Toml>>,
    admitted: Vec<Pattern>,
    refused: Excludes,
}

impl Scope {
    pub(super) fn admits(&self, manifest: &str) -> Option<bool> {
        let relative = if self.root == "." { manifest } else { manifest.strip_prefix(&self.root)?.strip_prefix('/')? };
        Some(!self.refused.contains(relative) && (self.admitted.is_empty() || self.admitted.iter().any(|row| row.matches(relative))))
    }
}

pub(super) fn workspace_of(path: &str, document: &Toml, evidence: &mut Evidence, read: &mut Read<'_>, cancelled: &dyn Fn() -> bool) -> Option<String> {
    if let Some(explicit) = document.get("package").get("workspace").text() {
        let owner = join(&resolve(directory(path), explicit)?, "Cargo.toml");
        let resolved = evidence.manifest(&owner, read, cancelled)??;
        return (!resolved.get("workspace").absent()).then_some(owner);
    }
    for ancestor in ancestors(path) {
        let owner = join(ancestor, "Cargo.toml");
        if evidence.manifest(&owner, read, cancelled)?.is_some_and(|row| !row.get("workspace").absent()) {
            return Some(owner);
        }
    }
    None
}

pub(super) fn scope(path: &str, evidence: &mut Evidence, read: &mut Read<'_>, cancelled: &dyn Fn() -> bool) -> Option<Scope> {
    let root = directory(path);
    let document = evidence.manifest(path, read, cancelled)??;
    let workspace = document.get("workspace");
    let declared = list(workspace.get("members"))?;
    let cargo_excluded = Excludes::new(list(workspace.get("exclude"))?)?;
    let admission = workspace.get("metadata").get("semio").get("repository");
    let admitted = list(admission.get("member-manifests"))?.iter().map(|row| Pattern::compile(row).ok()).collect::<Option<Vec<_>>>()?;
    let refused = Excludes::new(list(admission.get("exclude-patterns"))?)?;
    if !admission.absent() && (admission.get("schema-version").whole() != Some(1) || admitted.is_empty()) { return None; }
    if declared.is_empty() && document.get("package").absent() { return None; }
    let mut pending = VecDeque::new();
    for member in declared {
        if member.contains(['*', '?', '[', '{']) { return None; }
        let directory = resolve(root, &member)?;
        if !contains(root, &directory) { return None; }
        pending.push_back(directory);
    }
    if !document.get("package").absent() { pending.push_front(root.into()); }
    let listed: HashSet<_> = pending.iter().cloned().collect();
    if listed.len() > BOUNDS.manifests { return None; }
    let mut discovered = listed.clone();
    let mut packages = BTreeMap::new();
    let mut names = HashSet::new();
    let mut seen = HashSet::new();
    while let Some(member) = pending.pop_front() {
        if cancelled() { return None; }
        if !seen.insert(member.clone()) { continue; }
        let relative = if root == "." { member.as_str() } else if member == root { "." } else { member.strip_prefix(root)?.strip_prefix('/')? };
        if cargo_excluded.contains(relative) { continue; }
        let manifest = join(&member, "Cargo.toml");
        let package = evidence.manifest(&manifest, read, cancelled)??;
        let explicit = !package.get("package").get("workspace").absent();
        if (explicit || !listed.contains(&member)) && workspace_of(&manifest, &package, evidence, read, cancelled)? != path {
            if listed.contains(&member) { return None; }
            continue;
        }
        let name = package.get("package").get("name").text()?;
        if !names.insert(name.to_owned()) { return None; }
        for dependency in dependency_paths(&package, workspace, &member, root)? {
            if discovered.insert(dependency.clone()) {
                if discovered.len() > BOUNDS.manifests { return None; }
                pending.push_back(dependency);
            }
        }
        packages.insert(manifest, package);
    }
    Some(Scope { root: root.into(), document, packages, admitted, refused })
}

#[derive(Clone)]
pub(super) struct Target {
    pub(super) path: String,
    pub(super) name: Option<String>,
    pub(super) required_features: bool,
}

fn conventional(owner: &str, name: &str, read: &mut Read<'_>) -> Option<Option<String>> {
    if name.contains(['/','\\',':']) { return None; }
    let flat = join(owner, &format!("tests/{name}.rs"));
    let dir = join(owner, &format!("tests/{name}/main.rs"));
    match (read(&flat)?.is_some(), read(&dir)?.is_some()) {
        (true, false) => Some(Some(flat)),
        (false, true) => Some(Some(dir)),
        (false, false) => Some(None),
        (true, true) => None,
    }
}

fn automatic_tests(package: &Toml, workspace: &Toml, declared: usize) -> bool {
    let flag = package.get("autotests");
    if !flag.absent() { return flag.flag(); }
    let edition = package.get("edition");
    let edition = if edition.get("workspace").flag() { workspace.get("package").get("edition") } else { edition };
    declared == 0 || matches!(edition.text(), Some("2018" | "2021" | "2024"))
}

pub(super) fn targets(manifest: &str, document: &Toml, workspace: &Toml, read: &mut Read<'_>, list: &mut List<'_>, cancelled: &dyn Fn() -> bool) -> Option<Vec<Target>> {
    let owner = directory(manifest);
    let package = document.get("package");
    let lib = document.get("lib");
    let mut result = Vec::new();
    if (lib.get("test").absent() || lib.get("test").flag()) && (!lib.absent() || package.get("autolib").absent() || package.get("autolib").flag()) {
        let path = resolve(owner, lib.get("path").text().unwrap_or("src/lib.rs"))?;
        result.push(Target { path, name: None, required_features: false });
    }
    let tests = document.get("test").items();
    let mut names = HashSet::new();
    let mut paths = HashSet::new();
    for row in tests {
        if cancelled() { return None; }
        let name = row.get("name").text()?;
        if !names.insert(name.to_owned()) { return None; }
        let path = match row.get("path").text() {
            Some(path) => resolve(owner, path)?,
            None => conventional(owner, name, read)??,
        };
        paths.insert(path.clone());
        result.push(Target { path, name: Some(name.into()), required_features: !row.get("required-features").items().is_empty() });
    }
    if automatic_tests(package, workspace, tests.len()) {
        let directory = join(owner, "tests");
        for (entry, is_directory) in list(&directory)? {
            if cancelled() { return None; }
            if entry.starts_with('.') { continue; }
            let (name, path) = if is_directory {
                (entry.as_str(), join(&directory, &format!("{entry}/main.rs")))
            } else if let Some(name) = entry.strip_suffix(".rs") {
                (name, join(&directory, &entry))
            } else { continue; };
            if names.contains(name) || paths.contains(&path) || read(&path)?.is_none() { continue; }
            if result.iter().any(|row| row.name.as_deref() == Some(name)) { return None; }
            result.push(Target { path, name: Some(name.into()), required_features: false });
        }
    }
    Some(result)
}
