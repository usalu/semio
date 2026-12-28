//! 🧪️ Slots that share a picture keep distinct rows, the material of a selection has focus and light kinds are translated.

use super::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;

#[test]
fn slots_sharing_one_image_have_distinct_picture_keys() {
    let snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"},"images":[{"uri":"data:image/png;base64,iVBORw0KGgo="}],"textures":[{"source":0}]}"#).expect("opens");
    let keys: Vec<String> = ["metallicRoughness", "occlusion"]
        .iter()
        .flat_map(|slot| slot_rows(&snapshot, "material-0", Locale::En, slot, "a", "b", Some(0)))
        .filter_map(|row| match row {
            Row::Picture { key, .. } => Some(key),
            _ => None,
        })
        .collect();
    assert_eq!(keys, ["slot.metallicRoughness", "slot.occlusion"]);
}

#[test]
fn a_selected_material_has_focus_and_light_kinds_are_german() {
    assert_eq!(focus(&["node-0".to_string(), "material-1".to_string()]), "material-1");
    assert_eq!(focus(&["node-0".to_string()]), "node-0");
    assert_eq!(light_kind("spot", Locale::De), "Spotlicht");
}
