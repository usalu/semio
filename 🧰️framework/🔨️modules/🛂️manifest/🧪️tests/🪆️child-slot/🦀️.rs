//! 🪆️ Child slot declarations decode from the same neutral rows the TypeScript catalog validator reads.

use super::*;

#[test]
fn child_slot_rows_round_trip_and_refuse_unknown_keys() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪆️child-slot.json")).unwrap();
    let decode = |row: &serde_json::Value| semio_framework_pack_json::from_json_str::<ChildSlotDeclaration>(&row.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject);
    let declared = decode(&corpus["row"]).unwrap();
    assert_eq!(serde_json::to_value(&declared).unwrap(), corpus["row"]);
    for refused in corpus["rejected"].as_array().unwrap() {
        let mut row = corpus["row"].clone();
        for (key, value) in refused["set"].as_object().unwrap() {
            row[key.as_str()] = value.clone();
        }
        assert_eq!(decode(&row).is_ok(), refused["decodes"].as_bool().unwrap(), "{}", refused["case"]);
    }
}
