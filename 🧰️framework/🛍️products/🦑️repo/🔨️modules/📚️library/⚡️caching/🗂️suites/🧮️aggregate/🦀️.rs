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

pub fn js_space(character: char) -> bool {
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

fn resolve_targets(project: &Value, root: &str, routes: &[Route], cancelled: &dyn Fn() -> bool) -> Result<Vec<String>, String> {
    let (mut ids, mut seen, mut identities, mut prefixes) = (Vec::new(), BTreeSet::new(), BTreeMap::new(), BTreeSet::new());
    for route in routes {
        if cancelled() { return Err("cancelled".into()); }
        if route.id.is_empty() || route.id == "contracts" || route.commands.is_empty() || !seen.insert(route.id.as_str()) { return Err(format!("route-invalid:{}", route.id)); }
        ids.push(route.id.as_str());
        for command in &route.commands {
            let Some((id, prefix)) = command.arguments.split_last() else { return Err(format!("route-identity:{}", route.id)) };
            if command.entry.is_empty() || id != &route.id { return Err(format!("route-identity:{}", route.id)); }
            if identities.insert(command, route.id.as_str()).is_some() { return Err(format!("route-ambiguous:{}", route.id)); }
            prefixes.insert((command.entry.as_str(), prefix));
        }
    }
    let (aggregate, contracts) = (text("target"), text("contracts"));
    let targets = project["targets"].as_object().ok_or_else(|| format!("contracts-missing:{contracts}"))?;
    let mut matches: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (name, target) in targets {
        if cancelled() { return Err("cancelled".into()); }
        if name == aggregate || name == contracts || target["executor"] != "repo:script" { continue; }
        let options = &target["options"];
        let Some(command) = options["command"].as_str() else { continue; };
        let tokens = literal_tokens(command).ok_or_else(|| format!("command-literal:{name}"))?;
        let [program, entry, arguments @ ..] = tokens.as_slice() else { continue; };
        if program != "repo" || arguments.is_empty() { continue; }
        let cwd = if options["cwd"].is_null() { root } else { options["cwd"].as_str().ok_or_else(|| format!("coordinate-relative:{name}"))? };
        let command = Command { entry: coordinate(cwd, entry, root).ok_or_else(|| format!("coordinate-relative:{name}"))?, arguments: arguments.into() };
        if let Some(id) = identities.get(&command) { matches.entry(id).or_default().push(name.clone()); }
        else if command.arguments.split_last().is_some_and(|(_, prefix)| prefixes.contains(&(command.entry.as_str(), prefix))) { return Err(format!("route-undeclared:{name}")); }
    }
    let mut selected = Vec::new();
    for id in &ids {
        let names = matches.get(id).map_or(&[][..], Vec::as_slice);
        if names.len() != 1 { return Err(format!("route-targets:{id}:{}", names.len())); }
        selected.push(names[0].clone());
    }
    if targets.get(contracts).is_none_or(|target| target["executor"] != "repo:script") { return Err(format!("contracts-missing:{contracts}")); }
    let unique = selected.iter().collect::<BTreeSet<_>>();
    if unique.len() != selected.len() || selected.iter().any(|name| name == aggregate || name == contracts) { return Err("target-duplicate".into()); }
    selected.push(contracts.to_owned());
    selected.sort_unstable_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    if cancelled() { Err("cancelled".into()) } else { Ok(selected) }
}

/// 🔖️ Names the three original source files needed to qualify a current graph read.
pub fn source_paths() -> [&'static str; 3] { [text("manifest"), text("cacheTable"), text("buildTable")] }

/// 🚫️ Why an aggregate is refused: a named reason, a stale declaration, or tables that do not parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal { Refused { owner: String, reason: String }, Stale { owner: String }, Tables }

impl Refusal {
    /// 📣️ The refusal as the TypeScript `RepoError` string: code, namespaced text key and compact values.
    pub fn text(&self) -> Option<String> {
        match self {
            Self::Refused { owner, reason } => Some(format!("RepoError: invalid build.test.aggregate-refused {}", json!({"owner": owner, "reason": reason}))),
            Self::Stale { owner } => Some(format!("RepoError: invalid build.test.aggregate-stale {}", json!({"owner": owner}))),
            Self::Tables => None,
        }
    }
}

/// 🧮️ Derives the declaration the aggregate target must hold from the live tables, or why it cannot.
pub fn derive_checked(project: &str, cache: &str, build: &str, cancelled: &dyn Fn() -> bool) -> Result<Value, Refusal> {
    if cancelled() || project.len() as u64 > limit("projectBytes") || [cache, build].iter().any(|table| table.len() as u64 > limit("tableBytes")) { return Err(Refusal::Tables); }
    let project: Value = serde_json::from_str(project).map_err(|_| Refusal::Tables)?;
    let owner = project["name"].as_str().unwrap_or_default().to_owned();
    if project["name"] != text("owner") { return Err(Refusal::Refused { owner, reason: "owner".into() }); }
    let routes = read_routes(cache, build, cancelled).ok_or(Refusal::Tables)?;
    let selection = resolve_targets(&project, text("root"), &routes, cancelled).map_err(|reason| Refusal::Refused { owner, reason })?;
    let inputs = source_paths().into_iter().map(|path| format!("{{workspaceRoot}}/{path}"))
        .chain([format!("{{workspaceRoot}}/{}/**/*", text("implementation"))]).collect::<Vec<_>>();
    Ok(json!({"executor":"repo:noop","cache":false,"dependsOn":selection,"inputs":inputs,"outputs":[],
        "metadata":{"semio":{"cache":{"version":1,"class":"aggregate","reason":"orders-prerequisites"},"arguments":{"maximum":0}}}}))
}

/// 🧮️ Derives the declaration the aggregate target must hold; `None` when a table or the project is invalid.
pub fn derive(project: &str, cache: &str, build: &str, cancelled: &dyn Fn() -> bool) -> Option<Value> { derive_checked(project, cache, build, cancelled).ok() }

/// 🛡️ Why the declared aggregate is not the derived one; `None` when it is current.
pub fn refusal(project: &str, cache: &str, build: &str, cancelled: &dyn Fn() -> bool) -> Option<Refusal> {
    match derive_checked(project, cache, build, cancelled) {
        Err(refusal) => Some(refusal),
        Ok(expected) => {
            let declared: Value = serde_json::from_str(project).ok()?;
            (declared["targets"][text("target")] != expected).then(|| Refusal::Stale { owner: declared["name"].as_str().unwrap_or_default().to_owned() })
        }
    }
}

/// 🛡️ Requires the declared aggregate to match the unique suite-to-target join in both live tables.
pub fn accepts(project: &str, cache: &str, build: &str, cancelled: &dyn Fn() -> bool) -> bool {
    !cancelled() && refusal(project, cache, build, cancelled).is_none() && !cancelled()
}

/// 📍️ The workspace-relative aggregate policy paths: the manifest, its target, the cache and build tables.
pub fn policy(key: &str) -> &'static str { POLICY[key].as_str().expect("aggregate policy key") }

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
        assert!(resolve_targets(&project, "cache", &routes, &|| false).is_err());
    }
}
