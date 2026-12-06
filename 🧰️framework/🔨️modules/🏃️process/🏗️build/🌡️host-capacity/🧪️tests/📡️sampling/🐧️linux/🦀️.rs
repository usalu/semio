use super::memory_bounds;
use serde_json::Value;

#[test]
fn hierarchical_bounds_match_sqlite_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["effective"].as_array().unwrap() {
        let levels = row["levels"].as_array().unwrap().iter().map(|level| {
            let bytes = |field: &str| level[field].as_str()?.trim().parse::<u64>().ok();
            (bytes("maximum"), bytes("current"))
        });
        assert_eq!(memory_bounds(levels), (row["expect"]["limit"].as_u64(), row["expect"]["room"].as_u64()), "{}", row["name"]);
    }
}
