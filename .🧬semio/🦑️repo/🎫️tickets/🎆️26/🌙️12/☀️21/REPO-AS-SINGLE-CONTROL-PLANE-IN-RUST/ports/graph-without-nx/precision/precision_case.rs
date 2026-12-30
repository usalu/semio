//! 🧪️ Runs the case file of the TypeScript input precision engine against the Rust one.

use super::*;
use serde_json::{json, Value};

const CASE: &str = include_str!("../../../../📥️inputs/🎯️precision/🧪️tests/🔣️.json");

struct Fixture(Value);

impl Fixture {
    fn file(&self, path: &str) -> Option<&str> { self.0["workspace"]["files"][path].as_str() }
    fn paths(&self) -> Vec<String> { self.0["workspace"]["files"].as_object().into_iter().flatten().map(|(path, _)| path.clone()).collect() }
    fn specifiers(&self, file: &str) -> Vec<String> {
        let base = file.rsplit_once('/').map_or("", |(head, _)| head);
        crate::imports::specifiers(self.file(file).unwrap_or_default()).iter().filter(|found| found.starts_with('.')).filter_map(|found| {
            let target = normalize(&format!("{base}/{found}"));
            [target.clone(), format!("{target}.ts"), format!("{target}/🟦️.ts")].into_iter().find(|candidate| self.file(candidate).is_some())
        }).collect()
    }
}

impl Host for Fixture {
    fn opaque(&self, _: &str) -> bool { false }
    fn exists(&self, path: &str) -> bool { self.paths().iter().any(|held| held == path || held.starts_with(&format!("{path}/"))) }
    fn read_text(&self, path: &str) -> Option<String> { self.file(path).map(str::to_owned) }
    fn list_directory(&self, path: &str) -> Vec<(String, bool)> {
        let prefix = if path.is_empty() { String::new() } else { format!("{path}/") };
        let mut found: Vec<(String, bool)> = Vec::new();
        for rest in self.paths().iter().filter_map(|file| file.strip_prefix(&prefix)) {
            let name = rest.split('/').next().unwrap_or_default().to_owned();
            if !found.iter().any(|(known, _)| *known == name) { found.push((name, rest.contains('/'))); }
        }
        found
    }
    fn kind(&self, id: &str) -> Option<(String, Vec<String>)> {
        let kind = self.0["workspace"]["kinds"].get(id)?;
        Some((kind["emoji"].as_str()?.to_owned(), strings(&kind["extensionChains"])))
    }
    fn import_closure(&self, entries: &[String]) -> Vec<String> {
        let mut seen = std::collections::BTreeSet::new();
        let mut pending = entries.to_vec();
        while let Some(file) = pending.pop() {
            if self.file(&file).is_none() || !seen.insert(file.clone()) { continue; }
            pending.extend(self.specifiers(&file));
        }
        seen.into_iter().collect()
    }
    fn imports(&self, file: &str, _: &str) -> Vec<String> { self.specifiers(file) }
    fn manager_files(&self, _: &str, _: &str) -> Option<Vec<String>> { None }
    fn cargo_manifests(&self) -> Vec<String> {
        sorted(self.paths().iter().filter_map(|path| path.strip_suffix("Cargo.toml")).map(|head| head.trim_end_matches('/').to_owned()).collect())
    }
    fn cargo_roots(&self, directory: &str) -> Vec<String> {
        let roots = strings(&self.0["workspace"]["cargoRoots"][directory]);
        if roots.is_empty() { vec![directory.to_owned()] } else { roots }
    }
    fn cargo_sources(&self, root: &str, named: bool) -> Option<Vec<String>> {
        let workspace = &self.0["workspace"];
        let listed = if !named && !workspace["cargoDependencySources"][root].is_null() { &workspace["cargoDependencySources"][root] } else { &workspace["cargoSources"][root] };
        listed.as_array().map(|_| strings(listed))
    }
    fn cargo_toolchain(&self) -> Vec<String> { strings(&self.0["workspace"]["cargoToolchain"]) }
    fn cargo_identity(&self, _: &str) -> Option<Value> { None }
}

fn identity<'a>(row: &'a Value, outputs: &'a [String]) -> Identity<'a> {
    Identity { project: row["project"].as_str().unwrap_or_default(), target: row["target"].as_str().unwrap_or_default(), command: row["command"].as_str(), outputs }
}

#[test]
fn the_engine_answers_the_typescript_case_file() {
    let case: Value = serde_json::from_str(CASE).unwrap();
    let host = Fixture(case.clone());
    let document = &case["document"];
    admit(document).unwrap();
    for row in list(&case["globs"]) { assert_eq!(glob_matches(row["pattern"].as_str().unwrap(), row["path"].as_str().unwrap()), row["match"] == true, "{row}"); }
    for row in list(&case["commands"]) {
        let words = command_words(row["command"].as_str().unwrap()).map(|(script, words)| json!({"script": script, "words": words}));
        assert_eq!(words.unwrap_or(Value::Null), row["words"], "{row}");
    }
    for row in list(&case["jsonc"]) { assert_eq!(parse_jsonc(row["text"].as_str().unwrap()).unwrap(), row["value"]); }
    for row in list(&case["packageNames"]) { assert_eq!(json!(package_name(row["manifest"].as_str().unwrap())), row["name"]); }
    for (row, expected) in list(&case["derive"]).iter().zip(list(&case["expect"]["derive"])) {
        let outputs = strings(&row["identity"]["outputs"]);
        let identity = identity(&row["identity"], &outputs);
        let rule = select_rule(document, &identity).unwrap();
        let derived = if rule["evidence"] == "assumed" { json!({"rule": rule["id"], "assumed": true}) } else { derive(document, rule, &identity, &host).unwrap() };
        assert_eq!(&derived, expected, "{}", row["identity"]);
    }
    for row in list(&case["unselected"]) { assert!(select_rule(document, &identity(row, &[])).is_none()); }
    let export = &case["cargoExport"];
    for (outputs, expected) in [(strings(&export["identity"]["outputs"]), "files"), (Vec::new(), "withoutOutputs")] {
        let identity = identity(&export["identity"], &outputs);
        let derived = derive(document, select_rule(document, &identity).unwrap(), &identity, &host).unwrap();
        assert_eq!(derived["files"], export[expected]);
    }
    for row in list(&case["refusals"]) {
        let message = row["message"].as_str().unwrap().to_lowercase();
        let refused = if row["kind"] == "document" {
            let mut changed = document.clone();
            match row["mutate"].as_str().unwrap() {
                "wholeRepository" => changed["rules"][2]["reads"].as_array_mut().unwrap().push(json!({"globs": ["{workspaceRoot}/**/*"]})),
                "wholeRepositoryDot" => changed["rules"][2]["reads"].as_array_mut().unwrap().push(json!({"globs": ["{workspaceRoot}/./**/*"]})),
                "unknownProfile" => changed["rules"][0]["reads"] = json!([{"profile": "no-such-profile"}]),
                "duplicateRule" => changed["rules"][1]["id"] = changed["rules"][0]["id"].clone(),
                "unknownKey" => changed["surprise"] = json!(true),
                other => panic!("unknown mutation {other}"),
            }
            admit(&changed).unwrap_err()
        } else {
            let rule = json!({"id": row["rule"], "evidence": "static", "description": "refusal", "select": {"project": row["identity"]["project"]}, "replaces": [], "reads": row["reads"]});
            derive(document, &rule, &identity(&row["identity"], &[]), &host).unwrap_err()
        };
        assert!(refused.to_lowercase().contains(&message), "{refused} / {message}");
    }
}
