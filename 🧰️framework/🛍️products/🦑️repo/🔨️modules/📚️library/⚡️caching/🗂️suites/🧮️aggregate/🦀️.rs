//! 🧮️ Validates the canonical test aggregate from the current authored suite tables.

use semio_framework_filesystem_workspace::{EntryFacts, IndexedRead, Workspace};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, ValidationControl};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const SUITES: &str = include_str!("../../../../../../../🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json");
const AGGREGATE: &str = include_str!("🧬️schema/🔣️.json");
static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(AGGREGATE).expect("aggregate schema"));
static POLICY: LazyLock<&Value> = LazyLock::new(|| &SCHEMA["$defs"]["Policy"]["const"]);
static OBSERVATION: LazyLock<&Value> = LazyLock::new(|| &SCHEMA["$defs"]["NativeObservation"]["const"]);
static TABLE: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema: Value = serde_json::from_str(SUITES).expect("suite schema");
    schema["$ref"] = "#/definitions/Table".into();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("authored suite table")
});

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Command { entry: String, arguments: Vec<String> }

struct Route { id: String, commands: Vec<Command> }

fn text(key: &str) -> &str { POLICY[key].as_str().expect("aggregate policy key") }

fn suite_ids(source: &str, cancelled: &dyn Fn() -> bool) -> Option<(Vec<String>, Vec<String>)> {
    let bounds = ValidationControl::new(source.len().saturating_mul(8).clamp(65_536, 16_777_216));
    let (value, _) = TABLE.validate_document_observing(source, &bounds, cancelled).ok()?;
    let suites: Vec<_> = value["suites"].as_array()?.iter().map(|suite| suite["id"].as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let code: Vec<_> = value["codeSuites"].as_array()?.iter().map(|id| id.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let unique = suites.iter().chain(&code).collect::<BTreeSet<_>>();
    (unique.len() == suites.len() + code.len() && !cancelled()).then_some((suites, code))
}

fn read_routes(cache: &str, build: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<Route>> {
    let (cache, code) = suite_ids(cache, cancelled)?;
    let (build, _) = suite_ids(build, cancelled)?;
    let command = |entry: &str, tail: &[&str]| Command { entry: entry.into(), arguments: tail.iter().map(|item| (*item).into()).collect() };
    let routes = [("cacheEntry", cache), ("buildEntry", build)].into_iter().flat_map(|(key, ids)| ids.into_iter().map(move |id| {
        let commands = vec![command(text(key), &["test", &id])];
        Route { id, commands }
    })).chain(code.into_iter().map(|id| {
        let commands = vec![command(text("cacheEntry"), &["test", &id]), command(text("publicEntry"), &["test", "cache", &id])];
        Route { id, commands }
    })).collect();
    (!cancelled()).then_some(routes)
}

pub(super) fn js_space(character: char) -> bool {
    matches!(character, '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn quoted_end(source: &str) -> Option<usize> {
    let mut escaped = false;
    for (offset, character) in source[1..].char_indices() {
        if !escaped && character == '"' { return Some(offset + 2); }
        escaped = !escaped && character == '\\';
    }
    None
}

fn literal_tokens(mut source: &str) -> Option<Vec<String>> {
    let mut tokens = Vec::new();
    loop {
        source = source.trim_start_matches(js_space);
        if source.is_empty() { return Some(tokens); }
        let (end, token) = if source.starts_with('"') {
            let end = quoted_end(source)?;
            (end, serde_json::from_str(&source[..end]).ok()?)
        } else if let Some(after_quote) = source.strip_prefix('\'') {
            let end = after_quote.find('\'')? + 2;
            (end, source[1..end - 1].to_owned())
        } else {
            let end = source.find(js_space).unwrap_or(source.len());
            let token = &source[..end];
            if token.contains([';', '&', '|', '<', '>', '`', '$', '"', '\'']) { return None; }
            (end, token.to_owned())
        };
        source = &source[end..];
        if source.chars().next().is_some_and(|character| !js_space(character)) { return None; }
        tokens.push(token);
    }
}

fn coordinate(cwd: &str, entry: &str, root: &str) -> Option<String> {
    let cwd = cwd.replace("{projectRoot}", root).replace("{workspaceRoot}", ".").replace('\\', "/");
    if cwd.starts_with('/') || cwd.contains('{') { return None; }
    let entry = entry.replace('\\', "/");
    let mut parts = Vec::new();
    for component in (if entry.starts_with('/') { "" } else { &cwd }).split('/').chain(entry.split('/')) {
        match component {
            "" | "." => (),
            ".." => { parts.pop(); }
            _ => parts.push(component),
        }
    }
    Some(parts.join("/"))
}

fn resolve_targets(project: &Value, root: &str, routes: &[Route], cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
    let mut ids = BTreeSet::new();
    let mut identities = BTreeMap::new();
    let mut prefixes = BTreeSet::new();
    for route in routes {
        if cancelled() || route.id.is_empty() || route.id == "contracts" || route.commands.is_empty() || !ids.insert(route.id.as_str()) { return None; }
        for command in &route.commands {
            let (id, prefix) = command.arguments.split_last()?;
            if command.entry.is_empty() || id != &route.id || identities.insert(command, route.id.as_str()).is_some() { return None; }
            prefixes.insert((command.entry.as_str(), prefix));
        }
    }
    let aggregate = text("target");
    let contracts = text("contracts");
    let targets = project["targets"].as_object()?;
    let mut selected = BTreeMap::new();
    for (name, target) in targets {
        if cancelled() { return None; }
        if name == aggregate || name == contracts || target["executor"] != "repo:script" { continue; }
        let options = &target["options"];
        let Some(command) = options["command"].as_str() else { continue; };
        let tokens = literal_tokens(command)?;
        let [program, entry, arguments @ ..] = tokens.as_slice() else { continue; };
        if program != "repo" || arguments.is_empty() { continue; }
        let cwd = if options["cwd"].is_null() { root } else { options["cwd"].as_str()? };
        let command = Command { entry: coordinate(cwd, entry, root)?, arguments: arguments.into() };
        if let Some(id) = identities.get(&command) {
            if selected.insert(*id, name.clone()).is_some() { return None; }
        } else if prefixes.contains(&(command.entry.as_str(), command.arguments.split_last()?.1)) {
            return None;
        }
    }
    if targets.get(contracts)?["executor"] != "repo:script" || selected.len() != ids.len() { return None; }
    let mut names: Vec<_> = selected.into_values().chain([contracts.to_owned()]).collect();
    names.sort_unstable_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    (!cancelled()).then_some(names)
}

/// 🔖️ Names the three original source files needed to qualify a current graph read.
pub fn source_paths() -> [&'static str; 3] { [text("manifest"), text("cacheTable"), text("buildTable")] }

/// 🛡️ Requires the declared aggregate to match the unique suite-to-target join in both live tables.
pub fn accepts(project: &str, cache: &str, build: &str, cancelled: &dyn Fn() -> bool) -> bool {
    let read = || -> Option<bool> {
        if cancelled() || project.len() as u64 > limit("projectBytes") || [cache, build].iter().any(|table| table.len() as u64 > limit("tableBytes")) { return None; }
        let project: Value = serde_json::from_str(project).ok()?;
        if project["name"] != text("owner") { return None; }
        let routes = read_routes(cache, build, cancelled)?;
        let target = &project["targets"][text("target")];
        let selection = resolve_targets(&project, text("root"), &routes, cancelled)?;
        let inputs = source_paths().into_iter().map(|path| format!("{{workspaceRoot}}/{path}"))
            .chain([format!("{{workspaceRoot}}/{}/**/*", text("implementation"))]).collect::<Vec<_>>();
        Some(*target == json!({"executor":"repo:noop","cache":false,"dependsOn":selection,"inputs":inputs,"outputs":[],
            "metadata":{"semio":{"cache":{"version":1,"class":"aggregate","reason":"orders-prerequisites"},"arguments":{"maximum":0}}}}) && !cancelled())
    };
    read().unwrap_or(false)
}

fn limit(key: &str) -> u64 { OBSERVATION[key].as_u64().expect("aggregate observation limit") }

/// 🔏️ Holds the canonical aggregate preflight and its physical evidence through publication.
pub struct AggregateAuthority {
    root: PathBuf,
    workspace: Workspace,
    identity: (u64, u64),
    observations: BTreeMap<String, Option<EntryFacts>>,
}

impl AggregateAuthority {
    /// 📥️ Observes the same current material as the Original, without accepting links or stale schema.
    pub fn capture(root: &Path, cancelled: &dyn Fn() -> bool) -> Option<Self> {
        if cancelled() { return None; }
        let workspace = Workspace::new(root).ok()?;
        let identity = workspace.root_identity().ok()?;
        let mut authority = Self { root: root.into(), workspace, identity, observations: BTreeMap::new() };
        let aggregate_schema = format!("{}/🧬️schema/🔣️.json", text("implementation"));
        if authority.observe(&aggregate_schema, AGGREGATE.len() as u64, cancelled)?.as_deref()? != AGGREGATE { return None; }
        let [project, cache, build] = source_paths();
        if let Some(project) = authority.observe(project, limit("projectBytes"), cancelled)? {
            let suite_schema = OBSERVATION["physicalSuiteSchema"].as_str()?;
            if authority.observe(suite_schema, SUITES.len() as u64, cancelled)?.as_deref()? != SUITES { return None; }
            let maximum = limit("tableBytes");
            if !accepts(&project, &authority.observe(cache, maximum, cancelled)??,
                &authority.observe(build, maximum, cancelled)??, cancelled) { return None; }
        }
        authority.recheck(cancelled).then_some(authority)
    }

    /// 🔁️ Refuses replacement and a manifest appearing after an absent-manifest observation.
    pub fn recheck(&self, cancelled: &dyn Fn() -> bool) -> bool {
        let held = || Workspace::new(&self.root).and_then(|workspace| workspace.root_identity()).ok() == Some(self.identity);
        !cancelled() && held() && self.observations.iter().all(|(path, known)| {
            !cancelled() && self.workspace.entry_facts(path, cancelled).ok().as_ref() == Some(known)
        }) && held() && !cancelled()
    }

    fn observe(&mut self, path: &str, maximum: u64, cancelled: &dyn Fn() -> bool) -> Option<Option<String>> {
        let facts = self.workspace.entry_facts(path, cancelled).ok()?;
        let content = if let Some(facts) = &facts {
            if facts.directory || facts.link_count() != 1 || facts.byte_length() > maximum { return None; }
            let mut bytes = Vec::with_capacity(facts.byte_length() as usize);
            let actual = self.workspace.observe_entry_bytes(path, maximum, facts, cancelled, &mut |chunk| bytes.extend_from_slice(chunk)).ok()?;
            if actual != IndexedRead::Observed { return None; }
            Some(String::from_utf8(bytes).ok()?)
        } else { None };
        self.observations.insert(path.into(), facts);
        Some(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actual_checkout_matches_and_rejects_stale_aggregate() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|ancestor| ancestor.join("bun.lock").is_file()).unwrap();
        let observe = |key| std::fs::read_to_string(root.join(key)).unwrap();
        let [project, cache, build] = source_paths().map(observe);
        assert!(accepts(&project, &cache, &build, &|| false));
        let mut damaged: Value = serde_json::from_str(&project).unwrap();
        damaged["targets"][text("target")]["dependsOn"].as_array_mut().unwrap().pop();
        assert!(!accepts(&damaged.to_string(), &cache, &build, &|| false));
        assert!(!accepts(&project, &cache, &build, &|| true));
        assert!(AggregateAuthority::capture(root, &|| false).unwrap().recheck(&|| false));
    }

    #[test]
    fn original_neutral_join_and_duplicate_rules() {
        let row: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let routes: Vec<_> = row["routes"].as_array().unwrap().iter().map(|route| Route {
            id: route["id"].as_str().unwrap().into(),
            commands: route["commands"].as_array().unwrap().iter().map(|command| Command {
                entry: command["entry"].as_str().unwrap().into(),
                arguments: serde_json::from_value(command["arguments"].clone()).unwrap(),
            }).collect(),
        }).collect();
        let mut project = row["project"].clone();
        assert_eq!(json!(resolve_targets(&project, "cache", &routes, &|| false).unwrap()), row["expected"]);
        project["targets"]["duplicate"] = project["targets"]["test-alpha-exception"].clone();
        assert!(resolve_targets(&project, "cache", &routes, &|| false).is_none());
    }
}
