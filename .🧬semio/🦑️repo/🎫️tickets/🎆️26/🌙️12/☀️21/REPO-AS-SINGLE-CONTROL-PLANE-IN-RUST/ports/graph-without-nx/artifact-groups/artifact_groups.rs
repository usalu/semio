//! 🎭️ The `artifactSources` and `artifactCommandSources` input groups of a TypeScript artifact.
//! Oracles: `artifactSuitesV1`, `typedScriptInputsV1` and `inferProjectInputs` of the TypeScript producer. The runtime walk of a script closure is injected: it is the command closure walk of the native producer.

use serde_json::{json, Value};
use std::collections::{BTreeSet, HashSet};

const PREFIX: &str = "{workspaceRoot}/";

/// 🧪️ The suites a package script names literally, relative to the artifact folder, in order of appearance; only those that exist.
pub fn suites(script: &str, artifact: &str, exists: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    for line in script.lines() {
        let mut rest = line;
        while let Some(start) = rest.find(['"', '\'']) {
            let literal = &rest[start + 1..];
            let Some(end) = literal.find(['"', '\'']) else { break; };
            let name = &literal[..end];
            if name.contains("🧪️tests/") && (name.ends_with(".ts") || name.ends_with(".tsx")) {
                let path = format!("{artifact}/{}", name.trim_start_matches("./"));
                if exists(&path) { found.push(path); }
                rest = &literal[end + 1..];
            } else {
                rest = literal;
            }
        }
    }
    found
}

/// 🔏️ The runtime walk of the entries plus, to a fixed point, the walks of every module the walked modules import, erased imports included, because a type check reads them. `walk` lists the inputs of a set of entry paths;
/// `imports` gives the workspace paths a walked module's specifiers resolve to.
pub fn typed_closure(entries: &[String], walk: &dyn Fn(&BTreeSet<String>) -> Vec<String>, imports: &dyn Fn(&str) -> Vec<String>) -> Vec<String> {
    let mut roots: BTreeSet<String> = entries.iter().cloned().collect();
    let mut seen = HashSet::new();
    loop {
        let files = walk(&roots);
        let before = roots.len();
        for path in files.iter().filter_map(|name| name.strip_prefix(PREFIX)) {
            if seen.insert(path.to_owned()) { roots.extend(imports(path)); }
        }
        if roots.len() == before { return files; }
    }
}

/// 🎭️ The two artifact groups in composition order, from the typed closure of the sources, the scheduling view of the script closure and the command facts. `facts` carries `sources`, `command`, `scopeConfig`,
/// the javascript `environment` and `commands`, the composed `exclusions` and the authored declarations of both groups.
pub fn artifact_groups(facts: &Value) -> Vec<(String, Vec<Value>)> {
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let mut sources = list(&facts["sources"]);
    sources.push(json!("{projectRoot}/package.json"));
    sources.extend(list(&facts["exclusions"]));
    sources.extend(list(&facts["declarations"]["artifactSources"]));
    let mut command = list(&facts["command"]);
    command.push(json!(format!("{PREFIX}{}", facts["scopeConfig"].as_str().unwrap_or_default())));
    command.push(json!({"externalDependencies": ["typescript"]}));
    command.extend(list(&facts["environment"]).into_iter().map(|name| json!({"env": name})));
    command.extend(list(&facts["commands"]).into_iter().map(|runtime| json!({"runtime": runtime})));
    command.push(json!({"runtime": "node -p \"process.platform.concat(process.arch)\""}));
    command.extend(list(&facts["declarations"]["artifactCommandSources"]));
    vec![("artifactSources".to_owned(), sources), ("artifactCommandSources".to_owned(), command)]
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};
    use std::collections::BTreeSet;

    #[test]
    fn the_shared_cases_close_and_compose() {
        let corpus: Value = serde_json::from_str(include_str!("artifact-groups.json")).unwrap();
        let list = |value: &Value| value.as_array().into_iter().flatten().map(|row| row.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let suites = &corpus["suites"];
        assert_eq!(json!(super::suites(suites["script"].as_str().unwrap(), "o", &|path| list(&suites["files"]).iter().any(|held| held == path))), suites["expected"]);
        let closure = &corpus["closure"];
        let walk = |roots: &BTreeSet<String>| {
            let mut found = roots.clone();
            for _ in 0..8 { found.extend(found.clone().iter().flat_map(|from| list(&closure["runtime"][from.as_str()]))); }
            found.into_iter().map(|path| format!("{{workspaceRoot}}/{path}")).collect()
        };
        let files = super::typed_closure(&list(&closure["entries"]), &walk, &|from| list(&closure["erased"][from]));
        assert_eq!(json!(files), closure["expected"]);
        let groups = &corpus["groups"];
        assert_eq!(json!(super::artifact_groups(&groups["facts"])), groups["expected"]);
    }
}
