//! 🧪️ Canonical pointer source cut remains optional and never accepts null.

use semio_hub_trusted_catalog_contract::schema::TrustedCatalogCurrentPointerV1;

#[test]
fn pointer_source_cut_is_exact_and_optional() {
    let mut pointer = TrustedCatalogCurrentPointerV1 { profile_id: "fixture".into(), generation_id: "1".repeat(64), bundle_sha256: "2".repeat(64), publication_revision: "1".into(), source_cut_digest: None };
    let absent = pointer.encode().unwrap(); assert!(TrustedCatalogCurrentPointerV1::decode(&absent).is_ok());
    pointer.source_cut_digest = Some("3".repeat(64)); let present = pointer.encode().unwrap(); assert!(TrustedCatalogCurrentPointerV1::decode(&present).is_ok());
    let text = String::from_utf8(present).unwrap().replace(&format!("\"{}\"", "3".repeat(64)), "null"); assert!(TrustedCatalogCurrentPointerV1::decode(text.as_bytes()).is_err());
    pointer.source_cut_digest = Some("bad".into()); assert!(TrustedCatalogCurrentPointerV1::decode(&pointer.encode().unwrap()).is_err());
}
