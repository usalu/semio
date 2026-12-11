//! 🧪️ Runs the language-agnostic fixture of `../🧬️schema/🔣️.json`, the same file the TypeScript test reads.

use super::*;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;

fn fixture() -> Value { serde_json::from_str(include_str!("🔣️.json")).unwrap() }

fn strings(value: &Value) -> Vec<String> { value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect() }

#[test]
fn the_fixture_is_closed_against_the_schema() {
    let mut schema: Value = serde_json::from_str(SCHEMA).unwrap();
    schema["$ref"] = json!("#/definitions/Fixture");
    let validator = OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap();
    assert!(validator.validate_json(&fixture().to_string()).is_ok());
}

#[test]
fn every_source_of_the_fixture_yields_its_exports_open_flag_and_imports() {
    for row in fixture()["parse"].as_array().unwrap() {
        let facts = parse(row["source"].as_str().unwrap());
        let imports: Vec<Value> = facts.imports.iter().map(|item| json!({"spec": item.spec, "names": item.names})).collect();
        assert_eq!(json!(facts.exports), row["exports"], "{} exports", row["name"]);
        assert_eq!(json!(facts.open), row["open"], "{} open", row["name"]);
        assert_eq!(json!(imports), row["imports"], "{} imports", row["name"]);
    }
}

#[test]
fn every_import_specifier_of_the_fixture_resolves_to_its_candidate_paths() {
    for row in fixture()["candidates"].as_array().unwrap() {
        assert_eq!(candidates(row["importer"].as_str().unwrap(), row["spec"].as_str().unwrap()), strings(&row["paths"]), "{}", row["spec"]);
    }
}

#[test]
fn every_case_gives_the_decisions_and_findings_of_the_typescript_hold() {
    for case in fixture()["cases"].as_array().unwrap() {
        let mut hold = Hold::default();
        for (index, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let label = format!("{} step {index}", case["name"]);
            let op = step["op"].as_str().unwrap();
            if op == "findings" { assert_eq!(Value::Array(hold.findings("o", step["now"].as_u64().unwrap())), step["findings"], "{label}"); continue; }
            if op == "syntax" {
                let (path, source) = (step["path"].as_str().unwrap(), step["source"].as_str().unwrap());
                let decision = hold.decide_syntax(path, syntax_error(Policy::standard(), path, source).as_deref(), step["now"].as_u64().unwrap());
                assert_eq!(decision.to_value(), step["decision"], "{label}");
                continue;
            }
            if op == "delete" {
                let existing: Vec<String> = strings(&step["exists"]);
                let decision = hold.decide_delete(step["path"].as_str().unwrap(), &|candidate| existing.iter().any(|name| name == candidate), step["now"].as_u64().unwrap());
                assert_eq!(decision.to_value(), step["decision"], "{label}");
                continue;
            }
            let (path, facts) = (step["path"].as_str().unwrap(), parse(step["source"].as_str().unwrap()));
            match op {
                "observe" => hold.index.observe(path, &facts),
                "publish" => { hold.index.observe(path, &facts); hold.index.commit(path, &facts); }
                _ => {
                    let existing: Vec<String> = strings(&step["exists"]);
                    let decision = hold.decide(path, &facts, &|candidate| existing.iter().any(|name| name == candidate), step["now"].as_u64().unwrap());
                    assert_eq!(decision.to_value(), step["decision"], "{label}");
                }
            }
        }
    }
}

#[test]
fn every_source_of_the_syntax_fixture_gives_its_error_the_same_text_as_typescript() {
    for row in fixture()["syntax"].as_array().unwrap() {
        let error = syntax_error(Policy::standard(), row["path"].as_str().unwrap(), row["source"].as_str().unwrap());
        assert_eq!(error.as_deref(), row["error"].as_str(), "{}", row["name"]);
    }
}

#[test]
fn only_modules_of_the_policy_extensions_and_size_are_read() {
    let policy = Policy::standard();
    assert!(policy.eligible("a/🟦️.ts", 10));
    assert!(!policy.eligible("a/🦀️.rs", 10));
    assert!(!policy.eligible("a/x.ts", policy.maximum_bytes + 1));
    assert!(!policy.eligible("a/node_modules/x/y.js", 10));
    assert_eq!(policy.hold_milliseconds, 120000);
}
