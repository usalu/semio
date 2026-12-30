//! 🧰️ What the TypeScript producer changes on declared targets before it normalizes them: the pinned Wasm tooling of a `wasm` target and the exact outputs of the observed host platform.
//! Oracle: `withWasmTooling` and `withHostPlatformOutputsV1`.

use serde_json::{json, Value};

const TOKEN: &str = "--host-platform={hostPlatform}";
const BUILDERS: [&str; 2] = ["buildWasmWebV1", "buildRepositoryWasmWebV1"];
const PLATFORMS: [&str; 3] = ["darwin", "linux", "win32"];

/// 🖥️ The platform of this machine in the spelling the declarations use.
pub fn host_platform() -> &'static str { if cfg!(target_os = "macos") { "darwin" } else if cfg!(windows) { "win32" } else { "linux" } }

/// 🔎️ Whether a package script calls one of the Wasm builders.
pub fn builds_wasm(script: &str) -> bool {
    let mark = |mark: char| mark.is_ascii_alphanumeric() || mark == '_';
    BUILDERS.iter().any(|name| script.match_indices(name).any(|(at, _)| !script[..at].chars().next_back().is_some_and(mark) && script[at + name.len()..].trim_start().starts_with('(')))
}

fn wasm(target: &mut Value) {
    target["options"]["env"]["SEMIO_WASM_BUILD_REQUIRED"] = json!("1");
    let mut needs = target["dependsOn"].as_array().cloned().unwrap_or_default();
    needs.push(json!("workspace:deps-wasm"));
    let mut unique: Vec<Value> = Vec::new();
    for need in needs { if !unique.contains(&need) { unique.push(need); } }
    target["dependsOn"] = Value::Array(unique);
}

fn substitute(value: &mut Value, replacement: &str) {
    match value {
        Value::String(text) => *text = text.replace(TOKEN, replacement),
        Value::Array(items) => for item in items { substitute(item, replacement); },
        Value::Object(fields) => for (_, item) in fields { substitute(item, replacement); },
        _ => {}
    }
}

/// 🖥️ Binds the reserved host argument and replaces the outputs by those declared for `platform`.
pub fn host_outputs(target: &mut Value, platform: &str) -> Result<(), String> {
    let declaration = &target["metadata"]["semio"]["hostPlatformOutputsV1"];
    let outputs = &declaration["outputs"];
    let closed = declaration["version"] == 1 && declaration.as_object().is_some_and(|fields| fields.len() == 2)
        && outputs.as_object().is_some_and(|fields| fields.len() == 3 && PLATFORMS.iter().all(|name| fields.get(*name).is_some_and(Value::is_array)));
    if !closed { return Err("Closed host output declaration required".into()); }
    if target["cache"] == true && PLATFORMS.iter().any(|name| outputs[*name].as_array().is_some_and(Vec::is_empty)) { return Err("Cached host output declaration requires an output for every host".into()); }
    let options = &target["options"];
    let command = options["command"].as_str().unwrap_or_default();
    if command.is_empty() || options["forwardAllArgs"] != false || !options["commands"].is_null() || !options["args"].is_null() { return Err("One closed host-bound build command required".into()); }
    let overrides = ["command", "commands", "args", "outputs", "forwardAllArgs", "nativeOwnerCommand"];
    if target["configurations"].as_object().into_iter().flatten().any(|(_, configuration)| overrides.iter().any(|key| !configuration[*key].is_null())) { return Err("Host output command/configuration override refused".into()); }
    if command.split(|mark: char| mark.is_whitespace() || matches!(mark, '"' | '\'')).filter(|word| *word == TOKEN).count() != 1 { return Err("One reserved host argument required".into()); }
    let chosen = outputs[platform].clone();
    substitute(&mut target["options"], &format!("--host-platform={platform}"));
    target["outputs"] = chosen;
    Ok(())
}

/// 🧰️ Applies both to the declared targets of one project; `script` is its package script when the project owns one.
pub fn declare(targets: &mut [(String, Value)], script: Option<&str>, platform: &str) -> Result<(), String> {
    let required = script.is_some_and(builds_wasm);
    for (name, target) in targets {
        if name == "wasm" && (required || !target["metadata"]["semio"]["wasmPackageSourceV1"].is_null()) { wasm(target); }
        if !target["metadata"]["semio"]["hostPlatformOutputsV1"].is_null() { host_outputs(target, platform).map_err(|reason| format!("{name}: {reason}"))?; }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_targets_match_the_case_file() {
        let case: Value = serde_json::from_str(include_str!("toolchain-targets.json")).unwrap();
        for row in case["cases"].as_array().unwrap() {
            let mut targets = vec![(row["name"].as_str().unwrap().to_owned(), row["target"].clone())];
            let answer = declare(&mut targets, row["script"].as_str(), row["platform"].as_str().unwrap_or("linux"));
            match row["refusal"].as_str() {
                Some(refusal) => assert!(answer.unwrap_err().contains(refusal), "{}", row["title"]),
                None => { answer.unwrap(); assert_eq!(targets[0].1, row["expected"], "{}", row["title"]); }
            }
        }
    }
}
