use super::*;
use crate as blockers;
use semio_framework_test_fixtures::fixture_path;
use semio_framework_repo_events::Store;
use serde_json::{json, Value};

#[path = "../🧰️support/🔬️steps/🦀️.rs"]
mod steps;
use steps::{list_query, located, ranked, run_step};
use std::cell::Cell;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn fixture_dir() -> PathBuf {
    fixture_path!("..").join("..").join("🧪️tests").join("🧫️fixtures")
}

fn fixture(name: &str) -> Value {
    let path = fixture_dir().join(name);
    serde_json::from_slice(&fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("fixture json")
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("semio-repo-blockers-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
        fs::create_dir_all(&path).expect("temp dir");
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn same(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => (a.as_f64().unwrap_or(f64::NAN) - b.as_f64().unwrap_or(f64::NAN)).abs() < 1e-6,
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same(x, y)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(key, x)| b.get(key).is_some_and(|y| same(x, y))),
        _ => left == right,
    }
}

#[test]
fn scenarios_match_the_oracle() {
    let scenarios = fixture("📥️scenarios.json");
    let expected = fixture("🔬️expected.json");
    for (scenario, answer) in scenarios["scenarios"].as_array().expect("scenarios").iter().zip(expected["scenarios"].as_array().expect("expected")) {
        let dir = TempDir::new();
        let name = &scenario["id"];
        for (index, step) in scenario["steps"].as_array().expect("steps").iter().enumerate() {
            let got = run_step(&dir.0, step);
            assert!(same(&got, &answer["steps"][index]), "{name} step {index}: {got} != {}", answer["steps"][index]);
        }
        let now = scenario["now"].as_u64().expect("now");
        let reader = Blockers::open(&dir.0, "g1-reader").expect("open");
        let everything = reader.list(&ListQuery::default(), now, &Uninterrupted).expect("list");
        assert!(same(&json!(everything.blockers), &answer["rows"]), "{name} rows");
        assert!(same(&located(&everything.warnings), &answer["warnings"]), "{name} warnings {}", located(&everything.warnings));
        for (index, filter) in scenario["queries"].as_array().expect("queries").iter().enumerate() {
            let rows = reader.list(&list_query(filter), now, &Uninterrupted).expect("list").blockers;
            assert!(same(&ranked(&rows), &answer["queries"][index]), "{name} query {index}");
        }
        for (origin, events) in answer["events"].as_object().expect("events") {
            let replayed = Store::new(reader.directory().join(format!("{origin}.jsonl"))).replay(&Uninterrupted).expect("replay");
            let got: Vec<Value> = replayed.iter().map(|event| json!({"sequence": event.sequence, "kind": event.kind, "data": serde_json::from_str::<Value>(event.data.text()).expect("data")})).collect();
            assert!(same(&json!(got), events), "{name} events of {origin}");
        }
    }
}

#[test]
fn tables_speak_one_language_and_match_the_oracle() {
    let scenarios = fixture("📥️scenarios.json");
    let expected = fixture("🔬️expected.json");
    let scenario = scenarios["scenarios"].as_array().expect("scenarios").iter().find(|item| item["id"] == "ranking").expect("ranking");
    let dir = TempDir::new();
    for step in scenario["steps"].as_array().expect("steps") {
        run_step(&dir.0, step);
    }
    let now = scenario["now"].as_u64().expect("now");
    let reader = Blockers::open(&dir.0, "g1-reader").expect("open");
    for (index, item) in scenarios["tables"].as_array().expect("tables").iter().enumerate() {
        let rows = reader.list(&list_query(&item["query"]), now, &Uninterrupted).expect("list").blockers;
        let got = blockers::table(&rows, item["language"].as_str().unwrap_or_default()).map_or_else(|| json!({"refused": true}), |lines| json!({"lines": lines}));
        assert_eq!(got, expected["tables"][index], "table {index}");
        if let Some(lines) = got["lines"].as_array() {
            let text = lines.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n");
            let other = if item["language"] == "en" { ["SCHWERE", "KATEGORIE", "keine Blocker"] } else { ["SEVERITY", "CATEGORY", "no blockers"] };
            assert!(other.iter().all(|word| !text.contains(word)), "table {index} mixes languages: {text}");
        }
    }
}

#[test]
fn fingerprints_and_similarity_match_the_oracle() {
    let scenarios = fixture("📥️scenarios.json");
    let expected = fixture("🔬️expected.json");
    for (item, answer) in scenarios["fingerprints"].as_array().expect("fingerprints").iter().zip(expected["fingerprints"].as_array().expect("expected")) {
        let (area, summary) = (item["area"].as_str().expect("area"), item["summary"].as_str().expect("summary"));
        assert_eq!(normalize(area), answer["normalizedArea"].as_str().expect("area"));
        assert_eq!(normalize(summary), answer["normalizedSummary"].as_str().expect("summary"));
        assert_eq!(json!(tokens(summary)), answer["tokens"]);
        assert_eq!(fingerprint(item["category"].as_str().expect("category"), area.trim(), summary), answer["fingerprint"].as_str().expect("fingerprint"));
    }
    for (pair, answer) in scenarios["similarity"].as_array().expect("pairs").iter().zip(expected["similarity"].as_array().expect("expected")) {
        let (left, right) = (tokens(pair[0].as_str().expect("left")), tokens(pair[1].as_str().expect("right")));
        assert!((jaccard(&left, &right) - answer["jaccard"].as_f64().expect("jaccard")).abs() < 1e-12);
    }
}

#[test]
fn schema_cases_are_judged_as_the_oracle_validates() {
    for case in fixture("📥️scenarios.json")["schemaCases"].as_array().expect("cases") {
        let kind = match case["def"].as_str().expect("def") {
            "ReportPayload" => "blocker.report",
            "ConfirmPayload" => "blocker.confirm",
            "TriagePayload" => "blocker.triage",
            _ => "blocker.resolve",
        };
        let judged = decode(kind, &case["value"]);
        assert_eq!(judged.is_ok(), case["valid"].as_bool().expect("valid"), "{case}: {judged:?}");
    }
}

#[test]
fn vocabularies_equal_the_schema_in_order() {
    let schema = |name: &str| declared(name, "enum");
    assert_eq!(Category::NAMES, schema("Category"));
    assert_eq!(Severity::NAMES, schema("Severity"));
    assert_eq!(SuggestionKind::NAMES, schema("SuggestionKind"));
    assert_eq!(SuggestionScope::NAMES, schema("SuggestionScope"));
    assert_eq!(Decision::NAMES, schema("Decision"));
    assert_eq!(Priority::NAMES, schema("Priority"));
    assert_eq!(Status::NAMES, schema("Status"));
    assert!(!SCHEMA.is_empty() && declared("ReportPayload", "required").contains(&"fingerprint"));
}

#[test]
fn blocker_ids_follow_the_schema_pattern() {
    for id in ["g1-m07-42", "a-1", "g1--5"] {
        assert!(valid_id(id), "{id}");
    }
    for id in ["", "g1", "G1-1", "g1-0", "g1-01", "g1-x", "-1", "1-1", "g1-1 "] {
        assert!(!valid_id(id), "{id}");
    }
}

#[test]
fn origin_prefers_the_environment_then_the_machine_file_then_the_host() {
    let dir = TempDir::new();
    let env = |pairs: &'static [(&'static str, &'static str)]| move |key: &str| pairs.iter().find(|(name, _)| *name == key).map(|(_, value)| (*value).to_owned());
    assert_eq!(origin(&dir.0, &env(&[("SEMIO_FLEET_ORIGIN", "g1-server"), ("HOSTNAME", "Other")])), "g1-server");
    assert_eq!(origin(&dir.0, &env(&[("HOSTNAME", "Mac_Book.local")])), "mac-book-local");
    assert_eq!(origin(&dir.0, &env(&[("SEMIO_FLEET_ORIGIN", "Bad Origin"), ("HOSTNAME", "box")])), "box");
    let file = machine_state_file(&dir.0);
    fs::create_dir_all(file.parent().expect("parent")).expect("dir");
    fs::write(&file, r#"{"originId":"g1-m07"}"#).expect("machine file");
    assert_eq!(origin(&dir.0, &env(&[("HOSTNAME", "box")])), "g1-m07");
    assert_eq!(origin(&dir.0, &env(&[("SEMIO_FLEET_ORIGIN", "g1-env")])), "g1-env");
}

fn machine_state_file(root: &std::path::Path) -> PathBuf {
    root.join(".cache").join("f").join("machine.json")
}

#[test]
fn host_names_normalize_to_valid_origins() {
    for (host, wanted) in [("Mac_Book.local", "mac-book-local"), ("  HOST  ", "host"), ("9lives", "h-9lives"), ("---", "unknown"), ("", "unknown")] {
        assert_eq!(normalize_host(host), wanted);
        assert!(valid_origin(wanted));
    }
    assert!(normalize_host(&"a".repeat(100)).len() <= 64);
    assert!(!valid_origin("") && !valid_origin("A") && !valid_origin("-a") && !valid_origin(&"a".repeat(65)));
}

#[test]
fn open_refuses_an_invalid_origin_and_streams_live_per_origin() {
    let dir = TempDir::new();
    assert!(matches!(Blockers::open(&dir.0, "Bad"), Err(BlockerError::Origin(_))));
    let blockers = Blockers::open(&dir.0, "g1-m01").expect("open");
    let request = ReportRequest::new("w", "Something broke", Category::Build, Severity::Friction, Suggestion { summary: "fix it".into(), kind: SuggestionKind::Fix, scope: SuggestionScope::Local });
    let outcome = blockers.report(request, &Uninterrupted).expect("report");
    assert_eq!(outcome.blocker.id, "g1-m01-1");
    assert!(dir.0.join(".🧬semio").join("🦑️repo").join("🚧️blockers").join("g1-m01.jsonl").is_file());
}

struct Cancelled(Cell<usize>);

impl Interrupt for Cancelled {
    fn cancelled(&self) -> bool {
        self.0.set(self.0.get() + 1);
        true
    }
}

#[test]
fn a_cancelled_command_refuses_and_writes_nothing() {
    let dir = TempDir::new();
    let blockers = Blockers::open(&dir.0, "g1-m01").expect("open");
    let request = ReportRequest::new("w", "Something broke", Category::Build, Severity::Friction, Suggestion { summary: "fix it".into(), kind: SuggestionKind::Fix, scope: SuggestionScope::Local });
    assert_eq!(blockers.report(request, &Cancelled(Cell::new(0))).err(), Some(BlockerError::Cancelled));
    assert!(!blockers.directory().join("g1-m01.jsonl").exists());
}

#[test]
fn errors_have_stable_keys_and_bilingual_messages() {
    assert_eq!(BlockerError::Required("summary").to_string(), "blocker.required: summary is required / summary ist erforderlich");
    assert_eq!(BlockerError::NotFound("x-1".into()).key(), "not-found");
    assert_eq!("p0".parse::<Priority>(), Ok(Priority::P0));
    let unknown = "bogus".parse::<Category>().expect_err("unknown");
    assert_eq!(unknown, BlockerError::Unknown { field: "category", value: "bogus".into(), allowed: Category::NAMES });
    assert!(unknown.to_string().contains(" / unbekannter Wert \"bogus\" für category, erlaubt: build, "));
    for error in [BlockerError::Origin("X".into()), BlockerError::AlreadyResolved("a-1".into()), BlockerError::InvalidDuplicate("a-2".into()), BlockerError::Cancelled] {
        assert!(error.to_string().starts_with(&format!("blocker.{}: ", error.key())) && error.to_string().contains(" / "), "{error}");
    }
    assert!(Problem::DuplicateCycle("a-1".into()).to_string().contains(" / "));
}

#[test]
fn an_unreadable_blocker_directory_is_an_error_not_an_empty_fleet() {
    let dir = TempDir::new();
    let blockers = Blockers::open(&dir.0, "g1-m01").expect("open");
    assert_eq!(blockers.list(&ListQuery::default(), 0, &Uninterrupted).expect("missing is empty").blockers.len(), 0);
    let directory = blockers.directory();
    fs::create_dir_all(directory.parent().expect("parent")).expect("dir");
    fs::write(&directory, "not a directory").expect("file");
    assert_eq!(blockers.list(&ListQuery::default(), 0, &Uninterrupted).err().map(|error| error.key()), Some("store"));
}

#[test]
fn duplicate_chains_resolve_canonically_and_cycle_safely() {
    let row = |id: &str, status: Status, of: Option<&str>| {
        let suggestion = Suggestion { summary: "s".into(), kind: SuggestionKind::Fix, scope: SuggestionScope::Local };
        Blocker { id: id.into(), status, summary: "s".into(), detail: None, category: Category::Build, severity: Severity::Friction, area: None, suggestion, evidence: vec![], ticket: None, goal: None, fingerprint: "0".repeat(64), reporters: vec!["w".into()], origins: vec!["g1".into()], confirmations: 0, first_at: 0, last_at: 0, decision: None, priority: None, duplicate_of: of.map(str::to_owned), triage_ticket: None, resolution: None, score: 0.0 }
    };
    let rows = vec![row("a-1", Status::Duplicate, Some("a-2")), row("a-2", Status::Duplicate, Some("a-3")), row("a-3", Status::Open, None), row("b-1", Status::Duplicate, Some("b-2")), row("b-2", Status::Duplicate, Some("b-1"))];
    let find = |id: &str| rows.iter().find(|row| row.id == id);
    assert_eq!(canonical(&find, &rows[0]).id, "a-3");
    assert_eq!(canonical(&find, &rows[3]).id, "b-2");
    assert!(closes_cycle(&find, "a-3", "a-1") && closes_cycle(&find, "a-3", "a-3"));
    assert!(!closes_cycle(&find, "a-1", "a-3") && !closes_cycle(&find, "a-3", "b-1"));
}

#[test]
fn from_graphql_reads_a_wire_row_back_as_the_schema_row() {
    let wire = json!({"id": "g1-1", "status": "OPEN", "category": "BUILD", "severity": "BLOCKING", "summary": "s", "detail": null, "area": null, "suggestion": {"summary": "x", "kind": "FIX", "scope": "FLEET"}, "evidence": [], "ticket": null, "goal": null, "fingerprint": "0".repeat(64), "confirmations": 0, "score": 13.5, "origins": ["g1"], "reporters": ["w"], "firstAt": 1800000000000u64, "lastAt": 1800000000000u64, "decision": null, "priority": null, "duplicateOf": null, "triageTicket": null, "resolution": null});
    let row = Blocker::from_graphql(&wire).expect("row");
    let value = json!(row);
    assert_eq!(value["status"], "open");
    assert_eq!(value["firstAt"], 1800000000000u64);
    assert!(value.get("detail").is_none() && value["suggestion"]["kind"] == "fix");
}
