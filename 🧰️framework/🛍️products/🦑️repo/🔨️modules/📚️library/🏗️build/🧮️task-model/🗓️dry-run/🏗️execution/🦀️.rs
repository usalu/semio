//! 🏗️ Plans executable tasks through the finite graph projection protocol.

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Map, Value};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    version: Value,
    operation: Operation,
    graph: Graph,
    request: Request,
}

#[derive(Deserialize)]
enum Operation {
    #[serde(rename = "task-plan")]
    TaskPlan,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Graph {
    version: Value,
    projects: Map<String, Value>,
    dependencies: Vec<Edge>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Edge {
    source: String,
    target: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Authority { Prototype, Release }

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    tasks: Vec<String>,
    args: Vec<String>,
    project_order: Vec<String>,
    target_order: Vec<String>,
    exclude_dependencies: bool,
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    configuration: Option<String>,
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    authority: Option<Authority>,
}

fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(decoder: D) -> Result<Option<T>, D::Error> {
    T::deserialize(decoder).map(Some)
}

/// 📡️ Returns the dependency closure and which tasks receive the original literal arguments.
pub fn project(source: &str, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, i32> {
    if cancelled() { return Err(130); }
    let Envelope { version, operation: Operation::TaskPlan, graph, request } = serde_json::from_str(source).map_err(|_| 2)?;
    if version.as_f64() != Some(1.0) || graph.version.as_f64() != Some(1.0) { return Err(2); }
    let mut admitted = json!({"version":1,"dependencies":graph.dependencies});
    admitted["projects"] = Value::Object(graph.projects);
    let request = serde_json::to_value(request).map_err(|_| 2)?;
    match super::solve(&admitted, &request, cancelled) {
        Ok(plan) => serde_json::to_vec(&json!({"version":1,"plan":plan})).map_err(|_| 1),
        Err(super::Error::Cancelled) => Err(130),
        Err(super::Error::Unsupported | super::Error::Rejected(_)) => Err(unavailable),
    }
}

#[cfg(test)]
#[test]
fn shared_execution_plan_and_invalid_wires() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let mut graph = fixture["graph"].clone();
    graph.as_object_mut().unwrap().remove("namedInputs");
    for row in fixture["execution"].as_array().unwrap() {
        let mut request = row["request"].clone();
        request["projectOrder"] = json!(["app","bridge","lib","other"]);
        request["targetOrder"] = json!(["test","watch","locked","compile","lint-css","lint-js","check","loop-a","loop-b"]);
        if request.get("args").is_none() { request["args"] = json!([]); }
        if request.get("excludeDependencies").is_none() { request["excludeDependencies"] = json!(false); }
        let mut wire = json!({"version":1,"operation":"task-plan","graph":graph,"request":request});
        let source = wire.to_string();
        if row.get("error").is_some() {
            assert_eq!(project(&source, 75, &|| false), Err(75));
            continue;
        }
        let output: Value = serde_json::from_slice(&project(&source, 75, &|| false).unwrap()).unwrap();
        let mut recipients = output["plan"]["tasks"].as_array().unwrap().iter()
            .filter(|task| task["arguments"] == true).map(|task| task["id"].as_str().unwrap()).collect::<Vec<_>>();
        recipients.sort_unstable();
        assert_eq!(json!(recipients), row["arguments"]);
        assert_eq!(project(&source, 75, &|| true), Err(130));
        wire["request"]["authority"] = Value::Null;
        assert_eq!(project(&wire.to_string(), 75, &|| false), Err(2));
    }
}

#[cfg(test)]
#[test]
fn exact_self_dependencies_and_long_closures_have_linear_work() {
    use std::cell::Cell;
    let scale: Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let scale = &scale["executionScale"];
    let count = scale["projects"].as_u64().unwrap() as usize * 4;
    let maximum = count * scale["checkpointsPerProject"].as_u64().unwrap() as usize;
    let names = (0..count).map(|index| format!("p{index}")).collect::<Vec<_>>();
    let projects = names.iter().enumerate().map(|(index, name)| {
        let next = names.get(index + 1).map(|target| format!("{target}:run"));
        let depends = [Some("prepare".to_owned()), next].into_iter().flatten().collect::<Vec<_>>();
        (name.clone(), json!({"targets":{"run":{"dependsOn":depends},"prepare":{}}}))
    }).collect::<Map<_,_>>();
    let graph = json!({"version":1,"projects":projects,"dependencies":[]});
    let request = json!({"tasks":["p0:run"],"projectOrder":names,"targetOrder":["run","prepare"]});
    let steps = Cell::new(0);
    let solution = super::solve(&graph, &request, &|| { steps.set(steps.get() + 1); steps.get() > maximum }).unwrap();
    assert_eq!(solution.tasks.len(), count * 2);
    assert_eq!(solution.tasks.last().unwrap().id, "p0:run");
    assert_eq!(solution.tasks.first().unwrap().id, "p0:prepare");
    assert!(matches!(super::solve(&graph, &request, &|| true), Err(super::Error::Cancelled)));
}
