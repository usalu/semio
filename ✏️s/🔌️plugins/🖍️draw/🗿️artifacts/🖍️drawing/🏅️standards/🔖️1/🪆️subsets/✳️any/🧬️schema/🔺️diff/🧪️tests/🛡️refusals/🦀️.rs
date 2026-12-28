//! 🛡️ A refused diff leaves the document exactly as it was, whichever check refuses it.
use super::*;

#[test]
fn a_refused_diff_leaves_the_document_untouched() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🛡️refusals/🔣️.json")).expect("refusal fixture");
    let base: DrawingSnapshot = serde_json::from_value(fixture["base"].clone()).expect("base document");
    for row in fixture["rows"].as_array().expect("rows") {
        let name = row["name"].as_str().expect("name");
        let diff: DrawingDiff = serde_json::from_value(row["diff"].clone()).expect(name);
        let mut document = base.clone();
        let error = protocol::apply_diff_cold_into(&diff, &mut document).expect_err(name);
        assert_eq!(error.code, row["code"].as_str().expect("code"), "{name}");
        assert_eq!(error.target, serde_json::from_value::<Vec<String>>(row["target"].clone()).expect("target"), "{name}");
        assert_eq!(serde_json::to_value(&document).expect("document"), serde_json::to_value(&base).expect("base"), "{name}: the refused diff changed the document");
    }
}
