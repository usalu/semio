use super::*;
use serde_json::json;

fn row(id: &str, owner: &str, bytes: u64, phase: &str) -> Allocation { Allocation { funding: None, child: None, id: id.to_owned(), owner: owner.to_owned(), kind: "artifact-publication".to_owned(), bytes, phase: phase.to_owned() } }

fn quote(owner: &str, expected: Option<&str>) -> Request { Request { version: 1, owner: owner.to_owned(), kind: "artifact-publication".to_owned(), bytes: 10, expected_allocation: expected.map(str::to_owned) } }

#[test]
fn the_quote_is_closed_and_bounded_like_its_schema() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../🔣️schema.json")).unwrap();
    assert_eq!((schema["properties"]["owner"]["maxLength"].as_u64(), schema["properties"]["bytes"]["maximum"].as_u64()), (Some(256), Some(9_007_199_254_740_991)));
    assert!(read(&json!({"version": 1, "owner": "o", "kind": "artifact-publication", "bytes": 1})).is_ok());
    for bad in [json!({"version": 2, "owner": "o", "kind": "artifact-publication", "bytes": 1}), json!({"version": 1, "owner": "", "kind": "artifact-publication", "bytes": 1}), json!({"version": 1, "owner": "o", "kind": "other", "bytes": 1}), json!({"version": 1, "owner": "o", "kind": "artifact-publication", "bytes": 0}), json!({"version": 1, "owner": "o", "kind": "artifact-publication", "bytes": 1, "extra": 1}), json!({"version": 1, "owner": "o".repeat(257), "kind": "artifact-publication", "bytes": 1})] {
        assert_eq!(read(&bad).unwrap_err(), "storage.closed-native-storage-owner-quote-required", "{bad}");
    }
}

#[test]
fn only_one_agreeing_owner_allocation_is_selected() {
    let held = [row("a", "o", 10, "committed"), row("b", "p", 3, "reserved")];
    assert_eq!(allocation(&held, &quote("o", None)).unwrap().map(|row| row.id.as_str()), Some("a"));
    assert_eq!(allocation(&held, &quote("o", Some("a"))).unwrap().map(|row| row.id.as_str()), Some("a"));
    assert!(allocation(&held, &quote("none", None)).unwrap().is_none());
    assert!(allocation(&held, &quote("none", Some("a"))).unwrap_err().contains("disagrees"));
    assert!(allocation(&held, &quote("o", Some("z"))).unwrap_err().contains("disagrees"));
    assert!(allocation(&[row("a", "o", 11, "committed")], &quote("o", None)).unwrap_err().contains("disagrees"));
    assert!(allocation(&[row("a", "o", 10, "retiring")], &quote("o", None)).unwrap_err().contains("disagrees"));
    assert!(allocation(&[row("a", "o", 10, "committed"), row("b", "o", 10, "committed")], &quote("o", None)).unwrap_err().contains("ambiguous"));
}
