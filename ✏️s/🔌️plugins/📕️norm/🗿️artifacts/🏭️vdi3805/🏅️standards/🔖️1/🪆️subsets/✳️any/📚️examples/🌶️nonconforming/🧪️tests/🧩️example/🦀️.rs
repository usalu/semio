#[semio_framework_async_macros::async_test]
async fn primary_asset_is_nonempty() {
    let text = super::PRIMARY_TEXT;
    assert!(text.len() > 8);
}

#[semio_framework_async_macros::async_test]
async fn primary_asset_decodes_to_nonconforming_valve_dataset() {
    use semio_s_artifact_norm_vdi3805_io::text::snapshot::decode_vdi3805_dsl;
    use semio_s_artifact_norm_vdi3805_model::nonconforming_valve_dataset;
    let text = super::PRIMARY_TEXT;
    let decoded = decode_vdi3805_dsl(text).expect("nonconforming dsl");
    assert_eq!(decoded, nonconforming_valve_dataset());
}

#[semio_framework_async_macros::async_test]
async fn inference_determinism_law() {
    use semio_s_artifact_norm_vdi3805_inferences::Vdi3805Inference;
    use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;
    use protocol::Inference;
    let snapshot = Vdi3805Snapshot::default();
    assert_eq!(Vdi3805Inference::infer(&snapshot).expect("valid materialized inference fixture"), Vdi3805Inference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[semio_framework_async_macros::async_test]
async fn inference_default_law() {
    use semio_s_artifact_norm_vdi3805_inferences::Vdi3805Inference;
    use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;
    use protocol::Inference;
    assert_eq!(Vdi3805Inference::infer(&Vdi3805Snapshot::default()).expect("valid materialized inference fixture"), Vdi3805Inference::default());
}

#[semio_framework_async_macros::async_test]
async fn primary_asset_fails_named_checks_with_remedies() {
    use semio_s_artifact_norm_vdi3805_inferences::evaluate;
    use semio_s_artifact_norm_vdi3805_io::text::snapshot::decode_vdi3805_dsl;
    let report = evaluate(&decode_vdi3805_dsl(super::PRIMARY_TEXT).expect("nonconforming dsl"));
    let fails: Vec<_> = report.failing().collect();
    for fail in &fails {
        assert!(!fail.remedies.is_empty(), "fail {} must carry a remedy", fail.id);
    }
    let ids: Vec<&str> = fails.iter().map(|check| check.id.as_str()).collect();
    assert_eq!(ids, ["vdi3805.1.structure.catalog-file-recordCount", "vdi3805.1.structure.catalog-products-0-configuration-geometryRef", "vdi3805.2.authority.VLV-50-001", "vdi3805.12.historical.HIST-12"]);
    for id in ["vdi3805.2.dn.VLV-50-001", "vdi3805.2.kvs.VLV-50-001"] {
        let check = report.checks.iter().find(|check| check.id == id).expect("row");
        assert!(check.status == semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis && check.utilization > 1.0 && !check.remedies.is_empty(), "{id} shows the exceeded limit and stays open");
    }
}
