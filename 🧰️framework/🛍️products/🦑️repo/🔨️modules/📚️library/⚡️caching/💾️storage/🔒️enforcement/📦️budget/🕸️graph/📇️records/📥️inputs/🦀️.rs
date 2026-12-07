//! 📥️ Projects task input declarations during the Original's pinned Graph reader lifetime.

use super::{read_manifest, read_record, ReadError};
use semio_framework_filesystem_workspace::{IndexedRead, Workspace};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, SchemaError};
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fmt;
use std::io;
use semio_framework_process_stdio::WorkerOutput;
use std::path::Path;
use std::sync::LazyLock;

const SCHEMA: &str = include_str!("../🧬️schema/🔣️inputs.json");
static WIRE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("pinned inputs wire"));
static SCHEMA_VALIDATOR: LazyLock<OwnedJsonSchemaValidator> =
    LazyLock::new(|| OwnedJsonSchemaValidator::compile(SCHEMA).expect("pinned inputs request"));

fn policy() -> &'static Value { &WIRE["definitions"]["Transport"]["const"] }
fn limit(key: &str) -> u64 { policy()[key].as_u64().unwrap() }
fn unavailable() -> i32 { limit("unavailable") as i32 }

/// 📣️ Advertises the pinned inputs worker to the repository Original.
pub fn configure(command: &mut std::process::Command) {
    command.env(policy()["environment"].as_str().unwrap(), "1");
}

/// 🎟️ Serves a closed projection request for the exact snapshot the caller holds.
pub fn try_run(argument: &OsStr, cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if argument != policy()["argument"].as_str().unwrap() { return None; }
    Some(run(cancelled).err().unwrap_or(0))
}

fn run(cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    check(cancelled)?;
    let maximum = limit("maximumRequestBytes");
    let duration = std::time::Duration::from_millis(limit("maximumInputMilliseconds"));
    let bytes = semio_framework_process_stdio::read_stdin_prefix(maximum + 1, duration, cancelled)
        .map_err(|error| match error.kind() {
            io::ErrorKind::Interrupted => 130,
            io::ErrorKind::TimedOut => unavailable(),
            _ => 2,
        })?;
    if bytes.len() as u64 > maximum { return Err(unavailable()); }
    let source = std::str::from_utf8(&bytes).map_err(|_| 2)?;
    SCHEMA_VALIDATOR.validate_document_observing(source, &Default::default(), cancelled)
        .map_err(|error| match error {
            SchemaError::Cancelled => 130,
            SchemaError::LimitExceeded(_) => unavailable(),
            _ => 2,
        })?;
    let request: Value = serde_json::from_str(source).map_err(|_| 2)?;
    let text = |name: &str| request[name].as_str().unwrap();
    let workspace = Path::new(text("workspace"));
    let store = Path::new(text("store"));
    if !store.is_absolute() || std::env::current_dir().ok().as_deref() != Some(workspace) {
        return Err(unavailable());
    }
    let store = Workspace::new(store).map_err(|_| unavailable())?;
    let read = |name: &str, maximum| {
        let mut bytes = Vec::new();
        let observed = store.observe_indexed_bytes(name, maximum, None, cancelled, &mut |chunk| bytes.extend_from_slice(chunk))
            .map_err(|_| if cancelled() { 130 } else { unavailable() })?;
        if observed == IndexedRead::Observed { Ok(bytes) } else { Err(unavailable()) }
    };
    let task = TaskInputSelection::parse(text("target")).ok_or_else(unavailable)?;
    if request["selection"] != task.admission() { return Err(unavailable()); }
    let mut response = task.project(text("digest"), &read, cancelled)?;
    response.push(b'\n');
    if response.len() as u64 > limit("maximumOutputBytes") { return Err(unavailable()); }
    check(cancelled)?;
    WorkerOutput::stdout(cancelled).and_then(|output| output.send(response))
        .map_err(|_| if cancelled() { 130 } else { 1 })
}

fn check(cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    if cancelled() { Err(130) } else { Ok(()) }
}

fn status(error: ReadError) -> i32 {
    if error == ReadError::Cancelled { 130 } else { unavailable() }
}

struct Budget(u64);

impl Budget {
    fn charge(&mut self, value: &Value) -> Result<(), i32> {
        let size = serde_json::to_vec(value).map_err(|_| unavailable())?.len();
        self.0 = self.0.checked_sub(size as u64).ok_or_else(unavailable)?;
        Ok(())
    }
}

/// 🎯️ The exact project, target and optional configuration of one input query.
pub struct TaskInputSelection<'a> {
    identity: &'a str,
    project: &'a str,
    target: &'a str,
    configuration: Option<&'a str>,
}

impl<'a> TaskInputSelection<'a> {
    /// 📏️ Bounds the retained manifest and addressed record projection.
    pub fn maximum_bytes() -> u64 { limit("maximumProjectionBytes") }

    /// 📤️ Bounds one public projection result including its transport envelope.
    pub fn maximum_output_bytes() -> u64 { limit("maximumOutputBytes") }

    /// 🧭️ Parses the same one-task identity used by graph admission.
    pub fn parse(identity: &'a str) -> Option<Self> {
        let mut parts = identity.split(':');
        let project = parts.next().filter(|part| !part.is_empty())?;
        let target = parts.next().filter(|part| !part.is_empty())?;
        let configuration = parts.next();
        if configuration == Some("") || parts.next().is_some() { return None; }
        Some(Self { identity, project, target, configuration })
    }

    fn admission(&self) -> Value {
        let mut task = json!({"project":self.project,"target":self.target});
        if let Some(configuration) = self.configuration { task["configuration"] = json!(configuration); }
        json!({"kind":"tasks","tasks":[task],"excludeDependencies":true})
    }

    /// 🛰️ Projects an authenticated ordered resident slice only for this exact task admission.
    pub fn project_admitted_graph(&self, graph:&Value, projects:&[&str], targets:&[&str], cancelled:&dyn Fn()->bool) -> Result<Vec<u8>,i32> {
        check(cancelled)?;
        if graph["lean"]==true || graph["admission"]["selection"]!=self.admission() { return Err(unavailable()); }
        let request=json!({"target":self.identity,"projectOrder":projects,"targetOrder":targets});
        semio_framework_repo_task_model::task_inputs(graph,&request,unavailable(),cancelled)
    }

    /// 📥️ Projects only the addressed manifest admitted for this exact task.
    pub fn project(&self, digest: &str, read: &dyn Fn(&str, u64) -> Result<Vec<u8>, i32>, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, i32> {
        let (graph, project_order, target_order) = project_records(
            digest, &self.admission(), &|project,target| project == self.project && target == self.target, read, cancelled,
        )?;
        let request = json!({"target":self.identity,"projectOrder":project_order,"targetOrder":target_order});
        semio_framework_repo_task_model::task_inputs(&graph, &request, unavailable(), cancelled)
    }
}

/// 🧮️ Reads the same ordered authenticated records for a plan and omits unused declared task inputs.
pub fn dry_run(
    digest: &str,
    admission: &Value,
    mut request: Value,
    read: &dyn Fn(&str, u64) -> Result<Vec<u8>, i32>,
    cancelled: &dyn Fn() -> bool,
) -> Result<String, i32> {
    let affected_inputs = request["selection"]["operation"] == "affected" && request["selection"]["all"] != true;
    let (graph, project_order, target_order) = project_records(digest, admission, &|_,_| affected_inputs, read, cancelled)?;
    request["projectOrder"] = json!(project_order);
    request["targetOrder"] = json!(target_order);
    semio_framework_repo_task_model::dry_run_document(&graph, &request, unavailable(), cancelled)
}

type TaskGraph = (Value, Vec<String>, Vec<String>);

fn project_records(
    digest: &str,
    admission: &Value,
    inputs: &dyn Fn(&str,&str) -> bool,
    read: &dyn Fn(&str, u64) -> Result<Vec<u8>, i32>,
    cancelled: &dyn Fn() -> bool,
) -> Result<TaskGraph, i32> {
    check(cancelled)?;
    if digest.len() != 64 || !digest.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')) { return Err(unavailable()); }
    let maximum = TaskInputSelection::maximum_bytes();
    let source = read(&format!("snapshots/{digest}.json"), maximum)?;
    let manifest = read_manifest(&source, digest, cancelled).map_err(status)?;
    if manifest.graph.get("lean").is_some_and(|lean| lean == true)
        || manifest.graph.get("admission").and_then(|row| row.get("selection")) != Some(admission)
    {
        return Err(unavailable());
    }
    let record = |digest: &str| {
        check(cancelled)?;
        let bytes = read(&format!("snapshots/{digest}.gz"), maximum)?;
        read_record(&bytes, digest, cancelled).map_err(status)
    };
    let mut budget = Budget(maximum);
    let mut projects = Map::new();
    let mut project_order = Vec::new();
    let mut target_order = Vec::new();
    let mut target_names = BTreeSet::new();
    for (owner_name, digest) in manifest.projects {
        let mut owner: Owner = serde_json::from_slice(&record(&digest)?).map_err(|_| unavailable())?;
        let mut targets = Map::new();
        for (target, row) in owner.targets.0 {
            check(cancelled)?;
            if target_names.insert(target.clone()) { target_order.push(target.clone()); }
            let include_inputs = inputs(&owner_name,&target);
            targets.insert(target, target_view(row, include_inputs)?);
        }
        owner.other.insert("targets".into(), Value::Object(targets));
        let owner = Value::Object(owner.other);
        budget.charge(&owner)?;
        project_order.push(owner_name.clone());
        if projects.insert(owner_name, owner).is_some() { return Err(unavailable()); }
    }
    let mut dependencies = Vec::new();
    for digest in manifest.dependencies {
        let edges: Vec<Value> = serde_json::from_slice(&record(&digest)?).map_err(|_| unavailable())?;
        for edge in edges {
            check(cancelled)?;
            let mut row = edge.as_object().cloned().ok_or_else(unavailable)?;
            row.retain(|name, _| matches!(name.as_str(), "source" | "target"));
            let row = Value::Object(row);
            budget.charge(&row)?;
            dependencies.push(row);
        }
    }
    for digest in manifest.external_nodes.into_iter().flatten() {
        let _: Map<String, Value> = serde_json::from_slice(&record(&digest)?).map_err(|_| unavailable())?;
    }
    let mut graph = manifest.graph;
    graph.retain(|name, _| matches!(name.as_str(), "version" | "namedInputs"));
    graph.insert("projects".into(), Value::Object(projects));
    graph.insert("dependencies".into(), Value::Array(dependencies));
    Ok((Value::Object(graph), project_order, target_order))
}

fn target_view(row: Value, include_inputs: bool) -> Result<Value, i32> {
    let Value::Object(mut row) = row else { return Err(unavailable()); };
    let execution = row.remove("execution");
    let metadata = row.remove("metadata");
    row.retain(|name, _| matches!(name.as_str(), "configurations" | "continuous" | "defaultConfiguration" | "dependsOn")
        || include_inputs && name == "inputs");
    if let Some(execution) = execution.and_then(|value| value.as_object().cloned()) {
        let exposed: Map<_, _> = execution.into_iter().filter(|(name, _)| matches!(name.as_str(), "program" | "command" | "commands"))
            .map(|(name, _)| (name, Value::Null)).collect();
        row.insert("execution".into(), Value::Object(exposed));
    }
    if let Some(semio) = metadata.as_ref().and_then(|row| row.get("semio")) {
        let mut exposed = json!({"semio":{"buildMode":{}}});
        if let Some(arguments) = semio.get("arguments") { exposed["semio"]["arguments"] = arguments.clone(); }
        if let Some(fixed) = semio["buildMode"].get("fixed") { exposed["semio"]["buildMode"]["fixed"] = fixed.clone(); }
        row.insert("metadata".into(), exposed);
    }
    Ok(Value::Object(row))
}

#[derive(Deserialize)]
struct Owner {
    targets: OrderedTargets,
    #[serde(flatten, deserialize_with = "owner_fields")]
    other: Map<String, Value>,
}

fn owner_fields<'de, D: Deserializer<'de>>(decoder: D) -> Result<Map<String, Value>, D::Error> {
    let mut fields = Map::<String, Value>::deserialize(decoder)?;
    fields.retain(|name, _| matches!(name.as_str(), "root" | "tags" | "namedInputs"));
    Ok(fields)
}

struct OrderedTargets(Vec<(String, Value)>);

impl<'de> Deserialize<'de> for OrderedTargets {
    fn deserialize<D: Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        struct TargetVisitor;
        impl<'de> Visitor<'de> for TargetVisitor {
            type Value = OrderedTargets;
            fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result { out.write_str("ordered graph targets") }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut entries = Vec::new();
                let mut names = BTreeSet::new();
                while let Some((name, value)) = map.next_entry::<String, Value>()? {
                    if !names.insert(name.clone()) { return Err(serde::de::Error::custom("duplicate graph target")); }
                    entries.push((name, value));
                }
                Ok(OrderedTargets(entries))
            }
        }
        decoder.deserialize_map(TargetVisitor)
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
