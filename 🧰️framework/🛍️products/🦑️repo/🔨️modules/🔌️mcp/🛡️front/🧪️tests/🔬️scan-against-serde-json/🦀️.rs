//! 🔬️ The top-level scanner must project the same members as serde_json, the third-party reference, for every vector of the shared fixture.

use semio_framework_repo_mcp_front::scan::{array_len, classify, decode_string, members, quote, Kind};
use serde_json::Value;

const VECTORS: &str = include_str!("../🧫️fixtures/🔬️scan-vectors.json");

#[test]
fn members_and_classification_match_serde_json() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    for row in vectors["lines"].as_array().unwrap() {
        let line = row["line"].as_str().unwrap();
        let reference: Result<Value, _> = serde_json::from_str(line);
        let ours = members(line);
        match reference {
            Ok(Value::Object(object)) => {
                let found = ours.unwrap_or_else(|| panic!("scanner rejected {line}"));
                assert_eq!(found.len(), object.len(), "{line}");
                for (key, raw) in found {
                    let reparsed: Value = serde_json::from_str(raw).unwrap_or_else(|_| panic!("span {raw} of {line}"));
                    assert_eq!(&reparsed, object.get(key).unwrap(), "{line} member {key}");
                }
            }
            _ => assert!(ours.is_none(), "scanner accepted {line}"),
        }
        let expected = row["kind"].as_str().unwrap();
        let kind = match classify(line).kind { Kind::Request => "request", Kind::Notification => "notification", Kind::Response => "response", Kind::Invalid => "invalid" };
        assert_eq!(kind, expected, "{line}");
    }
}

#[test]
fn string_decoding_and_quoting_match_serde_json() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    for row in vectors["strings"].as_array().unwrap() {
        let raw = row.as_str().unwrap();
        let reference: String = serde_json::from_str(raw).unwrap();
        assert_eq!(decode_string(raw).as_deref(), Some(reference.as_str()), "{raw}");
        assert_eq!(serde_json::from_str::<String>(&quote(&reference)).unwrap(), reference);
    }
}

#[test]
fn array_length_matches_serde_json() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    for row in vectors["arrays"].as_array().unwrap() {
        let raw = row.as_str().unwrap();
        let reference: Vec<Value> = serde_json::from_str(raw).unwrap();
        assert_eq!(array_len(raw), Some(reference.len()), "{raw}");
    }
}
