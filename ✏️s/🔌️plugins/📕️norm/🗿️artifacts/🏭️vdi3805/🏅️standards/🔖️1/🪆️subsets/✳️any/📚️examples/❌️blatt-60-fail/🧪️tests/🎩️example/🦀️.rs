#[semio_framework_async_macros::async_test]
async fn primary_asset_decodes_and_fails() {
    use semio_s_artifact_norm_vdi3805_inferences::evaluate;
    use semio_s_artifact_norm_vdi3805_io::text::snapshot::decode_vdi3805_dsl;
    let text = super::PRIMARY_TEXT;
    let decoded = decode_vdi3805_dsl(text).expect("blatt-60-fail dsl");
    assert_eq!(decoded.catalog.products[0].sheet.0, 60);
    let report = evaluate(&decoded);
    assert!(report.failing().any(|check| check.id == "vdi3805.1.structure.catalog-file-recordCount"), "blatt-60-fail: the header declares the wrong record count");
    for check in report.failing() {
        assert!(check.remedies.iter().any(|r| r.applicable), "fail {} needs applicable remedy", check.id);
    }
}
