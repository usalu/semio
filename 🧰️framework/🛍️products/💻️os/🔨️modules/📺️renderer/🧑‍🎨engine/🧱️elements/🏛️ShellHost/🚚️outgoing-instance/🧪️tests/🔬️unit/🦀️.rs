//! 🧪️ The outgoing instance against the shared cases.
use super::*;
use serde_json::Value;

fn event(value: &Value) -> Event {
    let key = || value["key"].as_str().unwrap().to_string();
    let at = value["at"].as_u64().unwrap_or(0);
    match value["kind"].as_str().unwrap() {
        "switchAway" => Event::SwitchAway { key: key(), at },
        "answered" => Event::Answered { key: key(), at, committing: value["committing"].as_u64().unwrap() },
        "idle" => Event::Idle { key: key(), at },
        "persisted" => Event::Persisted { key: key(), at },
        "persistFailed" => Event::PersistFailed { key: key(), at },
        "switchBack" => Event::SwitchBack { key: key() },
        "retry" => Event::Retry { key: key(), at },
        "discard" => Event::Discard { key: key(), at },
        "lockFree" => Event::LockFree { at },
        "destroyed" => Event::Destroyed { key: key() },
        _ => Event::Tick { at },
    }
}

fn name(value: impl std::fmt::Debug) -> String {
    let text = format!("{value:?}");
    text[..1].to_lowercase() + &text[1..]
}

#[test]
fn every_case_matches() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut state = Vec::new();
        for expected in row["steps"].as_array().unwrap() {
            let effects: Vec<String> = step(&mut state, event(&expected["event"])).into_iter().map(|(effect, key)| format!("{}:{key}", name(effect))).collect();
            assert_eq!(serde_json::json!(effects), expected["effects"], "{}", row["name"]);
            let phases: Vec<String> = state.iter().map(|entry| format!("{}:{}", entry.key, name(entry.phase))).collect();
            assert_eq!(serde_json::json!(phases), expected["phases"], "{}", row["name"]);
            assert_eq!(unsaved(&state), expected["unsaved"].as_bool().unwrap(), "{}", row["name"]);
        }
    }
}

#[test]
fn every_first_save_matches() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["firstSave"].as_array().unwrap() {
        for each in row["steps"].as_array().unwrap() {
            let taken = first_save_step(each["busy"].as_bool().unwrap(), each["cancelled"].as_bool().unwrap());
            assert_eq!(name(taken), each["expected"].as_str().unwrap(), "{}", row["name"]);
        }
    }
}

#[test]
fn every_leaving_case_matches() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["leaving"].as_array().unwrap() {
        let repeating = row["repeating"].as_bool().unwrap();
        let cancelled: Vec<&str> = row["operations"].as_array().unwrap().iter().filter(|each| cancelled_on_leaving(each["abandonable"].as_bool().unwrap(), repeating)).map(|each| each["name"].as_str().unwrap()).collect();
        assert_eq!(serde_json::json!(cancelled), row["cancelled"], "{}", row["name"]);
    }
}
