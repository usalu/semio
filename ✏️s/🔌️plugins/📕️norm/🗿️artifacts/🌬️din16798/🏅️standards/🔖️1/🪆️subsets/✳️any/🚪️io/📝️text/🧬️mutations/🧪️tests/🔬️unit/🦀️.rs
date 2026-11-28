use crate::text::*;

#[semio_framework_async_macros::async_test]
async fn op_text_round_trips_change_annex() {
    let m = demo_mutation_cases().into_iter().next().expect("cases");
    semio_os_store_test_support::assert_op_line_round_trip(&m);
}

#[semio_framework_async_macros::async_test]
async fn every_variant_op_text_round_trips() {
    for mutation in demo_mutation_cases() {
        semio_os_store_test_support::assert_op_line_round_trip(&mutation);
    }
}

#[test]
fn every_demo_case_resolves_its_ids_and_is_accepted() {
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&demo_mutation_base(), demo_mutation_cases());
    assert!(failures.is_empty(), "{} demo case breach(es): {failures:#?}", failures.len());
}
