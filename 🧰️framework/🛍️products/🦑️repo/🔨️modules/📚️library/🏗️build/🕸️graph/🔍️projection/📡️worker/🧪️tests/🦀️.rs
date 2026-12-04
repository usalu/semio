//! 🧪️ Native worker protocol and cancellation tests.

use super::{general_projection, json, Value};

#[test]
fn cancelled_projection_validation_preserves_the_terminal_status() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️.json")).unwrap();
    let source = json!({"operation":"catalogue","version":1,"subject":"targets","rows":fixture["catalogue"]["rows"]}).to_string();
    let polls = std::cell::Cell::new(0);
    let cancel = || { polls.set(polls.get() + 1); polls.get() >= 2 };
    assert_eq!(general_projection(&source, "catalogue", 1024, 75, &cancel), Some(130));
    assert!(polls.get() >= 2);
    assert_eq!(general_projection("{}", "catalogue", 1024, 75, &|| false), Some(2));
    assert_eq!(general_projection("{}", "catalogue", 1024, 75, &|| true), Some(130));
}
