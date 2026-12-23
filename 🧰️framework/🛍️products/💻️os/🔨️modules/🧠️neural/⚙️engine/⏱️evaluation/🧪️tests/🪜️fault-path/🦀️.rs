//! 🪜️ The shared fault bounds, checked on built chains: however deep a recursion fails, the fault stays shallow and counts what it left out.

use super::*;
use serde_json::Value as Json;

fn chain(fault: &Dictionary) -> Vec<(String, String)> {
    let text = |level: &Dictionary, key: &str| level.get(key).and_then(Value::as_atom).and_then(Atom::as_str).unwrap_or_default().to_string();
    std::iter::successors(Some(fault), |level| level.get("cause").and_then(Value::as_dictionary)).map(|level| (text(level, "code"), text(level, "count"))).collect()
}

#[test]
fn faults_and_messages_stay_bounded_at_any_nesting() {
    let fixture: Json = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    assert_eq!(fixture["kept"], FAULT_LEVELS_KEPT);
    assert_eq!(fixture["bytes"], MESSAGE_BYTES_KEPT);
    for nesting in fixture["nestings"].as_array().unwrap().iter().map(|nesting| nesting.as_u64().unwrap()) {
        let mut built = fault("item", &[("index", "0")]);
        for _ in 1..nesting {
            built = bounded_fault(fault("item", &[("index", "0")]).insert("cause", Value::Dictionary(built)));
        }
        let levels = chain(&built);
        assert!(levels.len() <= 2 * FAULT_LEVELS_KEPT + 1, "{nesting}");
        let counted: u64 = levels.iter().map(|(code, count)| if code == "omitted" { count.parse().unwrap() } else { 1 }).sum();
        assert_eq!(counted, nesting);
        built.retire_cold();
    }
    for row in fixture["messages"].as_array().unwrap() {
        let text = row[0].as_str().unwrap().repeat(row[1].as_u64().unwrap() as usize);
        let cut = bounded_message(text.clone());
        assert!(cut.len() <= 2 * MESSAGE_BYTES_KEPT + " … ".len());
        assert!(text.starts_with(cut.split(" … ").next().unwrap()) && text.ends_with(cut.split(" … ").last().unwrap()));
    }
}
