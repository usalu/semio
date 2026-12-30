//! 🪢️ Shares the inputs several groups repeat. Oracle: `internProjectInputGroups` of the TypeScript producer.

use semio_framework_hash::sha256_hex;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// 🧾️ The groups of a project in the producer's composition order; a list and not a map, because sorting it changes the shared group.
pub type OrderedGroups = Vec<(String, Vec<Value>)>;

/// 🪢️ Replaces every set of at least four inputs that the same two or more groups hold by one `sharedSources<digest>` group. The order of the groups is the producer's composition order, because it decides the digest. Fails on a digest collision with an authored group.
pub fn intern(groups: &OrderedGroups) -> Option<OrderedGroups> {
    let mut order: Vec<String> = Vec::new();
    let mut entries: HashMap<String, (Value, Vec<&str>)> = HashMap::new();
    for (name, inputs) in groups {
        for input in inputs {
            let key = input.to_string();
            let entry = entries.entry(key.clone()).or_insert_with(|| {
                order.push(key);
                (input.clone(), Vec::new())
            });
            if !entry.1.contains(&name.as_str()) { entry.1.push(name); }
        }
    }
    let mut memberships: Vec<Vec<&str>> = Vec::new();
    let mut shared: Vec<(Vec<String>, Vec<Value>)> = Vec::new();
    for key in &order {
        let (input, names) = &entries[key];
        if names.len() < 2 { continue; }
        let at = memberships.iter().position(|held| held == names).unwrap_or_else(|| {
            memberships.push(names.clone());
            shared.push(Default::default());
            memberships.len() - 1
        });
        shared[at].0.push(key.clone());
        shared[at].1.push(input.clone());
    }
    let mut result = groups.clone();
    for (names, (keys, inputs)) in memberships.iter().zip(shared) {
        if inputs.len() < 4 { continue; }
        let name = format!("sharedSources{}", &sha256_hex(Value::Array(inputs.clone()).to_string().as_bytes())[..16]);
        if result.iter().any(|(held, _)| *held == name) { return None; }
        let held: HashSet<&String> = keys.iter().collect();
        for (owner, kept) in result.iter_mut().filter(|(owner, _)| names.contains(&owner.as_str())) {
            kept.retain(|input| !held.contains(&input.to_string()));
            kept.push(Value::String(name.clone()));
        }
        result.push((name, inputs));
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    #[test]
    fn the_shared_cases_intern() {
        let corpus: Value = serde_json::from_str(include_str!("interning.json")).unwrap();
        let rows = |value: &Value| value.as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().to_owned(), row[1].as_array().unwrap().clone())).collect::<Vec<_>>();
        for case in corpus["cases"].as_array().unwrap() {
            let shown = super::intern(&rows(&case["groups"])).unwrap();
            assert_eq!(shown, rows(&case["expected"]), "{}", case["name"]);
        }
    }
}
