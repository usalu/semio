//! 🔗️ Resolves declared dependencies and module specifiers into project edges.

use super::infer::RootConfig;
use super::roster::dir_of;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// 🔗️ One resolved project edge.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Edge { pub from: String, pub to: String, pub kind: &'static str }

/// 🔗️ The bare module specifiers and the already owner-resolved relative targets of the source files one project owns.
#[derive(Default)]
pub struct ProjectImports { pub production: BTreeSet<String>, pub test: BTreeSet<String>, pub relative_production: BTreeSet<String>, pub relative_test: BTreeSet<String> }

/// 🔗️ Everything edge resolution reads.
pub struct World<'a> {
    pub owners: BTreeMap<&'a str, &'a str>,
    pub configs: &'a BTreeMap<String, RootConfig>,
}

const BUILTINS: [&str; 46] = ["assert", "async_hooks", "buffer", "child_process", "cluster", "console", "constants", "crypto", "dgram", "diagnostics_channel", "dns", "domain", "events", "fs", "http", "http2", "https", "inspector", "module", "net", "os", "path", "perf_hooks", "process", "punycode", "querystring", "readline", "repl", "stream", "string_decoder", "sys", "timers", "tls", "trace_events", "tty", "url", "util", "v8", "vm", "wasi", "worker_threads", "zlib", "bun", "test", "sqlite", "sea"];

/// 📍️ Normalizes a relative path against a base directory; `None` when it leaves the workspace.
pub fn join(base: &str, relative: &str) -> Option<String> {
    let mut parts: Vec<&str> = if base.is_empty() { Vec::new() } else { base.split('/').collect() };
    for part in relative.split('/') {
        match part { "" | "." => {} ".." => { parts.pop()?; } other => parts.push(other) }
    }
    Some(parts.join("/"))
}

impl World<'_> {
    /// 🏛️ The project owning a path: the one with the longest root that is the path or a parent of it.
    pub fn owner_of(&self, path: &str) -> Option<&str> {
        let mut candidate = path;
        loop {
            if let Some(name) = self.owners.get(candidate) { return Some(name); }
            if candidate.is_empty() { return None; }
            candidate = dir_of(candidate);
        }
    }

    fn lookup(&self, key: &str, read: impl Fn(&Value) -> Option<String>) -> BTreeMap<String, String> {
        let mut found = BTreeMap::new();
        for (root, name) in &self.owners {
            if let Some(config) = self.configs.get(*root) {
                if let Some(entry) = config.get(key) { if let Some(value) = read(&entry.manifest) { found.entry(value).or_insert_with(|| (*name).to_owned()); } }
            }
        }
        found
    }

    fn workspace_dependency(&self, root: &str, alias: &str) -> Option<(String, Value)> {
        let mut directory = root;
        loop {
            if let Some(read) = self.configs.get(directory).and_then(|config| config.get("Cargo.toml")) {
                if let Some(spec) = read.manifest["tables"]["workspace.dependencies"].get(alias) { return Some((directory.to_owned(), spec.clone())); }
            }
            if directory.is_empty() { return None; }
            directory = dir_of(directory);
        }
    }
}

fn text(value: &Value) -> Option<String> { value.as_str().map(str::to_owned) }

/// 🔗️ Resolves the declared and imported dependencies of every named project into edges and external package names.
pub fn edges(world: &World<'_>, imports: &BTreeMap<String, ProjectImports>, ownerless: &str) -> (Vec<Edge>, BTreeMap<String, BTreeSet<String>>) {
    let by_package = world.lookup("package.json", |manifest| text(&manifest["name"]));
    let by_crate = world.lookup("Cargo.toml", |manifest| text(&manifest["name"]));
    let by_module = world.lookup("go.mod", |manifest| text(&manifest["module"]));
    let projects: BTreeSet<&str> = world.owners.values().copied().collect();
    let mut found = BTreeSet::new();
    let mut externals: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut add = |from: &str, to: Option<&str>, kind: &'static str| {
        if let Some(to) = to.filter(|to| *to != from) { found.insert(Edge { from: from.to_owned(), to: to.to_owned(), kind }); }
    };
    for (root, from) in &world.owners {
        let Some(config) = world.configs.get(*root) else { continue; };
        if let Some(read) = config.files.iter().map(|(_, read)| &read.manifest).find(|manifest| manifest["format"] == "project.json") {
            for name in read["implicitDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str) { add(from, projects.get(name).copied(), "implicit"); }
        }
        if let Some(read) = config.get("package.json") {
            for (section, kind) in [("dependencies", "package"), ("peerDependencies", "package"), ("optionalDependencies", "package"), ("devDependencies", "dev-package")] {
                for name in read.manifest[section].as_object().into_iter().flat_map(|fields| fields.keys()) {
                    match by_package.get(name) { Some(target) => add(from, Some(target), kind), None => { externals.entry((*from).to_owned()).or_default().insert(name.clone()); } }
                }
            }
        }
        if let Some(read) = config.get("Cargo.toml") {
            for (table, specs) in read.manifest["tables"].as_object().into_iter().flatten() {
                let kind = if table.ends_with("dev-dependencies") { "dev-cargo" } else if table.ends_with("build-dependencies") { "build-cargo" } else if table == "workspace.dependencies" { continue; } else { "cargo" };
                for (alias, spec) in specs.as_object().into_iter().flatten() {
                    let (base, spec) = if spec["workspace"] == true { world.workspace_dependency(root, alias).unwrap_or(((*root).to_owned(), spec.clone())) } else { ((*root).to_owned(), spec.clone()) };
                    let crate_name = spec["package"].as_str().unwrap_or(alias);
                    let target = spec["path"].as_str().and_then(|path| join(&base, path)).and_then(|path| world.owner_of(&path).map(str::to_owned)).or_else(|| by_crate.get(crate_name).cloned());
                    add(from, target.as_deref(), kind);
                }
            }
        }
        if let Some(read) = config.get("go.mod") {
            for row in read.manifest["requires"].as_array().into_iter().flatten().filter_map(|row| row[0].as_str()) {
                let target = by_module.iter().filter(|(module, _)| row == module.as_str() || row.starts_with(&format!("{module}/"))).max_by_key(|(module, _)| module.len()).map(|(_, name)| name.as_str());
                add(from, target, "go");
            }
        }
    }
    for (from, facts) in imports {
        if from == ownerless { continue; }
        for (targets, kind) in [(&facts.relative_production, "import"), (&facts.relative_test, "test-import")] {
            for target in targets { add(from, Some(target), kind); }
        }
        for (specifiers, kind) in [(&facts.production, "import"), (&facts.test, "test-import")] {
            for specifier in specifiers {
                if specifier.starts_with("node:") { continue; }
                let package = if specifier.starts_with('@') { specifier.splitn(3, '/').take(2).collect::<Vec<_>>().join("/") } else { specifier.split('/').next().unwrap_or("").to_owned() };
                if BUILTINS.contains(&package.as_str()) { continue; }
                match by_package.get(&package) { Some(target) => add(from, Some(target), kind), None => { externals.entry(from.clone()).or_default().insert(package); } }
            }
        }
    }
    (found.into_iter().collect(), externals)
}
