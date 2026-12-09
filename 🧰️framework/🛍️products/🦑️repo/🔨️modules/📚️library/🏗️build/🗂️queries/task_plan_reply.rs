use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

/// 🧾️ The environment variable that points the executor to the task plan file; the TS reader `readTaskPlanHandoffV1` verifies the pointer.
pub(super) const HANDOFF: &str = "SEMIO_BUILD_TASK_PLAN_REPLY";

/// 🪢️ The environment variable that points the executor to the graph slice of the plan; with it set the executor takes the graph instead of asking the host service.
pub(super) const SLICE: &str = "SEMIO_BUILD_PLAN_REPLY";

/// 🧵️ The task plan envelope of an executing document: every task with its identity, root and the ids it waits for or only needs running.
pub(super) fn envelope(document: &Value, tool: &str, generation: u64, manifest: &str) -> Value {
    let (graph, mut tasks) = (&document["plan"]["tasks"], Map::new());
    for row in document["tasks"].as_array().into_iter().flatten() {
        let id = row["id"].as_str().unwrap_or_default();
        let ids = |key: &str| graph[key][id].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
        let mut task = json!({"project": row["project"], "target": row["target"], "root": row["root"], "dependencies": ids("dependencies")});
        if let Some(configuration) = row.get("configuration").filter(|value| value.is_string()) { task["configuration"] = configuration.clone(); }
        let continuous = ids("continuousDependencies");
        if !continuous.is_empty() { task["continuousDependencies"] = json!(continuous); }
        tasks.insert(id.to_owned(), task);
    }
    json!({"version": 1, "tool": tool, "generation": {"number": generation, "manifest": manifest}, "selected": document["plan"]["selected"], "tasks": tasks})
}

/// 🗃️ Writes a content-addressed handoff file once and returns its pointer; an existing file with the same digest is the same file.
pub(super) fn store(directory: &std::path::Path, body: &str) -> std::io::Result<Value> {
    let pointer = pointer("", body);
    let path = directory.join(format!("{}.json", pointer["hash"].as_str().unwrap_or_default()));
    if std::fs::metadata(&path).map(|metadata| metadata.len()).ok() != Some(body.len() as u64) {
        std::fs::create_dir_all(directory)?;
        let temporary = directory.join(format!("{}.{}.tmp", pointer["hash"].as_str().unwrap_or_default(), std::process::id()));
        std::fs::write(&temporary, body)?;
        std::fs::rename(&temporary, &path)?;
    }
    Ok(json!({"path": path.to_str().ok_or(std::io::ErrorKind::InvalidInput)?, "hash": pointer["hash"], "size": pointer["size"]}))
}

/// 🔎️ The language-neutral reason the executor would refuse a plan, `None` when it accepts it: the same checks as `parseTaskPlanV1`.
pub(super) fn refusal(plan: &Value) -> Option<&'static str> {
    let text = |value: &Value| value.as_str().is_some_and(|text| !text.is_empty() && text.len() <= 1024);
    let digest = |value: &Value| value.as_str().is_some_and(|text| text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)));
    let strings = |value: &Value, minimum: usize| value.as_array().is_some_and(|rows| rows.len() >= minimum && rows.iter().all(text) && rows.iter().collect::<HashSet<_>>().len() == rows.len());
    let only = |value: &Value, allowed: &[&str]| value.as_object().is_some_and(|object| object.keys().all(|key| allowed.contains(&key.as_str())));
    let generation = &plan["generation"];
    let tasks = plan["tasks"].as_object().filter(|tasks| !tasks.is_empty());
    let shaped = only(plan, &["version", "tool", "generation", "selected", "tasks"]) && plan["version"] == 1
        && matches!(plan["tool"].as_str(), Some("nx" | "bazel" | "semio"))
        && only(generation, &["number", "manifest"]) && generation["number"].as_u64().is_some_and(|number| number >= 1) && digest(&generation["manifest"])
        && strings(&plan["selected"], 1)
        && tasks.is_some_and(|tasks| tasks.values().all(|task| only(task, &["project", "target", "configuration", "root", "dependencies", "continuousDependencies", "args"])
            && text(&task["project"]) && text(&task["target"]) && task["root"].is_string() && strings(&task["dependencies"], 0)
            && task.get("continuousDependencies").is_none_or(|value| strings(value, 0))
            && task.get("configuration").is_none_or(|value| matches!(value.as_str(), Some("prototype" | "release")))
            && task.get("args").is_none_or(|value| value.as_array().is_some_and(|rows| rows.iter().all(Value::is_string)))));
    if !shaped { return Some("schema"); }
    let tasks = tasks?;
    let waits = |id: &str| -> Vec<&str> {
        ["dependencies", "continuousDependencies"].iter().flat_map(|key| tasks[id][*key].as_array().into_iter().flatten().filter_map(Value::as_str)).collect()
    };
    for (id, task) in tasks {
        let identity = format!("{}:{}{}", task["project"].as_str()?, task["target"].as_str()?, task["configuration"].as_str().map(|configuration| format!(":{configuration}")).unwrap_or_default());
        if &identity != id { return Some("id-mismatch"); }
        for dependency in waits(id) {
            if dependency == id { return Some("self-dependency"); }
            if !tasks.contains_key(dependency) { return Some("unknown-task"); }
        }
    }
    if plan["selected"].as_array()?.iter().any(|id| id.as_str().is_none_or(|id| !tasks.contains_key(id))) { return Some("unknown-task"); }
    let mut state: HashMap<&str, bool> = HashMap::new();
    for start in tasks.keys() {
        if state.contains_key(start.as_str()) { continue; }
        state.insert(start, false);
        let mut stack = vec![(start.as_str(), 0usize)];
        while let Some((id, index)) = stack.last_mut().map(|(id, index)| (*id, *index)) {
            let edges = waits(id);
            if index >= edges.len() { state.insert(id, true); stack.pop(); continue; }
            stack.last_mut()?.1 += 1;
            match state.get(edges[index]) {
                Some(false) => return Some("cycle"),
                Some(true) => {}
                None => { state.insert(edges[index], false); stack.push((edges[index], 0)); }
            }
        }
    }
    None
}

/// 📨️ The pointer the executor trusts for a plan file: its digest and size.
pub(super) fn pointer(path: &str, body: &str) -> Value {
    json!({"path": path, "hash": semio_framework_hash::sha256_hex(body.as_bytes()), "size": body.len()})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vectors() -> Value { serde_json::from_str(include_str!("../🧭️invocation/🛰️plan/🧾️task-plan/🧪️tests/vectors.json")).unwrap() }

    #[test]
    fn the_refusal_of_every_vector_is_the_one_the_typescript_reader_names() {
        for case in vectors()["cases"].as_array().unwrap() {
            let expected = case["verdict"].as_str().filter(|verdict| *verdict != "ok");
            assert_eq!(refusal(&case["plan"]), expected, "{}", case["name"]);
        }
    }

    #[test]
    fn the_pointer_of_a_plan_file_is_its_digest_and_size() {
        for row in vectors()["pointers"].as_array().unwrap().iter().filter(|row| row["verdict"] == "ok") {
            let made = pointer("plan.json", row["body"].as_str().unwrap());
            assert_eq!((&made["hash"], &made["size"]), (&row["hash"], &row["size"]), "{}", row["name"]);
        }
    }

    #[test]
    fn a_stored_plan_is_found_again_by_its_digest_and_never_rewritten() {
        let directory = std::env::temp_dir().join(format!("semio-task-plan-reply-{}", std::process::id()));
        let first = store(&directory, "{\"a\":1}").unwrap();
        assert_eq!(first["hash"], pointer("", "{\"a\":1}")["hash"]);
        assert_eq!(std::fs::read_to_string(first["path"].as_str().unwrap()).unwrap(), "{\"a\":1}");
        assert_eq!(store(&directory, "{\"a\":1}").unwrap(), first);
        assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
        std::fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn the_executing_document_becomes_the_envelope_the_vector_names() {
        let case = &vectors()["fromExecuteDocument"];
        let generation = &vectors()["generation"];
        let made = envelope(&case["document"], case["tool"].as_str().unwrap(), generation["number"].as_u64().unwrap(), generation["manifest"].as_str().unwrap());
        assert_eq!(made, case["envelope"]);
        assert_eq!(refusal(&made), None);
    }
}
