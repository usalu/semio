//! 🧪️ The memory fact of one origin against the TypeScript twin.

use super::memory_of;
use semio_framework_io_ordered_json::Json;

#[test]
fn the_memory_fact_of_every_mirror_is_byte_identical_to_the_typescript_twin() {
    let fixture = Json::parse(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    let cases = fixture.get("cases").expect("cases").as_array();
    assert!(cases.len() >= 4);
    for case in cases {
        let (origin, now) = (case.get("origin").and_then(Json::as_str).expect("origin"), case.get("nowMs").and_then(Json::as_f64).expect("now") as u64);
        let found = memory_of(origin, case.get("mirror").expect("mirror"), now);
        assert_eq!(found.pretty(), case.get("expected").expect("expected").pretty(), "{origin}");
    }
}
