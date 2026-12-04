//! ✉️ The finite affected-project request over the admitted graph port.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: Value,
    operation: Operation,
    graph: Graph,
    files: Vec<String>,
}

#[derive(Deserialize)]
enum Operation {
    #[serde(rename = "affected-projects")]
    AffectedProjects,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Graph {
    version: Value,
    projects: Vec<Project>,
    dependencies: Vec<Edge>,
    #[serde(default)]
    named_inputs: Map<String, Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Project {
    name: String,
    root: String,
    targets: BTreeMap<String, Target>,
    #[serde(default)]
    named_inputs: Map<String, Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    #[serde(default)]
    inputs: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edge {
    source: String,
    target: String,
}

/// 🗺️ Decodes the closed wire roster and projects it with the shared task selector.
pub fn project(source: &str, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, i32> {
    let Request { version, operation: Operation::AffectedProjects, graph, files } = serde_json::from_str(source).map_err(|_| 2)?;
    if version.as_f64() != Some(1.0) || graph.version.as_f64() != Some(1.0) { return Err(2); }
    let mut projects = Map::new();
    for row in graph.projects {
        if cancelled() { return Err(130); }
        let targets = row.targets.into_iter().map(|(name, target)| (name, json!({"inputs":target.inputs}))).collect::<Map<_,_>>();
        let project = json!({"root":row.root,"targets":targets,"namedInputs":row.named_inputs});
        if projects.insert(row.name, project).is_some() { return Err(2); }
    }
    let mut dependencies = Vec::with_capacity(graph.dependencies.len());
    for edge in graph.dependencies {
        if cancelled() { return Err(130); }
        dependencies.push(json!({"source":edge.source,"target":edge.target}));
    }
    let graph = json!({"projects":projects,"dependencies":dependencies,"namedInputs":graph.named_inputs});
    match super::affected_projects(&graph, &files, cancelled) {
        Ok(projects) => serde_json::to_vec(&json!({"version":1,"projects":projects})).map_err(|_| 1),
        Err(super::Error::Cancelled) => Err(130),
        Err(super::Error::Unsupported | super::Error::Rejected(_)) => Err(unavailable),
    }
}

#[cfg(test)]
#[test]
fn affected_wire_checks_the_shared_schema_and_refuses_duplicate_projects() {
    let vectors: Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let wire = &vectors["wire"];
    let valid = &wire["valid"];
    let report = project(&valid.to_string(), 75, &|| false).unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&report).unwrap()["projects"], wire["expected"]);
    assert!(matches!(project(&valid.to_string(), 75, &|| true), Err(130)));
    for row in wire["invalid"].as_array().unwrap() {
        assert!(matches!(project(&row.to_string(), 75, &|| false), Err(2)), "{row}");
    }
    let mut duplicate = valid.clone();
    let rows = duplicate["graph"]["projects"].as_array_mut().unwrap();
    rows.push(rows[0].clone());
    assert!(matches!(project(&duplicate.to_string(), 75, &|| false), Err(2)));
}
