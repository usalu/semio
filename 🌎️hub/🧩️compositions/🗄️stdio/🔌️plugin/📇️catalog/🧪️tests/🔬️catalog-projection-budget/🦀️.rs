use super::*;

#[test]
fn native_codec_provider_identity_matches_portable_owner_contract() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧫️providers.json")).unwrap();
    for row in rows {
        let expected = CatalogIdentity {
            plugin_id: row["expectedPluginId"].as_str().unwrap(),
            package_id: row["expectedPackageId"].as_str().unwrap(),
        };
        let provider = NativeOpenableProviderSourceV1 {
            schema: "semio.stdio.native-openable-catalog-provider/v1".into(),
            provider_id: row["providerId"].as_str().unwrap().into(),
            plugin_id: row["pluginId"].as_str().unwrap().into(),
            package_id: row["packageId"].as_str().unwrap().into(),
            receipts: Vec::new(),
        };
        assert_eq!(validate_native_openable_projection_provider(&provider, &expected).is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn native_codec_projection_admits_only_the_selected_owners_exact_receipts() {
    fn kind() -> semio_framework::ArtifactKindSpec { unreachable!() }
    fn codec() -> semio_plugin::kernel::os_store::serialization::ArtifactCodec { unreachable!() }

    let mut provider: NativeOpenableProviderSourceV1 = semio_framework_pack_json::from_json_str(
        include_str!("../../📜️native-codec-factories-video.json"),
        semio_framework_pack_json::JsonMemberPolicy::Reject,
    ).unwrap();
    provider.receipts.retain(|row| row.factory_id == "stdio.native.avi.v1");
    let row = &provider.receipts[0];
    let factories = [NativeCodecFactory { id: "stdio.native.avi.v1", artifact: "avi", kind, codec }];
    let mut receipts = vec![NativeCodecFactoryReceipt {
        plugin_id: "stdio-video",
        package_id: "semio:stdio-video".into(),
        package_version: "0.1.0",
        factory_id: row.factory_id.clone(),
        descriptor_codec_id: row.descriptor_codec_id.clone(),
        runtime_capability_id: row.runtime_capability_id.clone(),
        artifact_kind: row.artifact_kind.clone(),
        schema: row.artifact_schema.clone(),
        pack_schema_hash: native_codec_hash(&row.pack_schema_hash).unwrap(),
        extension: row.extension.clone(),
        factory: codec,
    }];
    let identity = CatalogIdentity { plugin_id: "stdio-video", package_id: "semio:stdio-video" };
    assert!(validate_native_openable_projection(&provider, &identity, &receipts, &factories).is_ok());
    let mut wrong_path = provider.clone();
    wrong_path.receipts[0].protocol_path = wrong_path.receipts[0].protocol_path.replace("/🚪️io/", "/../🚪️io/");
    assert!(validate_native_openable_projection(&wrong_path, &identity, &receipts, &factories).is_err());
    receipts[0].plugin_id = "stdio";
    assert!(validate_native_openable_projection(&provider, &identity, &receipts, &factories).is_err());
    receipts[0].plugin_id = "stdio-video";
    receipts.push(receipts[0].clone());
    assert!(validate_native_openable_projection(&provider, &identity, &receipts, &factories).is_err());
    receipts.clear();
    assert!(validate_native_openable_projection(&provider, &identity, &receipts, &factories).is_err());
}

#[test]
fn catalog_projection_budget_matches_serde_and_refuses_before_overdraw() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../📇️catalog/🧪️tests/🧫️fixtures/📇️native-catalog-surface/🧪️budget.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let value = row["text"].as_str().unwrap();
        let mut budget = NativeCatalogProjectionBudget::new();
        budget.string(&[value], 16384).unwrap();
        let expected = row["encodedBytes"].as_u64().unwrap() as usize;
        assert_eq!(serde_json::to_vec(value).unwrap().len(), expected, "{}", row["id"]);
        assert_eq!(budget.projection, expected, "{}", row["id"]);
    }
    for row in fixture["aggregateCases"].as_array().unwrap() {
        let mut budget = NativeCatalogProjectionBudget::new();
        let projection = row["projectionCharges"].as_array().unwrap();
        let descriptors = row["descriptorCharges"].as_array().unwrap();
        let independent =
            projection.iter().map(|v| v.as_u64().unwrap()).sum::<u64>() <= fixture["projectionLimitBytes"].as_u64().unwrap() && descriptors.iter().map(|v| v.as_u64().unwrap()).sum::<u64>() <= fixture["descriptorLimitBytes"].as_u64().unwrap();
        let result = projection.iter().try_for_each(|value| budget.charge(value.as_u64().unwrap() as usize)).and_then(|()| descriptors.iter().try_for_each(|value| budget.descriptor(value.as_u64().unwrap() as usize)));
        assert_eq!(independent, row["accepted"].as_bool().unwrap(), "{}", row["id"]);
        assert_eq!(result.is_ok(), independent, "{}", row["id"]);
        assert!(budget.projection <= 2 * 1024 * 1024 && budget.descriptors <= 16 * 1024 * 1024);
    }
    let mut budget = NativeCatalogProjectionBudget::new();
    assert!(budget.charge(usize::MAX).is_err());
    assert_eq!(budget.projection, 0);
    assert!(budget.descriptor(usize::MAX).is_err());
    assert_eq!(budget.descriptors, 0);
    assert!(budget.string(&[""], 16).is_err());
    assert!(budget.string(&["éé"], 3).is_err());
}

#[test]
fn catalog_projection_preflight_matches_actual_serde_payload_bytes() {
    let schema = include_str!("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/📜️artifact-definition.json");
    let authored = catalog_definition_from_schema(schema).unwrap();
    let definitions = [ProjectionDefinition { definition: &authored.definition, authored_executables: Some(&authored.executable_ids) }];
    let identity = CatalogIdentity { plugin_id: "stdio", package_id: component_package_id().unwrap() };
    let expected = preflight_native_catalog_projection(&identity, &definitions, &[]).unwrap();
    let topic = catalog_contribution(NATIVE_ARTIFACT_CATALOG_TOPIC, native_artifact_catalog(&identity, &definitions, Vec::new()).unwrap()).unwrap();
    let json = semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&topic.payload));
    let payload: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(serde_json::to_vec(&payload).unwrap().len(), expected.projection);
    assert!(expected.descriptors > 0);
}

#[test]
fn hosted_catalog_topic_is_published_per_host_with_the_host_identity() {
    let host = hosted_artifact_catalog_contribution_for("stdio-demo", "semio:stdio-demo", &[]);
    assert!(host.is_err());
    assert_eq!(hosted_artifact_catalog_topic("stdio-demo"), "stdio.artifact-catalog.stdio-demo");
}
