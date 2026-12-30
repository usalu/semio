use crate::text::*;
use protocol::{OpBinary, OpText};

#[semio_framework_async_macros::async_test]
async fn op_text_binary_roundtrip_law() {
    for mutation in demo_mutation_cases() {
        let printed = mutation.print_op();
        assert!(!printed.contains('\n'), "print_op must be one line, got {printed:?}");
        let parsed = <Din4108Mutation as OpText>::parse_op(&printed).unwrap_or_else(|e| panic!("parse_op({printed:?}) failed: {e}"));
        assert_eq!(parsed, mutation, "print_op/parse_op round-trip mismatch (printed {printed:?})");

        let encoded = mutation.encode_op().unwrap_or_else(|e| panic!("encode_op failed: {e}"));
        let decoded = <Din4108Mutation as OpBinary>::decode_op(&encoded).unwrap_or_else(|e| panic!("decode_op failed: {e}"));
        assert_eq!(decoded, mutation, "encode_op/decode_op round-trip mismatch");
    }
}

#[test]
fn every_demo_case_resolves_its_ids_and_is_accepted() {
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&demo_mutation_base(), demo_mutation_cases());
    assert!(failures.is_empty(), "{} demo case breach(es): {failures:#?}", failures.len());
}

#[test]
fn a_case_input_without_its_value_is_refused_and_null_removes_it() {
    for kind in ["ChangeCaseText", "ChangeCaseNumber"] {
        let error = decode_din4108_mutation_json(&format!(r#"{{"{kind}":{{"caseId":"case","key":"input"}}}}"#)).expect_err("the schema requires the value");
        assert!(error.contains("value"), "{kind}: {error}");
        assert!(decode_din4108_mutation_json(&format!(r#"{{"{kind}":{{"caseId":"case","key":"input","value":null}}}}"#)).is_ok(), "{kind}: null removes the input");
    }
}
