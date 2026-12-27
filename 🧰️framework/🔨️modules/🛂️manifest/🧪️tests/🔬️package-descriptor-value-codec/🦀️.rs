
use super::*;

fn descriptor() -> PackageDescriptor {
    PackageDescriptor {
        descriptor_version: 1,
        package_id: "semio:value-codec-fixture".into(),
        role: PackageRole::Plugin,
        manifest: PluginManifest {
            tags: Vec::new(),
            plugin_id: "value-codec-fixture".into(),
            label: LocalizedLabel::data("Value Codec Fixture"),
            version: "1.0.0".into(),
            apps: Vec::new(),
            examples: Vec::new(),
            capabilities: Vec::new(),
            topic_contributions: Vec::new(),
            commands: Vec::new(),
            artifact_kinds: Vec::new(),
            hosted_artifact_kinds: Vec::new(), child_slots: Vec::new(), action_sets: Vec::new(),
            dependencies: Vec::new(),
            contributions: Vec::new(),
        },
        activation_events: Vec::new(),
        capability_requests: Vec::new(),
        extension_points: Vec::new(),
        execution: ExecutionMode::Isolated,
        execution_protocol: ExecutionProtocol { app_channel_version: 14 },
        window_selection_receipts: Vec::new(),
        picker_custody_receipts: Vec::new(),
        commit_witness_version: None,
        components: Vec::new(),
        quotas: QuotaSchema::default(),
        contributions: ContributionSet {
            io_entries: vec![IoEntryDescriptor {
                from: ArtifactDialect { artifact_kind: "s.value-codec-fixture.kind".into(), standard: "1".into(), subset: "*".into() },
                into: ArtifactDialect { artifact_kind: "s.stdio.json".into(), standard: "rfc8259".into(), subset: "*".into() },
                fidelity: semio_framework_io_schema::IoFidelity::Canonical,
                sniffs: true,
            }],
            ..ContributionSet::default()
        },
        assets: Vec::new(),
    }
}

#[test]
fn package_descriptor_first_party_codec_preserves_serde_wire_and_required_fields() {
    let descriptor = descriptor();
    let value = descriptor.to_value();
    assert_eq!(serde_json::Value::from(&value), serde_json::to_value(&descriptor).expect("serde oracle encodes descriptor"));
    assert_eq!(PackageDescriptor::from_value(value.clone()).expect("first-party codec decodes descriptor"), descriptor);
    let DslValue::Object(fields) = value else { panic!("descriptor must encode as an object") };
    for omitted in ["activationEvents", "capabilityRequests", "extensionPoints", "assets"] {
        assert!(!fields.iter().any(|(name, _)| name == omitted), "{omitted} must remain omitted when empty");
    }
    for required in ["descriptorVersion", "packageId", "executionProtocol"] {
        let mut missing = fields.clone();
        missing.retain(|(name, _)| name != required);
        let error = PackageDescriptor::from_value(DslValue::Object(missing)).expect_err("missing required descriptor field must fail");
        assert!(error.to_string().contains(required), "{error}");
    }
}

#[test]
fn package_descriptor_is_semantic_and_refuses_a_byte_binding() {
    let DslValue::Object(mut fields) = descriptor().to_value() else { panic!("descriptor must encode as an object") };
    let binding = DslValue::Object(vec![("wasmSha256".into(), DslValue::String("11".repeat(32)))]);
    fields.push(("hashes".into(), binding));
    let error = PackageDescriptor::from_value(DslValue::Object(fields.clone())).expect_err("a descriptor names no bytes; its ComponentReceiptV1 does");
    assert!(error.to_string().contains("hashes"), "{error}");
    let serde_wire = serde_json::Value::from(&DslValue::Object(fields));
    assert!(serde_json::from_value::<PackageDescriptor>(serde_wire).is_err(), "the serde projection refuses the binding as well");
}
