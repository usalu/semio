use crate::text::*;

#[semio_framework_async_macros::async_test]
async fn op_text_round_trips_insert_building() {
    semio_os_store_test_support::assert_op_line_round_trip(&demo_mutation_cases()[1]);
}

#[semio_framework_async_macros::async_test]
async fn every_variant_op_text_round_trips() {
    for mutation in demo_mutation_cases() {
        semio_os_store_test_support::assert_op_line_round_trip(&mutation);
    }
}

#[test]
fn a_case_input_without_its_value_is_refused_and_null_removes_it() {
    for kind in ["changeCaseText", "changeCaseNumber"] {
        let error = decode_en1998_mutation_json(&format!(r#"{{"mutation":"{kind}","caseId":"case","key":"input"}}"#)).expect_err("the schema requires the value");
        assert!(error.contains("value"), "{kind}: {error}");
        assert!(decode_en1998_mutation_json(&format!(r#"{{"mutation":"{kind}","caseId":"case","key":"input","value":null}}"#)).is_ok(), "{kind}: null removes the input");
    }
}
