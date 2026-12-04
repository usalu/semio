//! 🧮️ Plans repository tasks and expands inputs from an admitted graph.

#[path = "📥️declared-inputs/🦀️.rs"]
mod declared_inputs;
#[path = "🗓️dry-run/🦀️.rs"]
mod dry_run;
#[path = "../🧭️selection/🏃️run-many/🦀️.rs"]
pub mod run_many_request;

#[path = "../🔧️tools/🐙️semio/🗄️store/🗑️reset/🦀️.rs"]
pub mod products_reset;

pub use dry_run::affected_wire::project as affected;
pub use dry_run::execution::project as execution;
use serde_json::{json, Value};

/// 📋️ Produces the same task inputs result for an already admitted graph and ordered task request.
pub fn task_inputs(graph: &Value, request: &Value, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, i32> {
    declared_inputs::task_document(graph, request, unavailable, cancelled)
}

fn plan_result(graph: &Value, request: &Value, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Result<Result<String, dry_run::Refusal>, i32> {
    match dry_run::plan(graph, request, cancelled) {
        Ok((plan, order)) => Ok(Ok(dry_run::wire(&plan, &order))),
        Err(dry_run::Error::Cancelled) => Err(130),
        Err(dry_run::Error::Unsupported | dry_run::Error::Rejected(dry_run::Refusal::Message(_))) => Err(unavailable),
        Err(dry_run::Error::Rejected(refusal)) => Ok(Err(refusal)),
    }
}

/// 🗓️ Plans directly from the authenticated in-memory projection, preserving the public JSON field order.
pub fn dry_run_document(graph: &Value, request: &Value, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Result<String, i32> {
    plan_result(graph, request, unavailable, cancelled)?.map_err(|_| unavailable)
}

/// 📡️ Projects an already admitted task-model request through its existing wire contract.
pub fn project(source: &str, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, i32> {
    let mut request: Value = serde_json::from_str(source).map_err(|_| 2)?;
    match request["operation"].as_str() {
        Some("affected-git-query") => {
            let argv = request["argv"].as_array().ok_or(2)?.iter()
                .map(|word| word.as_str().ok_or(2)).collect::<Result<Vec<_>, _>>()?;
            let query = run_many_request::git_query(&argv, cancelled).map_err(|error|
                if error == run_many_request::ParseError::Cancelled { 130 } else { unavailable })?;
            serde_json::to_vec(&json!({"version":1,"query":query})).map_err(|_| 1)
        }
        Some("exec-plan" | "exec-argv") => dry_run::exec_plan(&request, cancelled).map_err(|error| {
            if matches!(error, dry_run::Error::Cancelled) { 130 } else { unavailable }
        }),
        Some("task-selection") => match dry_run::select(&request["graph"], &request["request"], cancelled) {
            Ok(tasks) => Ok(serde_json::to_vec(&json!({"version":1,"tasks":tasks})).expect("serializable task selection")),
            Err(dry_run::Error::Cancelled) => Err(130),
            Err(_) => Err(unavailable),
        },
        Some("task-inputs") => task_inputs(&request["graph"], &request["request"], unavailable, cancelled),
        Some("dry-run") => {
            run_many_request::normalize(&mut request["request"], cancelled).map_err(|error| {
                if error == run_many_request::ParseError::Cancelled { 130 } else { unavailable }
            })?;
            match plan_result(&request["graph"], &request["request"], unavailable, cancelled)? {
                Ok(document) => Ok(format!(r#"{{"version":1,"plan":{document}}}"#).into_bytes()),
                Err(refusal) => Ok(serde_json::to_vec(&json!({"version":1,"refusal":refusal})).expect("serializable dry-run refusal")),
            }
        }
        Some("declared-inputs") => {
            let project = request["project"].as_str().ok_or(2)?;
            let response = match declared_inputs::project(&request["graph"], project, request.get("inputs"), cancelled) {
                Ok(result) => json!({"version":1,"inputs":result}),
                Err(declared_inputs::ExpansionError::Cancelled) => return Err(130),
                Err(declared_inputs::ExpansionError::InvalidGraph) => json!({"version":1,"reason":declared_inputs::GRAPH}),
                Err(declared_inputs::ExpansionError::Refused(reason)) => json!({"version":1,"reason":reason}),
            };
            Ok(serde_json::to_vec(&response).expect("serializable projection"))
        }
        _ => Err(2),
    }
}

#[cfg(test)]
#[test]
fn run_many_selection_preserves_portable_ids_and_refusal() {
    let fixture: Value = serde_json::from_str(include_str!("🗓️dry-run/🧪️tests/🔣️.json")).unwrap();
    for row in fixture["runManyExecution"].as_array().unwrap() {
        let request = json!({"operation":"task-selection","graph":fixture["graph"],"request":row["request"]}).to_string();
        let answer = project(&request, 75, &|| false);
        if row.get("error").is_some() {
            assert_eq!(answer, Err(75));
        } else {
            assert_eq!(serde_json::from_slice::<Value>(&answer.unwrap()).unwrap(), json!({"version":1,"tasks":row["selected"]}));
        }
        assert_eq!(project(&request, 75, &|| true), Err(130));
    }
}

#[cfg(test)]
#[test]
fn terminal_dry_run_refusals_do_not_advance_past_earlier_errors() {
    let fixture: Value = serde_json::from_str(include_str!("🗓️dry-run/🧪️tests/🔣️.json")).unwrap();
    for row in fixture["terminalRefusals"].as_array().unwrap() {
        let task = row["task"].as_str().unwrap();
        let (owner, target) = task.split_once(':').unwrap();
        let mut graph = fixture["graph"].clone();
        if let Some(fields) = row["override"].as_object() {
            graph["projects"][owner]["targets"][target].as_object_mut().unwrap().extend(fields.clone());
        }
        let project_order: Vec<_> = graph["projects"].as_object().unwrap().keys().cloned().collect();
        let mut target_order = Vec::new();
        for project in graph["projects"].as_object().unwrap().values() {
            for name in project["targets"].as_object().unwrap().keys() {
                if !target_order.contains(name) { target_order.push(name.clone()); }
            }
        }
        let request = json!({"version":1,"operation":"dry-run","graph":graph,"request":{
            "selection":{"operation":"run","task":task},"args":row["args"],"excludeDependencies":false,
            "projectOrder":project_order,"targetOrder":target_order,
        }}).to_string();
        let result = project(&request, 8, &|| false);
        if let Some(refusal) = row.get("refusal") {
            let response = result.unwrap_or_else(|code| panic!("{} exited {code}", row["id"]));
            assert_eq!(serde_json::from_slice::<Value>(&response).unwrap(), json!({"version":1,"refusal":refusal}), "{}", row["id"]);
        } else {
            assert_eq!(result, Err(8), "{}", row["id"]);
        }
        assert_eq!(project(&request, 8, &|| true), Err(130));
    }
}

#[cfg(test)]
#[test]
fn shared_exec_plan_selects_project_owners() {
    let fixture: Value = serde_json::from_str(include_str!("../⚙️operations/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let fixture = &fixture["execSelection"];
    for case in fixture["cases"].as_array().unwrap() {
        let request = json!({"version":1,"operation":"exec-plan","owners":fixture["owners"],"projects":case["projects"],"exclude":case["exclude"]}).to_string();
        let reply = project(&request, 75, &|| false).unwrap();
        let document: Value = serde_json::from_slice(&reply).unwrap();
        let expected = case["expected"].as_array().unwrap().iter().map(|name| format!("{}:repo-exec", name.as_str().unwrap())).collect::<Vec<_>>();
        assert_eq!(document["plan"]["tasks"]["roots"], json!(expected));
        assert_eq!(project(&request, 75, &|| true), Err(130));
    }
}

#[cfg(test)]
#[test]
fn original_exec_arguments_preserve_plan_and_literal_program() {
    let source: Value = serde_json::from_str(include_str!("../⚙️operations/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("../🧭️selection/🏃️run-many/🧪️tests/exec.json")).unwrap();
    let owners = &source["execSelection"]["owners"];
    for row in fixture["accepted"].as_array().unwrap() {
        let expected = &row["request"];
        let normalized = json!({"version":1,"operation":"exec-plan","owners":owners,"projects":expected["projects"],"exclude":expected["exclude"]});
        let mut original = json!({"version":1,"operation":"exec-argv","owners":owners,"argv":row["arguments"],"dryRun":expected["dryRun"]});
        let answer = project(&original.to_string(), 75, &|| false).unwrap();
        let actual: Value = serde_json::from_slice(&answer).unwrap();
        assert_eq!(actual["execution"]["forwarded"], expected["args"]);
        let previous = project(&normalized.to_string(), 75, &|| false).unwrap();
        assert_eq!(json!({"version":actual["version"],"plan":actual["execution"]["plan"]}), serde_json::from_slice::<Value>(&previous).unwrap(), "{row}");
        assert_eq!(project(&original.to_string(), 75, &|| true), Err(130));
        original["dryRun"] = json!(!expected["dryRun"].as_bool().unwrap());
        assert_eq!(project(&original.to_string(), 75, &|| false), Err(75));
    }
    for row in fixture["refused"].as_array().unwrap() {
        let original = json!({"version":1,"operation":"exec-argv","owners":owners,"argv":row["arguments"],"dryRun":false});
        assert_eq!(project(&original.to_string(), 75, &|| false), Err(75), "{row}");
    }
}
