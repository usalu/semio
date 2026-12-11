use crate::text::*;
use protocol::{OpBinary, OpText};

#[semio_framework_async_macros::async_test]
async fn op_text_binary_roundtrip_law() {
    for mutation in demo_mutation_cases() {
        let printed = mutation.print_op();
        assert!(!printed.contains('\n'), "print_op must be one line, got {printed:?}");
        let parsed = <Iso16757Mutation as OpText>::parse_op(&printed).unwrap_or_else(|e| panic!("parse_op({printed:?}) failed: {e}"));
        assert_eq!(parsed, mutation, "print_op/parse_op round-trip mismatch (printed {printed:?})");

        let encoded = mutation.encode_op().unwrap_or_else(|e| panic!("encode_op failed: {e}"));
        let decoded = <Iso16757Mutation as OpBinary>::decode_op(&encoded).unwrap_or_else(|e| panic!("decode_op failed: {e}"));
        assert_eq!(decoded, mutation, "encode_op/decode_op round-trip mismatch");
    }
}

#[test]
fn type5_evidence_and_clear_roundtrip_through_both_codecs() {
    use semio_s_artifact_norm_iso16757_mut_products::set_product_type5_evidence::mutation::SetProductType5Evidence;
    use semio_s_artifact_norm_iso16757_model::part_1::Type5Evidence;
    for evidence in [None, Some(Type5Evidence { geometry_id: "geometry with spaces".into(), recognition: None })] {
        let mutation = Iso16757Mutation::SetProductType5Evidence(SetProductType5Evidence { product_id: "product".into(), variant_id: Some("variant".into()), new_evidence: evidence });
        assert_eq!(Iso16757Mutation::parse_op(&mutation.print_op()).unwrap(), mutation);
        assert_eq!(Iso16757Mutation::decode_op(&mutation.encode_op().unwrap()).unwrap(), mutation);
    }
}

#[test]
fn every_demo_case_resolves_its_ids_and_is_accepted() {
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&demo_mutation_base(), demo_mutation_cases());
    assert!(failures.is_empty(), "{} demo case breach(es): {failures:#?}", failures.len());
}
