//! 🦀️ The native crate stage of the target inference: command binding, owner-command wrapping, command closure recipes and their interned groups, Cargo lock digests, nextest configuration, the path-dependency closure and the generator preparation of native leaves.
//! @see ../🕸️graph/📥️inference/🧱️project-assembly/🟨️.mjs projectWithDefaults, the oracle of the target vectors
//! @see ../🕸️graph/📥️inference/🦀️native-manifests/🟨️.mjs nativeDependencyRoots, withNativePreparation
//! @see ../🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs closureHandleV1, closureTargetV1

use super::manifest::toml_json;
use semio_framework_hash::sha256_hex;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::LazyLock;

static INTERFACE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../📥️inputs/🔭️interface/🧬️schema/🔣️.json")).expect("interface policy")["definitions"]["Policy"]["const"].clone());
static RULES: LazyLock<Value> = LazyLock::new(|| super::policy::schema()["definitions"]["Native"]["const"].clone());

fn rule(key: &str) -> &'static str { RULES[key].as_str().unwrap_or_default() }

/// 🧬️ The workspace-relative source of authored generator contracts.
pub fn taxonomy_path() -> &'static str { rule("taxonomy") }

/// 🔤️ Orders two strings like JavaScript's default sort, by UTF-16 code unit.
pub fn utf16(left: &str, right: &str) -> std::cmp::Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

fn weight(character: char) -> (u8, u32, u8) {
    if character.is_alphabetic() { (2, character.to_lowercase().next().map_or(0, u32::from), u8::from(character.is_uppercase())) }
    else if character.is_ascii_digit() { (1, u32::from(character), 0) }
    else { (0, ["_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$"].iter().flat_map(|row| row.chars()).position(|mark| mark == character).map_or(99, |at| at as u32), 0) }
}

/// 🌐️ Orders two strings like the default ICU collation of `localeCompare`: punctuation before digits before letters, letters without case first.
pub fn locale(left: &str, right: &str) -> std::cmp::Ordering {
    let primary = left.chars().map(|c| { let w = weight(c); (w.0, w.1) }).cmp(right.chars().map(|c| { let w = weight(c); (w.0, w.1) }));
    primary.then_with(|| left.chars().map(|c| weight(c).2).cmp(right.chars().map(|c| weight(c).2)))
}

/// 🧮️ The JSON text of a value with every object key sorted by code unit, the identity text of a closure recipe.
pub fn canonical(value: &Value) -> String {
    match value {
        Value::Array(items) => format!("[{}]", items.iter().map(canonical).collect::<Vec<_>>().join(",")),
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|left, right| utf16(left, right));
            format!("{{{}}}", keys.into_iter().map(|key| format!("{}:{}", Value::String(key.clone()), canonical(&map[key]))).collect::<Vec<_>>().join(","))
        }
        other => other.to_string(),
    }
}

/// 🌁️ The identity of one closure recipe.
pub fn recipe_key(recipe: &Value) -> String { sha256_hex(canonical(recipe).as_bytes()) }

/// 📖️ Reads a literal command without evaluating shell operators.
pub fn literal_tokens(command: &str) -> Result<Vec<String>, String> {
    let chars: Vec<char> = command.chars().collect();
    let (mut at, mut tokens) = (0, Vec::new());
    while at < chars.len() {
        while at < chars.len() && chars[at].is_whitespace() { at += 1; }
        if at == chars.len() { break; }
        let start = at;
        if chars[at] == '"' {
            at += 1;
            while at < chars.len() { if chars[at] == '\\' { at += 2; continue; } let current = chars[at]; at += 1; if current == '"' { break; } }
            let text: String = chars[start..at.min(chars.len())].iter().collect();
            tokens.push(serde_json::from_str::<String>(&text).map_err(|_| "Native command requires literal discovered arguments".to_owned())?);
        } else if chars[at] == '\'' {
            at += 1;
            let end = chars[at..].iter().position(|c| *c == '\'').ok_or("Unclosed original native command")?;
            tokens.push(chars[at..at + end].iter().collect());
            at += end + 1;
        } else {
            while at < chars.len() && !chars[at].is_whitespace() { at += 1; }
            let token: String = chars[start..at].iter().collect();
            if token.chars().any(|c| ";&|<>`$\"'".contains(c)) { return Err("Native command requires literal discovered arguments".into()); }
            tokens.push(token);
        }
        if at < chars.len() && !chars[at].is_whitespace() { return Err("Native command requires distinct literal arguments".into()); }
    }
    Ok(tokens)
}

/// 🧭️ Resolves a path against an absolute base and removes `.` and `..` segments.
pub fn resolve(base: &str, path: &str) -> String {
    let joined = if path.starts_with('/') { path.to_owned() } else { format!("{base}/{path}") };
    let mut parts: Vec<&str> = Vec::new();
    for part in joined.split('/') { match part { "" | "." => {} ".." => { parts.pop(); } other => parts.push(other) } }
    format!("/{}", parts.join("/"))
}

/// 🔗️ A command with its outer script bound to an absolute path.
pub struct Bound { pub tokens: Vec<String>, pub script: Option<String>, pub command: String }

/// 🧭️ Binds only the outer runtime script of a literal command.
pub fn bind(command: &str, workspace: &str, directory: &str, project: &str) -> Result<Bound, String> {
    let expand = |value: &str| value.replace("{workspaceRoot}", workspace).replace("{projectRoot}", project);
    let cwd = resolve(workspace, &expand(directory));
    let tokens = literal_tokens(command)?;
    let program = tokens.first().cloned().unwrap_or_default();
    let mut arguments: Vec<String> = tokens.iter().skip(1).cloned().collect();
    let launcher = program == "repo" || program.ends_with("/repo") || program.ends_with("\\repo") || program.ends_with("repo.exe");
    let named = |name: &str| program == name || program.ends_with(&format!("/{name}")) || program.ends_with(&format!("\\{name}")) || program == format!("{name}.exe");
    let runtime = launcher || named("bun") || named("node");
    let index = if launcher {
        let mut at = 0;
        while at < arguments.len() { if arguments[at] == "--watch" || arguments[at].starts_with("--cwd=") { at += 1; } else if arguments[at] == "--cwd" { at += 2; } else { break; } }
        at
    } else if named("bun") && arguments.first().is_some_and(|word| word == "run") { 1 } else { 0 };
    let mut script = None;
    if runtime && arguments.get(index).is_some_and(|word| word.ends_with(super::targets::script_basename())) {
        let path = resolve(&cwd, &expand(&arguments[index]));
        if !path.starts_with(&format!("{workspace}/")) { return Err("Build command Source escapes workspace".into()); }
        arguments[index] = path.clone();
        script = Some(path);
    }
    let command = std::iter::once(&program).chain(arguments.iter()).map(|word| Value::String(word.clone()).to_string()).collect::<Vec<_>>().join(" ");
    Ok(Bound { tokens: std::iter::once(program).chain(arguments).collect(), script, command })
}

/// 📚️ One parsed Cargo manifest.
pub struct Cargo { pub document: Value, pub package: bool }

/// 🌍️ Everything the native stage reads from the workspace.
pub struct Native<'a> {
    pub workspace: &'a Path,
    pub owners: BTreeMap<String, String>,
    manifests: RefCell<HashMap<String, Option<Rc<Cargo>>>>,
    closures: RefCell<HashMap<(String, bool), Result<Rc<Vec<String>>, String>>>,
    contracts: std::cell::OnceCell<Result<Value, String>>,
}

fn parent(path: &str) -> String { path.rsplit_once('/').map_or_else(String::new, |(head, _)| head.to_owned()) }
fn join(base: &str, relative: &str) -> Option<String> { super::resolve::join(base, relative) }
fn manifest_path(root: &str) -> String { if root.is_empty() || root == "." { "Cargo.toml".into() } else { format!("{root}/Cargo.toml") } }

impl<'a> Native<'a> {
    /// 🌱️ A context over the owners (root to name) of the workspace.
    pub fn new(workspace: &'a Path, owners: BTreeMap<String, String>) -> Self { Self { workspace, owners, manifests: RefCell::default(), closures: RefCell::default(), contracts: std::cell::OnceCell::new() } }

    /// 📖️ The parsed manifest of one directory, `None` when absent or unparseable.
    pub fn cargo(&self, directory: &str) -> Option<Rc<Cargo>> {
        if let Some(held) = self.manifests.borrow().get(directory) { return held.clone(); }
        let text = std::fs::read_to_string(self.workspace.join(manifest_path(directory))).ok();
        let found = text.and_then(|text| semio_framework_toml_syntax::parse(&text, &|| false).ok()).map(|document| { let document = toml_json(&document); Rc::new(Cargo { package: document["package"].is_object(), document }) });
        self.manifests.borrow_mut().insert(directory.to_owned(), found.clone());
        found
    }

    fn workspace_of(&self, directory: &str, manifest: &Cargo) -> Option<String> {
        if let Some(reference) = manifest.document["package"]["workspace"].as_str() { return join(directory, reference); }
        let mut at = directory.to_owned();
        while !at.is_empty() && !self.cargo(&at).is_some_and(|found| found.document["workspace"].is_object()) {
            at = parent(&at);
            while !at.is_empty() && self.cargo(&at).is_none() { at = parent(&at); }
        }
        Some(at)
    }

    fn children(&self, directory: &str, tests: bool) -> Result<Vec<String>, String> {
        let manifest = self.cargo(directory).ok_or_else(|| format!("Native dependency has no Cargo manifest: {}", manifest_path(directory)))?;
        let workspace = self.workspace_of(directory, &manifest).ok_or("Native workspace escapes repository")?;
        let inherited = self.cargo(&workspace);
        let tables = std::iter::once(&manifest.document).chain(manifest.document["target"].as_object().into_iter().flat_map(|targets| targets.values()));
        let mut found = Vec::new();
        for table in tables {
            for kind in ["dependencies", "build-dependencies", "dev-dependencies"] {
                for (alias, declaration) in table[kind].as_object().into_iter().flatten() {
                    if !declaration.is_object() || (kind == "dev-dependencies" && !tests) { continue; }
                    let from_workspace = declaration["workspace"] == json!(true);
                    let dependency = if from_workspace { inherited.as_ref().map_or(&Value::Null, |ws| &ws.document["workspace"]["dependencies"][alias.as_str()]) } else { declaration };
                    let Some(path) = dependency["path"].as_str() else { continue; };
                    let child = join(if from_workspace { &workspace } else { directory }, path).ok_or("Native dependency escapes repository")?;
                    if self.cargo(&child).is_none() { return Err(format!("Native dependency has no Cargo manifest: {}", manifest_path(&child))); }
                    found.push(child);
                }
            }
        }
        Ok(found)
    }

    /// 🧬️ The workspace taxonomy's `generatorContracts`, read once per run.
    pub fn generator_contracts(&self) -> Result<&Value, String> {
        self.contracts.get_or_init(|| {
            let path = self.workspace.join(taxonomy_path());
            let text = match std::fs::read_to_string(&path) { Ok(text) => text, Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(json!({})), Err(error) => return Err(format!("{}: {error}", path.display())) };
            serde_json::from_str::<Value>(&text).map(|mut taxonomy| taxonomy["generatorContracts"].take()).map_err(|error| format!("{}: {error}", path.display()))
        }).as_ref().map_err(Clone::clone)
    }

    /// 🎯️ The target names a project's generator contracts own.
    pub fn generator_targets(&self, project: &str) -> Result<BTreeSet<String>, String> { Ok(generator_targets(self.generator_contracts()?, project)) }

    /// 🧬️ The generator contracts whose native consumers are among the roots, in target order.
    pub fn preparation(&self, roots: &BTreeSet<&str>) -> Result<Vec<Value>, String> { Ok(preparation(self.generator_contracts()?, roots)) }

    /// 👥️ The build-project owners of a crate's one-hop path dependencies, development dependencies included for tests: one row of the assembly's `nativeClosures`.
    pub fn direct_owners(&self, root: &str, tests: bool) -> Result<Vec<String>, String> {
        let directory = if root == "." { String::new() } else { root.to_owned() };
        let mut owners = self.children(&directory, tests)?.into_iter().map(|child| self.owners.get(&child).cloned().ok_or_else(|| format!("Native dependency has no build project owner: {child} (required by {root})"))).collect::<Result<Vec<_>, _>>()?;
        owners.sort_by(|left, right| utf16(left, right));
        owners.dedup();
        Ok(owners)
    }

    /// 🛠️ The directories of Cargo's local compilation closure of a crate, development dependencies only at the root.
    pub fn dependency_roots(&self, root: &str, tests: bool) -> Result<Rc<Vec<String>>, String> {
        let key = (root.to_owned(), tests);
        if let Some(held) = self.closures.borrow().get(&key) { return held.clone(); }
        let result = (|| {
            let mut visited = BTreeSet::new();
            let mut stack = vec![(if root == "." { String::new() } else { root.to_owned() }, tests)];
            while let Some((directory, include)) = stack.pop() {
                if !visited.insert(directory.clone()) { continue; }
                for child in self.children(&directory, include)? { stack.push((child, false)); }
            }
            let mut spelled: Vec<String> = visited.into_iter().map(|path| if path.is_empty() { ".".to_owned() } else { path }).collect();
            spelled.sort_by(|left, right| utf16(left, right));
            Ok(Rc::new(spelled))
        })();
        self.closures.borrow_mut().insert(key, result.clone());
        result
    }

    /// 🧪️ The nextest configuration the crate's workspace declares.
    pub fn nextest(&self, root: &str) -> Result<String, String> {
        let directory = if root == "." { String::new() } else { root.to_owned() };
        let manifest = self.cargo(&directory).ok_or("Cargo manifest absent")?;
        let mut scope = directory.clone();
        if let Some(reference) = manifest.document["package"]["workspace"].as_str() { scope = join(&scope, reference).ok_or("Cargo test policy escapes workspace")?; }
        else { while !scope.is_empty() && !self.cargo(&scope).is_some_and(|found| found.document["workspace"].is_object()) { scope = parent(&scope); } }
        Ok(if scope.is_empty() { ".config/nextest.toml".to_owned() } else { format!("{scope}/.config/nextest.toml") })
    }
}

/// 🔒️ The lock contract text and environment name of one manifest.
pub fn lock(manifest: &str) -> (String, String) {
    let text = format!("{{\"version\":1,\"manifest\":{}}}", Value::String(manifest.to_owned()));
    (format!("SEMIO_CARGO_LOCK_{}", sha256_hex(text.as_bytes())), text)
}

/// 🧾️ The recipe-bearing state of one project inference: interned command source groups, the recipes they name and the lock contracts.
#[derive(Default)]
pub struct Session { groups: Vec<(String, Value)>, keys: HashMap<String, String>, pub recipes: BTreeMap<String, Value>, pub literals: BTreeMap<String, Value>, pub locks: BTreeMap<String, String> }

fn module_literal(input: &Value) -> bool {
    let Some(text) = input.as_str() else { return false; };
    let rest = text.strip_prefix("{projectRoot}").or_else(|| text.strip_prefix("{workspaceRoot}"));
    let Some(rest) = rest.filter(|rest| rest.starts_with('/')) else { return false; };
    !rest.chars().any(|c| "*?{}[]".contains(c)) && [".ts", ".tsx", ".js", ".jsx", ".mts", ".cts", ".mjs", ".cjs"].iter().any(|suffix| text.ends_with(suffix))
}

impl Session {
    /// 🗳️ The fields of a target that decide its command closure.
    pub fn closure_target(&mut self, target: &Value) -> Value {
        let mut result = Map::new();
        for key in ["options", "configurations"] { if !target[key].is_null() { result.insert(key.into(), target[key].clone()); } }
        let modules: Vec<Value> = target["inputs"].as_array().into_iter().flatten().filter(|input| module_literal(input)).cloned().collect();
        if !modules.is_empty() {
            let digest = sha256_hex(Value::Array(modules.clone()).to_string().as_bytes());
            self.literals.insert(digest.clone(), Value::Array(modules));
            result.insert("inputsDigest".into(), json!(digest));
        }
        let semio = &target["metadata"]["semio"];
        if semio.is_object() {
            let mut kept = Map::new();
            for key in ["closure", "sourceInputObservation", "runtimeSourceEntries"] { if !semio[key].is_null() { kept.insert(key.into(), semio[key].clone()); } }
            result.insert("metadata".into(), json!({"semio": kept}));
        }
        Value::Object(result)
    }

    /// 🧷️ The interned group name of one list of command inputs.
    pub fn intern(&mut self, inputs: Value) -> String {
        let key = inputs.to_string();
        if let Some(name) = self.keys.get(&key) { return name.clone(); }
        let name = format!("commandSources{}", self.groups.len());
        self.keys.insert(key, name.clone());
        self.groups.push((name.clone(), inputs));
        name
    }

    /// 🧬️ Interns the symbolic list a recipe stands for.
    pub fn intern_recipe(&mut self, recipe: Value) -> String {
        let key = recipe_key(&recipe);
        self.recipes.insert(key.clone(), recipe);
        self.intern(json!([{"closureRef": key}]))
    }

    /// 🧰️ Interns the reference to a declared tool closure.
    pub fn intern_tool(&mut self, tool: &str) -> String { self.intern(json!([{"input": format!("toolClosure:{tool}:{}", rule("toolView")), "projects": [rule("providerProject")]}])) }

    /// 📛️ The named inputs of the interned groups and the symbolic marks of the recipe-bearing ones.
    pub fn groups(&self) -> (Map<String, Value>, Vec<Value>) {
        let mut inputs = Map::new();
        let mut symbolic = Vec::new();
        for (name, list) in &self.groups {
            inputs.insert(name.clone(), list.clone());
            if list.as_array().is_some_and(|items| items.iter().any(|item| item["closureRef"].is_string() && item.as_object().is_some_and(|map| map.len() == 1))) { symbolic.push(json!([name, false])); }
        }
        (inputs, symbolic)
    }

    /// 🏷️ The interned group count.
    pub fn len(&self) -> usize { self.groups.len() }
    /// 🏷️ Whether nothing was interned.
    pub fn is_empty(&self) -> bool { self.groups.is_empty() }
}

/// 🔌️ Whether the script of a command is the Cargo driver, whose closure reaches the native drivers.
pub fn runs_cargo_driver(command: &str) -> bool { command.contains(rule("cargoDriver")) }

/// 🧪️ Whether the closure of a bound owner command reaches the Cargo test driver: the words that select a command that tests.
pub fn reaches_test_driver(tokens: &[String]) -> bool {
    tokens.iter().any(|word| word == "test" || word == "owner-command" || word == "verify")
}

/// 🧭️ The one root of an interface-closure decision: whether a `check` of production scope keys its dependencies by interface.
pub fn interface_target(name: &str, target: &Value) -> bool {
    let policy = &INTERFACE["targets"];
    policy["names"].as_array().is_some_and(|names| names.iter().any(|item| item == name)) && target["metadata"]["semio"]["execution"]["scope"] == policy["scope"]
}

/// 🪢️ The dependency input of one `^nativeSources` or `^nativeTestSources` entry: a compact `{closureOf, tests}` project list that the assembly expands from its `nativeClosures`.
pub fn dependency_input(name: &str, target: &Value, input: &str, projects: &[String], owner: &str, tests: bool) -> Vec<Value> {
    if projects.is_empty() { return Vec::new(); }
    let policy = &INTERFACE["targets"];
    let group = if input == policy["dependencyInput"] && interface_target(name, target) { INTERFACE["group"].clone() } else { policy["sourceGroup"].clone() };
    vec![json!({"input": group, "projects": {"closureOf": owner, "tests": tests}})]
}

/// 🧬️ The generator contracts whose native consumers are among the roots, in target order; `contracts` is the workspace taxonomy's `generatorContracts`, read at run time.
pub fn preparation(contracts: &Value, roots: &BTreeSet<&str>) -> Vec<Value> {
    let mut selected: Vec<Value> = contracts.as_object().into_iter().flat_map(|map| map.values()).filter(|contract| contract["ownership"] == "owned" && contract["target"].is_string() && contract["nativeConsumers"].as_array().is_some_and(|list| list.iter().any(|path| path.as_str().is_some_and(|path| roots.contains(path))))).cloned().collect();
    selected.sort_by(|left, right| locale(left["target"].as_str().unwrap_or_default(), right["target"].as_str().unwrap_or_default()));
    selected
}

/// 🎯️ The target names a project's generator contracts own, from the workspace taxonomy's `generatorContracts`.
pub fn generator_targets(contracts: &Value, project: &str) -> BTreeSet<String> {
    contracts.as_object().into_iter().flat_map(|map| map.values()).flat_map(|contract| ["target", "previewTarget", "checkTarget"].into_iter().filter_map(|key| contract[key].as_str().map(str::to_owned))).filter_map(|target| target.strip_prefix(&format!("{project}:")).map(str::to_owned)).collect()
}

/// 📍️ The cargo manifest path of a project root.
pub fn manifest_of(root: &str) -> String { manifest_path(root) }

/// 📁️ The absolute workspace path of a context.
pub fn workspace_text(path: &Path) -> String { path.to_string_lossy().trim_end_matches('/').to_owned() }

/// 📂️ The workspace-relative directory of an absolute path.
pub fn relative_to(workspace: &str, path: &str) -> Option<String> { path.strip_prefix(&format!("{workspace}/")).map(str::to_owned) }

/// 🗂️ Resolves a path of the workspace into a buffer.
pub fn absolute(workspace: &Path, relative: &str) -> PathBuf { workspace.join(relative) }

/// 🔑️ The keys of the object under `outer` in a JSON text, in source order, so the interning order follows the file.
pub fn ordered_keys(text: &str, outer: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let blank = |mut at: usize| { while at < bytes.len() && bytes[at].is_ascii_whitespace() { at += 1; } at };
    let string = |at: usize| -> Option<(String, usize)> {
        let mut end = at + 1;
        while end < bytes.len() && bytes[end] != b'"' { end += if bytes[end] == b'\\' { 2 } else { 1 }; }
        if end >= bytes.len() { return None; }
        Some((serde_json::from_str(&text[at..=end]).ok()?, end + 1))
    };
    fn skip(text: &str, at: usize, blank: &dyn Fn(usize) -> usize, string: &dyn Fn(usize) -> Option<(String, usize)>) -> Option<usize> {
        let bytes = text.as_bytes();
        let at = blank(at);
        match *bytes.get(at)? {
            b'"' => string(at).map(|found| found.1),
            open @ (b'{' | b'[') => {
                let close = if open == b'{' { b'}' } else { b']' };
                let mut next = blank(at + 1);
                if bytes.get(next) == Some(&close) { return Some(next + 1); }
                loop {
                    if open == b'{' { let (_, end) = string(blank(next))?; next = blank(end) + 1; }
                    next = blank(skip(text, next, blank, string)?);
                    match *bytes.get(next)? { b',' => next = blank(next + 1), found if found == close => return Some(next + 1), _ => return None }
                }
            }
            _ => { let mut next = at; while next < bytes.len() && !matches!(bytes[next], b',' | b'}' | b']') && !bytes[next].is_ascii_whitespace() { next += 1; } Some(next) }
        }
    }
    let members = |start: usize, collect: &mut Vec<String>, wanted: Option<&str>| -> Option<Option<usize>> {
        let mut next = blank(start + 1);
        if bytes.get(next) == Some(&b'}') { return Some(None); }
        loop {
            let (key, end) = string(blank(next))?;
            let value = blank(blank(end) + 1);
            if wanted == Some(key.as_str()) && bytes.get(value) == Some(&b'{') { return Some(Some(value)); }
            if wanted.is_none() { collect.push(key); }
            next = blank(skip(text, value, &blank, &string)?);
            match *bytes.get(next)? { b',' => next = blank(next + 1), b'}' => return Some(None), _ => return None }
        }
    };
    let mut keys = Vec::new();
    let start = blank(0);
    if bytes.get(start) != Some(&b'{') { return keys; }
    if let Some(Some(inner)) = members(start, &mut Vec::new(), Some(outer)) { members(inner, &mut keys, None); }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recipes_hash_their_sorted_text() {
        assert_eq!(canonical(&json!({"b": [1, {"d": 1, "c": 2}], "a": "x"})), "{\"a\":\"x\",\"b\":[1,{\"c\":2,\"d\":1}]}");
        assert_eq!(recipe_key(&json!({"fn": "native-command"})), sha256_hex(b"{\"fn\":\"native-command\"}"));
    }

    #[test]
    fn commands_bind_like_the_typescript_binding() {
        let bound = bind("repo \"a/📜️script.ts\" native cargo check --manifest \"m/Cargo.toml\"", "/w", ".", "p").unwrap();
        assert_eq!(bound.command, "\"repo\" \"/w/a/📜️script.ts\" \"native\" \"cargo\" \"check\" \"--manifest\" \"m/Cargo.toml\"");
        assert_eq!(bound.script.as_deref(), Some("/w/a/📜️script.ts"));
        assert!(literal_tokens("echo $HOME").is_err());
    }

    #[test]
    fn keys_keep_their_source_order() {
        let text = "{\"name\": \"a\", \"targets\": {\"z\": {\"x\": [1, {\"q\": 2}]}, \"a\": 1, \"m\": \"t\"}, \"other\": {\"k\": 1}}";
        assert_eq!(ordered_keys(text, "targets"), ["z", "a", "m"]);
    }

    #[test]
    fn locks_digest_the_manifest_contract() {
        let (name, text) = lock("a/Cargo.toml");
        assert_eq!(text, "{\"version\":1,\"manifest\":\"a/Cargo.toml\"}");
        assert_eq!(name, format!("SEMIO_CARGO_LOCK_{}", sha256_hex(text.as_bytes())));
    }

    #[test]
    fn interned_groups_follow_first_use() {
        let mut session = Session::default();
        let first = session.intern_recipe(json!({"fn": "native-command"}));
        assert_eq!((first.as_str(), session.intern_recipe(json!({"fn": "native-command"})).as_str(), session.intern_tool("cargo-lock-owner").as_str()), ("commandSources0", "commandSources0", "commandSources1"));
    }

    #[test]
    fn locale_order_puts_punctuation_before_letters() {
        let mut names = vec!["@semio-tech/ui-rs:generate", "@semio-tech/assets:build", "@semio-tech/dsl-derive-rs:generate-schema-index", "@semio-tech/ui-styling-tokens:generate"];
        names.sort_by(|a, b| locale(a, b));
        assert_eq!(names, ["@semio-tech/assets:build", "@semio-tech/dsl-derive-rs:generate-schema-index", "@semio-tech/ui-rs:generate", "@semio-tech/ui-styling-tokens:generate"]);
    }
}
