//! 🔗️ Every EN 1998 demo case references rows of its demo document and is accepted as a real change.

#[test]
fn every_demo_case_resolves_its_ids_and_is_accepted() {
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&crate::demo_mutation_base(), crate::demo_mutation_cases());
    assert!(failures.is_empty(), "{} demo case breach(es): {failures:#?}", failures.len());
}
