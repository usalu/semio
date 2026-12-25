//! 🧪️ Plays the shared vectors of the history retry.
//! @see ./🧫️fixtures/🔣️.json

use super::*;

#[test]
fn the_history_retry_follows_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut row: Option<HistoryRetry> = None;
        for step in case["steps"].as_array().unwrap() {
            let now = step["atMs"].as_u64().unwrap();
            let due = history_due(row.as_ref(), now);
            assert_eq!(due, step["due"].as_bool().unwrap(), "{}: {step}", case["name"]);
            if due { row = if step["answered"].as_bool().unwrap() { None } else { Some(history_failed(row.as_ref(), now)) }; }
            let expected = step["row"].as_object().map(|each| HistoryRetry { attempts: each["attempts"].as_u64().unwrap(), since_ms: each["sinceMs"].as_u64().unwrap(), next_ms: each["nextMs"].as_u64().unwrap() });
            assert_eq!(row, expected, "{}: {step}", case["name"]);
            assert_eq!(row.as_ref().is_some_and(history_reported), step["reported"].as_bool().unwrap(), "{}: {step}", case["name"]);
        }
    }
}
