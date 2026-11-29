use crate::text::snapshot::*;
use semio_s_plugin_norm_compliance::AnnexChoice;

#[semio_framework_async_macros::async_test]
async fn document_dsl_round_trips() {
    semio_os_store_test_support::assert_dsl_round_trip(&En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
}

#[semio_framework_async_macros::async_test]
async fn dsl_round_trip_agrees_with_print_parse_wrappers() {
    let document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let printed = print_dsl(&document);
    assert_eq!(parse_dsl(&printed).expect("parse printed document"), document);
}

#[semio_framework_async_macros::async_test]
async fn default_snapshot_is_de_building() {
    let document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_eq!(document.annex, AnnexChoice::De);
    assert_eq!(document.structure_kind, semio_s_artifact_norm_en1994_model::StructureKind::Building);
    assert!(!document.beams.is_empty());
}
