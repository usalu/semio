//! 🏭️ Couples generator contracts, their output roots and verifying targets to Build producers.
//! Oracle: the generator-outputs component of the TypeScript producer; the cases are its own.

use serde_json::{json, Value};

const DIGEST_SCRIPT: &str = r#"const c=require("crypto"),f=require("fs"),p=require("path"),r=process.argv[1],h=c.createHash("sha256");(function walk(x){if(!f.existsSync(x))return;const s=f.lstatSync(x);if(s.isDirectory())for(const e of f.readdirSync(x).sort())walk(p.join(x,e));else if(s.isFile()){h.update(p.relative(r,x).split(p.sep).join("/")+"\0");h.update(f.readFileSync(x));}})(r);process.stdout.write(h.digest("hex"));"#;

fn strings<'a>(value: &'a Value) -> impl Iterator<Item = &'a str> { value.as_array().into_iter().flatten().filter_map(Value::as_str) }

/// 📍️ The absolute path of a declared output, which may leave the workspace; `None` for an unrecognized shape. Both tokens are replaced once, in this order.
pub fn output_path(output: &str, root: &str, workspace: &str) -> Option<String> {
    if !output.starts_with("{projectRoot}/") && !output.starts_with("{workspaceRoot}/") { return None; }
    let relative = output.replacen("{projectRoot}", root, 1).replacen("{workspaceRoot}", ".", 1);
    let mut parts: Vec<&str> = Vec::new();
    for part in workspace.split('/').chain(relative.split('/')) { match part { "" | "." => {} ".." => { parts.pop(); } other => parts.push(other) } }
    Some(format!("{}{}", if workspace.starts_with('/') { "/" } else { "" }, parts.join("/")))
}

/// 🧮️ The runtime input that digests the current bytes below an absolute output root, ignored files included.
pub fn digest(absolute: &str) -> Value { json!({"runtime": format!("node -e {} {}", Value::from(DIGEST_SCRIPT), Value::from(absolute))}) }

/// 🧬️ The inputs and prerequisites a contract authors; `fingerprints` is the `generatorInputs` policy.
pub fn contract_inputs(contract: &Value, fingerprints: &Value) -> Result<(Vec<Value>, Vec<Value>), String> {
    let fingerprint = match contract.get("inputDiscovery") {
        None => None,
        Some(discovery) => {
            let kind = discovery["kind"].as_str().unwrap_or_default();
            Some(fingerprints.get(kind).ok_or_else(|| format!("Generator input discovery has no fingerprint owner: {kind}"))?)
        }
    };
    let mut inputs: Vec<Value> = strings(&contract["inputPatterns"]).map(|path| json!(format!("{{workspaceRoot}}/{path}"))).collect();
    inputs.extend(fingerprint.map(|row| json!({"dependentTasksOutputFiles": row["output"]})));
    Ok((inputs, fingerprint.map(|row| row["target"].clone()).into_iter().collect()))
}

/// 🧬️ Each output under the Build producer of its root, in contract order.
pub fn output_owners(contracts: &[&Value], root: &str, project: &str, targets: &[&str]) -> Result<Vec<(String, Vec<String>)>, String> {
    let mut owners: Vec<(String, Vec<String>)> = Vec::new();
    let mut slot = |owners: &mut Vec<(String, Vec<String>)>, target: &str| owners.iter().position(|(held, _)| held == target).unwrap_or_else(|| { owners.push((target.to_owned(), Vec::new())); owners.len() - 1 });
    for contract in contracts {
        let owned = contract["ownership"] == "owned" && (contract["ownerPath"] == root || contract["outputRoots"].as_array().into_iter().flatten().any(|output| output.get("producer").unwrap_or(contract)["ownerPath"] == root));
        if !owned { continue; }
        if contract["ownerPath"] == root { slot(&mut owners, contract["target"].as_str().unwrap_or_default()); }
        for output in contract["outputRoots"].as_array().into_iter().flatten() {
            let owner = output.get("producer").unwrap_or(contract);
            if owner["ownerPath"] != root { continue; }
            let path = output["path"].as_str().unwrap_or_default();
            let target = owner["target"].as_str().filter(|target| target.strip_prefix(project).and_then(|rest| rest.strip_prefix(':')).is_some_and(|name| targets.contains(&name)));
            let at = slot(&mut owners, target.ok_or_else(|| format!("Generator output has no Build producer: {path}"))?);
            owners[at].1.push(format!("{{workspaceRoot}}/{path}"));
        }
    }
    Ok(owners)
}

/// 🪞️ The digests a `check` target needs for the outputs of its `generate` siblings, each path once. `targets` are the siblings in authored order.
pub fn coupling(name: &str, authored: &[Value], targets: &[(&str, &Value)], root: &str, workspace: &str) -> Vec<Value> {
    if name != "check" && !name.starts_with("check-") { return Vec::new(); }
    let mut held: Vec<Value> = authored.iter().filter(|entry| entry["runtime"].is_string()).map(|entry| json!({"runtime": entry["runtime"]})).collect();
    let before = held.len();
    for (sibling, target) in targets {
        if *sibling == name || *sibling != "generate" && !sibling.starts_with("generate-") { continue; }
        for output in strings(&target["outputs"]) {
            let Some(path) = output_path(output, root, workspace) else { continue; };
            let entry = digest(&path);
            if !held.contains(&entry) { held.push(entry); }
        }
    }
    held.split_off(before)
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    #[test]
    fn the_cases_of_the_typescript_component_hold() {
        let text = include_str!("../../📥️inference/🏭️generator-outputs/🧪️tests/🔣️.json");
        let corpus: Value = serde_json::from_str(text).unwrap();
        let policy: Value = serde_json::from_str(include_str!("../../../../⚡️caching/🔣️policy.json")).unwrap();
        let fingerprints = &policy["generatorInputs"];
        let rows = |key: &str| corpus[key].as_array().unwrap().clone();
        for row in rows("inputs") {
            let actual = super::contract_inputs(&row["contract"], fingerprints);
            if let Some(error) = row["error"].as_str() { assert_eq!(actual.unwrap_err(), error, "{}", row["name"]); continue; }
            let expected = match row["fingerprint"].as_str() {
                Some(kind) => {
                    let mut inputs: Vec<Value> = row["contract"]["inputPatterns"].as_array().unwrap().iter().map(|path| json!(format!("{{workspaceRoot}}/{}", path.as_str().unwrap()))).collect();
                    inputs.push(json!({"dependentTasksOutputFiles": fingerprints[kind]["output"]}));
                    json!({"inputs": inputs, "dependsOn": [fingerprints[kind]["target"]]})
                }
                None => row["expected"].clone(),
            };
            let (inputs, depends) = actual.unwrap();
            assert_eq!(json!({"inputs": inputs, "dependsOn": depends}), expected, "{}", row["name"]);
        }
        for row in rows("owners") {
            let contracts: Vec<&Value> = row["contracts"].as_object().unwrap().values().collect();
            let targets: Vec<&str> = row["targets"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
            let actual = super::output_owners(&contracts, row["root"].as_str().unwrap(), row["project"].as_str().unwrap(), &targets);
            match row["error"].as_str() { Some(error) => assert_eq!(actual.unwrap_err(), error, "{}", row["name"]), None => assert_eq!(json!(actual.unwrap()), row["expected"], "{}", row["name"]) }
        }
        let workspace = corpus["workspaceRoot"].as_str().unwrap();
        for row in rows("paths") {
            let shown = super::output_path(row["output"].as_str().unwrap(), row["root"].as_str().unwrap(), workspace);
            assert_eq!(json!(shown), row["expected"], "{row}");
        }
        for row in rows("couplings") {
            let mut authored: Vec<Value> = row["authored"].as_array().into_iter().flatten().map(|path| super::digest(path.as_str().unwrap())).collect();
            authored.extend(row["authoredOther"].as_array().into_iter().flatten().cloned());
            let named = text.find(&format!("\"name\": {}", row["name"])).unwrap();
            let declared = crate::native::ordered_keys(&text[text[..named].rfind('{').unwrap()..], "targets");
            assert_eq!(declared.len(), row["targets"].as_object().unwrap().len(), "{}", row["name"]);
            let targets: Vec<(&str, &Value)> = declared.iter().map(|name| (name.as_str(), &row["targets"][name.as_str()])).collect();
            let actual = super::coupling(row["target"].as_str().unwrap(), &authored, &targets, row["root"].as_str().unwrap(), workspace);
            let expected: Vec<Value> = row["expected"].as_array().unwrap().iter().map(|path| super::digest(path.as_str().unwrap())).collect();
            assert_eq!(actual, expected, "{}", row["name"]);
        }
    }
}
