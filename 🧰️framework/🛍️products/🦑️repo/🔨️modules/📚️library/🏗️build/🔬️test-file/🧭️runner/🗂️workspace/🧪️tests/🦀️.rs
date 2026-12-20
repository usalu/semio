//! 🧪️ Compares repeated workspace selections with the neutral ownership fixture.

use super::{Evidence, Ownership};
use crate::runner::Selection;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

fn listing(files: &Value, directory: &str) -> Option<Vec<(String, bool)>> {
    let prefix = format!("{directory}/");
    let mut entries = BTreeMap::new();
    for path in files.as_object()?.keys().filter_map(|path| path.strip_prefix(&prefix)) {
        let (entry, directory) = path.split_once('/').map_or((path, false), |(entry, _)| (entry, true));
        entries.insert(entry.to_owned(), directory);
    }
    Some(entries.into_iter().collect())
}

#[test]
fn shared_workspace_ownership_reuses_observed_manifests_and_matches_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let reads = check(&fixture);
    for manifest in ["Cargo.toml", "domain/Cargo.toml", "domain/companion/Cargo.toml"] {
        assert_eq!(reads.get(manifest), Some(&1));
    }
    let mut evidence = Evidence::default();
    let rules = json!({"manifest":"Cargo.toml","manifestLocations":["."],"arguments":["cargo"]});
    let result = evidence.select("domain/library.rs", &rules, &mut |_| panic!("cancelled read"), &mut |_| panic!("cancelled listing"), &||true);
    assert!(result.is_none());
}


#[test]
fn single_member_ownership_proves_nested_tests_and_refuses_unowned_files() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/single-member.json")).unwrap();
    check(&fixture);
}

#[test]
fn component_workspace_fallback_uses_the_portable_cargo_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/cargo-workspace-fallback.json")).unwrap();
    check(&fixture);

    let mut close = fixture.clone();
    close["files"]["a/editor/lib.rs"] = json!("#[cfg(test)]\n#[path = \"tool/🧪️tests/🔬️unit/leaf.rs\"]\nmod tests;\n");
    close["cases"][0] = json!({"file": fixture["file"], "crate": "editor", "kind": "lib", "target": null});
    assert!(!check(&close).contains_key("a/schema/tests/lib.rs"));

    let mut implicit = fixture.clone();
    let package = implicit["files"]["a/editor/tool/Cargo.toml"].as_str().unwrap().replace("workspace = \"../..\"\n", "");
    implicit["files"]["a/editor/tool/Cargo.toml"] = json!(package);
    implicit["cases"][0] = json!({"file": fixture["file"], "refusal": "runner.cargo-target", "targets": ""});
    check(&implicit);

    let mut conditional = fixture.clone();
    let source = conditional["files"]["a/schema/tests/lib.rs"].as_str().unwrap().replace("#[cfg(test)]", "#[cfg(all(test, feature = \"optional\"))]");
    conditional["files"]["a/schema/tests/lib.rs"] = json!(source);
    conditional["cases"][0] = json!({"file": fixture["file"], "refusal": "runner.cargo-conditional", "targets": "mirror:null"});
    check(&conditional);

    let mut ambiguous = fixture.clone();
    let root = ambiguous["files"]["a/Cargo.toml"].as_str().unwrap().replace("\"schema/tests\"", "\"schema/tests\", \"schema/other\"");
    let other = ambiguous["files"]["a/schema/tests/Cargo.toml"].as_str().unwrap().replace("name = \"mirror\"", "name = \"other\"");
    ambiguous["files"]["a/Cargo.toml"] = json!(root);
    ambiguous["files"]["a/schema/other/Cargo.toml"] = json!(other);
    ambiguous["files"]["a/schema/other/lib.rs"] = fixture["files"]["a/schema/tests/lib.rs"].clone();
    ambiguous["cases"][0] = json!({"file": fixture["file"], "refusal": "runner.cargo-ambiguous", "targets": "other:null, mirror:null"});
    check(&ambiguous);
}

fn check(fixture: &Value) -> HashMap<String, usize> {
    let rules = json!({"manifest":"Cargo.toml","manifestLocations":[".","📦️packages/🦀️rust"],"arguments":["cargo"]});
    let files = &fixture["files"];
    let mut evidence = Evidence::default();
    let mut reads = HashMap::<String,usize>::new();
    let mut load = |path: &str| {
        *reads.entry(path.to_owned()).or_default() += 1;
        Some(files[path].as_str().map(str::to_owned))
    };
    let cases = fixture["cases"].as_array().unwrap();
    for row in cases.iter().chain(cases) {
        let file = row["file"].as_str().unwrap();
        let result = evidence.select(file, &rules, &mut load, &mut |path| listing(files, path), &||false);
        match result {
            Some(Ownership::Selected(Selection::Cargo { crate_, kind, target, manifest, arguments, .. })) => {
                assert_eq!((json!(crate_), json!(kind), json!(target)), (row["crate"].clone(), row["kind"].clone(), row["target"].clone()), "{file}");
                assert_eq!(&arguments[1..4], &["test".to_owned(), "--manifest-path".to_owned(), manifest], "{file}");
            }
            Some(Ownership::Refused { code, targets }) => {
                assert_eq!(json!(code), row["refusal"], "{file}");
                assert_eq!(targets, row["targets"].as_str().unwrap_or_default(), "{file}");
            }
            _ => panic!("missing evidence for {file}"),
        }
    }
    reads
}
