//! 🧪️ The streamed list identity equals the identity of the same list's whole JSON text, written by `serde_json`.
use super::*;
use crate::io::binary::entity_identity::mint_edit_id;

#[test]
fn a_streamed_operation_list_commits_the_identity_of_its_whole_json() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut observer = |_| true;
    let mut control = NativeEncodeControl::new(1 << 20, &mut observer);
    for case in fixture["cases"].as_array().unwrap() {
        let forwards: Vec<Vec<String>> = serde_json::from_value(case["forwards"].clone()).unwrap();
        let (replica, sequence) = (case["replica"].as_u64().unwrap(), i32::try_from(case["sequence"].as_i64().unwrap()).unwrap());
        let whole = serde_json::to_string(&forwards).unwrap();
        let expected = (mint_edit_id(replica, sequence, whole.as_bytes(), &mut control).unwrap(), whole.len());
        assert_eq!(mint_list_edit_id(replica, sequence, &forwards, &mut control).unwrap(), expected, "{}", case["name"]);
    }
}
