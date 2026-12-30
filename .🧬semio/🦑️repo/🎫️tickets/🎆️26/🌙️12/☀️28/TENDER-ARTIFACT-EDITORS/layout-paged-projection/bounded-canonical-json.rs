use semio_framework_pack_json::{encode_bounded_canonical_json, from_json_str, JsonMemberPolicy};
use semio_framework_value::{DslValue, ValueRefusalKind};

#[test]
fn bounded_writer_matches_independent_json_and_rejects_truncation() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("bounded-canonical-json.json")).unwrap();
    let mut expected = contract["tree"].clone();
    expected["long"] = serde_json::Value::String(
        contract["longText"].as_str().unwrap().repeat(contract["repetitions"].as_u64().unwrap() as usize),
    );
    let typed: DslValue = from_json_str(&expected.to_string(), JsonMemberPolicy::Reject).unwrap();
    let mut previous = 0;
    let encoded = encode_bounded_canonical_json(&typed, 1024 * 1024, &mut |bytes| {
        assert!(bytes >= previous);
        previous = bytes;
        true
    }).unwrap();
    assert_eq!(previous, encoded.len());
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&encoded).unwrap(), expected);
    assert_eq!(
        encode_bounded_canonical_json(&typed, encoded.len(), &mut |_| true).unwrap(),
        encoded,
    );
    let size = encode_bounded_canonical_json(&typed, encoded.len() - 1, &mut |_| true).unwrap_err();
    assert_eq!(size.kind, ValueRefusalKind::OwnershipLimit);
    let canceled = encode_bounded_canonical_json(&typed, encoded.len(), &mut |bytes| bytes < 4096).unwrap_err();
    assert_eq!(canceled.kind, ValueRefusalKind::Canceled);
}
