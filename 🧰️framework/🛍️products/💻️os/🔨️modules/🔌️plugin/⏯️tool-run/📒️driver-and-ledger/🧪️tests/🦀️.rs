use super::cover_receipt;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};

#[test]
fn a_receipt_is_covered_by_the_widest_of_its_quote_and_its_posted_effects() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("receipt cover fixture");
    let axes = |value: &serde_json::Value| value.as_array().expect("axes").iter().map(|axis| axis.as_u64().expect("axis") as usize).collect::<Vec<_>>();
    let grant = |value: &serde_json::Value| {
        let axis = axes(value);
        RetainedCloneGrant { maximum_items: axis[0], maximum_copy_bytes: axis[1], maximum_capacity_bytes: axis[2], maximum_release_bytes: axis[3], maximum_depth: axis[4] }
    };
    let progress = |value: &serde_json::Value| {
        let axis = axes(value);
        RetainedCloneProgress { copied_items: axis[0], copied_bytes: axis[1], retained_capacity_bytes: axis[2], released_bytes: axis[3] }
    };
    for case in law["cases"].as_array().expect("cases") {
        let mut held = None;
        for receipt in case["receipts"].as_array().expect("receipts") {
            held = Some(cover_receipt(held, grant(&case["grant"]), progress(receipt)).expect("a receipt never loses its slot"));
        }
        let (covered, total) = held.expect("receipt");
        assert_eq!((covered, total), (grant(&case["covered"]["grant"]), progress(&case["covered"]["progress"])), "{}", case["name"]);
        assert!(total.fits(covered) && covered.maximum_depth > 0, "{}", case["name"]);
    }
}
