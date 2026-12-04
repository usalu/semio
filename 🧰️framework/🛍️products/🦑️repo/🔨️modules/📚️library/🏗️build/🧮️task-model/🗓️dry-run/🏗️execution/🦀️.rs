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
    #[serde(rename = "task-execution-plan")]
    TaskExecutionPlan,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Graph {
    version: Value,
    projects: Map<String, Value>,
    dependencies: Vec<Edge>,
    #[serde(rename = "namedInputs", default, deserialize_with = "present")]
    named_inputs: Option<Map<String, Value>>,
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
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    tasks: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    selection: Option<Selection>,
    args: Vec<String>,
    project_order: Vec<String>,
    target_order: Vec<String>,
    exclude_dependencies: bool,
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    configuration: Option<String>,
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    authority: Option<Authority>,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "kebab-case", deny_unknown_fields)]
enum Selection {
    Run {
        task: String,
        #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
        mode: Option<String>,
    },
    RunMany {
        projects: Vec<String>,
        exclude: Vec<String>,
        targets: Vec<String>,
        #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
        mode: Option<String>,
    },
    RunArgv {
        argv: Vec<String>,
        #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
        mode: Option<String>,
    },
    RunManyArgv {
        argv: Vec<String>,
        #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
        mode: Option<String>,
    },
    AffectedArgv {
        argv: Vec<String>,
        #[serde(rename = "observedFiles", default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
        observed_files: Option<Vec<String>>,
        #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
        mode: Option<String>,
    },
    Affected {
        files: Vec<String>,
        all: bool,
        exclude: Vec<String>,
        targets: Vec<String>,
        #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
        mode: Option<String>,
    },
}

fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(decoder: D) -> Result<Option<T>, D::Error> {
    T::deserialize(decoder).map(Some)
}

/// 📡️ Returns the dependency closure and which tasks receive the original literal arguments.
pub fn project(source: &str, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, i32> {
    if cancelled() { return Err(130); }
    let Envelope { version, operation, graph, request } = serde_json::from_str(source).map_err(|_| 2)?;
    if version.as_f64() != Some(1.0) || graph.version.as_f64() != Some(1.0) { return Err(2); }
    let selecting = matches!(operation, Operation::TaskExecutionPlan);
    if request.selection.is_some() != selecting || request.tasks.is_some() == selecting
        || !selecting && graph.named_inputs.is_some() { return Err(2); }
    let mut admitted = json!({"version":1,"dependencies":graph.dependencies});
    admitted["projects"] = Value::Object(graph.projects);
    if let Some(named_inputs) = graph.named_inputs { admitted["namedInputs"] = Value::Object(named_inputs); }
    let mut request = serde_json::to_value(request).map_err(|_| 2)?;
    let forwarded = crate::run_many_request::normalize(&mut request, cancelled).map_err(|error| {
        if error == crate::run_many_request::ParseError::Cancelled { 130 } else { unavailable }
    })?;
    match super::solve(&admitted, &request, cancelled) {
        Ok(plan) => {
            if cancelled() { return Err(130); }
            let mut response = match &plan.requested {
                Some(requested) => json!({"version":1,"execution":{"requested":requested,"plan":plan}}),
                None => json!({"version":1,"plan":plan}),
            };
            if let Some(forwarded) = forwarded { response["execution"]["forwarded"] = json!(forwarded); }
            serde_json::to_vec(&response).map_err(|_| 1)
        }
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
fn original_run_many_argv_drives_the_same_executable_plan() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    for row in fixture["runManyExecution"].as_array().unwrap() {
        let mut request = row["request"].clone();
        request["projectOrder"] = json!(["app","bridge","lib","other"]);
        request["targetOrder"] = json!(["test","watch","locked","compile","lint-css","lint-js","check","loop-a","loop-b"]);
        request["args"] = row.get("forwarded").cloned().unwrap_or_else(|| json!([]));
        request["excludeDependencies"] = json!(false);
        let mut ordinary = json!({"version":1,"operation":"task-execution-plan","graph":fixture["graph"],"request":request});
        let expected = project(&ordinary.to_string(), 75, &|| false);
        let mode = ordinary["request"]["selection"].get("mode").cloned();
        ordinary["request"]["selection"] = json!({"operation":"run-many-argv","argv":row["argv"].as_array().unwrap()[1..]});
        if let Some(mode) = mode { ordinary["request"]["selection"]["mode"] = mode; }
        ordinary["request"]["args"] = json!([]);
        ordinary["request"].as_object_mut().unwrap().remove("configuration");
        let actual = project(&ordinary.to_string(), 75, &|| false);
        if let Ok(expected) = expected {
            let mut actual: Value = serde_json::from_slice(&actual.unwrap()).unwrap();
            let forwarded = actual["execution"].as_object_mut().unwrap().remove("forwarded").unwrap();
            assert_eq!(forwarded, row["forwarded"]);
            assert_eq!(actual, serde_json::from_slice::<Value>(&expected).unwrap());
        } else {
            assert_eq!(actual, expected);
        }
        ordinary["request"]["args"] = json!(["injected"]);
        assert_eq!(project(&ordinary.to_string(), 75, &|| false), Err(75));
        assert_eq!(project(&ordinary.to_string(), 75, &|| true), Err(130));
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


#[cfg(test)]
#[test]
fn execution_routes_preserve_raw_selection_and_normalized_closure() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let graph = &fixture["graph"];
    for row in fixture["executionRoutes"].as_array().unwrap() {
        let args = row["args"].as_array().cloned().unwrap_or_default();
        let mut wire = json!({"version":1,"operation":"task-execution-plan","graph":graph,"request":{
            "selection":row["selection"],"args":args,"excludeDependencies":false,
            "projectOrder":["app","bridge","lib","other"],
            "targetOrder":["test","watch","locked","compile","lint-css","lint-js","check","loop-a","loop-b"]
        }});
        let source = wire.to_string();
        let projected = project(&source, 75, &|| false);
        if row.get("error").is_some() {
            assert_eq!(projected, Err(75), "{row}");
        } else {
            let response: Value = serde_json::from_slice(&projected.unwrap()).unwrap();
            let execution = &response["execution"];
            assert_eq!(execution["requested"], row["requested"], "{row}");
            assert_eq!(execution["plan"]["selected"], row["selected"], "{row}");
            let mut forwarded = execution["plan"]["tasks"].as_array().unwrap().iter()
                .filter(|task| task["arguments"] == true).map(|task| task["id"].as_str().unwrap()).collect::<Vec<_>>();
            forwarded.sort_unstable();
            assert_eq!(json!(forwarded), row["arguments"], "{row}");
        }
        assert_eq!(project(&source, 75, &|| true), Err(130));
        wire["request"]["tasks"] = json!(["lib:compile"]);
        assert_eq!(project(&wire.to_string(), 75, &|| false), Err(2));
        wire["request"].as_object_mut().unwrap().remove("tasks");
        wire["request"]["selection"]["argv"] = row["argv"].clone();
        assert_eq!(project(&wire.to_string(), 75, &|| false), Err(2));
    }
}

#[cfg(test)]
#[test]
fn original_run_argv_keeps_task_and_argument_ownership() {
    let planner: Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("../../../🧭️selection/🏃️run-many/🧪️tests/single.json")).unwrap();
    for row in fixture["accepted"].as_array().unwrap() {
        let mut normalized = row["request"].clone();
        let task = normalized.as_object_mut().unwrap().remove("task").unwrap();
        normalized["selection"] = json!({"operation":"run","task":task});
        normalized["projectOrder"] = json!(["app","bridge","lib","other"]);
        normalized["targetOrder"] = json!(["test","watch","locked","compile","lint-css","lint-js","check","loop-a","loop-b"]);
        let mut raw = normalized.clone();
        raw["selection"] = json!({"operation":"run-argv","argv":row["arguments"]});
        raw["args"] = json!([]);
        raw["excludeDependencies"] = json!(false);
        raw.as_object_mut().unwrap().remove("configuration");
        let envelope = |operation, request| json!({"version":1,"operation":operation,"graph":planner["graph"],"request":request});
        for operation in ["dry-run","task-execution-plan"] {
            let normalized = envelope(operation, normalized.clone()).to_string();
            let raw = envelope(operation, raw.clone());
            let execute = |wire: &str| if operation == "dry-run" { crate::project(wire, 75, &|| false) } else { project(wire, 75, &|| false) };
            let actual = execute(&raw.to_string());
            let expected = execute(&normalized);
            match (actual, expected) {
                (Ok(actual), Ok(expected)) => {
                    let mut actual: Value = serde_json::from_slice(&actual).unwrap();
                    if operation == "task-execution-plan" {
                        assert_eq!(actual["execution"].as_object_mut().unwrap().remove("forwarded").unwrap(), row["request"]["args"]);
                    }
                    assert_eq!(actual, serde_json::from_slice::<Value>(&expected).unwrap(), "{row}");
                }
                (actual, expected) => assert_eq!(actual, expected, "{row}"),
            }
            for (field, value) in [("configuration",json!("release")),("args",json!(["injected"])),("excludeDependencies",json!(true))] {
                let mut competing = raw.clone();
                competing["request"][field] = value;
                assert_eq!(execute(&competing.to_string()), Err(75), "{row}");
            }
        }
    }
}
