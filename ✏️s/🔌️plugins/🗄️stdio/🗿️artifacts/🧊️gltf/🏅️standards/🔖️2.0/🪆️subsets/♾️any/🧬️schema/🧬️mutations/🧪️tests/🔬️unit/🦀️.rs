use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::mutations::*;
use protocol::SemanticMutation;

#[test]
fn aggregate_descriptor_roster_is_exactly_the_direct_leaf_roster() {
    let schema: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🔣️.json")).unwrap();
    let expected = schema["oneOf"].as_array().unwrap().iter().map(|leaf| leaf["properties"]["mutation"]["const"].as_str().unwrap().to_owned()).collect::<std::collections::BTreeSet<_>>();
    let actual = GltfMutation::kinds().iter().map(|descriptor| descriptor.kind.split('-').enumerate().map(|(index, word)| if index == 0 { word.to_owned() } else { word[..1].to_uppercase() + &word[1..] }).collect::<String>()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(GltfMutation::kinds().len(), expected.len());
    assert_eq!(actual, expected);
}

#[test]
fn mutation_rejection_messages_match_the_language_neutral_json_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/📨️mutation-carriers/🔣️.json")).unwrap();
    for case in fixture["rejections"].as_array().unwrap() {
        let outcome = crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome(case["code"].as_str().unwrap(), case["path"].as_str().unwrap(), case["detail"].as_str().unwrap().to_owned());
        let encoded: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&outcome)).unwrap();
        assert_eq!(encoded, case["outcome"]);
    }
}

#[test]
fn mutation_inverse_is_a_concrete_kind_on_the_language_neutral_wire() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/📨️mutation-carriers/🔣️.json")).unwrap();
    let mutation: GltfMutation = semio_framework_pack_json::from_json_str(&fixture["apply"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut base = GltfSnapshot::default();
    base.document.scene = Some(0);
    base.document.scenes = vec![Default::default(), Default::default()];
    let outcome = <GltfMutation as protocol::ColdMutation<GltfSnapshot>>::diff(&mutation, &base);
    assert!(outcome.messages().is_empty());
    let next = protocol::apply_diff_cold(outcome.diff(), &base).unwrap();
    assert_eq!(next.document.scene, Some(1));
    let inverse = <GltfMutation as protocol::ColdMutation<GltfSnapshot>>::inverse(&mutation, &base).expect("valid retained mutation inverse fixture");
    assert_eq!(inverse.len(), 1);
    let encoded: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&inverse[0])).unwrap();
    assert_eq!(encoded, fixture["inverse"]);
    let restored: GltfMutation = semio_framework_pack_json::from_json_str(&encoded.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let outcome = <GltfMutation as protocol::ColdMutation<GltfSnapshot>>::diff(&restored, &next);
    assert!(outcome.messages().is_empty());
    assert_eq!(protocol::apply_diff_cold(outcome.diff(), &next).unwrap(), base);
    assert!(size_of::<GltfMutation>() <= fixture["maximumInlineBytes"].as_u64().unwrap() as usize);
}

/// 🔀️ A stored edit is read back by the operation receiver, not by `decode_op`: every committed mutation must cross both.
#[test]
fn every_committed_mutation_is_received_as_a_document_load_reads_it() {
    let carriers = semio_framework_test_fixtures::fixture_path!("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/📨️mutation-carriers/🔣️.json");
    let mut pending = vec![std::path::Path::new(&carriers).parent().and_then(std::path::Path::parent).unwrap().to_path_buf()];
    let mut mutations = Vec::new();
    while let Some(folder) = pending.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if folder.ends_with("🦠️mutation") {
                let text = std::fs::read_to_string(&path).unwrap();
                mutations.push(semio_framework_pack_json::from_json_str::<GltfMutation>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{}: {error:?}", path.display())));
            }
        }
    }
    assert!(!mutations.is_empty());
    semio_os_kernel::os_dsl::original_receiving::check_receiving_round_trip(&mutations).unwrap();
}
