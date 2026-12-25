#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::*;
use protocol::SemanticMutation;

/// 🧱️ Checks that one direct mutation owner agrees with its derived descriptor, payload schema, language surfaces and the JSON catalog.
fn assert_direct_owner_correspondence(mutation_root: &std::path::Path, descriptor_kinds: &[&str], vectors: &[semio_framework_pack_json::Value], kind: &str, aggregate_variant: &str, directory: &str, binary_tag: u64) {
        let owner = mutation_root.join(directory);
        let source = std::fs::read_to_string(owner.join("🦀️.rs")).expect("direct Rust owner");
        let descriptor_source = std::fs::read_to_string(owner.join("🔣️.json")).expect("direct language-neutral descriptor");
        let descriptor: semio_framework_pack_json::Value = semio_framework_pack_json::parse(&descriptor_source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("direct descriptor must be valid JSON");
        assert!(descriptor_kinds.contains(&kind), "direct owner {directory} must have a derived descriptor");
        assert!(source.contains("protocol::MutationKind"), "direct owner {directory} must implement its payload");
        assert!(!source.contains(concat!("::", "mutation::")), "direct owner {directory} must not route through a nested mutation module");
        assert_eq!(descriptor["semanticKind"].as_str(), Some(kind));
        assert_eq!(descriptor["aggregateVariant"].as_str(), Some(aggregate_variant));
        assert_eq!(descriptor["payloadSchema"].as_str(), Some("🧬️schema/🔣️.json"));
        assert_eq!(descriptor["textOpcode"].as_str(), Some(kind));
        assert_eq!(descriptor["binaryTag"].as_u64(), Some(binary_tag));
        assert_eq!(descriptor["invertibility"].as_str(), Some("explicit-mutation"));
        assert_eq!(descriptor["diffParticipation"].as_str(), Some("detect"));
        assert_eq!(descriptor["composition"].as_str(), Some("atomic"));
        assert_eq!(descriptor["requiredLanguageSurfaces"], semio_framework_pack_json::json!(["rust", "typescript", "graphql", "protobuf", "json-schema", "text", "binary"]));
        assert!(descriptor["owner"].as_str().expect("descriptor owner").ends_with(&format!("/🧬️mutations/{directory}")));
        assert!(!descriptor["outcomeClasses"].as_array().expect("descriptor outcome classes").is_empty());
        let payload_schema_source = std::fs::read_to_string(owner.join("🧬️schema/🔣️.json")).expect("direct JSON payload schema");
        let payload_schema: semio_framework_pack_json::Value = semio_framework_pack_json::parse(&payload_schema_source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("direct payload schema must be valid JSON");
        assert_eq!(payload_schema["title"].as_str(), Some(aggregate_variant));
        let names_owner = |surface: std::path::PathBuf| {
            let surface_source = std::fs::read_to_string(&surface).unwrap_or_else(|error| panic!("mutation surface {}: {error}", surface.display()));
            assert!(surface_source.contains(kind) || surface_source.contains(aggregate_variant), "{} must name {kind}", surface.display());
        };
        for surface in ["🟦️.ts", "🔗️.graphql", "🛰️.proto"] {
            let leaf = owner.join(surface);
            names_owner(if leaf.exists() { leaf } else { mutation_root.join(surface) });
        }
        for codec in ["📝️text", "💾️binary"] {
            names_owner(mutation_root.join("../../🚪️io").join(codec).join("🧬️mutations").join(directory).join("🦀️.rs"));
        }
        assert!(vectors.iter().any(|vector| vector["mutationId"].as_str() == Some(kind) && vector["mutationDirectoryName"].as_str() == Some(directory)), "direct owner {directory} must correspond to the JSON catalog");
}

#[test]
fn direct_owners_descriptors_surfaces_and_catalog_correspond() {
    let mutation_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../🧬️mutations");
    let descriptor_kinds: Vec<_> = RewriteRuleMutation::kinds().iter().map(|descriptor| descriptor.kind).collect();
    let catalog_source = std::fs::read_to_string(mutation_root.join("../../🔮️oracles/🔣️.json")).expect("language-neutral oracle catalog");
    let catalog: semio_framework_pack_json::Value = semio_framework_pack_json::parse(&catalog_source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("language-neutral oracle catalog must be valid JSON");
    let mutation_catalog = &catalog["mutationCatalogs"][0];
    let catalog_kinds: Vec<_> = mutation_catalog["kinds"].as_array().expect("catalog kinds").iter().map(|kind| kind.as_str().expect("string kind")).collect();
    assert_eq!(descriptor_kinds, catalog_kinds);
    let vectors = mutation_catalog["vectors"].as_array().expect("catalog vectors");
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "edit-working-graph", "EditWorkingGraph", "🖼️edit-working-graph", 0);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "create-rule-node", "CreateRuleNode", "🟢️create-rule-node", 1);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "change-rule-node", "ChangeRuleNode", "🔵️change-rule-node", 2);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "delete-rule-node", "DeleteRuleNode", "🔴️delete-rule-node", 3);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "create-rule-edge", "CreateRuleEdge", "🔗️create-rule-edge", 4);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "change-rule-edge", "ChangeRuleEdge", "🪢️change-rule-edge", 5);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "delete-rule-edge", "DeleteRuleEdge", "✂️delete-rule-edge", 6);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "rename-rule-variable", "RenameRuleVariable", "🏷️rename-rule-variable", 7);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "edit-condition", "EditCondition", "❓️edit-condition", 8);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "set-assignment", "SetAssignment", "📝️set-assignment", 9);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "remove-assignment", "RemoveAssignment", "🧽️remove-assignment", 10);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "set-parameter-spec", "SetParameterSpec", "🎛️set-parameter-spec", 11);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "remove-parameter-spec", "RemoveParameterSpec", "🗜️remove-parameter-spec", 12);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "change-strategy", "ChangeStrategy", "♟️change-strategy", 13);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "change-parameter-binding", "ChangeParameterBinding", "🔧️change-parameter-binding", 14);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "remove-parameter-binding", "RemoveParameterBinding", "🧹️remove-parameter-binding", 15);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "change-rule-layout-point", "ChangeRuleLayoutPoint", "📐️change-rule-layout-point", 16);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "remove-rule-layout-point", "RemoveRuleLayoutPoint", "🗑️remove-rule-layout-point", 17);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "drag-rule-nodes", "DragRuleNodes", "🫳️drag-rule-nodes", 18);
    assert_direct_owner_correspondence(&mutation_root, &descriptor_kinds, vectors, "set-rule-layout-points", "SetRuleLayoutPoints", "📍️set-rule-layout-points", 19);
    assert!(!catalog_kinds.contains(&"set-state") && !catalog_kinds.contains(&"set-snapshot"));
}

#[test]
fn rewriting_declared_json_mutations_and_sparse_deltas_preserve_roles(){
 let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
 let catalog:serde_json::Value=serde_json::from_str(&std::fs::read_to_string(root.join("🔮️oracles/🔣️.json")).unwrap()).unwrap();
 let vectors=catalog["mutationCatalogs"][0]["vectors"].as_array().unwrap();assert_eq!(vectors.len(),20);
 let mut scenarios=0;
 for vector in vectors{
  let directory=vector["mutationDirectoryName"].as_str().unwrap();
  for scenario in vector["scenarios"].as_array().unwrap(){
   let case=root.join("🧪️tests/🧫️fixtures/🧬️mutations").join(directory).join(scenario["directoryName"].as_str().unwrap());
   let mutation_json=std::fs::read_to_string(case.join("🦠️mutation/🔣️.json")).unwrap();
   let mutation=crate::standards::v1::subsets::any::io::text::mutations::decode_rewriting_mutation_json(&mutation_json).unwrap();
   let encoded=crate::standards::v1::subsets::any::io::text::mutations::encode_rewriting_mutation_json(&mutation).unwrap();
   assert_eq!(serde_json::from_str::<serde_json::Value>(&encoded).unwrap(),serde_json::from_str::<serde_json::Value>(&mutation_json).unwrap(),"{directory}: mutation declared roles");
   let diff_json=std::fs::read_to_string(case.join("🔺️diff/🔣️.json")).unwrap();
   let diff=crate::standards::v1::subsets::any::io::text::diff::decode_rewriting_diff_json(&diff_json).unwrap();
   let encoded=crate::standards::v1::subsets::any::io::text::diff::encode_rewriting_diff_json(&diff).unwrap();
   assert_eq!(serde_json::from_str::<serde_json::Value>(&encoded).unwrap(),serde_json::from_str::<serde_json::Value>(&diff_json).unwrap(),"{directory}: sparse declared roles");
   scenarios+=1;
  }
 }
 assert_eq!(scenarios,20);
 for text in[r#"{"mutation":"editLhs","newLhs":"serialized carrier"}"#,r#"{"mutation":"setParameterSpec","parameter":"serialized carrier"}"#,r#"{"mutation":"editWorkingGraph","newWorkingGraph":"serialized carrier"}"#]{
  let refusal=crate::standards::v1::subsets::any::io::text::mutations::decode_rewriting_mutation_json(text).unwrap_err();
  assert_eq!(refusal.kind,semio_framework_value::ValueRefusalKind::InvalidValue);
 }
}
