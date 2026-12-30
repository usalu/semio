use semio_s_artifact_norm_din4108_inferences::evaluate;
use semio_s_artifact_norm_din4108_io::text::snapshot::{decode_din4108_dsl, decode_din4108_snapshot_json};

#[semio_framework_async_macros::async_test]
async fn demo_dsl_decodes_without_failure_and_waits_for_confirmed_norm_values() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let text = include_str!("../../../../🖼️assets/🎬️demo/🗣️.dsl.semio");
    let snap = decode_din4108_dsl(text).expect("demo dsl");
    let report = evaluate(&snap);
    assert_eq!(report.failing().map(|check| check.id.clone()).collect::<Vec<_>>(), Vec::<String>::new());
    assert!(report.checks.iter().any(|check| check.status == CheckStatus::UnverifiedBasis));
    assert!(!report.complies());
}

#[semio_framework_async_macros::async_test]
async fn inference_determinism_law() {
    use semio_s_artifact_norm_din4108_inferences::Din4108Inference;
    use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
    use protocol::Inference;
    let snapshot = Din4108Snapshot::default();
    assert_eq!(Din4108Inference::infer(&snapshot).expect("valid materialized inference fixture"), Din4108Inference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[semio_framework_async_macros::async_test]
async fn inference_default_law() {
    use semio_s_artifact_norm_din4108_inferences::Din4108Inference;
    use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
    use protocol::Inference;
    assert_eq!(Din4108Inference::infer(&Din4108Snapshot::default()).expect("valid materialized inference fixture"), Din4108Inference::default());
}

/// 🧫️ The browser route opens the demo and edits it the way the layer-thickness vector does, so that vector starts from the demo and turns the mould criterion of the wall from met, with an unconfirmed limit, to fail.
#[semio_framework_async_macros::async_test]
async fn the_layer_thickness_vector_starts_from_the_demo_and_fails_the_mould_criterion() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let demo = decode_din4108_dsl(include_str!("../../../../🖼️assets/🎬️demo/🗣️.dsl.semio")).expect("demo dsl");
    let before = decode_din4108_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📏️change-layer-thickness/✅apply/🔣️.before.json")).expect("before");
    let after = decode_din4108_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📏️change-layer-thickness/✅apply/🔣️.after.json")).expect("after");
    assert_eq!(before, demo);
    let status = |document: &semio_s_artifact_norm_din4108_model::Din4108Snapshot| evaluate(document).checks.iter().find(|check| check.id == "din4108-2.frsi.wall-north").map(|check| check.status.clone());
    assert_eq!((status(&before), status(&after)), (Some(CheckStatus::UnverifiedBasis), Some(CheckStatus::Fail)));
}
