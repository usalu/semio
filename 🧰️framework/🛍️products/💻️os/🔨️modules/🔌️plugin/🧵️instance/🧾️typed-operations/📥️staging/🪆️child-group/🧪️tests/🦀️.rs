//! 🧪️ Private child receiving grant conformance.
use super::{child_publication_receiving_quote, RetainedCloneGrant};

fn grant(value: &serde_json::Value) -> RetainedCloneGrant {
    let axis = |index: usize| value[index].as_u64().unwrap() as usize;
    RetainedCloneGrant {
        maximum_items: axis(0),
        maximum_copy_bytes: axis(1),
        maximum_capacity_bytes: axis(2),
        maximum_release_bytes: axis(3),
        maximum_depth: axis(4),
    }
}

#[test]
fn private_child_publication_respects_the_issued_receiving_grant() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let headroom = &case["headroom"];
        let (quote, work) = child_publication_receiving_quote(
            grant(&case["requested"]),
            grant(&case["live"]),
            (headroom[0].as_u64().unwrap() as usize, headroom[1].as_u64().unwrap() as usize,
             headroom[2].as_u64().unwrap()),
            case["fuel"].as_u64().unwrap(),
        );
        assert_eq!(quote, grant(&case["quote"]));
        assert_eq!(work, case["work"].as_u64().unwrap());
        assert_eq!(quote.restricted_by(grant(&case["issued"])), grant(&case["funded"]));
    }
}
