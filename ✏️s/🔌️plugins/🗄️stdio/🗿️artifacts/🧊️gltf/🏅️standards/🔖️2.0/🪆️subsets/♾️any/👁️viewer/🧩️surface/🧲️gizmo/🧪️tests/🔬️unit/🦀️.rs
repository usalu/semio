//! 🧪️ Only subtree roots move, and hidden, animated or skinned nodes get no gizmo.

use super::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;

#[test]
fn a_child_of_a_selected_parent_is_no_root_and_driven_nodes_have_no_anchor() {
    let snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0,2]}],"nodes":[{"translation":[1,0,0],"children":[1]},{},{"translation":[3,2,0]}],"accessors":[{"componentType":5126,"type":"SCALAR","count":1},{"componentType":5126,"type":"VEC3","count":1}],"animations":[{"samplers":[{"input":0,"output":1}],"channels":[{"sampler":0,"target":{"node":2,"path":"translation"}}]}]}"#).expect("opens");
    let document = &snapshot.document;
    let both = vec!["node-0".to_string(), "node-1".to_string()];
    assert_eq!(roots(document, &both), vec![0]);
    assert_eq!(anchor(document, &both, &BTreeSet::new()), Some([1.0, 0.0, 0.0]));
    assert_eq!(anchor(document, &["node-2".to_string()], &BTreeSet::new()), None);
    assert_eq!(anchor(document, &both, &BTreeSet::from([0])), None);
}
