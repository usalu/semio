//! 🔑️ The key of every planned task, folded over the task graph exactly as the TypeScript `taskKeysV1` of the derived-nodes task state folds it.
#![cfg_attr(not(test), allow(dead_code))]

use serde_json::{json, Value};
use std::collections::HashMap;

/// 🧾️ The canonical text of a JSON value: object keys recursively in code point order, no whitespace; the byte identity `canonicalJsonV1` gives every stored document.
pub(super) fn canonical(value: &Value) -> String {
    match value {
        Value::Array(rows) => format!("[{}]", rows.iter().map(canonical).collect::<Vec<_>>().join(",")),
        Value::Object(members) => {
            let mut names: Vec<_> = members.keys().collect();
            names.sort_unstable();
            format!("{{{}}}", names.into_iter().map(|name| format!("{}:{}", Value::from(name.as_str()), canonical(&members[name]))).collect::<Vec<_>>().join(","))
        }
        other => other.to_string(),
    }
}

fn digest(value: &Value) -> String { semio_framework_hash::sha256_hex(canonical(value).as_bytes()) }

/// 🔗️ The key of each task of `order` (dependencies first): `None` when its own key or one of its dependencies' keys is unknown, else the digest of its own key, the sorted keys of the tasks it waits for that `order` holds, and the digest of the forwarded arguments. `tasks` maps an id to its own key and the ids it depends on; a dependency outside `order` or not yet folded is ignored.
pub(super) fn keys(order: &[String], tasks: &HashMap<String, (Option<String>, Vec<String>)>, forwarded: &[Value]) -> HashMap<String, Option<String>> {
    let arguments = (!forwarded.is_empty()).then(|| digest(&json!(forwarded)));
    let mut folded: HashMap<String, Option<String>> = HashMap::new();
    for id in order {
        let Some((own, depends)) = tasks.get(id) else { continue };
        let mut waits: Vec<&String> = depends.iter().filter(|name| folded.contains_key(*name)).collect();
        waits.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
        let known: Vec<Option<&String>> = waits.iter().map(|name| folded[*name].as_ref()).collect();
        let key = own.as_ref().filter(|_| known.iter().all(Option::is_some)).map(|own| {
            let mut row = json!({"own": own, "dependencies": known});
            if let Some(arguments) = &arguments { row["arguments"] = json!(arguments); }
            digest(&row)
        });
        folded.insert(id.clone(), key);
    }
    folded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_keys_are_byte_identical_to_the_typescript_task_keys() {
        let vectors: Value = serde_json::from_str(include_str!("🧪️tests/task-keys.json")).unwrap();
        for case in vectors["cases"].as_array().unwrap() {
            let strings = |value: &Value| value.as_array().unwrap().iter().map(|row| row.as_str().unwrap().to_owned()).collect::<Vec<_>>();
            let tasks: HashMap<_, _> = case["tasks"].as_object().unwrap().iter().map(|(id, task)| (id.clone(), (task["own"].as_str().map(str::to_owned), strings(&task["dependsOn"])))).collect();
            let made = keys(&strings(&case["order"]), &tasks, case["forwarded"].as_array().unwrap());
            let expected: HashMap<_, _> = case["keys"].as_object().unwrap().iter().map(|(id, key)| (id.clone(), key.as_str().map(str::to_owned))).collect();
            assert_eq!(made, expected, "{}", case["name"]);
        }
    }
}
