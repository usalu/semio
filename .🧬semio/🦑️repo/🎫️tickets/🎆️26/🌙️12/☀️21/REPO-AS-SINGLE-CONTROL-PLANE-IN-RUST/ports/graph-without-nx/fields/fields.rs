//! 🏷️ The target fields the TypeScript producer adds after normalizing: artifact inputs and receipts, stored Wasm packages, checks of generator contracts, check/generate coupling and the private owner group.
//! Oracle: the second part of `projectWithDefaults` of the TypeScript producer.

use super::generator_outputs;
use serde_json::{json, Map, Value};

const OWNER_PRIVATE_USERS: [&str; 3] = ["default", "production", "nativeTestSources"];

/// 📌️ What the augmentations read of one project: `authored` are the targets of its `project.json`, `order` the target names in composition order, `receipts` the store-receipt policy,
/// `contracts` the generator contracts this root owns and `fingerprints` the `generatorInputs` policy.
pub struct Facts<'a> {
    pub root: &'a str,
    pub workspace: &'a str,
    pub artifact: bool,
    pub owner_private: bool,
    pub authored: &'a Value,
    pub order: &'a [String],
    pub receipts: &'a Value,
    pub contracts: &'a [&'a Value],
    pub fingerprints: &'a Value,
}

fn list(value: &Value) -> Vec<Value> { value.as_array().cloned().unwrap_or_default() }

fn unique(values: Vec<Value>) -> Vec<Value> {
    let mut found: Vec<Value> = Vec::new();
    for value in values { if !found.contains(&value) { found.push(value); } }
    found
}

fn cached(target: &Value) -> bool { target["cache"].as_bool() == Some(true) }

fn decide(target: &mut Value, class: &str, reason: &str) { target["metadata"]["semio"]["cache"] = json!({"version": 1, "class": class, "reason": reason}); }

/// 🧾️ One restorable receipt replaces the outputs of a target whose products live in the managed store.
fn receipted(target: &mut Value, name: &str, reason: &str, receipts: &Value) {
    let part = |key: &str| receipts[key].as_str().unwrap_or_default().to_owned();
    target["outputs"] = json!([format!("{}/{}/{name}{}", part("projectRootToken"), part("directory"), part("extension"))]);
    if cached(target) { decide(target, "deterministic", "pure-function-of-inputs"); } else { decide(target, "managed-output", reason); }
}

fn artifact(target: &mut Value, name: &str, authored: &Value, receipts: &Value) {
    let shared: &[&str] = if name == "build" { &[] } else { &["default", "^default"] };
    let inputs = shared.iter().chain(&["artifactSources", "artifactCommandSources"]).map(|input| json!(input)).chain(list(&authored["inputs"])).collect();
    target["inputs"] = Value::Array(unique(inputs));
    if name == "build" { return receipted(target, name, "outputs-are-store-links", receipts); }
    if name == "test" { target["outputs"] = json!([]); }
    if cached(target) { decide(target, "deterministic", "check-without-outputs"); }
}

/// 🏷️ Applies the per-target augmentations in the producer's order to the normalized targets. Fails for an input discovery kind without a fingerprint owner.
pub fn augment(targets: &mut Map<String, Value>, facts: &Facts<'_>, narrow: &mut dyn FnMut(&str, &mut Value) -> Result<(), String>) -> Result<(), String> {
    let names: Vec<String> = facts.order.iter().filter(|name| targets.contains_key(name.as_str())).cloned().chain(targets.keys().filter(|name| !facts.order.contains(name)).cloned()).collect();
    for name in &names {
        let target = &mut targets[name.as_str()];
        if facts.artifact && matches!(name.as_str(), "build" | "check" | "test") { artifact(target, name, &facts.authored[name.as_str()], facts.receipts); }
        if !target["metadata"]["semio"]["wasmPackageSourceV1"].is_null() { receipted(target, name, "outputs-in-managed-store", facts.receipts); }
        narrow(name, target)?;
        let uses_owner = target["inputs"].as_array().is_some_and(|inputs| inputs.iter().any(|input| input.as_str().is_some_and(|input| OWNER_PRIVATE_USERS.contains(&input))));
        if facts.owner_private && cached(target) && uses_owner && target["metadata"]["semio"]["inputPrecision"].is_null() {
            if let Some(inputs) = target["inputs"].as_array_mut() { inputs.push(json!("ownerPrivate")); }
        }
    }
    for contract in facts.contracts {
        let Some(check) = contract["checkTarget"].as_str().map(|check| check.rsplit(':').next().unwrap_or(check)) else { continue; };
        let Some(target) = targets.get_mut(check) else { continue; };
        let (inputs, depends) = generator_outputs::contract_inputs(contract, facts.fingerprints)?;
        let mut all = if target["inputs"].is_array() { list(&target["inputs"]) } else { vec![json!("default"), json!("^default")] };
        all.extend(inputs);
        for output in contract["outputRoots"].as_array().into_iter().flatten() {
            let path = output["path"].as_str().unwrap_or_default();
            all.push(generator_outputs::digest(&format!("{}/{path}", facts.workspace.trim_end_matches('/'))));
        }
        target["inputs"] = Value::Array(all);
        target["cache"] = json!(target["cache"].as_bool() != Some(false));
        if !depends.is_empty() { target["dependsOn"] = Value::Array(unique(list(&target["dependsOn"]).into_iter().chain(depends).collect())); }
    }
    let snapshot = targets.clone();
    let siblings: Vec<(&str, &Value)> = names.iter().map(|name| (name.as_str(), &snapshot[name.as_str()])).collect();
    for name in &names {
        let target = &mut targets[name.as_str()];
        if !cached(target) { continue; }
        let extra = generator_outputs::coupling(name, &list(&target["inputs"]), &siblings, facts.root, facts.workspace);
        if !extra.is_empty() {
            let mut inputs = list(&target["inputs"]);
            inputs.extend(extra);
            target["inputs"] = Value::Array(inputs);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    #[test]
    fn the_shared_cases_augment_the_targets() {
        let corpus: Value = serde_json::from_str(include_str!("fields.json")).unwrap();
        for case in corpus["cases"].as_array().unwrap() {
            let mut targets = case["targets"].as_object().unwrap().clone();
            let contracts: Vec<&Value> = case["contracts"].as_array().into_iter().flatten().collect();
            let order: Vec<String> = case["order"].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect();
            let facts = super::Facts { root: "r", workspace: "/ws", artifact: case["artifact"] == true, owner_private: case["ownerPrivate"] == true, authored: &case["authored"], order: &order, receipts: &corpus["receipts"], contracts: &contracts, fingerprints: &json!({}) };
            super::augment(&mut targets, &facts, &mut |_, _| Ok(())).unwrap();
            for (path, expected) in case["expected"].as_object().unwrap() { assert_eq!(&Value::Object(targets.clone()).pointer(path).cloned().unwrap_or_default(), expected, "{}: {path}", case["name"]); }
        }
    }
}
