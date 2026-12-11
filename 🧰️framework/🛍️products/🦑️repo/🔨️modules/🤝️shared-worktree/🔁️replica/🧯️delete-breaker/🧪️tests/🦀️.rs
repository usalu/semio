//! 🧪️ Runs the language-agnostic fixture of `../🧬️schema/🔣️.json`, the same file the TypeScript test reads.

use super::*;
use crate::ledger::{Row, RowKind};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;

fn fixture() -> Value { serde_json::from_str(include_str!("🔣️.json")).unwrap() }

#[test]
fn the_fixture_is_closed_against_the_schema() {
    let mut schema: Value = serde_json::from_str(SCHEMA).unwrap();
    schema["$ref"] = json!("#/definitions/Fixture");
    let validator = OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap();
    assert!(validator.validate_json(&fixture().to_string()).is_ok());
}

#[test]
fn every_case_gives_the_verdicts_and_states_of_the_typescript_breaker() {
    for case in fixture()["cases"].as_array().unwrap() {
        let policy = Policy::from_value(&case["policy"]);
        let mut state = State::default();
        for (index, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            if step["op"] == "confirm" { state.confirm(step["count"].as_u64().unwrap()); }
            else { assert_eq!(state.judge(&policy, &expand(step["items"].as_array().unwrap()), None).to_value(), step["verdict"], "{} step {index}", case["name"]); }
            assert_eq!(state.to_value(), step["state"], "{} step {index} state", case["name"]);
        }
    }
}

#[test]
fn every_finding_is_the_bilingual_sentence_of_the_fixture_and_validates() {
    let mut schema: Value = serde_json::from_str(SCHEMA).unwrap();
    schema["$ref"] = json!("#/definitions/Finding");
    let validator = OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap();
    for row in fixture()["findings"].as_array().unwrap() {
        let latch = latch_from_value(&row["latch"]);
        let made = finding(row["kind"].as_str().unwrap(), row["origin"].as_str().unwrap(), &latch, latch.count, &Policy { root_manifests: vec![], ..Policy::standard().clone() });
        assert_eq!(made, row["finding"], "{}", row["name"]);
        assert!(validator.validate_json(&made.to_string()).is_ok(), "{}", row["name"]);
    }
}

#[test]
fn the_policy_of_the_schema_is_read_and_names_the_eight_root_manifests() {
    let policy = Policy::standard();
    assert_eq!(policy.root_manifests.len(), 8);
    assert!(policy.root_manifests.iter().any(|name| name == "CLAUDE.md") && policy.maximum_deletes > 0);
}

fn closed(definition: &str, value: &Value) -> bool {
    let mut schema: Value = serde_json::from_str(SCHEMA).unwrap();
    schema["$ref"] = json!(format!("#/definitions/{definition}"));
    OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap().validate_json(&value.to_string()).is_ok()
}

fn strings(value: &Value) -> Vec<String> { value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect() }

#[test]
fn every_share_case_trips_or_passes_as_in_typescript_the_window_counting_the_admitted_deletes() {
    for case in fixture()["shareCases"].as_array().unwrap() {
        let policy = Policy::from_value(&case["policy"]);
        let rule = ShareRule::from_value(&case["share"]);
        let (mut state, mut rows) = (State::default(), Vec::new());
        for (index, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let tracked = step["tracked"].clone();
            let lookup = |prefix: &str| tracked[prefix].as_u64().unwrap_or(0);
            let items: Vec<Item> = strings(&step["paths"]).into_iter().map(|path| Item { ms: step["ms"].as_u64().unwrap(), path }).collect();
            let verdict = state.judge(&policy, &items, Some(Share { rule, rows: &mut rows, tracked: &lookup }));
            assert_eq!(verdict.to_value(), step["verdict"], "{} step {index}", case["name"]);
        }
    }
}

#[test]
fn every_intent_case_covers_what_its_prefix_origin_expiry_and_budget_allow() {
    for case in fixture()["intentCases"].as_array().unwrap() {
        let intents: Vec<Intent> = case["intents"].as_array().unwrap().iter().map(|row| Intent { id: row["id"].as_str().unwrap().to_owned(), origin: row["origin"].as_str().unwrap().to_owned(), prefix: row["prefix"].as_str().unwrap().to_owned(), maximum: row["maximum"].as_u64().unwrap(), wall_ms: row["wallMs"].as_u64().unwrap(), until_ms: row["untilMs"].as_u64().unwrap(), reason: row["reason"].as_str().unwrap().to_owned(), agent: row["agent"].as_str().map(str::to_owned), revert: row["kind"] == "revert" }).collect();
        let made = if case["cover"] == "revert" { cover_reverts } else { cover }(&intents, case["origin"].as_str().unwrap(), case["nowMs"].as_u64().unwrap(), &strings(&case["paths"]), &mut HashMap::new());
        assert_eq!(made.covered, strings(&case["covered"]), "{}", case["name"]);
        assert_eq!(made.uncovered, strings(&case["uncovered"]), "{}", case["name"]);
        let remaining: BTreeMap<String, u64> = case["remaining"].as_object().unwrap().iter().map(|(key, value)| (key.clone(), value.as_u64().unwrap())).collect();
        assert_eq!(made.remaining, remaining, "{}", case["name"]);
    }
}

#[test]
fn every_vacant_case_names_the_unmounted_volume_and_the_wiped_directory_a_local_fault() {
    for case in fixture()["vacantCases"].as_array().unwrap() {
        assert_eq!(vacant(case["rootPresent"].as_bool().unwrap(), case["rootEmpty"].as_bool().unwrap_or(false), case["tracked"].as_u64().unwrap(), case["deleting"].as_u64().unwrap()), case["vacant"].as_bool().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn the_ledger_writes_lists_reads_prunes_and_names_the_blobs_of_the_trash() {
    let store = std::env::temp_dir().join(format!("delete-ledger-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&store);
    std::fs::create_dir_all(store.join("v1")).unwrap();
    let sha = "a".repeat(64);
    let rows = vec![Row { path: "x/one.txt".to_owned(), base: Some(sha.clone()), kind: RowKind::File { executable: true } }, Row { path: "x/alias".to_owned(), base: None, kind: RowKind::Link { target: "one.txt".to_owned() } }, Row { path: "x/gone".to_owned(), base: None, kind: RowKind::None }];
    let batch = ledger::Batch { id: ledger::new_batch_id(5_000_000_000_000), origin: "m1".to_owned(), wall_ms: 5_000_000_000_000, count: 3, sample: vec!["x/one.txt".to_owned()], machine: "host-1".to_owned(), pid: 7, reason: "intent".to_owned(), process: Some("lane".to_owned()), intent: Some("intent-aaaaaa".to_owned()), note: Some("tidy".to_owned()) };
    assert!(closed("Batch", &batch.to_value()));
    for row in &rows { assert!(closed("Row", &row.to_value()), "{row:?}"); }
    ledger::write_batch(&store, &batch, &rows).unwrap();
    assert_eq!(ledger::list_batches(&store, 0, None), vec![batch.clone()]);
    assert_eq!(ledger::read_batch(&store, "m1", &batch.id), Some((batch.clone(), rows)));
    let mut found = Vec::new();
    assert_eq!(ledger::trash_hashes(&store, 5_000_000_000_000 + 10, ledger::trash_retention_ms(), &mut |hash| found.push(hash.to_owned())).unwrap(), 1);
    assert_eq!(found, vec![sha]);
    assert_eq!(ledger::trash_hashes(&store, 5_000_000_000_000 + ledger::trash_retention_ms() + 1, ledger::trash_retention_ms(), &mut |_| panic!("expired")).unwrap(), 0);
    let file = ledger::batch_directory(&store, "m1").join(format!("{}.jsonl", batch.id));
    let whole = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, whole.replacen("\"kind\":\"file\"", "\"kind\":\"bad\"", 1)).unwrap();
    assert!(ledger::trash_hashes(&store, 5_000_000_000_000 + 10, ledger::trash_retention_ms(), &mut |_| {}).is_err());
    std::fs::write(&file, whole).unwrap();
    assert_eq!(ledger::prune_batches(&store, 5_000_000_000_000, ledger::trash_retention_ms()), 0);
    assert_eq!(ledger::prune_batches(&store, 5_000_000_000_000 + ledger::trash_retention_ms() + 10_000, ledger::trash_retention_ms()), 1);
    let intent = Intent { id: "intent-aaaaaa".to_owned(), origin: "m1".to_owned(), prefix: "old".to_owned(), maximum: 5, wall_ms: 1, until_ms: 100, reason: "tidy".to_owned(), agent: Some("lane".to_owned()), revert: false };
    ledger::write_intent(&store, &intent).unwrap();
    assert_eq!(ledger::read_intents(&store, "m1", 50), vec![intent.clone()]);
    assert!(ledger::read_intents(&store, "m1", 100).is_empty());
    assert!(ledger::write_intent(&store, &Intent { prefix: "../up".to_owned(), ..intent }).is_err());
    let _ = std::fs::remove_dir_all(&store);
}

#[test]
fn the_thresholds_of_the_schema_are_read() {
    assert_eq!(ShareRule::standard(), ShareRule { basis_points: 3000, minimum_deletes: 200, depth: 3 });
    assert_eq!(vacant_rule(), (50, 100));
    assert_eq!(ledger::trash_retention_ms(), 86_400_000);
}

#[test]
fn ledger_rows_match_typescript_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("ledger-parity.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let parsed = Row::from_value(&case["row"]);
        assert_eq!(parsed.is_some(), case["valid"].as_bool().unwrap(), "{}", case["name"]);
        if let Some(row) = parsed { assert_eq!(row.to_value(), case["row"]); }
    }
}

#[test]
fn the_audit_log_appends_closed_decisions_rotates_and_skips_a_damaged_line() {
    let directory = std::env::temp_dir().join(format!("delete-audit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    let decision = ledger::Decision { wall_ms: 5, kind: "paused".to_owned(), origin: "a".to_owned(), machine: "m1".to_owned(), pid: 7, count: 2, reason: "rate".to_owned(), sample: vec!["x".to_owned()] };
    assert!(closed("Decision", &decision.to_value()));
    ledger::append_decision(&directory, &decision).unwrap();
    let confirmed = ledger::Decision { wall_ms: 6, kind: "confirmed".to_owned(), reason: "operator".to_owned(), sample: vec![], ..decision.clone() };
    ledger::append_decision(&directory, &confirmed).unwrap();
    let file = ledger::audit_path(&directory);
    std::fs::write(&file, format!("{}{{broken\n", std::fs::read_to_string(&file).unwrap())).unwrap();
    assert_eq!(ledger::read_decisions(&directory, 10), vec![decision.clone(), confirmed.clone()]);
    assert_eq!(ledger::read_decisions(&directory, 1), vec![confirmed]);
    assert!(ledger::append_decision(&directory, &ledger::Decision { kind: "deleted".to_owned(), ..decision.clone() }).is_err());
    std::fs::write(&file, "x".repeat(4_194_304)).unwrap();
    ledger::append_decision(&directory, &ledger::Decision { wall_ms: 9, ..decision }).unwrap();
    assert_eq!(ledger::read_decisions(&directory, 10).iter().map(|row| row.wall_ms).collect::<Vec<_>>(), vec![9]);
    assert_eq!(std::fs::metadata(file.with_extension("jsonl.1")).unwrap().len(), 4_194_304);
    let _ = std::fs::remove_dir_all(&directory);
}
