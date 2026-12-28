use crate::standards::v2_0::subsets::any::schema::snapshot::GltfMorphTarget;
use semio_framework_pack_json::{ArtifactCanonicalJsonNode as Node, ArtifactCanonicalJsonText as Text, ArtifactCanonicalJsonTree as Tree};
use super::camera::canonical;

#[test]
fn morph_target_canonical_wire_matches_typed_and_independent_json() {
    let targets = [
        GltfMorphTarget(Vec::new()),
        GltfMorphTarget(vec![("POSITION".into(), 1), ("NORMAL".into(), 3)]),
    ];
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("🧬️morph.json")).unwrap();
    for (target, expected) in targets.iter().zip(fixtures["cases"].as_array().unwrap()) {
        let expected = serde_json::from_str::<serde_json::Value>(expected.as_str().unwrap()).unwrap();
        let typed = semio_framework_pack_json::to_json_string(target);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&typed).unwrap(), expected);
        assert_eq!(canonical(target), expected);
        assert!(matches!(target.canonical_tree_node().unwrap(), Node::Object(length) if length == target.0.len()));
        for (index, (name, _)) in target.0.iter().enumerate() {
            let Text::Contiguous(key) = target.canonical_tree_key(index).unwrap() else { panic!("attribute key is not contiguous") };
            assert_eq!(key, name);
            assert_eq!(key.as_ptr(), name.as_ptr());
        }
    }
}
