//! 🧪️ Plays the language-agnostic fixture of the head divergence self-check (also played by `🟦️.ts` and the Python oracle).
//! @see ./🧫️fixtures/🔣️.json

use super::*;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn rows(value: &Value) -> Vec<(&str, &str)> { value.as_array().unwrap().iter().map(|row| (row["path"].as_str().unwrap(), row["hlc"].as_str().unwrap())).collect() }

fn side(item: &Value, sample_limit: usize) -> Value {
    let mut made = summary(rows(&item["rows"]), sample_limit);
    made["originId"] = item["originId"].clone();
    made["cursors"] = item["cursors"].clone();
    made
}

#[test]
fn the_hash_and_summary_vectors_hold() {
    let fixture = fixture();
    for row in fixture["hashes"].as_array().unwrap() {
        assert_eq!(fnv32_hex(row["text"].as_str().unwrap()), row["fnv32"].as_str().unwrap());
        assert_eq!(bucket_of(row["text"].as_str().unwrap()), row["bucket"].as_u64().unwrap() as usize);
    }
    for row in fixture["summaries"].as_array().unwrap() { assert_eq!(summary(rows(&row["rows"]), row["limit"].as_u64().unwrap() as usize), row["expected"], "{}", row["name"]); }
}

#[test]
fn the_relation_vectors_hold() {
    for row in fixture()["relations"].as_array().unwrap() { assert_eq!(relation(&row["left"], &row["right"]), row["expected"].as_str().unwrap(), "{}", row["name"]); }
}

#[test]
fn the_comparison_vectors_hold() {
    for row in fixture()["compares"].as_array().unwrap() {
        let sample_limit = row["limit"].as_u64().unwrap() as usize;
        assert_eq!(compare(&side(&row["reference"], sample_limit), &side(&row["other"], sample_limit), limit("maximumPaths")), row["expected"], "{}", row["name"]);
    }
}

#[test]
fn the_finding_vectors_hold() {
    let authorities: Vec<String> = POLICY["authorityOrigins"].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect();
    for row in fixture()["findings"].as_array().unwrap() {
        let now = row["nowMs"].as_u64().unwrap();
        let records: Vec<Value> = row["records"].as_array().unwrap().iter().map(|item| { let mut made = side(item, row["limit"].as_u64().unwrap() as usize); made["wallMs"] = json!(now as i64 - item["ageMs"].as_i64().unwrap()); made }).collect();
        assert_eq!(Value::Array(findings(&records, now, &authorities, limit("maximumPaths"))), row["expected"], "{}", row["name"]);
    }
}

#[test]
fn the_heal_vectors_hold_and_every_verdict_is_exercised() {
    let fixture = fixture();
    let mut seen = std::collections::BTreeSet::new();
    for row in fixture["heals"].as_array().unwrap() {
        assert_eq!(heal_verdict(&row["input"]), row["expected"].as_str().unwrap(), "{}", row["name"]);
        seen.insert(row["expected"].as_str().unwrap().to_owned());
    }
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    for verdict in schema["definitions"]["HealVerdict"]["enum"].as_array().unwrap() { assert!(seen.contains(verdict.as_str().unwrap()), "{verdict}"); }
}

#[test]
fn the_record_carries_the_summary_and_validates_against_the_attest_schema() {
    let attest: Value = serde_json::from_str(include_str!("../../../🩺️attest/🧬️schema/🔣️.json")).unwrap();
    let mut root = attest.clone();
    root["$ref"] = json!("#/definitions/Heads");
    let validator = semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap();
    let made = record("g1-m02", 5, json!({"g1-m01": {"segment": 1, "bytes": 2}}), summary([("a.ts", "1797564000000-000000-g1-m01")], limit("sampleLimit")));
    validator.validate_json(&made.to_string()).unwrap();
    let mut damaged = made.clone();
    damaged["root"] = json!("xyz");
    assert!(validator.validate_json(&damaged.to_string()).is_err());
    assert_eq!(attest["definitions"]["HeadAuthority"]["const"]["origins"], POLICY["authorityOrigins"]);
}
