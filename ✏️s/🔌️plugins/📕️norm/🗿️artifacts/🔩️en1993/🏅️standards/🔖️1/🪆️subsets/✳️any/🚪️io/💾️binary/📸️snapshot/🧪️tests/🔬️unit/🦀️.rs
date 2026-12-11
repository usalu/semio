use crate::binary::snapshot::*;

#[semio_framework_async_macros::async_test]
async fn document_pack_round_trips_and_agrees_with_dsl() {
    let document = En1993Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    semio_os_store_test_support::assert_dsl_pack_equivalence(&document);
    let bytes = encode(&document);
    assert_eq!(decode(&bytes).expect("decode"), document);
}

#[semio_framework_async_macros::async_test]
async fn case_inputs_survive_text_and_binary_round_trip() {
    let mut document = En1993Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    document.cases.push(semio_s_artifact_norm_en1993_model::CaseRow {
        id: "case-1".into(), label_en: "Steel check".into(), label_de: "Stahlnachweis".into(), entry_id: "M-01".into(),
        numbers: vec![semio_s_artifact_norm_en1993_model::CaseNumber { id: "fy".into(), value: 355.0 }],
        texts: vec![semio_s_artifact_norm_en1993_model::CaseText { id: "grade".into(), value: "S355".into() }],
    });
    semio_os_store_test_support::assert_dsl_pack_equivalence(&document);
    assert_eq!(decode(&encode(&document)).expect("decode"), document);
}
