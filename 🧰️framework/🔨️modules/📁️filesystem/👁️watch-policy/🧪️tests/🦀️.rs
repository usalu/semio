//! 🧪️ The language-agnostic fixture and the inline contract of the watch policy, run in Rust; the TypeScript twin and the Python oracle read the same fixture.
//! @see ./🧫️fixtures/🔣️.json

use crate::{backlog_report, classify_path, policy, tool_output_findings, Activity, Admit, ChurnGate};
use serde_json::{json, Value};
use std::{cell::Cell, rc::Rc};

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture") }

fn clocked(coalesce: Option<Value>) -> (Rc<Cell<u64>>, ChurnGate) {
    let clock = Rc::new(Cell::new(0));
    let reader = clock.clone();
    (clock, match coalesce { Some(value) => ChurnGate::with(move || reader.get(), value), None => ChurnGate::new(move || reader.get()) })
}

fn answer(admit: Admit) -> &'static str { if admit == Admit::Hold { "hold" } else { "publish" } }

#[test]
fn every_vector_class_matches() {
    for row in fixture()["classes"].as_array().unwrap() { assert_eq!(classify_path(row["path"].as_str().unwrap()), row["class"].as_str().unwrap(), "{}", row["path"]); }
}

#[test]
fn backlog_vectors_match() {
    for row in fixture()["backlog"].as_array().unwrap() {
        let behind: Vec<(String, u64)> = row["behind"].as_array().unwrap().iter().map(|item| (item["origin"].as_str().unwrap().to_owned(), item["events"].as_u64().unwrap())).collect();
        let tail: Vec<String> = row["tail"].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect();
        let (over, top) = backlog_report(&behind, &tail);
        let over: Vec<Value> = over.iter().map(|item| json!({"origin": item.origin, "events": item.events, "bound": item.bound})).collect();
        let top: Vec<Value> = top.iter().map(|item| json!({"source": item.source, "events": item.events, "share": item.share})).collect();
        assert_eq!(Value::Array(over), row["over"], "{}", row["name"]);
        assert_eq!(Value::Array(top), row["top"], "{}", row["name"]);
    }
}

#[test]
fn tool_output_vectors_match() {
    for row in fixture()["toolOutput"].as_array().unwrap() {
        let rows: Vec<Activity> = row["rows"].as_array().unwrap().iter().map(|item| Activity { path: item["path"].as_str().unwrap().to_owned(), bytes: item["bytes"].as_u64().unwrap(), rewrites: item["rewrites"].as_u64().unwrap() }).collect();
        let listed: Vec<String> = tool_output_findings(&rows).into_iter().map(|item| item.path).collect();
        let expected: Vec<String> = row["listed"].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect();
        assert_eq!(listed, expected, "{}", row["name"]);
    }
}

#[test]
fn churn_vectors_match() {
    let (clock, mut gate) = clocked(None);
    let steps = fixture()["churn"]["steps"].as_array().unwrap().clone();
    for step in &steps {
        clock.set(step["at"].as_u64().unwrap());
        let got = answer(gate.admit(step["path"].as_str().unwrap(), step["stamp"].as_str().unwrap(), step["bytes"].as_u64().unwrap_or(0)));
        assert_eq!(got, step["expect"].as_str().unwrap(), "{} {} {}", step["at"], step["path"], step["stamp"]);
    }
}

#[test]
fn exempt_classes_never_hold_and_others_hold_the_fifth_change() {
    let (clock, mut gate) = clocked(None);
    let mut holds = |path: &str| (0..8).filter(|index| { clock.set(*index); gate.admit(path, &index.to_string(), 0) == Admit::Hold }).count();
    assert_eq!(holds("✏️s/a.ts"), 4);
    assert_eq!(holds(".git/objects/aa/1"), 0);
    assert_eq!(holds(".cache/f/index/x"), 0);
}

#[test]
fn a_held_path_ships_when_quiet_for_the_declared_time() {
    let (clock, mut gate) = clocked(None);
    let quiet = policy()["coalesce"]["quietMilliseconds"].as_u64().unwrap();
    for index in 0..5u64 { clock.set(index); gate.admit("✏️s/b.ts", &index.to_string(), 0); }
    clock.set(4 + quiet - 1);
    assert_eq!(gate.admit("✏️s/b.ts", "4", 0), Admit::Hold);
    clock.set(4 + quiet);
    assert_eq!(gate.admit("✏️s/b.ts", "4", 0), Admit::Publish);
}

#[test]
fn free_changes_fall_with_the_size_of_the_file() {
    let coalesce = &policy()["coalesce"];
    let (free, budget) = (coalesce["freeChanges"].as_u64().unwrap(), coalesce["windowByteBudget"].as_u64().unwrap());
    let shipped = |bytes: u64| { let (clock, mut gate) = clocked(None); (0..12u64).filter(|index| { clock.set(*index); gate.admit(&format!("✏️s/size-{bytes}.log"), &index.to_string(), bytes) == Admit::Publish }).count() as u64 };
    assert_eq!(shipped(1), free);
    assert_eq!(shipped(budget / 2), 2);
    assert_eq!(shipped(budget), 1);
    assert_eq!(shipped(100 * budget), coalesce["minimumFreeChanges"].as_u64().unwrap());
}

#[test]
fn the_byte_window_holds_a_second_large_publish_until_it_ends() {
    let coalesce = &policy()["coalesce"];
    let (window, budget) = (coalesce["byteWindowMilliseconds"].as_u64().unwrap(), coalesce["byteWindowBudget"].as_u64().unwrap());
    let (clock, mut gate) = clocked(None);
    let size = budget / 2 + 1;
    assert_eq!(gate.admit("✏️s/burst.log", "a", size), Admit::Publish);
    clock.set(1);
    assert_eq!(gate.admit("✏️s/burst.log", "b", size), Admit::Hold);
    clock.set(window - 1);
    assert_eq!(gate.admit("✏️s/burst.log", "b", size), Admit::Hold);
    clock.set(window);
    assert_eq!(gate.admit("✏️s/burst.log", "b", size), Admit::Publish);
    clock.set(window + 1);
    assert_eq!(gate.admit("✏️s/burst.log", "c", size), Admit::Hold);
}

#[test]
fn a_retry_of_the_same_state_counts_nothing_and_the_table_stays_bounded() {
    let (clock, mut gate) = clocked(None);
    for index in 0..20 { clock.set(index); assert_eq!(gate.admit("✏️s/c.ts", "same", 0), Admit::Publish); }
    clock.set(10 * policy()["coalesce"]["windowMilliseconds"].as_u64().unwrap());
    for index in 0..4 { assert_eq!(gate.admit("✏️s/c.ts", &format!("n{index}"), 0), Admit::Publish); }
    let mut small = policy()["coalesce"].clone();
    small["retainedPaths"] = json!(10);
    let (_clock, mut gate) = clocked(Some(small));
    for index in 0..4 { gate.admit("✏️s/idle.ts", &format!("i{index}"), 0); }
    for index in 0..=4 { gate.admit("✏️s/busy.ts", &format!("b{index}"), 0); }
    for index in 0..30 { gate.admit(&format!("✏️s/f{index}.ts"), "a", 0); }
    assert_eq!(gate.admit("✏️s/idle.ts", "i-next", 0), Admit::Publish);
    assert_eq!(gate.admit("✏️s/busy.ts", "b-next", 0), Admit::Hold);
}

#[test]
fn the_python_oracle_agrees() {
    let oracle = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧪️tests/🐍️.py");
    let Ok(run) = std::process::Command::new("python3").args(["-I", oracle]).output() else { return };
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout));
}
