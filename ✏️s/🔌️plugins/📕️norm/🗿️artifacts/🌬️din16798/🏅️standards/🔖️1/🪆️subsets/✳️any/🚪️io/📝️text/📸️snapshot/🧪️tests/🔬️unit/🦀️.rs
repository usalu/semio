use crate::snapshot::*;

#[semio_framework_async_macros::async_test]
async fn document_dsl_round_trips() {
    semio_os_store_test_support::assert_dsl_round_trip(&Din16798Snapshot::default());
}

#[semio_framework_async_macros::async_test]
async fn bundled_example_fixture_parses_and_round_trips() {
    let document = parse_dsl(DEFAULT_EXAMPLE_TEXT).expect("parse bundled example");
    semio_os_store_test_support::assert_dsl_round_trip(&document);
}

#[semio_framework_async_macros::async_test]
async fn inspection_evidence_dsl_round_trips() {
    let mut document = Din16798Snapshot::default();
    document.vent_systems[0].inspection_evidence = Some(semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence { original_documents: semio_s_artifact_norm_din16798_model::OriginalDocumentsState::Reviewed, subsequent_alterations: semio_s_artifact_norm_din16798_model::SubsequentAlterationsState::NoneAvailable, original_documents_basis: "drawings".into(), subsequent_alterations_basis: "archive search".into(), design_documentation: "design".into(), system_characteristics: "system".into(), operations_and_maintenance: "log".into(), visual_survey: "survey".into(), inspection_report: "report".into(), recommendations: "recommendations".into(), ..Default::default() });
    semio_os_store_test_support::assert_dsl_round_trip(&document);
}

#[semio_framework_async_macros::async_test]
async fn seasonal_operation_choice_survives_dsl() {
    for mode in ["fixed_hvac_seasonal_operating", "fixed_hvac_personal_fan"] {
        let mut document = Din16798Snapshot::default();
        document.zones[0].comfort_model = mode.into();
        semio_os_store_test_support::assert_dsl_round_trip(&document);
    }
}
