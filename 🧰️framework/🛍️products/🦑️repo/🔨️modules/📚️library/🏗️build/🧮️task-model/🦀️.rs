//! 🧮️ Plans repository tasks and expands inputs from an admitted graph.

#[path = "📥️declared-inputs/🦀️.rs"]
mod declared_inputs;
#[path = "🗓️dry-run/🦀️.rs"]
mod dry_run;

pub use dry_run::affected_wire::project as affected;
pub use dry_run::execution::project as execution;
use serde_json::{json, Value};

/// 📡️ Projects an already admitted task-model request through its existing wire contract.
pub fn project(source: &str, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, i32> {
    let request: Value = serde_json::from_str(source).map_err(|_| 2)?;
    match request["operation"].as_str() {
        Some("task-selection") => match dry_run::select(&request["graph"], &request["request"], cancelled) {
            Ok(tasks) => Ok(serde_json::to_vec(&json!({"version":1,"tasks":tasks})).expect("serializable task selection")),
            Err(dry_run::Error::Cancelled) => Err(130),
            Err(_) => Err(unavailable),
        },
        Some("task-inputs") => declared_inputs::task_document(&request["graph"], &request["request"], unavailable, cancelled),
        Some("dry-run") => match dry_run::plan(&request["graph"], &request["request"], cancelled) {
            Ok((plan, order)) => Ok(format!(r#"{{"version":1,"plan":{}}}"#, dry_run::wire(&plan, &order)).into_bytes()),
            Err(dry_run::Error::Cancelled) => Err(130),
            Err(dry_run::Error::Unsupported | dry_run::Error::Rejected(dry_run::Refusal::Message(_))) => Err(unavailable),
            Err(dry_run::Error::Rejected(refusal)) => Ok(serde_json::to_vec(&json!({"version":1,"refusal":refusal})).expect("serializable dry-run refusal")),
        },
        Some("declared-inputs") => {
            let project = request["project"].as_str().ok_or(2)?;
            let response = match declared_inputs::project(&request["graph"], project, request.get("inputs"), cancelled) {
                Ok(result) => json!({"version":1,"inputs":result}),
                Err(reason) => json!({"version":1,"reason":reason}),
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
