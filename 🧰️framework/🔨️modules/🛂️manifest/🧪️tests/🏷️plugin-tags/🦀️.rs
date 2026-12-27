//! 🏷️ Exact tag selection shared with the TypeScript manifest.
use super::*;

#[test]
fn selects_unique_plugin_ids_by_exact_tag() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let manifests: Vec<PluginManifest> = fixture["manifests"].as_array().unwrap().iter().map(|row| PluginManifest {
        plugin_id: row["pluginId"].as_str().unwrap().into(),
        tags: row["tags"].as_array().into_iter().flatten().map(|tag| tag.as_str().unwrap().to_string()).collect(),
        label: LocalizedLabel::data("fixture"), version: "1.0.0".into(), apps: Vec::new(), examples: Vec::new(), capabilities: Vec::new(), topic_contributions: Vec::new(), commands: Vec::new(), artifact_kinds: Vec::new(), hosted_artifact_kinds: Vec::new(), child_slots: Vec::new(), action_sets: Vec::new(), dependencies: Vec::new(), contributions: Vec::new(),
    }).collect();
    for case in fixture["cases"].as_array().unwrap() {
        let expected: Vec<String> = case["ids"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect();
        assert_eq!(PluginManifest::plugin_ids_for_tag(&manifests, case["tag"].as_str().unwrap()), expected);
    }
}

#[test]
fn tag_admission_matches_portable_cases_for_serde_and_packed_values() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).unwrap();
    let item_limit = schema["$defs"]["PluginTags"]["maxItems"].as_u64().unwrap() as usize;
    let length_limit = schema["$defs"]["PluginTags"]["items"]["maxLength"].as_u64().unwrap() as usize;
    let manifest = PluginManifest {
        plugin_id: "fixture".into(),
        tags: Vec::new(),
        label: LocalizedLabel::data("fixture"),
        version: "1.0.0".into(),
        apps: Vec::new(),
        examples: Vec::new(),
        capabilities: Vec::new(),
        topic_contributions: Vec::new(),
        commands: Vec::new(),
        artifact_kinds: Vec::new(),
        hosted_artifact_kinds: Vec::new(),
        child_slots: Vec::new(),
        action_sets: Vec::new(),
        dependencies: Vec::new(),
        contributions: Vec::new(),
    };
    let mut cases: Vec<(serde_json::Value, bool)> = fixture["admission"].as_array().unwrap().iter()
        .map(|case| (case["value"].clone(), case["accepted"].as_bool().unwrap())).collect();
    cases.extend([
        (serde_json::json!((0..item_limit).map(|index| index.to_string()).collect::<Vec<_>>()), true),
        (serde_json::json!((0..=item_limit).map(|index| index.to_string()).collect::<Vec<_>>()), false),
        (serde_json::json!(["x".repeat(length_limit)]), true),
        (serde_json::json!(["x".repeat(length_limit + 1)]), false),
    ]);
    let baseline = serde_json::to_value(manifest).unwrap();
    assert!(serde_json::from_value::<PluginManifest>(baseline.clone()).unwrap().tags.is_empty());
    let without_tags: DslValue = semio_framework_pack_json::from_json_str(&baseline.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(PluginManifest::from_value(without_tags).unwrap().tags.is_empty());
    for (tags, accepted) in cases {
        let mut wire = baseline.clone();
        wire["tags"] = tags.clone();
        let serde_admitted = serde_json::from_value::<PluginManifest>(wire.clone()).is_ok();
        let packed: DslValue = semio_framework_pack_json::from_json_str(&wire.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut allow = |_| true;
        let mut control = semio_framework_value::native_decoding::NativeDecodeControl::new(1_000_000, &mut allow);
        let controlled_admitted = PluginManifest::from_value_controlled(&packed, &mut control).is_ok();
        let packed_admitted = PluginManifest::from_value(packed).is_ok();
        let authored_tags = tags.as_array().and_then(|values| values.iter().map(|value| value.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>());
        let authored_admitted = authored_tags.is_some_and(|tags| PluginManifest::check_tags(&tags).is_ok());
        assert_eq!(authored_admitted, accepted, "authored tags: {tags}");
        assert_eq!(serde_admitted, accepted, "serde tags: {tags}");
        assert_eq!(packed_admitted, accepted, "packed tags: {tags}");
        assert_eq!(controlled_admitted, accepted, "controlled packed tags: {tags}");
    }
}
