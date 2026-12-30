//! 🗂️ The `default` and `production` input groups of a project in the source representation, from facts alone.
//! Oracle: `inferProjectInputs` of the TypeScript producer with `sourceRepresentation: "source"`, before `internProjectInputGroups`, which runs over all groups at once.

use serde_json::{json, Value};
use std::collections::HashSet;

fn strings<'a>(value: &'a Value) -> impl Iterator<Item = &'a str> { value.as_array().into_iter().flatten().filter_map(Value::as_str) }

fn list(value: &Value) -> impl Iterator<Item = Value> + '_ { value.as_array().into_iter().flatten().cloned() }

/// 👻️ The exclusions of the opaque source directories below a root.
pub fn opaque(root: &str, protocol: &Value) -> Vec<Value> {
    let digits = protocol["digestHex"].as_u64().unwrap_or(0) as usize;
    strings(&protocol["prefixes"]).flat_map(|prefix| {
        let name = format!("{prefix}{}", "[a-f0-9]".repeat(digits));
        [json!(format!("!{root}/**/{name}")), json!(format!("!{root}/**/{name}/**/*"))]
    }).collect()
}

/// 📚️ The exclusions of the example collections below a root.
pub fn examples(root: &str, facts: &Value) -> [Value; 2] {
    let names = format!("{{{}}}", strings(&facts["exampleCollections"]).collect::<Vec<_>>().join(","));
    let member = facts["moduleMember"].as_str().unwrap_or_default();
    [json!(format!("!{root}/{names}/**/*")), json!(format!("!{root}/**/!({member})/{names}/**/*"))]
}

/// 🧹️ First occurrences only; `{projectRoot}` and its workspace spelling are one input.
pub fn deduplicate(inputs: impl IntoIterator<Item = Value>, root: &str) -> Vec<Value> {
    let project = if root == "." { "{workspaceRoot}".to_owned() } else { format!("{{workspaceRoot}}/{root}") };
    let mut seen = HashSet::new();
    inputs.into_iter().filter(|input| seen.insert(input.as_str().map_or_else(|| input.to_string(), |text| text.replace("{projectRoot}", &project)))).collect()
}

/// 🗂️ Composes the two groups. `facts` carries `root`, `owner`, `runner`, the detected `tools` in order, the `toolchains` policy, the `ownerTree` and `nativeTests` globs,
/// the authored `default` and `production` declarations, the output `exclusions`, `runtimeStateDirectories`, `generatedDirectories`, `ephemeralOwnerGlobs` and the opacity protocol.
pub fn named_groups(facts: &Value) -> Vec<(String, Vec<Value>)> {
    let root = facts["root"].as_str().unwrap_or_default();
    let owner = facts["owner"].as_str().unwrap_or(root);
    let runner = facts["runner"].as_str().unwrap_or_default();
    let owned = owner != root;
    let cargo = strings(&facts["tools"]).any(|tool| tool == "cargo");
    let owner_root = format!("{{workspaceRoot}}/{owner}");
    let mut inputs = vec![json!("{projectRoot}/**/*"), json!({"runtime": "node -p \"process.platform.concat(process.arch)\""})];
    if owned {
        if cargo { inputs.extend(list(&facts["nativeTests"])); }
        inputs.extend(list(&facts["ownerTree"]));
    }
    for tool in strings(&facts["tools"]) {
        let contract = &facts["toolchains"][tool];
        inputs.extend(strings(&contract["files"]).map(|file| json!(format!("{{workspaceRoot}}/{file}"))));
        inputs.extend(strings(&contract["environment"]).map(|name| json!({"env": name})));
        inputs.extend(strings(&contract["commands"]).map(|command| json!({"runtime": if tool == "python" { format!("{command} {}", Value::from(root)) } else { command.to_owned() }})));
    }
    inputs.extend(strings(&facts["runtimeStateDirectories"]).map(|path| json!(format!("!{{workspaceRoot}}/{path}/**/*"))));
    for directory in strings(&facts["generatedDirectories"]) {
        inputs.push(json!(format!("!{{projectRoot}}/**/{directory}/**/*")));
        if owned { inputs.push(json!(format!("!{owner_root}/**/{directory}/**/*"))); }
    }
    inputs.extend(opaque("{projectRoot}", &facts["opacity"]));
    if owned { inputs.extend(opaque(&owner_root, &facts["opacity"])); }
    if owner != runner { inputs.push(json!(format!("!{{workspaceRoot}}/{runner}/**/🧪️tests/**/*"))); }
    let mut production = vec![json!("!{projectRoot}/**/🧪️tests/**/*")];
    production.extend(examples("{projectRoot}", facts));
    production.extend(examples("{workspaceRoot}", facts));
    production.extend([json!("!{projectRoot}/**/*.feature"), json!("!{projectRoot}/**/*.stories.{ts,tsx}")]);
    if owned { production.push(json!(format!("!{owner_root}/**/🧪️tests/**/*"))); }
    let mut exclusions: Vec<Value> = list(&facts["exclusions"]).collect();
    if owned && cargo {
        for glob in strings(&facts["ephemeralOwnerGlobs"]) {
            exclusions.extend([json!(format!("!{owner_root}/{glob}")), json!(format!("!{owner_root}/{glob}/**/*"))]);
        }
    }
    let base: Vec<Value> = inputs.into_iter().chain(list(&facts["default"])).chain(exclusions).collect();
    let default = deduplicate(base.iter().cloned(), root);
    let production = deduplicate(base.into_iter().chain(production).chain(list(&facts["production"])), root);
    vec![("default".to_owned(), default), ("production".to_owned(), production)]
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    #[test]
    fn the_shared_cases_compose_both_groups() {
        let corpus: Value = serde_json::from_str(include_str!("named-groups.json")).unwrap();
        for case in corpus["cases"].as_array().unwrap() {
            let expected = json!([["default", case["expected"]["default"]], ["production", case["expected"]["production"]]]);
            assert_eq!(json!(super::named_groups(&case["facts"])), expected, "{}", case["name"]);
        }
    }
}
