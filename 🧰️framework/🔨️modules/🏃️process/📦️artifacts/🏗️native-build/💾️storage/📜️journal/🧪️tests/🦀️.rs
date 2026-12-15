use super::*;
use serde_json::{json, Value};

const FIXTURE: &str = include_str!("../../🧪️tests/🧫️fixtures/🔣️.json");
const STORAGE: &str = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage";

fn oracle() -> Value {
    let mut at = std::env::current_dir().unwrap();
    while !at.join(STORAGE).exists() { assert!(at.pop(), "workspace root not found"); }
    let base = at.join(STORAGE);
    let output = std::process::Command::new("python3").args(["-I", &base.join("📜️journal/🧪️tests/🐍️.py").to_string_lossy(), &base.join("🧪️tests/🧫️fixtures/🔣️.json").to_string_lossy()]).output().expect("python3 is required by the independent oracle");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn row(id: &str, owner: &str, kind: &str, bytes: u64, phase: &str) -> Allocation { Allocation { funding: None, child: None, id: id.to_owned(), owner: owner.to_owned(), kind: kind.to_owned(), bytes, phase: phase.to_owned() } }

fn reserved(allocation: Allocation) -> Event { Event::Reserved { allocation } }

fn committed(bytes: u64, id: &str) -> State {
    let state = apply(&state(), &reserved(row(id, "o", "artifact-publication", bytes, "reserved")), 1000).unwrap();
    apply(&state, &Event::Committed { id: id.to_owned() }, 1000).unwrap()
}

#[test]
fn the_shared_cases_equal_the_authored_totals_and_the_sqlite_oracle() {
    let (fixture, answers): (Value, Value) = (serde_json::from_str(FIXTURE).unwrap(), oracle());
    let capacity = fixture["capacity"].as_u64().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (mut current, mut refused) = (state(), false);
        for event in case["events"].as_array().unwrap() {
            let event: Event = serde_json::from_value(event.clone()).unwrap();
            match apply(&current, &event, capacity) {
                Ok(next) => current = next,
                Err(message) => { assert!(message.contains("capacity"), "{name}: {message}"); refused = true; break; }
            }
        }
        let used = used_bytes(&current).unwrap();
        assert_eq!((json!(used), json!(refused)), (case["used"].clone(), case["refused"].clone()), "{name}");
        assert_eq!(answers[name], json!([used, refused]), "{name}");
    }
}

#[test]
fn a_checkpoint_replays_every_held_phase_and_begins_only_an_empty_journal() {
    let mut current = state();
    for (index, phase) in ["reserved", "committed", "retiring"].iter().enumerate() {
        let id = index.to_string().repeat(32);
        current = apply(&current, &reserved(row(&id, "cp", "compiler-workspace", index as u64 + 1, "reserved")), 100).unwrap();
        if *phase != "reserved" { current = apply(&current, &if *phase == "committed" { Event::Committed { id } } else { Event::Retiring { id } }, 100).unwrap(); }
    }
    let event = Event::Checkpoint { state: current.clone() };
    assert_eq!(apply(&state(), &event, 100).unwrap(), current);
    assert_eq!(used_bytes(&current).unwrap(), 6);
    assert!(apply(&current, &event, 100).unwrap_err().contains("checkpoint"));
    assert!(apply(&state(), &event, 5).unwrap_err().contains("capacity"));
}

#[test]
fn persistent_state_is_never_retired_and_transitions_are_exact() {
    let state = apply(&state(), &reserved(row("p", "o", "persistent-state", 5, "reserved")), 100).unwrap();
    let state = apply(&state, &Event::Committed { id: "p".to_owned() }, 100).unwrap();
    assert!(apply(&state, &Event::Retiring { id: "p".to_owned() }, 100).unwrap_err().contains("Persistent"));
    assert!(apply(&state, &Event::Committed { id: "p".to_owned() }, 100).unwrap_err().contains("transition"));
    assert!(apply(&state, &Event::Retired { id: "missing".to_owned() }, 100).unwrap_err().contains("not held"));
    assert!(apply(&state, &reserved(row("p", "o", "compiler-workspace", 1, "reserved")), 100).unwrap_err().contains("already held"));
}

#[test]
fn rebudget_shrinks_and_regrow_enlarges_only_the_exact_committed_publication() {
    let state = committed(100, "a");
    let exact = state.allocations[0].clone();
    let shrunk = apply(&state, &Event::Rebudgeted { expected_sequence: 2, allocation: exact.clone(), bytes: 40 }, 1000).unwrap();
    assert_eq!(shrunk.allocations[0].bytes, 40);
    assert!(apply(&state, &Event::Rebudgeted { expected_sequence: 1, allocation: exact.clone(), bytes: 40 }, 1000).is_err());
    assert!(apply(&state, &Event::Rebudgeted { expected_sequence: 2, allocation: exact.clone(), bytes: 100 }, 1000).is_err());
    assert_eq!(apply(&state, &Event::Regrown { expected_sequence: 2, allocation: exact.clone(), bytes: 900 }, 1000).unwrap().allocations[0].bytes, 900);
    assert!(apply(&state, &Event::Regrown { expected_sequence: 2, allocation: exact, bytes: 1001 }, 1000).is_err());
}

#[test]
fn replacement_funding_retains_the_predecessor_until_it_settles_atomically() {
    let base = committed(100, "a");
    let predecessor = Predecessor { id: "a".to_owned(), owner: "o".to_owned(), kind: "artifact-publication".to_owned(), bytes: 100, phase: "committed".to_owned() };
    let delta = Allocation { funding: Some(Funding { version: 1, phase: "reserved".to_owned(), predecessor, target_bytes: 160, context_sha256: "c".repeat(64) }), ..row("b", "o", "artifact-publication", 60, "reserved") };
    let held = apply(&base, &Event::FundingReserved { expected_sequence: 2, allocation: delta.clone() }, 1000).unwrap();
    assert_eq!(used_bytes(&held).unwrap(), 160);
    assert!(apply(&held, &Event::FundingReserved { expected_sequence: 3, allocation: Allocation { id: "c".to_owned(), ..delta.clone() } }, 1000).is_err());
    assert!(apply(&base, &Event::FundingReserved { expected_sequence: 2, allocation: delta.clone() }, 120).unwrap_err().contains("capacity"));
    let aborted = apply(&held, &Event::FundingAborted { expected_sequence: 3, allocation: delta.clone() }, 1000).unwrap();
    assert_eq!(used_bytes(&aborted).unwrap(), 100);
    let settled = apply(&held, &Event::FundingSettled { expected_sequence: 3, allocation: delta.clone() }, 1000).unwrap();
    assert_eq!(settled.allocations.len(), 1);
    let only = &settled.allocations[0];
    assert_eq!((only.id.as_str(), only.bytes, only.phase.as_str(), only.funding.as_ref().unwrap().phase.as_str()), ("b", 160, "committed", "settled"));
}

#[test]
fn a_funding_association_is_only_created_by_the_replacement_issuer() {
    let funding = Funding { version: 1, phase: "reserved".to_owned(), predecessor: Predecessor { id: "a".to_owned(), owner: "o".to_owned(), kind: "artifact-publication".to_owned(), bytes: 1, phase: "committed".to_owned() }, target_bytes: 2, context_sha256: "c".repeat(64) };
    let forged = Allocation { funding: Some(funding), ..row("b", "o", "artifact-publication", 1, "reserved") };
    assert!(apply(&state(), &reserved(forged), 100).unwrap_err().contains("issuer"));
    let child = Allocation { child: Some(Child { version: 1, allocation: "x".to_owned(), parent_identity: "p".to_owned(), directory: "/d".to_owned(), filesystem_bytes: 1, maximum_physical_bytes: 1, policy_sha256: "s".repeat(64) }), ..row("x", "o", "compiler-state", 5, "reserved") };
    assert!(apply(&state(), &reserved(child.clone()), 100).is_ok());
    assert!(apply(&state(), &reserved(Allocation { kind: "compiler-workspace".to_owned(), ..child }), 100).unwrap_err().contains("child"));
}

const RELEASE: &str = include_str!("🔣️release.json");

#[test]
fn the_persistent_state_release_cases_equal_the_closed_schema_projection_and_the_sqlite_oracle() {
    let mut at = std::env::current_dir().unwrap();
    while !at.join(STORAGE).exists() { assert!(at.pop(), "workspace root not found"); }
    let base = at.join(STORAGE).join("📜️journal/🧪️tests");
    let output = std::process::Command::new("python3").args(["-I", &base.join("🐍️release.py").to_string_lossy(), &base.join("🔣️release.json").to_string_lossy()]).output().expect("python3 is required");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let answers: Value = serde_json::from_slice(&output.stdout).unwrap();
    let cases: Vec<Value> = serde_json::from_str(RELEASE).unwrap();
    assert!(cases.len() > 1);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let state: State = serde_json::from_value(case["state"].clone()).unwrap();
        let outcome = serde_json::from_value::<Event>(case["event"].clone()).map_err(|error| error.to_string()).and_then(|event| apply(&state, &event, 1000));
        assert_eq!(json!(outcome.is_ok()), case["accepted"], "{name}");
        assert_eq!(answers[name], case["accepted"], "{name}");
        if let Ok(next) = outcome { assert_eq!((next.sequence, next.allocations.len()), (state.sequence + 1, state.allocations.len() - 1), "{name}"); assert!(next.allocations.iter().all(|row| row.kind != "persistent-state"), "{name}"); }
    }
}
