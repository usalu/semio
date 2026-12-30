//! 🎯️ Derives the narrowed inputs of one target from its input precision rule over an injected host. Oracle: `deriveInputsV1` of the TypeScript producer, whose case file the test reads.

pub mod host;
mod scan;

use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub use scan::*;

const WORKSPACE: &str = "{workspaceRoot}/";
const SOURCES: [&str; 4] = [".ts", ".tsx", ".mts", ".cts"];
const SKIPPED: [&str; 2] = ["node_modules", ".git"];

/// 🧰️ The tree, taxonomy and dependency analyses the engine consults; it does no I/O itself.
pub trait Host {
    fn opaque(&self, path: &str) -> bool;
    fn exists(&self, path: &str) -> bool;
    fn read_text(&self, path: &str) -> Option<String>;
    fn list_directory(&self, path: &str) -> Vec<(String, bool)>;
    fn kind(&self, id: &str) -> Option<(String, Vec<String>)>;
    fn import_closure(&self, entries: &[String]) -> Vec<String>;
    fn imports(&self, file: &str, tsconfig: &str) -> Vec<String>;
    fn manager_files(&self, ecosystem: &str, role: &str) -> Option<Vec<String>>;
    fn cargo_manifests(&self) -> Vec<String>;
    fn cargo_roots(&self, directory: &str) -> Vec<String>;
    fn cargo_sources(&self, root: &str, named: bool) -> Option<Vec<String>>;
    fn cargo_toolchain(&self) -> Vec<String>;
    fn cargo_identity(&self, directory: &str) -> Option<Value>;
}

/// 🏷️ What a rule selects a target by.
pub struct Identity<'a> {
    pub project: &'a str,
    pub target: &'a str,
    pub command: Option<&'a str>,
    pub outputs: &'a [String],
}

fn list(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }

fn strings(value: &Value) -> Vec<String> { list(value).iter().filter_map(Value::as_str).map(str::to_owned).collect() }

/// 🧹️ First occurrences in order.
fn unique<T: PartialEq>(values: impl IntoIterator<Item = T>) -> Vec<T> {
    let mut found = Vec::new();
    for value in values { if !found.contains(&value) { found.push(value); } }
    found
}

/// 🔢️ The order of JavaScript string comparison.
fn sorted(mut values: Vec<String>) -> Vec<String> {
    values.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    values
}

/// 📍️ Resolves `.` and `..` segments.
pub fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part { "" | "." => {} ".." => { parts.pop(); } other => parts.push(other) }
    }
    parts.join("/")
}

fn parent(path: &str) -> &str { path.rsplit_once('/').map_or("", |(head, _)| head) }

fn source(path: &str) -> bool { SOURCES.iter().any(|end| path.ends_with(end)) }

fn extension(path: &str, admitted: impl Fn(&str) -> bool) -> bool { path.rsplit_once('.').is_some_and(|(_, tail)| !tail.is_empty() && admitted(tail)) }

fn plain_extension(path: &str) -> bool { extension(path, |tail| tail.bytes().all(|byte| byte.is_ascii_lowercase())) }

fn numbered_extension(path: &str) -> bool { extension(path, |tail| tail.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())) }

fn bare(pattern: &str) -> &str {
    let mut rest = pattern.strip_prefix('!').unwrap_or(pattern);
    rest = rest.strip_prefix(WORKSPACE).or_else(|| rest.strip_prefix("{projectRoot}/")).unwrap_or(pattern);
    while let Some(next) = rest.strip_prefix("./") { rest = next; }
    rest
}

/// ✅️ Refuses whole-repository patterns, unknown profiles, nested profiles, duplicate rules and unknown document keys.
pub fn admit(document: &Value) -> Result<(), String> {
    const KEYS: [&str; 8] = ["$schema", "version", "retained", "messages", "exclusions", "profiles", "routes", "rules"];
    if let Some(key) = document.as_object().and_then(|fields| fields.keys().find(|key| !KEYS.contains(&key.as_str()))) { return Err(format!("Input precision document refused: unknown key {key}")); }
    let profiles = &document["profiles"];
    let reads = profiles.as_object().into_iter().flatten().flat_map(|(_, profile)| list(&profile["reads"])).chain(list(&document["rules"]).iter().flat_map(|rule| list(&rule["reads"])));
    for pattern in reads.flat_map(|read| list(&read["globs"])).filter_map(Value::as_str) {
        if matches!(bare(pattern), "**/*" | "**" | "*") { return Err(format!("Input precision pattern selects the whole repository: {pattern}")); }
    }
    let mut ids = BTreeSet::new();
    for rule in list(&document["rules"]) {
        let id = rule["id"].as_str().unwrap_or_default();
        if !ids.insert(id) { return Err(format!("Input precision rule declared twice: {id}")); }
        for name in list(&rule["reads"]).iter().filter_map(|read| read["profile"].as_str()) {
            let Some(profile) = profiles.get(name) else { return Err(format!("Input precision rule {id} reads unknown profile {name}")); };
            if list(&profile["reads"]).iter().any(|inner| !inner["profile"].is_null()) { return Err(format!("Input precision profile {name} nests another profile")); }
        }
    }
    Ok(())
}

/// 🎯️ The first rule a target falls under.
pub fn select_rule<'a>(document: &'a Value, identity: &Identity<'_>) -> Option<&'a Value> {
    let tokens = identity.command.and_then(command_words).map(|(script, words)| [vec![script], words].concat()).unwrap_or_default();
    list(&document["rules"]).iter().find(|rule| {
        let select = &rule["select"];
        if select["project"] != identity.project { return false; }
        if select["targets"].is_null() && select["commands"].is_null() { return true; }
        list(&select["targets"]).iter().any(|target| target == identity.target)
            || list(&select["commands"]).iter().any(|head| { let head = strings(head); head.len() <= tokens.len() && head.iter().zip(&tokens).all(|(word, token)| word == token) })
    })
}

#[derive(Default)]
struct Parts { patterns: Vec<String>, files: Vec<String>, markers: Vec<Value> }

impl Parts {
    fn take(&mut self, other: Parts) {
        self.patterns.extend(other.patterns);
        self.files.extend(other.files);
        self.markers.extend(other.markers);
    }
}

/// 📊️ Crate name to directory; hidden trees never own a crate and the first directory of a name wins.
fn crate_index(host: &dyn Host) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for directory in host.cargo_manifests() {
        if directory.split('/').any(|part| part.starts_with('.')) { continue; }
        let manifest = if directory.is_empty() { "Cargo.toml".to_owned() } else { format!("{directory}/Cargo.toml") };
        if let Some(name) = host.read_text(&manifest).and_then(|text| package_name(&text)) { found.entry(name).or_insert(directory); }
    }
    found
}

/// ⛓️ The sources of the crates in the given directories and every path dependency they compile with.
fn crate_directories(directories: &[String], host: &dyn Host) -> Parts {
    let mut found = Parts::default();
    for directory in directories {
        found.markers.extend(host.cargo_identity(directory));
        for root in host.cargo_roots(directory) {
            let sources = host.cargo_sources(&root, directories.contains(&root));
            found.patterns.push(format!("{WORKSPACE}{root}/Cargo.toml"));
            match sources {
                Some(sources) => found.files.extend(sources.iter().map(|file| file.replacen(WORKSPACE, "", 1))),
                None => found.patterns.extend([format!("{WORKSPACE}{root}/**/*"), format!("!{WORKSPACE}{root}/**/target/**")]),
            }
        }
    }
    found.patterns.extend(host.cargo_toolchain().iter().map(|file| format!("{WORKSPACE}{file}")));
    Parts { patterns: unique(found.patterns), files: unique(found.files), markers: unique(found.markers) }
}

fn crates(packages: &[String], host: &dyn Host, index: &BTreeMap<String, String>) -> Result<Parts, String> {
    if packages.is_empty() { return Ok(Parts::default()); }
    let directories = packages.iter().map(|name| index.get(name).cloned().ok_or_else(|| format!("Unknown Cargo package: {name}"))).collect::<Result<Vec<_>, _>>()?;
    Ok(crate_directories(&directories, host))
}

fn directories_of(directories: &[String], host: &dyn Host) -> Parts {
    if directories.is_empty() { Parts::default() } else { crate_directories(directories, host) }
}

struct Program { include: Option<Vec<String>>, exclude: Option<Vec<String>>, files: Vec<String>, chain: Vec<String>, directory: String }

fn configuration(path: &str, host: &dyn Host, seen: &[String]) -> Result<Program, String> {
    if seen.iter().any(|known| known == path) { return Err(format!("TypeScript configuration cycle: {path}")); }
    let text = host.read_text(path).ok_or_else(|| format!("TypeScript configuration missing: {path}"))?;
    let json = parse_jsonc(&text)?;
    let directory = normalize(parent(path));
    let mut found = Program { include: None, exclude: None, files: Vec::new(), chain: Vec::new(), directory: directory.clone() };
    let parents = match &json["extends"] { Value::String(one) => vec![one.clone()], other => strings(other) };
    let chain_seen = [seen, &[path.to_owned()]].concat();
    for extends in parents.iter().filter(|extends| extends.starts_with('.')) {
        let resolved = normalize(&format!("{directory}/{extends}"));
        let file = if resolved.ends_with(".json") { resolved } else { format!("{resolved}.json") };
        let base = configuration(&file, host, &chain_seen)?;
        let rebase = |patterns: &[String]| patterns.iter().map(|pattern| normalize(&format!("{}/{pattern}", base.directory))).collect::<Vec<_>>();
        found.files.extend(rebase(&base.files));
        found.include = base.include.as_deref().map(rebase).or(found.include);
        found.exclude = base.exclude.as_deref().map(rebase).or(found.exclude);
        found.chain.extend(base.chain);
        found.chain.push(file);
    }
    let own = |key: &str| json[key].as_array().map(|_| strings(&json[key]).iter().map(|pattern| normalize(&format!("{directory}/{pattern}"))).collect::<Vec<_>>());
    found.files = unique(found.files.into_iter().chain(own("files").unwrap_or_default()));
    found.include = own("include").or(found.include);
    found.exclude = own("exclude").or(found.exclude);
    Ok(found)
}

fn excluded(patterns: &[String], path: &str) -> bool { patterns.iter().any(|pattern| glob_matches(pattern, path) || glob_matches(&format!("{pattern}/**"), path)) }

fn walk(base: &str, host: &dyn Host, admit: &dyn Fn(&str, &str) -> bool, keep: &dyn Fn(&str) -> bool, found: &mut Vec<String>) {
    let mut pending = vec![base.to_owned()];
    while let Some(directory) = pending.pop() {
        if host.opaque(&directory) { continue; }
        for (name, is_directory) in host.list_directory(&directory) {
            let path = if directory.is_empty() { name.clone() } else { format!("{directory}/{name}") };
            if host.opaque(&path) || SKIPPED.contains(&name.as_str()) || !admit(&name, &path) { continue; }
            if is_directory { pending.push(path); } else if source(&path) && keep(&path) { found.push(path); }
        }
    }
}

fn literal_directory(pattern: &str, stop: usize) -> String { normalize(&pattern[..pattern[..stop].rfind('/').unwrap_or(0)]) }

/// 🗳️ The TypeScript files the include globs of a tsconfig select below its excludes.
pub fn include_roots(include: &[String], exclude: &[String], host: &dyn Host) -> Vec<String> {
    let mut found = Vec::new();
    for pattern in include {
        match pattern.find(['*', '?', '{', '[']) {
            None => if !host.opaque(pattern) && source(pattern) && host.exists(pattern) { found.push(pattern.clone()); },
            Some(stop) => walk(&literal_directory(pattern, stop), host, &|_, path| !excluded(exclude, path), &|path| glob_matches(pattern, path), &mut found),
        }
    }
    sorted(unique(found))
}

/// 🔭️ The TypeScript files the entry globs select, negations applied, hidden trees skipped.
pub fn entry_files(globs: &[String], host: &dyn Host) -> Vec<String> {
    let strip = |glob: &str| normalize(&glob.replacen(WORKSPACE, "", 1));
    let exclude: Vec<String> = globs.iter().filter_map(|glob| glob.strip_prefix('!')).map(strip).collect();
    let mut found = Vec::new();
    for pattern in globs.iter().filter(|glob| !glob.starts_with('!')).map(|glob| strip(glob)) {
        match pattern.find(['*', '?', '{', '[']) {
            None => if !host.opaque(&pattern) && source(&pattern) && host.exists(&pattern) && !excluded(&exclude, &pattern) { found.push(pattern.clone()); },
            Some(stop) => walk(&literal_directory(&pattern, stop), host, &|name, path| !name.starts_with('.') && !excluded(&exclude, path), &|path| glob_matches(&pattern, path), &mut found),
        }
    }
    sorted(unique(found))
}

/// ⌨️ The program of a tsconfig: include globs, the import closure of the selected files, the configuration chain and the package manifests resolution reads.
pub fn program_inputs(tsconfig: &str, entries: Option<&[String]>, host: &dyn Host) -> Result<(Vec<String>, Vec<String>, Vec<String>), String> {
    let tsconfig = normalize(tsconfig);
    let config = configuration(&tsconfig, host, &[])?;
    let everything = if config.directory.is_empty() { "**/*".to_owned() } else { format!("{}/**/*", config.directory) };
    let include = if entries.is_some() { Vec::new() } else { config.include.clone().unwrap_or_else(|| vec![everything]) };
    let exclude = if entries.is_some() { Vec::new() } else { config.exclude.clone().unwrap_or_default() };
    let mut roots = BTreeSet::new();
    let mut ordered: Vec<String> = match entries {
        Some(entries) => entry_files(entries, host),
        None => config.files.iter().filter(|file| !host.opaque(file) && host.exists(file)).cloned().collect(),
    };
    if entries.is_some() && ordered.is_empty() { return Err(format!("Program entries select no TypeScript file: {tsconfig}")); }
    if !include.is_empty() { ordered.extend(include_roots(&include, &exclude, host)); }
    roots.extend(ordered.iter().cloned());
    let mut seen = BTreeSet::new();
    let mut pending: Vec<String> = sorted(roots.iter().cloned().collect());
    while let Some(file) = pending.pop() {
        if !seen.insert(file.clone()) || !source(&file) { continue; }
        pending.extend(host.imports(&file, &tsconfig).into_iter().filter(|path| !seen.contains(path)));
    }
    let covered = |path: &str| include.iter().any(|pattern| glob_matches(pattern, path)) && !excluded(&exclude, path);
    let mut manifests = Vec::new();
    for path in &seen {
        let parts: Vec<&str> = path.split('/').collect();
        if let Some(manifest) = (0..parts.len()).rev().map(|depth| [&parts[..depth], &["package.json"]].concat().join("/")).find(|manifest| host.exists(manifest)) { manifests.push(manifest); }
    }
    let patterns = include.iter().map(|pattern| format!("{WORKSPACE}{pattern}")).chain(exclude.iter().map(|pattern| format!("!{WORKSPACE}{pattern}"))).collect();
    let files = seen.iter().filter(|path| !covered(path)).cloned().chain(config.chain.iter().cloned()).chain([tsconfig.clone()]).chain(manifests);
    Ok((patterns, sorted(unique(files)), sorted(roots.into_iter().collect())))
}

struct Derivation<'a> {
    document: &'a Value,
    identity: &'a Identity<'a>,
    host: &'a dyn Host,
    words: Vec<String>,
    found: Parts,
    groups: Vec<String>,
    unresolved: Vec<String>,
    reads: Vec<Value>,
    cargo_declared: bool,
    cargo_unresolved: bool,
}

impl Derivation<'_> {
    fn closure(&mut self, entries: &[String]) {
        if !entries.is_empty() { let closure = self.host.import_closure(entries); self.found.files.extend(closure); }
    }

    fn plain_files(&mut self, resolved: &[String]) { self.found.files.extend(resolved.iter().filter(|path| !source(path) && plain_extension(path)).cloned()); }

    fn read(&mut self, read: &Value, label: &str) -> Result<(), String> {
        let before = (self.found.patterns.len(), self.found.files.len());
        let (project, target) = (self.identity.project, self.identity.target);
        let host = self.host;
        let name = if let Some(profile) = read["profile"].as_str() {
            let document = self.document;
            for inner in list(&document["profiles"][profile]["reads"]) { self.read(inner, &format!("{label}{profile}/"))?; }
            return Ok(());
        } else if let Some(input) = read["input"].as_str() {
            self.groups.push(input.to_owned());
            format!("input:{input}")
        } else if let Some(manager) = read.get("manager") {
            let (ecosystem, role) = (manager["ecosystem"].as_str().unwrap_or_default(), manager["role"].as_str().unwrap_or_default());
            let names = host.manager_files(ecosystem, role).ok_or("Selected manager file provider required")?;
            if names.is_empty() { return Err("Selected manager file role is empty".into()); }
            for path in names {
                if path.is_empty() || path.contains(['\\', '!', '*', '?', '{', '}']) || path.split('/').any(|part| matches!(part, "" | "." | "..")) { return Err("Relative selected manager file required".into()); }
                self.found.patterns.push(format!("{WORKSPACE}{path}"));
            }
            format!("manager:{ecosystem}:{role}")
        } else if read.get("globs").is_some() {
            self.found.patterns.extend(strings(&read["globs"]));
            "globs".to_owned()
        } else if read.get("kinds").is_some() {
            let ids = strings(&read["kinds"]);
            let mut patterns = Vec::new();
            for id in &ids {
                let (emoji, chains) = host.kind(id).ok_or_else(|| format!("Unknown taxonomy file kind: {id}"))?;
                for base in strings(&read["under"]) {
                    let base = normalize(&base);
                    let head = if base.is_empty() { String::new() } else { format!("{base}/") };
                    for chain in &chains { patterns.push(format!("{WORKSPACE}{head}**/{}{chain}", if read["named"] == true { emoji.as_str() } else { "*" })); }
                }
            }
            self.found.patterns.extend(unique(patterns));
            format!("kinds:{}", ids.join("+"))
        } else if let Some(cargo) = read.get("cargo") {
            let (packages, directories) = (strings(&cargo["packages"]), strings(&cargo["directories"]));
            if packages.is_empty() && directories.is_empty() { return Err(format!("Cargo read names no package or directory: {project}:{target}")); }
            let index = if packages.is_empty() { BTreeMap::new() } else { crate_index(host) };
            self.found.take(crates(&packages, host, &index)?);
            self.found.take(directories_of(&directories, host));
            self.cargo_declared = true;
            format!("cargo:{}", [packages, directories].concat().join("+"))
        } else if let Some(script) = read.get("script") {
            let declared = script["source"].as_str().unwrap_or_default();
            let path = normalize(declared);
            let text = host.read_text(&path).ok_or_else(|| format!("Script source missing: {declared}"))?;
            let facts = literal_facts(&text);
            let (resolved, unresolved) = resolve_literals(&facts.paths, host, parent(&path));
            let entries: Vec<String> = [path.clone()].into_iter().chain(resolved.iter().filter(|path| source(path)).cloned()).collect();
            let index = if facts.crates.is_empty() { BTreeMap::new() } else { crate_index(host) };
            let named = crates(&facts.crates, host, &index)?;
            let manifests: Vec<String> = resolved.iter().filter(|path| host.exists(&format!("{path}/Cargo.toml"))).cloned().collect();
            self.found.take(named);
            self.found.take(directories_of(&manifests, host));
            self.plain_files(&resolved);
            self.closure(&entries);
            self.unresolved.extend(unresolved);
            format!("script:{declared}")
        } else if let Some(dispatch) = read.get("dispatch") {
            let declared = dispatch["source"].as_str().unwrap_or_default();
            let path = normalize(declared);
            let text = host.read_text(&path).ok_or_else(|| format!("Dispatch source missing: {declared}"))?;
            let after = strings(&dispatch["after"]);
            let segments = self.words.get(1 + after.len()..).unwrap_or_default();
            let branches = selected_branches(dispatch_branches(&text), segments);
            if !after.iter().enumerate().all(|(index, word)| self.words.get(index + 1) == Some(word)) { return Err(format!("Dispatch routing words differ for {}: {}", self.words.join(" "), after.join(" "))); }
            if branches.is_empty() { return Err(format!("Dispatch source has no branch for {}: {declared}", self.words.join(" "))); }
            let paths: Vec<String> = branches.iter().flat_map(|branch| branch.paths.clone()).collect();
            let (resolved, unresolved) = resolve_literals(&paths, host, parent(&path));
            let manifests: Vec<String> = resolved.iter().filter(|path| host.exists(&format!("{path}/Cargo.toml"))).cloned().collect();
            let named = unique(branches.iter().flat_map(|branch| branch.crates.clone()));
            let index = if named.is_empty() { BTreeMap::new() } else { crate_index(host) };
            let packages = crates(&named, host, &index)?;
            self.found.take(packages);
            self.found.take(directories_of(&manifests, host));
            if named.is_empty() && manifests.is_empty() && branches.iter().any(|branch| branch.cargo) { self.cargo_unresolved = true; }
            let entries: Vec<String> = resolved.iter().filter(|path| source(path) && host.exists(path)).cloned().collect();
            self.plain_files(&resolved);
            self.closure(&entries);
            self.unresolved.extend(unresolved);
            "dispatch".to_owned()
        } else if let Some(router) = read.get("router") {
            let declared = router["source"].as_str().unwrap_or_default();
            let held = router["classes"].as_str().unwrap_or(declared);
            let (path, classes) = (normalize(declared), normalize(held));
            let registrations = host.read_text(&path).ok_or_else(|| format!("Router source missing: {declared}"))?;
            let text = host.read_text(&classes).ok_or_else(|| format!("Router class source missing: {classes}"))?;
            let inner = inner_command_words(self.identity.command.unwrap_or_default()).ok_or_else(|| format!("Router read needs a script command: {project}:{target}"))?;
            let word = inner.first().ok_or_else(|| format!("Router read needs a command word: {project}:{target}"))?.clone();
            let class = router_class_name(&registrations, &word).ok_or_else(|| format!("Router source registers no command {word}: {declared}"))?;
            let body = router_class_body(&text, &class).ok_or_else(|| format!("Router class {class} not found in {classes}"))?;
            let branch = inner.get(1).and_then(|second| router_branch(&body, second)).unwrap_or_else(|| body.clone());
            let branch = format!("{branch}{}", router_constants(&text, &branch));
            let facts = literal_facts(&branch);
            let index = crate_index(host);
            let named = unique(facts.crates.iter().cloned().chain(quoted(&branch, '"').into_iter().filter(|literal| index.contains_key(literal))));
            let bases = unique([parent(&path).to_owned(), parent(&classes).to_owned()].into_iter().chain(strings(&router["bases"])));
            let resolutions: Vec<(Vec<String>, Vec<String>)> = bases.iter().map(|base| resolve_literals(&facts.paths, host, base)).collect();
            let found = unique(resolutions.iter().flat_map(|row| row.0.clone()));
            let manifests: Vec<String> = found.iter().filter(|path| host.exists(&format!("{path}/Cargo.toml"))).cloned().collect();
            let directories: Vec<String> = found.iter().filter(|path| !manifests.contains(path) && !numbered_extension(path)).cloned().collect();
            let entries: Vec<String> = found.iter().filter(|path| source(path) && host.exists(path)).cloned().collect();
            if named.is_empty() && manifests.is_empty() && runs_cargo(&branch) { return Err(format!("Router command {word} runs Cargo without a literal package: {project}:{target}")); }
            if named.is_empty() && found.is_empty() { return Err(format!("Router command {word} names no package or path: {project}:{target}")); }
            let packages = crates(&named, host, &index)?;
            let roots = directories_of(&manifests, host);
            self.found.patterns.extend(packages.patterns);
            self.found.patterns.extend(roots.patterns);
            self.found.patterns.extend(directories.iter().map(|path| format!("{WORKSPACE}{path}/**/*")));
            self.found.markers.extend(packages.markers.into_iter().chain(roots.markers));
            self.found.files.extend(packages.files.into_iter().chain(roots.files));
            self.found.files.extend(found.iter().filter(|path| !source(path) && !directories.contains(path) && !manifests.contains(path)).cloned());
            self.closure(&entries);
            self.unresolved.extend(unique(resolutions.iter().flat_map(|row| row.1.clone())).into_iter().filter(|path| resolutions.iter().all(|row| row.1.contains(path))));
            format!("router:{}", inner.iter().take(2).cloned().collect::<Vec<_>>().join(" "))
        } else if let Some(program) = read.get("program") {
            let tsconfig = program["tsconfig"].as_str().unwrap_or_default();
            let entries = program["entries"].as_array().map(|_| strings(&program["entries"]));
            let (patterns, files, _) = program_inputs(tsconfig, entries.as_deref(), host)?;
            self.found.patterns.extend(patterns);
            self.found.files.extend(files);
            format!("program:{tsconfig}{}", entries.map(|entries| format!("[{}]", entries.len())).unwrap_or_default())
        } else {
            let tail = self.words.get(1..).unwrap_or_default();
            let document = self.document;
            let mut route: Option<(usize, &Value)> = None;
            for row in list(&document["routes"]) {
                let words = strings(&row["words"]);
                if words.len() <= tail.len() && words.iter().zip(tail).all(|(word, held)| word == held) && route.is_none_or(|(length, _)| words.len() > length) { route = Some((words.len(), row)); }
            }
            let (_, route) = route.ok_or_else(|| format!("No owner route for {project}:{target}"))?;
            let root = route["root"].as_str().unwrap_or_default();
            self.found.patterns.push(format!("{WORKSPACE}{root}/**/*"));
            if host.exists(&format!("{root}/Cargo.toml")) { self.found.take(crate_directories(&[root.to_owned()], host)); }
            let script = format!("{root}/📜️script.ts");
            if host.exists(&script) { self.closure(&[script]); }
            format!("owner:{}", route["project"].as_str().unwrap_or_default())
        };
        self.reads.push(json!({"read": format!("{label}{name}"), "patterns": self.found.patterns.len() - before.0, "files": self.found.files.len() - before.1}));
        Ok(())
    }
}

/// 🧮️ The narrowest declared inputs of one target under its rule.
pub fn derive(document: &Value, rule: &Value, identity: &Identity<'_>, host: &dyn Host) -> Result<Value, String> {
    let words = identity.command.and_then(command_words).map(|(script, words)| [vec![script], words].concat()).unwrap_or_default();
    let mut derivation = Derivation { document, identity, host, words, found: Parts::default(), groups: Vec::new(), unresolved: Vec::new(), reads: Vec::new(), cargo_declared: false, cargo_unresolved: false };
    for read in list(&rule["reads"]) { derivation.read(read, "")?; }
    let Derivation { found, groups, unresolved, reads, cargo_declared, cargo_unresolved, .. } = derivation;
    let (project, target) = (identity.project, identity.target);
    if cargo_unresolved && !cargo_declared { return Err(format!("Dispatch branch runs cargo without a literal package and the rule declares none: {project}:{target}")); }
    if let Some(pattern) = found.patterns.iter().find(|pattern| !pattern.starts_with('!') && matches!(bare(pattern), "**/*" | "**")) { return Err(format!("Input precision derived a pattern that selects the whole repository: {pattern} ({project}:{target})")); }
    let positive = found.patterns.iter().any(|pattern| !pattern.starts_with('!'));
    let written = |path: &str| identity.outputs.iter().any(|output| path == output || path.strip_prefix(output.as_str()).is_some_and(|rest| rest.starts_with('/')));
    let retained = if list(&rule["replaces"]).is_empty() { Vec::new() } else { strings(&document["retained"]) };
    let patterns = unique(found.patterns.into_iter().chain(if positive { strings(&document["exclusions"]) } else { Vec::new() }));
    let files = sorted(unique(found.files.into_iter().filter(|path| !written(path))));
    let mut result = json!({"rule": rule["id"], "drops": rule["replaces"], "patterns": patterns, "groups": unique(retained.into_iter().chain(groups)), "files": files, "unresolved": unique(unresolved), "reads": reads});
    if !found.markers.is_empty() { result["markers"] = Value::Array(unique(found.markers)); }
    Ok(result)
}

#[cfg(test)]
mod precision_case;
