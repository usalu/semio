use crate::standards::v2_0::subsets::any::schema::snapshot::{
    GltfCameraProjection, GltfJson, GltfOrthographic, GltfPerspective,
};
use semio_framework_pack_json::{
    ArtifactCanonicalJsonNode as Node, ArtifactCanonicalJsonText as Text,
    ArtifactCanonicalJsonTree as Tree,
};

pub(super) fn canonical(value: &dyn Tree) -> serde_json::Value {
    match value.canonical_tree_node().unwrap() {
        Node::Null => serde_json::Value::Null,
        Node::Bool(value) => value.into(),
        Node::U64(value) => value.into(),
        Node::F64(value) => serde_json::Number::from_f64(value).unwrap().into(),
        Node::String(value) => value.into(),
        Node::Text(Text::Contiguous(value)) => value.into(),
        Node::Array(length) => (0..length)
            .map(|index| canonical(value.canonical_tree_child(index).unwrap()))
            .collect(),
        Node::Object(length) => {
            let mut object = serde_json::Map::new();
            for index in 0..length {
                let Text::Contiguous(key) = value.canonical_tree_key(index).unwrap() else {
                    panic!("camera key is not contiguous")
                };
                object.insert(key.into(), canonical(value.canonical_tree_child(index).unwrap()));
            }
            object.into()
        }
        _ => panic!("unexpected camera canonical node"),
    }
}

#[test]
fn camera_projection_canonical_wire_matches_typed_and_independent_json() {
    let projections = [
        GltfCameraProjection::Perspective(GltfPerspective {
            aspect_ratio: Some(1.5),
            yfov: 0.75,
            zfar: Some(100.0),
            znear: 0.125,
            extensions: None,
            extras: Some(GltfJson::Null),
        }),
        GltfCameraProjection::Orthographic(GltfOrthographic {
            xmag: 2.0,
            ymag: 3.0,
            zfar: 20.0,
            znear: 0.5,
            extensions: None,
            extras: None,
        }),
    ];
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("📷️camera.json")).unwrap();
    for (projection, expected) in projections.iter().zip(fixtures["cases"].as_array().unwrap()) {
        let typed = semio_framework_pack_json::to_json_string(projection);
        let expected = serde_json::from_str::<serde_json::Value>(expected.as_str().unwrap()).unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&typed).unwrap(), expected);
        assert_eq!(canonical(projection), expected);
    }
}
