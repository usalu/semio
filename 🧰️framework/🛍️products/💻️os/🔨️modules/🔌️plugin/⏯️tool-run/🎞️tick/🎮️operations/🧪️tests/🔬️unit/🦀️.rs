//! 🧪️ A finalization whose rows are gone is refused instead of indexing an empty list.

use super::*;

#[test]
fn a_missing_row_is_a_refusal() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️retained-rows.json")).expect("fixture parses");
    for case in fixture["cases"].as_array().expect("cases") {
        let rows: Vec<u64> = case["rows"].as_array().expect("rows").iter().map(|row| row.as_u64().expect("row")).collect();
        let found = retained_row(rows.get(case["index"].as_u64().expect("index") as usize));
        assert_eq!(found.as_ref().ok().map(|row| **row), case["row"].as_u64(), "{}", case["name"]);
    }
}
