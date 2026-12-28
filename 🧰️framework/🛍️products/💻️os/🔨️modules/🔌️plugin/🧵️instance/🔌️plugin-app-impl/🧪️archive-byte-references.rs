use super::*;

#[test]
fn exact_query_only_and_bounded_dispatch() {
    let parse = |text| semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(archive_byte_reference_query(&parse(r#"{"part":"archive-byte-references-v1"}"#)));
    assert!(!archive_byte_reference_query(&parse(r#"{"part":"archive-byte-references-v1","other":1}"#)));
    let bytes = archive_byte_reference_dispatch(|name, payload, output, admit| {
        assert_eq!(name, "archive-byte-references-v1");
        assert!(payload.is_empty());
        assert!(admit(1));
        let answer = br#"{"version":1,"references":[]}"#;
        output[..answer.len()].copy_from_slice(answer);
        Some(answer.len())
    }).unwrap();
    assert_eq!(bytes, br#"{"version":1,"references":[]}"#);
    assert!(archive_byte_reference_dispatch(|_, _, _, _| None).is_none());
    assert!(archive_byte_reference_dispatch(|_, _, _, admit| { assert!(!admit(10_000_001)); Some(0) }).is_none());
}

#[test]
fn member_query_requires_only_its_exact_capability() {
    let parse = |text| semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(archive_member_reference_query(&parse(r#"{"part":"archive-byte-references-v2"}"#)));
    assert!(!archive_member_reference_query(&parse(r#"{"part":"archive-byte-references-v2","other":1}"#)));
    assert!(!archive_member_reference_query(&parse(r#"{"part":"archive-byte-references-v1"}"#)));
}
