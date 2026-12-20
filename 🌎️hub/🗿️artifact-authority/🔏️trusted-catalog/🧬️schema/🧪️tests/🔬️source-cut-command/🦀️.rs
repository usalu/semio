//! 🧪️ A present source-cut claim must be a string, never null.
use semio_hub_trusted_catalog_contract::schema::TrustedCatalogPublicationCommandV1;

#[test]
fn source_cut_command_distinguishes_absence_and_null() {
    let mut command = serde_json::json!({"schema":"semio.hub.trusted-catalog-publication/v1","requestId":"a".repeat(32),"profileId":"fixture","generationId":"b".repeat(64),"bundleSha256":"c".repeat(64),"expectedCurrentSha256":null});
    assert!(serde_json::from_value::<TrustedCatalogPublicationCommandV1>(command.clone()).unwrap().source_cut_digest.is_none());
    let digest = "d".repeat(64);
    command["sourceCutDigest"] = serde_json::json!(digest.clone());
    assert_eq!(serde_json::from_value::<TrustedCatalogPublicationCommandV1>(command.clone()).unwrap().source_cut_digest.as_deref(), Some(digest.as_str()));
    command["sourceCutDigest"] = serde_json::Value::Null;
    assert!(serde_json::from_value::<TrustedCatalogPublicationCommandV1>(command).is_err());
}
