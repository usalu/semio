//! 🦀️ The `nativeSources`, `nativeInterface`, `nativeTestSources`, `cargoToolchain` and `ownerPrivate` input groups, from facts alone.
//! Oracle: `inferProjectInputs` of the TypeScript producer, before compaction and interning. The source lists are facts: the Rust mount walker (`cargoSourceSetV1`) is not ported.

use serde_json::{json, Value};
use std::collections::HashSet;

fn strings<'a>(value: &'a Value) -> impl Iterator<Item = &'a str> { value.as_array().into_iter().flatten().filter_map(Value::as_str) }

fn list(value: &Value) -> impl Iterator<Item = Value> + '_ { value.as_array().into_iter().flatten().cloned() }

/// 🚫️ A group without a positive workspace input keeps no workspace exclusion.
fn closed(mut inputs: Vec<Value>) -> Vec<Value> {
    if !inputs.iter().any(|input| input.as_str().is_some_and(|text| text.starts_with("{workspaceRoot}/"))) {
        inputs.retain(|input| !input.as_str().is_some_and(|text| text.starts_with("!{workspaceRoot}/")));
    }
    inputs
}

/// 🧱️ The files of one crate view: its static sources, or the whole project and owner trees without them.
fn view(facts: &Value, sources: &Value, production: bool) -> Vec<Value> {
    if !strings(&facts["tools"]).any(|tool| tool == "cargo") { return vec![json!("production")]; }
    let root = facts["root"].as_str().unwrap_or_default();
    let owner = facts["owner"].as_str().unwrap_or(root);
    let owned = owner != root;
    let owner_root = format!("{{workspaceRoot}}/{owner}");
    let first: Vec<Value> = if sources.is_array() {
        std::iter::once(json!(format!("{{workspaceRoot}}/{}", facts["nativeManifest"].as_str().unwrap_or_default()))).chain(list(sources)).collect()
    } else {
        let mut whole = vec![json!("{projectRoot}/**/*")];
        if owned { whole.push(json!(format!("{owner_root}/**/*"))); }
        whole
    };
    let mut seen = HashSet::new();
    let mut inputs: Vec<Value> = first.into_iter().filter(|input| seen.insert(input.to_string())).collect();
    if production {
        inputs.push(json!("!{projectRoot}/**/🧪️tests/**/*"));
        inputs.extend(list(&facts["examples"]));
        if owned { inputs.push(json!(format!("!{owner_root}/**/🧪️tests/**/*"))); }
    }
    for directory in strings(&facts["generatedDirectories"]) {
        inputs.push(json!(format!("!{{projectRoot}}/**/{directory}/**/*")));
        if owned { inputs.push(json!(format!("!{owner_root}/**/{directory}/**/*"))); }
    }
    inputs.extend(list(&facts["opaque"]));
    inputs.extend(list(&facts["exclusions"]));
    inputs
}

/// 🦀️ The native groups in composition order. `facts` carries `root`, `owner`, `tools`, `nativeManifest`, `nativeSources` and `nativeTests` (`null` without a static reading), the authored declarations of the three native groups,
/// `examples`, `opaque` and `exclusions` in their composed spelling, `generatedDirectories`, `ownerPrivate`, the `cargoFiles` of the toolchain and the `lockToken` of the manifest.
pub fn native_groups(facts: &Value) -> Vec<(String, Vec<Value>)> {
    let cargo = strings(&facts["tools"]).any(|tool| tool == "cargo");
    let mut groups = Vec::new();
    if cargo {
        let files = strings(&facts["cargoFiles"]).map(|file| json!(format!("{{workspaceRoot}}/{file}")));
        groups.push(("cargoToolchain".to_owned(), files.chain(facts["lockToken"].as_str().map(|token| json!({"env": token}))).collect()));
    }
    let private: Vec<Value> = list(&facts["ownerPrivate"]).collect();
    if !private.is_empty() { groups.push(("ownerPrivate".to_owned(), private)); }
    let authored: Vec<Value> = list(&facts["declarations"]["nativeSources"]).collect();
    let production = closed(view(facts, &facts["nativeSources"], true).into_iter().chain(authored.clone()).collect());
    let tests = closed(view(facts, &facts["nativeTests"], false).into_iter().chain(authored).chain(list(&facts["declarations"]["nativeTestSources"])).collect());
    groups.push(("nativeSources".to_owned(), production.clone()));
    if cargo { groups.push(("nativeInterface".to_owned(), production)); }
    groups.push(("nativeTestSources".to_owned(), tests));
    groups
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    #[test]
    fn the_shared_cases_compose_the_native_groups() {
        let corpus: Value = serde_json::from_str(include_str!("native-groups.json")).unwrap();
        for case in corpus["cases"].as_array().unwrap() {
            let shown: Vec<Value> = super::native_groups(&case["facts"]).into_iter().map(|(name, inputs)| json!([name, inputs])).collect();
            assert_eq!(json!(shown), case["expected"], "{}", case["name"]);
        }
    }
}
