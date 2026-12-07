//! 🧪️ Neutral UTF-16 inputs pin exact text wire and refusal behavior.
use super::write_text;

#[test]
fn clipboard_wire_preserves_absence_unicode_and_bounded_refusals() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows {
        let units: Option<Vec<u16>> = serde_json::from_value(row["units"].clone()).unwrap();
        let expected: Option<Vec<u8>> = serde_json::from_value(row["wire"].clone()).unwrap();
        let mut wire = Vec::new();
        let result = write_text(&mut wire, units.as_deref(), row["limit"].as_u64().unwrap() as usize);
        match expected {
            Some(expected) => { result.unwrap(); assert_eq!(wire, expected); }
            None => { assert!(result.is_err()); assert!(wire.is_empty()); }
        }
    }
}
