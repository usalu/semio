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
fn first_frame_follows_open_document_identity() {
    let first = ([0.0; 3], [1.0; 3]);
    let second = ([3.0; 3], [9.0; 3]);
    assert_eq!(framed(901, "document-a", 0, Some(first)), Some(first));
    assert_eq!(framed(901, "document-a", 0, Some(second)), Some(first));
    assert_eq!(framed(901, "document-b", 0, Some(second)), Some(second));
    assert_ne!(document_stamp("document-a", 0), document_stamp("document-b", 0));
    assert_eq!(framed(901, "document-a", 1, Some(second)), Some(second));
    assert_ne!(document_stamp("document-a", 0), document_stamp("document-a", 1));
}

#[test]
fn a_hidden_node_takes_its_light_and_camera_out_of_the_rig() {
    let snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"},"extensionsUsed":["KHR_lights_punctual"],"extensions":{"KHR_lights_punctual":{"lights":[{"type":"point"}]}},"scenes":[{"nodes":[0,1]}],"cameras":[{"type":"perspective","perspective":{"yfov":1,"znear":0.1}}],"nodes":[{"extensions":{"KHR_lights_punctual":{"light":0}}},{"camera":0}]}"#).expect("opens");
    let rig = scene_assembly::assemble(&snapshot, None).rig;
    assert_eq!((rig.lights.len(), rig.cameras.len()), (1, 1));
    let shown = shown_rig(&rig, &BTreeSet::from([0, 1]));
    assert!(shown.lights.is_empty() && shown.cameras.is_empty());
}

#[test]
fn a_view_that_draws_nothing_says_so_and_offers_an_editor_its_starts() {
    let snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0]}],"nodes":[{}]}"#).expect("opens");
    let assembly = scene_assembly::assemble(&snapshot, None);
    let lane = |editable, locale| serde_json::from_str::<serde_json::Value>(&with_empty_state(selection_json(&[], None, None, None), empty_state(&assembly, &BTreeSet::new(), editable, locale))).expect("json")["emptyState"].clone();
    assert_eq!(lane(false, Locale::En), serde_json::json!({"message": "Nothing to show yet.", "actions": []}));
    let started = lane(true, Locale::De);
    assert_eq!(started["message"], "Noch nichts zu sehen.");
    assert_eq!(started["actions"].as_array().unwrap().iter().map(|action| action["action"].as_str().unwrap()).collect::<Vec<_>>(), ["gltfAddShape", "gltfOpenFiles", "loadExample"]);
    assert_eq!(started["actions"][0]["args"], serde_json::json!({"shape": "box"}));
}
