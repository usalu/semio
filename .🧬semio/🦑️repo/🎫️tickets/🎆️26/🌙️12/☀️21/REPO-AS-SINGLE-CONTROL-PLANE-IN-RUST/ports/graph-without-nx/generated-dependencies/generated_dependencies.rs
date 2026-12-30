//! 🧬️ The generator tasks a command needs: every target depends on the producers of the generated files its script's modules import.
//! Oracle: `targetScriptSources(…).generatedDependencies` and `applyBuildGeneratedTaskDependenciesV1`; cases: the graph fixture of the TypeScript source-demand law.
//! Where the walk is not exact it takes the larger closure and names the target, so parity can list it.

use super::precision::{command_tokens, glob_matches, normalize};
use crate::imports;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;

const MODULES: [&str; 8] = [".ts", ".tsx", ".js", ".jsx", ".mts", ".cts", ".mjs", ".cjs"];
const INFERRED: [&str; 4] = [".ts", ".tsx", ".js", ".jsx"];
const BUILTINS: [&str; 43] = ["assert", "async_hooks", "buffer", "bun", "child_process", "cluster", "console", "constants", "crypto", "dgram", "diagnostics_channel", "dns", "domain", "events", "fs", "http", "http2", "https", "inspector", "module", "net", "os", "path", "perf_hooks", "process", "punycode", "querystring", "readline", "repl", "stream", "string_decoder", "sys", "timers", "tls", "trace_events", "tty", "url", "util", "v8", "vm", "wasi", "worker_threads", "zlib"];
const MODULE_DIRECTORIES: [&str; 2] = ["import.meta.dirname", "import.meta.dir"];
const DECLARATIONS: [&str; 3] = [".d.ts", ".d.mts", ".d.cts"];

/// 🏭️ The paths and package specifiers that only exist once a task has run, each with its task.
#[derive(Default, Debug)]
pub struct Producers {
    pub paths: Vec<(String, String)>,
    pub specifiers: BTreeMap<String, String>,
}

fn extended(path: &str) -> bool {
    path.rsplit('/').next().is_some_and(|name| name.contains('.'))
}

impl Producers {
    /// 📤️ The output roots of every owned generator contract.
    pub fn contracts(&mut self, contracts: &Value) {
        for contract in contracts.as_object().into_iter().flatten().map(|(_, contract)| contract).filter(|contract| contract["ownership"] == "owned") {
            let Some(target) = contract["target"].as_str() else { continue };
            for output in contract["outputRoots"].as_array().into_iter().flatten().filter_map(|row| row["path"].as_str()).filter(|path| normalize(path) == *path) {
                self.paths.push((output.to_owned(), target.to_owned()));
            }
        }
    }

    /// 📦️ The artifact package and Wasm package outputs one project declares.
    pub fn project(&mut self, root: &str, declaration: &Value, public: &str, files: &[String]) {
        let Some(name) = declaration["name"].as_str() else { return };
        if let Some(target) = declaration["metadata"]["semio"]["artifactPackage"]["target"].as_str() {
            for file in files {
                self.paths.push((normalize(&format!("{root}/{public}/{file}")), format!("{name}:{target}")));
            }
        }
        for (target, declared) in declaration["targets"].as_object().into_iter().flatten() {
            let wasm = &declared["metadata"]["semio"]["wasmPackageSourceV1"];
            let task = format!("{name}:{target}");
            if let Some(owner) = wasm["sourceOwner"].as_str() {
                self.paths.push((normalize(&format!("{owner}/🕸️bindings")), task.clone()));
            }
            for output in wasm["compileOutputs"].as_array().into_iter().flatten() {
                if let Some(specifier) = output["specifier"].as_str() {
                    self.specifiers.insert(specifier.to_owned(), task.clone());
                }
                for path in [&output["path"], &output["declarations"]].into_iter().filter_map(Value::as_str) {
                    self.paths.push((path.to_owned(), task.clone()));
                }
            }
        }
    }

    /// 🎯️ The tasks that produce a path, an extensionless one included.
    pub fn of(&self, path: &str) -> BTreeSet<&str> {
        let inferred: Vec<String> = if extended(path) { Vec::new() } else { INFERRED.iter().map(|suffix| format!("{path}{suffix}")).collect() };
        self.paths
            .iter()
            .filter(|(output, _)| path == output || path.strip_prefix(output.as_str()).is_some_and(|rest| rest.starts_with('/')) || inferred.contains(output))
            .map(|(_, task)| task.as_str())
            .collect()
    }
}

#[derive(Default)]
struct Node {
    next: Vec<String>,
    tasks: BTreeSet<String>,
    unsure: BTreeSet<String>,
    manifests: BTreeSet<String>,
}

/// 📍️ One entry module of a command and the router words the command passes it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    pub path: String,
    pub words: bool,
}

/// 🚶️ The module walk of a workspace; files are read once for all targets. `packages` are the workspace packages by name, `stops` the entry modules of declared tools, whose closures hold no generated import by law.
#[derive(Default)]
pub struct Walker {
    pub workspace: PathBuf,
    pub producers: Producers,
    pub packages: BTreeMap<String, String>,
    pub stops: BTreeSet<String>,
    nodes: RefCell<HashMap<(String, bool), Rc<Node>>>,
}

fn leaves<'a>(value: &'a Value, found: &mut Vec<&'a str>) {
    match value {
        Value::String(text) => found.push(text),
        Value::Array(items) => {
            for item in items {
                leaves(item, found);
            }
        }
        Value::Object(map) => {
            for item in map.values() {
                leaves(item, found);
            }
        }
        _ => {}
    }
}

fn module(path: &str) -> bool {
    MODULES.iter().any(|suffix| path.ends_with(suffix))
}

fn schemed(specifier: &str) -> bool {
    specifier.split_once(':').is_some_and(|(head, _)| head.starts_with(|first: char| first.is_ascii_alphabetic()) && head.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"+.-".contains(&byte)))
}

fn literal(text: &str) -> Option<(&str, &str)> {
    let quote = text.chars().next().filter(|quote| matches!(quote, '"' | '\'' | '`'))?;
    let end = text[1..].find(quote)?;
    let found = &text[1..1 + end];
    (!(quote == '`' && found.contains("${"))).then_some((found, &text[end + 2..]))
}

fn argument(text: &str) -> &str {
    let mut depth = 0usize;
    for (at, byte) in text.bytes().enumerate() {
        match byte {
            b'(' => depth += 1,
            b')' if depth == 0 => return &text[..at],
            b')' => depth -= 1,
            _ => {}
        }
    }
    text
}

/// 🏷️ A callee without the namespace it is read from.
fn unqualified(text: &str) -> &str {
    text.split_once('.').filter(|(head, _)| !head.is_empty() && head.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$')).map_or(text, |(_, tail)| tail)
}

/// 🧭️ What follows a leading expression for the module's own directory.
fn module_directory(start: &str) -> Option<&str> {
    let Some(argument) = unqualified(start).strip_prefix("dirname(") else { return MODULE_DIRECTORIES.iter().find_map(|directory| start.strip_prefix(directory)) };
    unqualified(argument.trim_start()).strip_prefix("fileURLToPath(import.meta.url))")
}

/// 🔗️ The paths a source resolves against itself: `new URL` over its own address and a join over its own directory.
fn urls(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    if !["import.meta.url", "import.meta.dir"].iter().any(|own| source.contains(own)) {
        return found;
    }
    for (at, opening) in source.match_indices("new URL(") {
        let Some((path, rest)) = literal(source[at + opening.len()..].trim_start()) else { continue };
        let own = rest.trim_start().strip_prefix(',').is_some_and(|base| argument(base).contains("import.meta.url"));
        if own && !path.contains(':') && !path.starts_with('/') {
            found.push(path.to_owned());
        }
    }
    for call in ["join(", "resolve("] {
        for (at, _) in source.match_indices(call) {
            if source[..at].chars().next_back().is_some_and(|before| before.is_alphanumeric() || before == '_' || before == '$') {
                continue;
            }
            let start = source[at + call.len()..].trim_start();
            let Some(mut rest) = module_directory(start) else { continue };
            let mut parts = Vec::new();
            while let Some(next) = rest.trim_start().strip_prefix(',').map(str::trim_start) {
                if next.starts_with(')') {
                    rest = next;
                    break;
                }
                let Some((part, after)) = literal(next) else {
                    parts.clear();
                    break;
                };
                parts.push(part);
                rest = after;
            }
            if !parts.is_empty() && rest.trim_start().starts_with(')') {
                found.push(format!("./{}", parts.join("/")));
            }
        }
    }
    found.iter().map(|path| imports::unescaped(path)).collect()
}

impl Walker {
    fn file(&self, path: &str) -> bool {
        self.workspace.join(path).is_file()
    }

    fn resolve_file(&self, path: &str) -> Option<String> {
        let mut candidates = vec![path.to_owned()];
        for suffix in MODULES.iter().chain(&[".json"]) {
            candidates.push(format!("{path}{suffix}"));
        }
        for suffix in INFERRED {
            candidates.push(format!("{path}/index{suffix}"));
        }
        if let Some(stem) = path.strip_suffix(".js") {
            candidates.extend([format!("{stem}.ts"), format!("{stem}.tsx")]);
        }
        candidates.into_iter().find(|candidate| self.file(candidate))
    }

    fn package(&self, from: &str, name: &str) -> Option<String> {
        if let Some(directory) = self.packages.get(name) {
            return Some(directory.clone());
        }
        let root = std::fs::canonicalize(&self.workspace).ok()?;
        let linked = Path::new(from).ancestors().skip(1).find_map(|directory| std::fs::canonicalize(self.workspace.join(directory).join("node_modules").join(name)).ok())?;
        let local = linked.strip_prefix(&root).ok()?.to_string_lossy().replace('\\', "/");
        Some(if local.split('/').any(|part| part == "node_modules") { String::new() } else { local })
    }

    fn bare(&self, from: &str, specifier: &str, node: &mut Node) {
        if schemed(specifier) || BUILTINS.contains(&specifier.split('/').next().unwrap_or_default()) {
            return;
        }
        if let Some(task) = self.producers.specifiers.get(specifier) {
            node.tasks.insert(task.clone());
            return;
        }
        let segments = if specifier.starts_with('@') { 2 } else { 1 };
        let name = specifier.split('/').take(segments).collect::<Vec<_>>().join("/");
        let subpath = format!(".{}", &specifier[name.len()..]);
        let Some(directory) = self.package(from, &name) else {
            node.unsure.insert(format!("unresolved {specifier}"));
            return;
        };
        if directory.is_empty() && !self.packages.contains_key(&name) {
            return;
        }
        let declared = normalize(&format!("{directory}/package.json"));
        let text = std::fs::read_to_string(self.workspace.join(&declared)).ok();
        if text.is_some() {
            node.manifests.insert(declared);
        }
        let manifest: Value = text.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
        let exports = &manifest["exports"];
        let mut targets = Vec::new();
        if exports.is_string() && subpath == "." {
            leaves(exports, &mut targets);
        } else if !exports[subpath.as_str()].is_null() {
            leaves(&exports[subpath.as_str()], &mut targets);
        }
        let mut targets: Vec<String> = targets.into_iter().map(str::to_owned).collect();
        for (pattern, value) in exports.as_object().into_iter().flatten() {
            let Some((head, tail)) = pattern.split_once('*') else { continue };
            let Some(middle) = subpath.strip_prefix(head).and_then(|rest| rest.strip_suffix(tail)) else { continue };
            let mut found = Vec::new();
            leaves(value, &mut found);
            targets.extend(found.into_iter().map(|target| target.replace('*', middle)));
        }
        if targets.is_empty() {
            targets.push(if subpath != "." { subpath.clone() } else { manifest["main"].as_str().unwrap_or("index").to_owned() });
        }
        for target in targets {
            self.reach(&normalize(&format!("{directory}/{target}")), node);
        }
    }

    fn reach(&self, path: &str, node: &mut Node) {
        let tasks = self.producers.of(path);
        if tasks.len() > 1 || !tasks.is_empty() && !extended(path) && self.resolve_file(path).is_some() {
            node.unsure.insert(format!("ambiguous producer of {path}"));
        }
        if !tasks.is_empty() {
            node.tasks.extend(tasks.into_iter().map(str::to_owned));
            return;
        }
        match self.resolve_file(path) {
            Some(file) => node.next.push(file),
            None => {
                node.unsure.insert(format!("missing {path}"));
            }
        }
    }

    fn node(&self, file: &str, types: bool) -> Rc<Node> {
        if let Some(held) = self.nodes.borrow().get(&(file.to_owned(), types)) {
            return held.clone();
        }
        let erased = !types && DECLARATIONS.iter().any(|suffix| file.ends_with(suffix));
        let source = if erased { String::new() } else { std::fs::read_to_string(self.workspace.join(file)).unwrap_or_default() };
        let mut node = Node::default();
        let base = file.rsplit_once('/').map_or("", |(head, _)| head);
        let named = if types { imports::specifiers(&source) } else { imports::value_specifiers(&source) };
        if imports::computed(&source) {
            node.unsure.insert(format!("computed import in {file}"));
        }
        for target in urls(&source) {
            let path = normalize(&format!("{base}/{}", target.split(['?', '#']).next().unwrap_or_default()));
            let tasks = self.producers.of(&path);
            if !tasks.is_empty() {
                node.tasks.extend(tasks.into_iter().map(str::to_owned));
            } else if self.file(&path) {
                node.next.push(path);
            }
        }
        for specifier in named.iter().map(String::as_str) {
            let plain = &specifier[..specifier.get(1..).and_then(|rest| rest.find(['?', '#'])).map_or(specifier.len(), |at| at + 1)];
            if plain.starts_with('.') {
                self.reach(&normalize(&format!("{base}/{plain}")), &mut node);
            } else {
                self.bare(file, plain, &mut node);
            }
        }
        let node = Rc::new(node);
        self.nodes.borrow_mut().insert((file.to_owned(), types), node.clone());
        node
    }

    /// 📚️ The modules the walks of this walker read, and the package manifests that resolved their imports.
    pub fn read(&self) -> BTreeSet<String> {
        self.nodes.borrow().iter().flat_map(|((file, _), node)| std::iter::once(file).chain(&node.manifests).cloned()).collect()
    }

    /// 🕸️ The producers the modules of the entries reach, and why the walk is not exact where it is not. `types` follows type-only declarations too, as a compiler program does.
    pub fn walk(&self, entries: &[Entry], types: bool) -> (BTreeSet<String>, BTreeSet<String>) {
        let (mut tasks, mut unsure, mut seen) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        let mut pending: Vec<String> = Vec::new();
        for entry in entries {
            if entry.words {
                unsure.insert(format!("router words of {}", entry.path));
            } else if self.stops.contains(&entry.path) {
                continue;
            }
            if seen.insert(entry.path.clone()) {
                pending.push(entry.path.clone());
            }
        }
        while let Some(file) = pending.pop() {
            if !module(&file) {
                continue;
            }
            let node = self.node(&file, types);
            tasks.extend(node.tasks.iter().cloned());
            unsure.extend(node.unsure.iter().cloned());
            for next in &node.next {
                if !self.stops.contains(next) && seen.insert(next.clone()) {
                    pending.push(next.clone());
                }
            }
        }
        (tasks, unsure)
    }

    fn script(&self, token: &str, cwd: &str, root: &str) -> Option<String> {
        let spelled = token.replace("{projectRoot}", root).replace("{workspaceRoot}", ".");
        [cwd, "", root].iter().map(|base| normalize(&format!("{}/{spelled}", base.replace("{projectRoot}", root).replace("{workspaceRoot}", ".")))).find(|path| self.file(path))
    }

    /// 🧾️ The script modules the command recipes of a sealed target name, its configurations included.
    pub fn entries(&self, root: &str, target: &Value) -> Vec<Entry> {
        let mut found = BTreeSet::new();
        let recipes = std::iter::once(&target["execution"]).chain(target["configurations"].as_object().into_iter().flatten().map(|(_, row)| &row["execution"]));
        for recipe in recipes {
            let cwd = recipe["cwd"].as_str().or_else(|| target["execution"]["cwd"].as_str()).unwrap_or(".");
            let mut commands: Vec<Vec<String>> = Vec::new();
            for command in std::iter::once(&recipe["command"]).chain(recipe["commands"].as_array().into_iter().flatten()) {
                if let Some(text) = command.as_str().or_else(|| command["command"].as_str()) {
                    commands.push(command_tokens(text));
                }
            }
            let owner = &recipe["nativeOwnerCommand"];
            let owned: Vec<String> = std::iter::once(&owner["program"]).chain(owner["arguments"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect();
            let arguments: Vec<String> = recipe["args"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
            for tokens in commands.into_iter().chain([owned, arguments]) {
                for (at, token) in tokens.iter().enumerate().filter(|(_, token)| module(token)) {
                    let from = owner["workingDirectory"].as_str().unwrap_or(cwd);
                    if let Some(path) = self.script(token, from, root) {
                        found.insert(Entry { path, words: at + 1 < tokens.len() });
                    }
                }
            }
        }
        if found.is_empty() {
            return Vec::new();
        }
        found.extend(self.continuations(root).into_iter().map(|path| Entry { path, words: true }));
        found.into_iter().collect()
    }

    /// 🦀️ The scripts the Cargo execution declaration of the project's crate continues with.
    fn continuations(&self, root: &str) -> Vec<String> {
        let manifest = normalize(&format!("{root}/Cargo.toml"));
        let Some(document) = std::fs::read_to_string(self.workspace.join(&manifest)).ok().and_then(|text| semio_framework_toml_syntax::parse(&text, &|| false).ok()) else { return Vec::new() };
        let Some(reference) = crate::manifest::toml_json(&document)["package"]["metadata"]["semio"]["cargo-execution"].as_str().map(str::to_owned) else { return Vec::new() };
        let declaration: Value = std::fs::read_to_string(self.workspace.join(normalize(&format!("{root}/{reference}")))).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
        let mut found = Vec::new();
        leaves(&declaration, &mut found);
        found.into_iter().filter(|text| module(text)).filter_map(|text| self.script(text, "", root)).collect()
    }

    fn listed(&self, directory: &str, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(self.workspace.join(directory)).into_iter().flatten().flatten() {
            let Ok(name) = entry.file_name().into_string() else { continue };
            if name == "node_modules" || name.starts_with('.') {
                continue;
            }
            let path = normalize(&format!("{directory}/{name}"));
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                self.listed(&path, found);
            } else if module(&path) {
                found.push(path);
            }
        }
    }

    /// 📚️ The entries a target declares beside its command, and whether it names a compiler program.
    pub fn declared(&self, root: &str, target: &Value) -> (Vec<Entry>, bool) {
        let metadata = &target["metadata"]["semio"];
        let local = |text: &str| normalize(&text.replace("{projectRoot}", root).replace("{workspaceRoot}", "."));
        let mut found: Vec<String> = target["inputs"]
            .as_array()
            .into_iter()
            .flatten()
            .chain(metadata["runtimeSourceEntries"].as_array().into_iter().flatten())
            .filter_map(Value::as_str)
            .filter(|text| ["{projectRoot}/", "{workspaceRoot}/"].iter().any(|head| text.strip_prefix(head).is_some_and(|rest| module(rest) && !rest.contains(['*', '?', '{']))))
            .map(local)
            .filter(|path| self.file(path))
            .collect();
        for pattern in metadata["closure"]["modules"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            let pattern = local(pattern);
            let fixed: Vec<&str> = pattern.split('/').take_while(|part| !part.contains(['*', '?', '{'])).collect();
            let mut files = Vec::new();
            self.listed(&fixed.join("/"), &mut files);
            found.extend(files.into_iter().filter(|path| glob_matches(&pattern, path)));
        }
        let program = metadata["closure"]["typescript"].is_array();
        if program {
            self.listed(if root == "." { "" } else { root }, &mut found);
        }
        (found.into_iter().map(|path| Entry { path, words: false }).collect(), program)
    }

    /// 🧩️ Adds the producers of one sealed target; the reasons returned are those that made the walk larger than TypeScript's.
    pub fn target(&self, project: &str, root: &str, name: &str, target: &mut Value) -> Result<BTreeSet<String>, String> {
        let (declared, program) = self.declared(root, target);
        let mut entries = self.entries(root, target);
        entries.extend(declared);
        if entries.is_empty() {
            return Ok(BTreeSet::new());
        }
        let (mut tasks, mut unsure) = self.walk(&entries, program);
        if program {
            unsure.insert("compiler program taken as every module of the project".to_owned());
        }
        let own = format!("{project}:{name}");
        if tasks.contains(&own) && !unsure.is_empty() {
            tasks.remove(&own);
            unsure.insert("own output reached, edge dropped".to_owned());
        }
        apply(project, name, target, &tasks)?;
        Ok(unsure)
    }
}

/// 🔗️ Makes a target depend on its producers and hash what they publish.
pub fn apply(project: &str, name: &str, target: &mut Value, producers: &BTreeSet<String>) -> Result<(), String> {
    if producers.is_empty() {
        return Ok(());
    }
    let mut inputs = target["inputs"].as_array().cloned().unwrap_or_else(|| vec![json!("default"), json!("^default")]);
    let mut depends = target["dependsOn"].as_array().cloned().unwrap_or_default();
    for producer in producers {
        if *producer == format!("{project}:{name}") {
            return Err(format!("Generated task cannot consume its own output: {producer}"));
        }
        let owner = producer.rsplit_once(':').map_or(producer.as_str(), |(owner, _)| owner);
        let input = if owner == project { json!("default") } else { json!({"input": "default", "projects": [owner]}) };
        if !inputs.contains(&input) {
            inputs.push(input);
        }
        if !depends.iter().any(|held| held == producer.as_str()) {
            depends.push(json!(producer));
        }
    }
    target["inputs"] = Value::Array(inputs);
    target["dependsOn"] = Value::Array(depends);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Entry, Producers, Walker};
    use serde_json::{json, Value};
    use std::collections::BTreeSet;

    #[test]
    fn the_paths_a_source_resolves_against_itself_are_the_ones_typescript_names() {
        let cases: Value = serde_json::from_str(include_str!("scanner.json")).unwrap();
        for case in cases["urls"].as_array().unwrap() {
            let found: BTreeSet<String> = super::urls(case["source"].as_str().unwrap()).into_iter().collect();
            assert_eq!(json!(found), case["paths"], "{}", case["name"]);
        }
    }

    fn fixture() -> Value {
        serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🕸️graph/🔣️.json")).unwrap()
    }

    #[test]
    fn a_path_below_an_output_root_names_its_producer() {
        let fixture = fixture();
        for key in ["cases", "extensionless"] {
            for row in fixture["generatedCompileOutputs"][key].as_array().unwrap() {
                let outputs: Vec<Value> = row["outputs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .enumerate()
                    .map(|(at, path)| json!({"ownership": "owned", "target": format!("p{at}:generate"), "outputRoots": [{"path": path}]}))
                    .collect();
                let mut producers = Producers::default();
                producers.contracts(&Value::Object(outputs.into_iter().enumerate().map(|(at, contract)| (at.to_string(), contract)).collect()));
                let found = producers.of(row["path"].as_str().unwrap()).len();
                if row["accepted"] == true {
                    assert_eq!(found, 1, "{}", row["id"]);
                } else if row["source"].is_null() && row["outputs"].as_array().unwrap().len() == 1 {
                    assert_eq!(found, 0, "{}", row["id"]);
                }
            }
        }
    }

    #[test]
    fn a_module_name_that_is_not_one_literal_is_computed() {
        let cases: Value = serde_json::from_str(include_str!("computed-imports.json")).unwrap();
        for row in cases["cases"].as_array().unwrap() {
            assert_eq!(super::imports::computed(row["source"].as_str().unwrap()), row["computed"].as_bool().unwrap(), "{}", row["id"]);
        }
    }

    #[test]
    fn the_traversal_cases_demand_the_producers_typescript_demands() {
        let traversal = fixture()["sourceDemand"]["traversal"].clone();
        for row in traversal["cases"].as_array().unwrap() {
            let id = row["id"].as_str().unwrap();
            let workspace = std::env::temp_dir().join(format!("semio-generated-{}-{id}", std::process::id()));
            std::fs::create_dir_all(&workspace).unwrap();
            for (path, text) in traversal["files"].as_object().unwrap() {
                std::fs::write(workspace.join(path), text.as_str().unwrap()).unwrap();
            }
            if let Some(peer) = row["peer"].as_str() {
                std::fs::write(workspace.join("peer.ts"), peer).unwrap();
            }
            std::fs::write(workspace.join("package.json"), "{\"main\":\"peer.ts\"}").unwrap();
            let mut walker = Walker { workspace: workspace.clone(), packages: [("fixture-peer".to_owned(), String::new())].into(), ..Default::default() };
            walker.producers.paths.push(("generated.ts".to_owned(), "fixture-app:generate".to_owned()));
            let (mut applied, mut refused) = (serde_json::Map::new(), false);
            for root in row["roots"].as_array().unwrap() {
                let name = root["target"].as_str().unwrap();
                let mut tasks = BTreeSet::new();
                for (key, types) in [("runtime", false), ("compile", true)] {
                    let entries: Vec<Entry> = root[key].as_array().unwrap().iter().map(|path| Entry { path: path.as_str().unwrap().to_owned(), words: false }).collect();
                    tasks.extend(walker.walk(&entries, types).0);
                }
                let mut target = json!({});
                match super::apply("fixture-app", name, &mut target, &tasks) {
                    Ok(()) if !tasks.is_empty() => {
                        applied.insert(name.to_owned(), target["dependsOn"].clone());
                    }
                    Ok(()) => {}
                    Err(_) => refused = true,
                }
            }
            assert_eq!(refused, !row["refusal"].is_null(), "{id}");
            if !refused {
                assert_eq!(Value::Object(applied), row["expectedDependencies"], "{id}");
            }
            std::fs::remove_dir_all(workspace).unwrap();
        }
    }

    #[test]
    fn a_consumer_keeps_its_dependencies_and_gains_the_producer() {
        let fixture = fixture()["generatedCompileOutputs"].clone();
        for (name, producers) in fixture["dependencies"].as_object().unwrap() {
            let mut target = fixture["project"]["targets"][name].clone();
            let producers: BTreeSet<String> = producers.as_array().unwrap().iter().map(|producer| producer.as_str().unwrap().to_owned()).collect();
            super::apply("fixture-app", name, &mut target, &producers).unwrap();
            assert_eq!(target["dependsOn"], json!(["existing", "fixture-app:generate"]));
            assert_eq!(target["inputs"], json!(["source", "default"]));
        }
    }
}
