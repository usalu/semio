//! 🧪️ Invalid catalog proposals are refused without committing them.

use super::*;

#[test]
fn shared_preflight_refuses_invalid_catalog_binding() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/🧩️mixed-bundle/🧪️tests/🔣️.json")).unwrap();
    let rule: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let record: TrustedBundlePackageV1 = serde_json::from_value(fixture["bundle"]["packages"][1].clone()).unwrap();
    let package = DocumentOpenPackageV1 { plugin_id: record.plugin_id, package_id: record.package_id, version: record.version, component_sha256: record.component.sha256, component_blake3: record.component.blake3, descriptor_byte_sha256: record.descriptor.sha256, execution_protocol: DocumentExecutionProtocolV1 { app_channel_version: record.execution_protocol.app_channel_version }, component_receipt: record.receipt, factory_group: None };
    let mut plan = ArtifactAssemblyRegistryPlan::default();
    plan.catalog_bindings.push(ArtifactCatalogBinding { contributor: package.clone(), owner: package, artifact: DocumentOpenArtifactV1 { kind: rule["invalidArtifactKind"].as_str().unwrap().into(), schema: "fixture".into(), pack_schema_hash: "1".repeat(64) }, target: None, capability: ArtifactCatalogCapability::UnlinkedGuest });
    let assembly = semio_framework_schema_registry::assembly::begin().unwrap();
    assert!(check(&assembly, &ArtifactAssemblyRegistryPlan::default()).is_ok());
    assert_eq!(check(&assembly, &plan).is_ok(), rule["accepted"].as_bool().unwrap());
}
