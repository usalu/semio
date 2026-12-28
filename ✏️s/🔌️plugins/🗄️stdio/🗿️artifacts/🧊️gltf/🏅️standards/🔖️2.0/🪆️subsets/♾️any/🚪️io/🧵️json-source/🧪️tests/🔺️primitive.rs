use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfJson, GltfMorphTarget, GltfPrimitive};
use semio_framework_pack_json::{ArtifactCanonicalJsonNode as Node, ArtifactCanonicalJsonText as Text, ArtifactCanonicalJsonTree as Tree};
use super::camera::canonical;

#[test]
fn primitive_canonical_attributes_match_typed_and_independent_json() {
    let primitives = [
        GltfPrimitive::default(),
        GltfPrimitive {
            attributes: vec![("POSITION".into(), 1), ("NORMAL".into(), 3)],
            indices: Some(0),
            material: Some(2),
            mode: Some(4),
            targets: vec![GltfMorphTarget(vec![("TANGENT".into(), 5)])],
            extensions: Some(GltfJson::Object(vec![("vendor".into(), GltfJson::Bool(true))])),
            extras: Some(GltfJson::Null),
        },
    ];
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("🔺️primitive.json")).unwrap();
    for (primitive, expected) in primitives.iter().zip(fixtures["cases"].as_array().unwrap()) {
        let expected = serde_json::from_str::<serde_json::Value>(expected.as_str().unwrap()).unwrap();
        let typed = semio_framework_pack_json::to_json_string(primitive);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&typed).unwrap(), expected);
        assert_eq!(canonical(primitive), expected);
        let attributes = primitive.canonical_tree_child(0).unwrap();
        assert!(matches!(attributes.canonical_tree_node().unwrap(), Node::Object(length) if length == primitive.attributes.len()));
        for (index, (name, _)) in primitive.attributes.iter().enumerate() {
            let Text::Contiguous(key) = attributes.canonical_tree_key(index).unwrap() else { panic!("attribute key is not contiguous") };
            assert_eq!(key, name);
            assert_eq!(key.as_ptr(), name.as_ptr());
        }
    }
}
