use crate::text::*;
use protocol::OpBinary;

#[semio_framework_async_macros::async_test]
async fn every_demo_mutation_roundtrips_text_and_binary() {
    for mutation in demo_mutation_cases() {
        let text = <En1990Mutation as protocol::OpText>::print_op(&mutation);
        let decoded = <En1990Mutation as protocol::OpText>::parse_op(&text).expect("decode text");
        assert_eq!(decoded, mutation);
        let bin = mutation.encode_op().expect("encode bin");
        let decoded_bin = En1990Mutation::decode_op(&bin).expect("decode bin");
        assert_eq!(decoded_bin, mutation);
    }
}

#[test]
fn every_demo_case_resolves_its_ids_and_is_accepted() {
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&demo_mutation_base(), demo_mutation_cases());
    assert!(failures.is_empty(), "{} demo case breach(es): {failures:#?}", failures.len());
}

#[test]
fn a_case_input_without_its_value_is_refused_and_null_removes_it() {
    for kind in ["changeCaseText", "changeCaseNumber"] {
        let error = decode_en1990_mutation_json(&format!(r#"{{"mutation":"{kind}","caseId":"case","key":"input"}}"#)).expect_err("the schema requires the value");
        assert!(error.contains("value"), "{kind}: {error}");
        assert!(decode_en1990_mutation_json(&format!(r#"{{"mutation":"{kind}","caseId":"case","key":"input","value":null}}"#)).is_ok(), "{kind}: null removes the input");
    }
}
