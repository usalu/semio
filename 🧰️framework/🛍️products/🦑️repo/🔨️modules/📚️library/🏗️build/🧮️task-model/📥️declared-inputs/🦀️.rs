//! 📥️ Expands task input declarations from an already admitted portable build graph.

use super::dry_run::{self, IndexedGraph};
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, LazyLock};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("input declaration schema"));
static POLICY: LazyLock<(usize, usize)> = LazyLock::new(|| {
    let policy = &SCHEMA["definitions"]["ExpansionPolicy"]["const"];
    (policy["maximumDepth"].as_u64().unwrap() as usize, policy["maximumEntries"].as_u64().unwrap() as usize)
});
static DEFAULT: LazyLock<Value> = LazyLock::new(|| json!(["{projectRoot}/**/*"]));
const BOUND: &str = "Build input expansion bound exceeded";
pub(super) const GRAPH: &str = "Invalid declared input graph";

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ExpansionError {
    Cancelled,
    InvalidGraph,
    Refused(String),
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub(super) enum Input {
    File { exclude: bool, pattern: String },
    Environment { name: String },
    Runtime { command: String },
    External { names: Vec<String> },
    DependencyOutputs,
    Unsupported { description: String },
}

struct Expansion<'a> {
    graph: &'a Value,
    projects: &'a Map<String, Value>,
    adjacency: &'a HashMap<&'a str, Vec<&'a str>>,
    active: HashSet<(&'a str, &'a str)>,
    closures: HashMap<&'a str, Arc<[&'a str]>>,
    expanded: Vec<Input>,
    remaining: usize,
    cancelled: &'a dyn Fn() -> bool,
}

/// 🔭️ Projects the declared inputs of an effective task. The graph reader must establish its publication authority separately.
pub(super) fn project(graph: &Value, project: &str, inputs: Option<&Value>, cancelled: &dyn Fn() -> bool) -> Result<Vec<Input>, ExpansionError> {
    let index = IndexedGraph::read(graph, cancelled).map_err(|error| match error {
        dry_run::Error::Cancelled => ExpansionError::Cancelled,
        _ => ExpansionError::InvalidGraph,
    })?;
    expand_inputs(&index, project, inputs, cancelled)
}

fn expand_inputs(index: &IndexedGraph<'_>, project: &str, inputs: Option<&Value>, cancelled: &dyn Fn() -> bool) -> Result<Vec<Input>, ExpansionError> {
    let mut expansion = Expansion { graph: index.graph, projects: index.projects, adjacency: &index.edges, active: HashSet::new(), closures: HashMap::new(), expanded: Vec::new(), remaining: POLICY.1, cancelled };
    expansion.list(inputs.unwrap_or(&DEFAULT), project, 0)?;
    Ok(expansion.expanded)
}

/// 📄️ Selects, validates and renders one admitted task's declared input document.
pub(super) fn task_document(graph: &Value, request: &Value, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, i32> {
    use super::dry_run::Error;
    if cancelled() { return Err(130); }
    let result = if request["target"] == "" {
        let texts = &SCHEMA["definitions"]["MissingTask"]["const"];
        json!({"version":1,"reason":format!("{}\n{}", texts["en"].as_str().unwrap(),texts["de"].as_str().unwrap())})
    } else {
        let index = IndexedGraph::read(graph, cancelled).map_err(|error| if error == Error::Cancelled { 130 } else { unavailable })?;
        match dry_run::inputs_for_task(&index, request, cancelled) {
            Ok((owner, declarations)) => match expand_inputs(&index, &owner, declarations, cancelled) {
                Ok(rows) => json!({"version":1,"document":serde_json::to_string_pretty(&rows).expect("serializable input rows")}),
                Err(ExpansionError::Cancelled) => return Err(130),
                Err(ExpansionError::InvalidGraph) => return Err(unavailable),
                Err(ExpansionError::Refused(reason)) => json!({"version":1,"reason":reason}),
            },
            Err(Error::Cancelled) => return Err(130),
            Err(Error::Unsupported) => return Err(unavailable),
            Err(Error::Rejected(dry_run::Refusal::Message(reason))) => json!({"version":1,"reason":reason}),
            Err(Error::Rejected(_)) => return Err(unavailable),
        }
    };
    if cancelled() { return Err(130); }
    Ok(serde_json::to_vec(&result).expect("serializable task input document"))
}

impl<'a> Expansion<'a> {
    fn owner(&self, name: &str) -> Result<(&'a str, &'a Value), ExpansionError> {
        self.projects.get_key_value(name).map(|(key, value)| (key.as_str(), value)).ok_or_else(|| ExpansionError::Refused(format!("Unknown build input project: {name}")))
    }

    fn group(&self, owner: &'a Value, name: &str) -> Option<(&'a str, &'a Value)> {
        owner["namedInputs"].as_object().and_then(|groups| groups.get_key_value(name))
            .or_else(|| self.graph["namedInputs"].as_object().and_then(|groups| groups.get_key_value(name)))
            .map(|(key, values)| (key.as_str(), values))
            .or_else(|| (name == "default").then_some(("default", &*DEFAULT)))
    }

    fn named(&mut self, group: &str, project: &str, depth: usize) -> Result<(), ExpansionError> {
        let (project, owner) = self.owner(project)?;
        let (key, values) = self.group(owner, group)
            .filter(|(_, values)| values.is_array()).ok_or_else(|| ExpansionError::Refused(format!("Unknown build input group: {project}:{group}")))?;
        if !self.active.insert((project, key)) { return Err(ExpansionError::Refused(format!("Build input group cycle: {project}:{group}"))); }
        let outcome = self.list(values, project, depth + 1);
        self.active.remove(&(project, key));
        outcome
    }

    fn dependencies(&mut self, project: &'a str) -> Result<Arc<[&'a str]>, ExpansionError> {
        if let Some(known) = self.closures.get(project) { return Ok(Arc::clone(known)); }
        let mut known = Vec::new();
        let mut seen = HashSet::from([project]);
        let mut pending = VecDeque::from([project]);
        while let Some(source) = pending.pop_front() {
            if (self.cancelled)() { return Err(ExpansionError::Cancelled); }
            for &target in self.adjacency.get(source).into_iter().flatten() {
                if seen.insert(target) {
                    known.push(target);
                    pending.push_back(target);
                }
            }
        }
        let known: Arc<[_]> = known.into();
        self.closures.insert(project, Arc::clone(&known));
        Ok(known)
    }

    fn list(&mut self, values: &Value, project: &str, depth: usize) -> Result<(), ExpansionError> {
        if depth > POLICY.0 { return Err(ExpansionError::Refused(BOUND.into())); }
        let (project, owner) = self.owner(project)?;
        for value in values.as_array().ok_or(ExpansionError::InvalidGraph)? { self.expand(value, project, owner, depth)?; }
        Ok(())
    }

    fn expand(&mut self, input: &Value, project: &'a str, owner: &'a Value, depth: usize) -> Result<(), ExpansionError> {
        if depth > POLICY.0 || self.remaining == 0 { return Err(ExpansionError::Refused(BOUND.into())); }
        self.remaining -= 1;
        if (self.cancelled)() { return Err(ExpansionError::Cancelled); }
        let row = match input {
            Value::String(value) => {
                if let Some(name) = value.strip_prefix('^') {
                    for &target in self.dependencies(project)?.iter() {
                        if name.starts_with("{projectRoot}") || name.starts_with("{workspaceRoot}") {
                            self.expand(&Value::String(name.into()), target, self.owner(target)?.1, depth + 1)?;
                        } else { self.named(name, target, depth)?; }
                    }
                    return Ok(());
                }
                if self.group(owner, value).is_some() { return self.named(value, project, depth); }
                file(value, owner)?
            }
            Value::Object(object) => {
                if let Some(name) = input["env"].as_str() { Input::Environment { name: name.into() } }
                else if let Some(pattern) = input["fileset"].as_str() { file(pattern, owner)? }
                else if let Some(names) = input["externalDependencies"].as_array() {
                    let mut names: Vec<_> = names.iter().filter_map(Value::as_str).collect();
                    sort_strings(&mut names);
                    Input::External { names: names.into_iter().map(str::to_owned).collect() }
                }
                else if let Some(command) = input["runtime"].as_str() { Input::Runtime { command: command.into() } }
                else if object.contains_key("dependentTasksOutputFiles") { Input::DependencyOutputs }
                else if let Some(group) = input["input"].as_str() {
                    match input.get("projects") {
                        _ if input["dependencies"] == true => for &target in self.dependencies(project)?.iter() { self.named(group, target, depth)?; },
                        None => self.named(group, project, depth)?,
                        Some(Value::String(target)) => self.named(group, target, depth)?,
                        Some(Value::Array(targets)) => for target in targets { self.named(group, target.as_str().ok_or(ExpansionError::InvalidGraph)?, depth)?; },
                        _ => return Err(ExpansionError::InvalidGraph),
                    }
                    return Ok(());
                } else {
                    let mut keys: Vec<_> = object.keys().map(String::as_str).collect();
                    sort_strings(&mut keys);
                    unsupported(keys.join(","))
                }
            }
            Value::Array(values) => {
                let mut keys: Vec<_> = (0..values.len()).map(|index| index.to_string()).collect();
                keys.sort_unstable();
                unsupported(keys.join(","))
            }
            Value::Bool(_) => unsupported("boolean"),
            Value::Number(_) => unsupported("number"),
            Value::Null => unsupported("object"),
        };
        self.expanded.push(row);
        Ok(())
    }
}

fn file(pattern: &str, owner: &Value) -> Result<Input, ExpansionError> {
    let root = owner["root"].as_str().ok_or(ExpansionError::InvalidGraph)?;
    let (text, exclude) = pattern.strip_prefix('!').map_or((pattern, false), |text| (text, true));
    let mut parts = text.split("{workspaceRoot}");
    let root = if root == "." { "" } else { root };
    let mut text = parts.next().unwrap_or_default().replace("{projectRoot}", root);
    for part in parts {
        text.push_str(&part.strip_prefix('/').unwrap_or(part).replace("{projectRoot}", root));
    }
    let text = text.strip_prefix("./").unwrap_or(&text).trim_start_matches('/');
    Ok(Input::File { exclude, pattern: text.into() })
}

fn sort_strings(values: &mut [&str]) {
    values.sort_unstable_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
}

fn unsupported(description: impl Into<String>) -> Input {
    Input::Unsupported { description: description.into() }
}

#[cfg(test)]
#[test]
fn expands_the_portable_corpus() {
    let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    let literal = &fixture["literalPath"];
    let local = json!({"version":1,"projects":{"local":{"root":literal["root"]}},"dependencies":[]});
    let inputs = project(&local, "local", literal.get("inputs"), &|| false).unwrap();
    assert_eq!(serde_json::to_value(inputs).unwrap(), literal["expected"]);
    let graph = &fixture["graph"];
    let task = |target: &str| {
        let (project_id, selection) = target.split_once(':').unwrap();
        let target = selection.split(':').next().unwrap();
        project(graph, project_id, graph["projects"][project_id]["targets"][target].get("inputs"), &|| false)
    };
    for (target, expected) in fixture["projections"].as_object().unwrap() {
        assert_eq!(&serde_json::to_value(task(target).unwrap()).unwrap(), expected, "{target}");
        let (project_id, selection) = target.split_once(':').unwrap();
        let target = selection.split(':').next().unwrap();
        let mut wire = json!({"operation":"declared-inputs","graph":graph,"project":project_id});
        if let Some(inputs) = graph["projects"][project_id]["targets"][target].get("inputs") {
            wire["inputs"] = inputs.clone();
        }
        let response = super::project(&wire.to_string(), 75, &|| false).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&response).unwrap(), json!({"version":1,"inputs":expected}));
    }
    for (target, expected) in fixture["refusals"].as_object().unwrap() {
        assert_eq!(task(target).unwrap_err(), ExpansionError::Refused(expected.as_str().unwrap().into()), "{target}");
    }
    let request = json!({"operation":"declared-inputs","graph":graph,"project":"app"}).to_string();
    let checks = std::cell::Cell::new(0);
    let cancel = || { checks.set(checks.get() + 1); checks.get() >= 2 };
    assert_eq!(super::project(&request, 75, &cancel), Err(130));
    assert_eq!(project(graph, "app", None, &|| true).unwrap_err(), ExpansionError::Cancelled);
    assert_eq!(project(&json!({"version":1,"lean":true}), "app", None, &|| false).unwrap_err(), ExpansionError::InvalidGraph);
}

#[cfg(test)]
#[test]
fn task_selection_and_declared_output_match_the_portable_corpus() {
    let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    let graph = &fixture["graph"];
    let projects = graph["projects"].as_object().unwrap();
    let target_order: std::collections::BTreeSet<_> = projects.values().flat_map(|project| project["targets"].as_object().unwrap().keys()).collect();
    let request = |target: &str| json!({"operation":"task-inputs","graph":graph,
        "request":{"target":target,"projectOrder":projects.keys().collect::<Vec<_>>(),"targetOrder":target_order}}).to_string();
    for (target, expected) in fixture["projections"].as_object().unwrap() {
        let response = super::project(&request(target),75,&||false).unwrap();
        let response: Value = serde_json::from_slice(&response).unwrap();
        let document = response["document"].as_str().unwrap();
        assert_eq!(&serde_json::from_str::<Value>(document).unwrap(), expected, "{target}");
        if expected[0]["kind"] == "file" {
            assert!(document.starts_with("[\n  {\n    \"kind\": \"file\",\n    \"exclude\":"), "{document}");
        }
    }
    for (target, expected) in fixture["refusals"].as_object().unwrap().iter().chain(fixture["targetRefusals"].as_object().unwrap()) {
        let response = super::project(&request(target),75,&||false).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&response).unwrap(),json!({"version":1,"reason":expected}),"{target}");
    }
    assert_eq!(super::project(&request("app:build"),75,&||true), Err(130));
}

#[cfg(test)]
#[test]
fn task_input_selection_and_expansion_visit_each_graph_edge_once() {
    let corpus: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    let case = &corpus["edgeVisits"];
    let mut graph = case["graph"].clone();
    let checkpoints = |graph: &Value| {
        let count = std::cell::Cell::new(0);
        let document = task_document(graph, &case["request"], 75, &|| { count.set(count.get() + 1); false }).unwrap();
        (count.get(), document)
    };
    let (base, document) = checkpoints(&graph);
    let edges = case["count"].as_u64().unwrap() as usize;
    graph["dependencies"] = Value::Array(vec![case["edge"].clone(); edges]);
    let (total, result) = checkpoints(&graph);
    assert_eq!(document, result);
    assert_eq!(total - base, edges);
}
