//! 🪟️ Picker work follows the successful visible rows, even after rapid scrolling.
use super::*;

#[test]
fn picker_requests_follow_the_current_projection() {
    let rules: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut previews = PickerPreviews::default();
    for rule in rules.as_array().unwrap() {
        if let Some(done) = rule["settle"].as_u64() { previews.settle(done as usize); }
        let visible = PickerInterest::default();
        for row in rule["visible"].as_array().unwrap() { visible.insert(row.as_u64().unwrap() as usize); }
        previews.set_interest(visible);
        assert_eq!(previews.next(), rule["next"].as_u64().map(|id| id as usize));
        assert_eq!(previews.take_retry(), rule["retry"].as_bool().unwrap());
    }
}
