//! 📏️ What one batch carries counts forward operations (fixture `🔣️.json`).

use super::ArtifactStoreOneItemFootprint;

#[test]
fn a_shared_edit_is_charged_for_its_operations() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("shared edit limit fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let mut total = 0;
        let refused = case["rows"].as_array().expect("rows").iter().any(|row| {
            let bytes = usize::try_from(row[0].as_u64().expect("bytes")).expect("usize");
            (0..row[1].as_u64().expect("count")).any(|_| ArtifactStoreOneItemFootprint::charge_shared(&mut total, bytes).is_err())
        });
        assert_eq!(refused, case["refused"] == true, "{}", case["name"]);
    }
}
