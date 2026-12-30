//! 🔎️ Laws for borrowing a child's original local materialization.

use super::*;

#[test]
fn typed_borrow_lends_the_same_owner_without_adding_a_lease() {
    for line in include_str!("🔣️.csv").lines().skip(1) {
        let row: Vec<_> = line.split(',').collect();
        let owner = Arc::new(73_u32);
        let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: "child".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "fixture".into(), standard: "1".into(), subset: "any".into() } };
        let mut child = ArtifactChild::<()>::new("child".into(), target);
        if row[0] != "absent" { child.set_local_owner(Arc::clone(&owner)); }
        assert_eq!(Arc::strong_count(&owner), row[2].parse::<usize>().unwrap(), "{line}");
        let value = match row[0] {
            "absent" | "matched" => child.local_owner_ref::<u32>().map(|value| {
                assert!(std::ptr::eq(value, owner.as_ref()), "{line}");
                *value
            }),
            "wrong_type" => child.local_owner_ref::<String>().map(|_| 0),
            _ => panic!("invalid fixture"),
        };
        assert_eq!(value, (row[1] == "value").then_some(73), "{line}");
        assert_eq!(Arc::strong_count(&owner), row[3].parse::<usize>().unwrap(), "{line}");
        drop(child);
        assert_eq!(Arc::strong_count(&owner), 1, "{line}");
    }
}
