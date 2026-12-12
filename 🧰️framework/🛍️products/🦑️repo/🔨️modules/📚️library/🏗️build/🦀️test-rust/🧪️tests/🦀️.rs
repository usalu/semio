use super::*;
use serde_json::{Value, json};

#[test]
fn selections_match_the_shared_vectors() {
    let corpus: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut metadata = json!({"workspace_members": [], "packages": []});
    for (name, tests) in corpus["packages"].as_object().unwrap() {
        let mut targets = vec![json!({"name": normalize(name), "kind": ["lib"]})];
        targets.extend(tests.as_array().unwrap().iter().map(|test| json!({"name": test, "kind": ["test"]})));
        metadata["workspace_members"].as_array_mut().unwrap().push(json!(name));
        metadata["packages"].as_array_mut().unwrap().push(json!({"id": name, "name": name, "targets": targets}));
    }
    let workspace = packages(&serde_json::to_vec(&metadata).unwrap()).unwrap();
    for row in corpus["selections"].as_array().unwrap() {
        let path = row["path"].as_str().unwrap();
        match select(path, &workspace) {
            Err(key) => assert_eq!(row["error"], key, "{path}"),
            Ok(selection) => assert_eq!(
                row["expected"],
                json!({
                    "path": path, "package": selection.package, "binary": selection.binary,
                    "target": selection.target(), "filter": selection.filter
                }),
                "{path}"
            ),
        }
    }
}

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str)
}

#[test]
fn standalone_verdicts_require_the_requested_harness() {
    let corpus: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in corpus["verdicts"].as_array().unwrap() {
        if row.get("owners").is_some() {
            continue;
        }
        let output = strings(&row["output"]).collect::<Vec<_>>().join("\n");
        for (part, expected) in row["parts"].as_array().unwrap().iter().zip(strings(&row["expected"])) {
            let filters: Vec<_> = strings(&part["filters"]).collect();
            for width in [1, 7, 256] {
                let mut evidence = HarnessEvidence::new(part["binary"].as_str().unwrap(), &filters);
                for bytes in output.as_bytes().chunks(width) {
                    evidence.observe(bytes);
                }
                evidence.finish();
                let states: Vec<_> = filters.iter().map(|name| evidence.result(name)).collect();
                let observed = if states.contains(&Some(false)) {
                    "failed"
                } else if states.contains(&None) {
                    "split"
                } else {
                    "ok"
                };
                assert_eq!(observed, expected, "{}", row["id"]);
            }
        }
    }
}

#[test]
fn long_diagnostic_lines_do_not_mask_subsequent_test_results() {
    let mut evidence = HarnessEvidence::new("sample", &["case"]);
    let noise = [b'x'; 8192];
    for _ in 0..8193 {
        evidence.observe(&noise);
    }
    evidence.observe(b"\nRunning tests/a.rs (target/debug/deps/sample-1234)\ntest case ... ok\n");
    evidence.finish();
    assert_eq!(evidence.result("case"), Some(true));
}

#[test]
fn merged_arguments_match_the_shared_vectors() {
    let corpus: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in corpus["arguments"].as_array().unwrap() {
        let parts: Vec<Part> = serde_json::from_value(row["parts"].clone()).unwrap();
        let args = arguments(row["target"]["name"].as_str(), &parts);
        assert_eq!(json!(args), row["expected"], "{}", row["id"]);
    }
}

#[test]
fn merge_material_matches_the_environment_vectors() {
    let rows: Value = serde_json::from_str(include_str!("merge-environment.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let material = |side: &str| {
            let environment = serde_json::from_value(row[side].clone()).unwrap();
            merge_material("work", &environment)
        };
        let shared = material("left").zip(material("right")).is_some_and(|(left, right)| left == right);
        assert_eq!(shared, row["share"], "{}", row["name"]);
    }
}
