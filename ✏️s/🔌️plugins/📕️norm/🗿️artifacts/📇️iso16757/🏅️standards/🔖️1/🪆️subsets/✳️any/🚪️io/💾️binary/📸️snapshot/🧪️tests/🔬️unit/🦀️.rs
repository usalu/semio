use crate::binary::snapshot::*;

#[test]
// 🪲️ Blocked on the same confirmed upstream `pack` crate bug as `architect/spine/rs/lib.rs`'s
// `sample_plugin_dsl_pack_equivalence` (see its comment there): `pack::value`'s self-describing
// `TableSoA` decoder (`decode_table_soa`, `pack/value/rs/lib.rs`) has no `RecordSpec` for a
// `#[dsl(table)]` row's nested non-primitive `Record` columns, so it can't backfill an `Option<T>`
// sub-field of that nested record (here: `Names.short_name`, `None` on many rows of this fixture's
// `#[dsl(table)]` catalogue tables — `ProductGroup`/`ProductClass`/`Product`/`Subject` etc. all
fn document_dsl_pack_equivalence_the_reference_fixture() {
    semio_os_store_test_support::assert_dsl_pack_equivalence(&Iso16757Snapshot::reference_fixture());
}

#[semio_framework_async_macros::async_test]
async fn pack_round_trips_the_reference_fixture() {
    let document = Iso16757Snapshot::reference_fixture();
    let bytes = encode(&document);
    assert_eq!(decode(&bytes).expect("decode"), document);
}

#[test]
fn type5_evidence_round_trips_native_snapshots() {
    use semio_s_artifact_norm_iso16757_model::part_1::{RecognitionAssessment, RecognitionResult, Type5Evidence, valid_type5_assessed_at};
    use pack::snapshot::ArtifactDsl;
    let mut document = Iso16757Snapshot::reference_fixture();
    let assessment = RecognitionAssessment { result: RecognitionResult::Recognized, assessed_class_id: "class-valve".into(), assessed_geometry_fingerprint: "sha256:v1:abc".into(), assessor: "reviewer".into(), assessed_at: "2024-02-29T12:34:56.123Z".into() };
    assert!(valid_type5_assessed_at(&assessment.assessed_at));
    for invalid in ["0000-01-01T00:00:00Z", "2026-12-22T23:59:60Z", "2023-02-29T00:00:00Z", "2024-02-29T24:00:00Z", "2024-01-01T00:00:00.Z", "2024-01-01T00:00:00+00:00"] { assert!(!valid_type5_assessed_at(invalid), "{invalid}"); }
    let product = &mut document.catalogue.products[0];
    product.type5 = Some(Type5Evidence { geometry_id: "geometry-product".into(), recognition: Some(assessment.clone()) });
    product.variants[0].type5 = Some(Type5Evidence { geometry_id: "geometry-variant".into(), recognition: Some(RecognitionAssessment { result: RecognitionResult::NotRecognized, ..assessment }) });
    let json = semio_framework_pack_json::to_json_string(&document);
    assert!(json.contains("\"recognized\"") && json.contains("\"notRecognized\""));
    let decoded: Iso16757Snapshot = semio_framework_pack_json::from_json_str(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json");
    assert_eq!(decoded, document);
    assert_eq!(decode(&encode(&document)).expect("binary"), document);
    let text = document.print_dsl();
    assert_eq!(Iso16757Snapshot::parse_dsl(&text).expect("text"), document);
}
