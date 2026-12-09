//! 🧪️ The Warden mirror schema as the fleet reader compiles it: per-subject rows are admitted, closed and carried by the memory fact.

use super::{project, MIRROR};
use serde_json::{json, Value};

fn state() -> Value {
    serde_json::from_str::<Value>(include_str!("🔣️.json")).expect("fixture")["state"].clone()
}

fn with_top(rows: Value) -> String {
    let mut value = state();
    value["subjects"]["top"] = rows;
    value.to_string()
}

#[test]
fn per_subject_rows_are_part_of_the_closed_mirror() {
    let schema = MIRROR.as_ref().expect("schema");
    let row = json!({"pid":22496,"kind":"bun-eval","owner":"bun loader","elapsedSeconds":7184,"megabytes":3700,"cpuSeconds":2514.25});
    assert!(schema.validate_json(&state().to_string()).is_ok());
    assert!(schema.validate_json(&with_top(json!([row]))).is_ok());
    assert!(schema.validate_json(&with_top(json!([{"pid":1,"kind":"x","elapsedSeconds":0,"megabytes":0}]))).is_ok());
    assert!(schema.validate_json(&with_top(json!([{"pid":1,"kind":"x","elapsedSeconds":0,"megabytes":0,"command":"x"}]))).is_err(), "a row is closed");
    assert!(schema.validate_json(&with_top(json!([{"pid":1,"kind":"x","elapsedSeconds":0}]))).is_err(), "a row names its footprint");
    assert!(schema.validate_json(&with_top(Value::Array((1..=9).map(|pid| json!({"pid":pid,"kind":"x","elapsedSeconds":0,"megabytes":0})).collect()))).is_err(), "at most eight rows");
}

#[test]
fn the_projection_of_a_mirror_with_rows_keeps_the_closed_memory_fact() {
    let mut mirror = state();
    mirror["subjects"]["top"] = json!([{"pid":22496,"kind":"bun-eval","elapsedSeconds":7184,"megabytes":3700}]);
    let fact = project("g1-m08", 1_793_000_000_000, &mirror);
    assert_eq!(fact["subjects"], mirror["subjects"]["count"]);
    assert_eq!(fact["subjectMegabytes"], mirror["subjects"]["megabytes"]);
    assert!(fact.get("top").is_none());
}
