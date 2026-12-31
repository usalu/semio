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
fn a_hidden_node_takes_its_draw_records_light_and_camera_out_of_the_rig() {
    let snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"},"extensionsUsed":["KHR_lights_punctual"],"extensions":{"KHR_lights_punctual":{"lights":[{"type":"point"}]}},"scenes":[{"nodes":[0,1]}],"cameras":[{"type":"perspective","perspective":{"yfov":1,"znear":0.1}}],"nodes":[{"extensions":{"KHR_lights_punctual":{"light":0}}},{"camera":0}]}"#).expect("opens");
    let mut rig = scene_assembly::assemble(&snapshot, None).rig;
    for node in 0..2 {
        let instance = format!("node-{node}-0@0");
        rig.bindings.push(scene_assembly::GltfRigBinding { instance: instance.clone(), node, skin: 0 });
        rig.instance_offsets.push(scene_assembly::GltfRigInstanceOffset { instance, node, matrix: rig.frame });
    }
    assert_eq!((rig.lights.len(), rig.cameras.len()), (1, 1));
    let shown = shown_rig(&rig, &BTreeSet::from([0]));
    assert!(shown.lights.is_empty());
    assert_eq!(shown.cameras.len(), 1);
    assert_eq!(shown.bindings.len(), 1);
    assert_eq!(shown.bindings[0].node, 1);
    assert_eq!(shown.instance_offsets.len(), 1);
    assert_eq!(shown.instance_offsets[0].node, 1);
    assert_eq!((rig.bindings.len(), rig.instance_offsets.len()), (2, 2));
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

#[test]
fn camera_mount_ids_follow_node_lineage_without_stale_cache_hits() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("camera-lineage.json")).unwrap();
    let source = &fixture["document"];
    let config = GltfViewConfig::default();
    let document_id = "camera-lineage";
    let revision = Some((809120, [39; 32], 0));
    let hidden = BTreeSet::new();
    let render = |document: &serde_json::Value, body: &str| {
        let lanes = cache::lanes(revision, Some(0), &hidden, (Some(body), None), || {
            let snapshot = parse_gltf_document(&serde_json::to_vec(document).unwrap()).unwrap();
            let mut rig = scene_assembly::assemble(&snapshot, None).rig;
            identify_cameras(&mut rig, body);
            Ok::<_, ()>(cache::Lanes { meshes: String::new(), instances: String::new(), rig: scene_assembly::rig_json(&rig), content: SceneContent::default() })
        }).unwrap();
        let rig: serde_json::Value = serde_json::from_str(&lanes.rig).unwrap();
        rig["cameras"].as_array().unwrap().iter().map(|camera| camera["id"].clone()).collect::<Vec<_>>()
    };
    assert_eq!(render(source, ""), *fixture["initial"].as_array().unwrap());
    for case in fixture["cases"].as_array().unwrap() {
        let original = source["nodes"].as_array().unwrap();
        let (shift, nodes) = if case["operation"] == "reorder" {
            let order: Vec<usize> = serde_json::from_value(case["order"].clone()).unwrap();
            let nodes = order.iter().map(|index| original[*index].clone()).collect();
            (lineage::Shift::Reordered(order), nodes)
        } else {
            let index = case["index"].as_u64().unwrap() as usize;
            let mut nodes = original.clone();
            nodes.remove(index);
            (lineage::Shift::Deleted(index), nodes)
        };
        let mut document = source.clone();
        let roots: Vec<usize> = (0..nodes.len()).collect();
        document["nodes"] = serde_json::Value::Array(nodes);
        document["scenes"][0]["nodes"] = serde_json::json!(roots);
        let entries = lineage::follow(&config, document_id, original.len(), &[shift]).unwrap();
        let body = lineage::entry(&entries, document_id).unwrap();
        assert_eq!(render(&document, body), *case["expected"].as_array().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn animation_ids_follow_registered_edits_and_preserve_unpublished_slots() {
    use super::super::config::GltfViewConfigMutation;
    use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::{self as kinds, GltfMutation};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("animation-lineage.json")).unwrap();
    let mut config = GltfViewConfig::default();
    let mut snapshot = GltfSnapshot::default();
    snapshot.document.animations.resize_with(fixture["initial"].as_array().unwrap().len(), Default::default);
    let doc = "clip-identity";
    for step in fixture["steps"].as_array().unwrap() {
        let field = |key| step[key].as_u64().unwrap() as usize;
        let change: GltfMutation = match step["edit"].as_str().unwrap() {
            "create" => kinds::create_animation::mutation(kinds::create_animation::GltfCreateAnimationPayload {
                restoring: false, position: field("position"), animation: None,
            }),
            "delete" => kinds::delete_animation::mutation(kinds::delete_animation::GltfDeleteAnimationPayload { index: field("index") }),
            "move" => kinds::move_animation::mutation(kinds::move_animation::GltfMoveAnimationPayload {
                index: field("index"), position: field("position"),
            }),
            "reorder" => kinds::reorder_animations::mutation(kinds::reorder_animations::GltfReorderAnimationsPayload {
                order: serde_json::from_value(step["order"].clone()).unwrap(),
            }),
            other => panic!("unexpected edit {other}"),
        };
        let edits = lineage::follow_edits(&snapshot, &mut std::iter::once(&change), &config, doc);
        let [GltfViewConfigMutation::Animations(animation_ids)] = edits.as_slice() else { panic!("missing animation lineage") };
        config.animations = animation_ids.clone();
        let ids: Vec<u32> = serde_json::from_value(step["ids"].clone()).unwrap();
        snapshot.document.animations.resize_with(ids.len(), Default::default);
        let body = lineage::entry(&config.animations, doc).unwrap();
        assert_eq!(lineage::published_ids(body, ids.len()).unwrap(), ids);
        let slots: Vec<usize> = serde_json::from_value(step["slots"].clone()).unwrap();
        let mut rig = scene_assembly::GltfRig {
            clips: slots.iter().map(|slot| scene_assembly::GltfRigClip {
                id: format!("animation-{slot}"), name: String::new(), duration: 0.0, channels: Vec::new(),
            }).collect(),
            ..Default::default()
        };
        identify_clips(&mut rig, ids.len(), body);
        let expected: Vec<_> = slots.into_iter().map(|slot| format!("animation-lineage-{}", ids[slot])).collect();
        assert_eq!(rig.clips.into_iter().map(|clip| clip.id).collect::<Vec<_>>(), expected);
    }
}
