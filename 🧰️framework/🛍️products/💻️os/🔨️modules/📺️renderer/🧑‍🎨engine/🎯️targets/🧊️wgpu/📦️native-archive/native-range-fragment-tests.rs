use super::*;

#[test]
fn source_fragment_is_bounded_and_stops_at_exact_end() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-fragment.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let n = |key: &str| row[key].as_u64().unwrap() as usize;
        assert_eq!(fragment_end(n("length"), n("offset"), n("maximum")), row["end"].as_u64().map(|n| n as usize));
    }
}
