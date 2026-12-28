//! 🧪️ The gizmo is published only for an armed tool, the fit stays with its document, and hidden nodes take their lights along.

use super::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;

#[test]
fn only_an_armed_transform_tool_publishes_the_gizmo() {
    let ids = vec!["node-0".to_string()];
    let armed = selection_json(&ids, None, Some("rotate"), Some([1.0, 2.0, 3.0]));
    let value: serde_json::Value = serde_json::from_str(&armed).expect("json");
    assert_eq!((value["transformMode"].as_str(), value["gumballActive"].as_bool(), value["gumballTarget"][2].as_f64()), (Some("rotate"), Some(true), Some(3.0)));
    for idle in [selection_json(&ids, None, None, Some([0.0; 3])), selection_json(&ids, None, Some("select"), Some([0.0; 3])), selection_json(&ids, None, Some("move"), None)] {
        assert!(!idle.contains("gumballActive"), "{idle}");
    }
}

#[test]
fn edits_keep_the_stamp_and_the_first_framing() {
    let mut snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{}],"accessors":[{"componentType":5126,"type":"VEC3","count":3}]}"#).expect("opens");
    let stamp = document_stamp(&snapshot);
    snapshot.document.nodes[0].translation = Some([5.0, 0.0, 0.0]);
    snapshot.document.asset.generator = Some("edited".into());
    assert_eq!(document_stamp(&snapshot), stamp);
    let first = ([0.0; 3], [1.0; 3]);
    assert_eq!(framed(901, stamp, Some(first)), Some(first));
    assert_eq!(framed(901, stamp, Some(([0.0; 3], [9.0; 3]))), Some(first));
    snapshot.document.accessors[0].count = 4;
    assert_ne!(document_stamp(&snapshot), stamp);
}

#[test]
fn a_hidden_node_takes_its_light_and_camera_out_of_the_rig() {
    let snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"},"extensionsUsed":["KHR_lights_punctual"],"extensions":{"KHR_lights_punctual":{"lights":[{"type":"point"}]}},"scenes":[{"nodes":[0,1]}],"cameras":[{"type":"perspective","perspective":{"yfov":1,"znear":0.1}}],"nodes":[{"extensions":{"KHR_lights_punctual":{"light":0}}},{"camera":0}]}"#).expect("opens");
    let rig = scene_assembly::assemble(&snapshot, None).rig;
    assert_eq!((rig.lights.len(), rig.cameras.len()), (1, 1));
    let shown = shown_rig(&rig, &BTreeSet::from([0, 1]));
    assert!(shown.lights.is_empty() && shown.cameras.is_empty());
}
