//! 🧩️ The `component` and `component-model` targets of a plugin or extension crate.
//! Oracle: `componentBuildTargets`; cases: the corpus of the TypeScript component-cache law and of the model-target test.

use serde_json::{json, Value};

const DRIVER: &str = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts";
const BINARYEN: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🧬️schema/🔣️.json";
const KINDS: [&str; 2] = ["plugin", "extension"];

/// 🏷️ Whether Cargo declares its package as a plugin or extension component.
pub fn is_component(manifest: &Value) -> bool {
    let metadata = &manifest["package"]["metadata"];
    metadata["component"]["package"].as_str().is_some_and(|package| !package.is_empty()) && KINDS.contains(&metadata["semio"]["component-kind"].as_str().unwrap_or_default())
}

fn canonical(path: &str) -> bool {
    !path.chars().any(|c| "\\<>:\"|?*".contains(c) || c < ' ') && !path.split('/').any(|part| matches!(part, "" | "." | "..")) && (path == "Cargo.toml" || path.ends_with("/Cargo.toml"))
}

/// 🎯️ The two targets of the component crate at `root`; none when the manifest declares no component.
pub fn declare(root: &str, manifest: &Value, toolchain: &Value, receipts: &Value) -> Result<Vec<(String, Value)>, String> {
    if !is_component(manifest) {
        return Ok(Vec::new());
    }
    let path = if root == "." { "Cargo.toml".to_owned() } else { format!("{root}/Cargo.toml") };
    let library = manifest["lib"]["crate-type"].as_array().is_some_and(|types| types.len() == 1 && types[0] == "cdylib");
    if !library {
        return Err(format!("Component {} must be a cdylib-only component crate: {path}", manifest["package"]["metadata"]["component"]["package"].as_str().unwrap_or_default()));
    }
    if !canonical(&path) {
        return Err("Canonical relative component manifest required".to_owned());
    }
    let owner = Some(super::precision::normalize(&format!("{root}/../.."))).filter(|owner| !owner.is_empty()).unwrap_or_else(|| ".".to_owned());
    let quoted = |text: &str| Value::from(text).to_string();
    let listed = |key: &str| toolchain[key].as_array().cloned().unwrap_or_default();
    let receipt = |name: &str| {
        format!("{}/{}/{name}{}", receipts["projectRootToken"].as_str().unwrap_or_default(), receipts["directory"].as_str().unwrap_or_default(), receipts["extension"].as_str().unwrap_or_default())
    };
    let inputs = |model: bool| {
        let mut inputs = vec![
            json!("nativeSources"),
            json!("^nativeSources"),
            json!({"dependentTasksOutputFiles": "**/*"}),
            json!(format!("{{workspaceRoot}}/{owner}/🛂️.descriptor.semio")),
            json!(format!("{{workspaceRoot}}/{owner}/🔣️.json")),
        ];
        if !model {
            inputs.push(json!(format!("{{workspaceRoot}}/{BINARYEN}")));
        }
        inputs.extend(listed("files").iter().filter_map(Value::as_str).map(|file| json!(format!("{{workspaceRoot}}/{file}"))));
        inputs.extend(listed("environment").into_iter().map(|env| json!({"env": env})));
        inputs.extend(listed("commands").into_iter().map(|runtime| json!({"runtime": runtime})));
        if !model {
            inputs.push(json!({"externalDependencies": ["@bytecodealliance/jco", "@bytecodealliance/preview2-shim"]}));
        }
        inputs.push(json!({"runtime": "node -p \"process.platform.concat(process.arch)\""}));
        inputs
    };
    let target = |name: &str, depends: &[&str], model: bool, command: String| {
        (
            name.to_owned(),
            json!({
                "executor": "repo:script", "cache": true, "parallelism": false,
                "metadata": {"semio": {"orchestrator": true, "componentStoreV1": {"version": 1}, "execution": {"version": 1, "kind": "orchestration"}, "cache": {"version": 1, "class": "deterministic", "reason": "pure-function-of-inputs"}}},
                "dependsOn": depends, "inputs": inputs(model), "outputs": [receipt(name)],
                "options": {"cwd": ".", "command": command, "forwardAllArgs": false},
            }),
        )
    };
    let describe = "@semio-tech/os-plugin-describe-rs:build";
    Ok(vec![
        target(
            "component",
            &[describe, "@semio-tech/os-plugin-native-transpile-rs:build", "@semio-tech/framework-plugin-web:support", "workspace:deps-wasm-opt"],
            false,
            format!("repo {} component --manifest {}", quoted(DRIVER), quoted(&path)),
        ),
        target("component-model", &[describe], true, format!("repo {} component --manifest {} --facet model", quoted(DRIVER), quoted(&path))),
    ])
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    #[test]
    fn the_typescript_corpus_declares_the_component_targets() {
        let corpus: Value = serde_json::from_str(include_str!("../../📥️inference/🧪️tests/🧩️component-cache/🔣️.json")).unwrap();
        let toolchain = serde_json::from_str::<Value>(include_str!("../../../../⚡️caching/🔣️policy.json")).unwrap()["toolchains"]["cargo"].clone();
        let receipts = serde_json::from_str::<Value>(include_str!("../../../🧾️store-receipt/🧬️schema/🔣️.json")).unwrap()["definitions"]["Policy"]["const"].clone();
        for row in corpus["crates"].as_array().unwrap() {
            let (id, root) = (row["id"].as_str().unwrap(), row["root"].as_str().unwrap());
            let manifest = json!({"package": {"metadata": {"component": {"package": "semio:fixture"}, "semio": {"component-kind": row["kind"]}}}, "lib": {"crate-type": row["crateTypes"]}});
            let declared = super::declare(root, &manifest, &toolchain, &receipts);
            if row["expect"] == "refused" {
                assert!(declared.is_err(), "{id}");
                continue;
            }
            let targets = declared.unwrap();
            if row["expect"].is_null() {
                assert!(targets.is_empty(), "{id}");
                continue;
            }
            let (name, target) = &targets[0];
            assert_eq!(*name, corpus["target"], "{id}");
            assert_eq!(target["dependsOn"], corpus["dependsOn"], "{id}");
            assert_eq!(target["metadata"]["semio"]["cache"]["class"], corpus["cache"]["class"], "{id}");
            let inputs = target["inputs"].as_array().unwrap();
            assert!(inputs.contains(&json!({"externalDependencies": corpus["externalDependencies"]})), "{id}");
            for file in row["expect"]["descriptorFiles"].as_array().unwrap() {
                assert!(inputs.contains(&json!(format!("{{workspaceRoot}}/{}/{}", row["expect"]["descriptorOwner"].as_str().unwrap(), file.as_str().unwrap()))), "{id}");
            }
            assert!(inputs.iter().any(|input| input.as_str().is_some_and(|text| text.ends_with(corpus["binaryenManifest"].as_str().unwrap()))), "{id}");
        }
        let model: Value = serde_json::from_str(include_str!("../../../📸️snapshot/🎯️source/🧬️generated/🧪️cases.json")).unwrap();
        assert_eq!(super::DRIVER, model["driver"]);
        assert!(super::canonical(model["manifest"].as_str().unwrap()));
        for path in model["invalidPaths"].as_array().unwrap() {
            assert!(!super::canonical(path.as_str().unwrap()), "{path}");
        }
    }
}
