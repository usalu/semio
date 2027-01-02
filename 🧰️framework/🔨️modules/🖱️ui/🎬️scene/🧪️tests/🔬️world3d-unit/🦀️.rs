//! 🛰️ Unit proofs of the world-3d scene: its lane contract, presentation defaults, lane split and merge, and pack and value codecs.

use super::*;
use serde_json::Value;

#[test]
fn world3d_scene_domain_id_round_trips_as_camel_case_and_omits_when_none() {
    let mut scene = World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into());
    scene.domain_id = Some("cad".into());
    scene.domain_granularity_id = Some("handle".into());
    let value = serde_json::to_value(&scene).expect("serialize");
    assert_eq!(value.get("domainId").and_then(Value::as_str), Some("cad"));
    assert_eq!(value.get("domainGranularityId").and_then(Value::as_str), Some("handle"));
    let back: World3dScene = serde_json::from_value(value).expect("deserialize");
    assert_eq!(back, scene);

    let bare = World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into());
    let bare_value = serde_json::to_value(&bare).expect("serialize");
    assert!(bare_value.get("domainId").is_none());
    assert!(bare_value.get("domainGranularityId").is_none());
}

//#region 🚚️World3dSceneLanes
/// 🚚️ The ONE language-neutral declaration both this crate and `🧰️framework/🔨️modules/🔺️mesh/🟦️.ts`
/// are pinned against — see `World3dSceneLane`'s docstring.
const WORLD3D_SCENE_LANE_CONTRACT: &str = include_str!("../🧫️fixtures/🚚️world3d-scene-lanes/🔣️.json");

fn world3d_lane_contract() -> Value {
    serde_json::from_str(WORLD3D_SCENE_LANE_CONTRACT).expect("world-3d lane contract parses")
}

fn world3d_scene_from_json(value: &Value) -> World3dScene {
    serde_json::from_value(value.clone()).expect("contract scene deserializes")
}

#[test]
fn world3d_drawing_planes_split_and_reassemble() {
    let payload = r#"[{"id":"text","interactionId":"node","origin":[0,0,0],"axisX":[1,0,0],"axisY":[0,1,0],"layers":[]}]"#;
    let mut scene = World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into());
    scene.drawing_planes_json = Some(payload.into());
    let (mut spine, lanes) = scene.split_lanes();
    assert!(spine.drawing_planes_json.is_none());
    let lane = lanes.iter().find(|lane| lane.key == "framework.scene.world3d.drawingPlanes").unwrap();
    assert_eq!(lane.payload, payload);
    assert!(spine.merge_lane(lane.key, lane.payload.clone()));
    assert_eq!(spine.drawing_planes_json.as_deref(), Some(payload));
}

#[test]
fn world3d_scene_lanes_mirror_the_language_neutral_declaration() {
    let contract = world3d_lane_contract();
    assert_eq!(contract["schema"].as_str(), Some(World3dScene::SCHEMA));
    assert_eq!(contract["laneKeyPrefix"].as_str(), Some(WORLD3D_SCENE_LANE_KEY_PREFIX));
    let declared = contract["lanes"].as_array().expect("lanes array");
    assert_eq!(declared.len(), World3dSceneLane::ALL.len());
    for (lane, entry) in World3dSceneLane::ALL.into_iter().zip(declared) {
        assert_eq!(entry["lane"].as_str(), Some(lane.name()));
        assert_eq!(entry["field"].as_str(), Some(lane.field()));
        assert_eq!(entry["bodyKey"].as_str(), Some(lane.body_key()));
        assert_eq!(entry["optional"].as_bool(), Some(lane.optional()));
        assert_eq!(entry["overlay"].as_bool().unwrap_or(false), lane.overlay());
        assert_eq!(lane.body_key(), format!("{WORLD3D_SCENE_LANE_KEY_PREFIX}{}", lane.name()));
        assert_eq!(World3dSceneLane::from_body_key(lane.body_key()), Some(lane));
        assert_eq!(World3dSceneLane::from_name(lane.name()), Some(lane));
    }
    assert_eq!(World3dSceneLane::from_body_key("puzzle3d-main-top"), None);
    let spine_fields: Vec<&str> = contract["spineFields"].as_array().expect("spineFields").iter().map(|field| field.as_str().expect("spine field")).collect();
    for field in &spine_fields {
        assert!(!WORLD3D_SCENE_LANE_FIELDS.contains(field), "spine field {field} must not also be a lane");
    }
    let base = serde_json::to_value(World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into())).expect("serialize base");
    let keys: Vec<&str> = base.as_object().expect("object").keys().map(String::as_str).collect();
    for key in &keys {
        assert!(spine_fields.contains(key) || WORLD3D_SCENE_LANE_FIELDS.contains(key), "scene field {key} is declared neither spine nor lane");
    }
}

#[test]
fn world3d_presentation_is_typed_and_defaults_to_an_interactive_rectangular_world() {
    let contract = world3d_lane_contract();
    let defaults: World3dPresentation = serde_json::from_value(contract["presentation"]["defaults"].clone()).expect("default presentation");
    assert_eq!(defaults, World3dPresentation::default());
    let icon: World3dPresentation = serde_json::from_value(contract["presentation"]["icon"].clone()).expect("icon presentation");
    assert_eq!(icon.viewport_mask, SceneViewportMask3d::Ellipse);
    assert_eq!(icon.clear, World3dPresentationClear::Transparent);
    assert_eq!(icon.source_aspect, Some(2.0));
    assert!(!icon.show_grid && !icon.show_gizmo && !icon.interactive);
    for invalid in contract["presentation"]["rejections"].as_array().expect("rejections") {
        let decoded = serde_json::from_value::<World3dPresentation>(invalid.clone());
        let rejected = decoded.is_err() || decoded.is_ok_and(|value| value.source_aspect.is_some_and(|aspect| !aspect.is_finite() || aspect <= 0.0));
        assert!(rejected, "invalid presentation must be rejected: {invalid}");
    }
}

#[test]
fn world3d_scene_splits_into_the_declared_lanes_and_merges_back() {
    let contract = world3d_lane_contract();
    let round_trip = &contract["roundTrip"];
    let assembled = world3d_scene_from_json(&round_trip["assembled"]);
    let (spine, lanes) = assembled.split_lanes();

    let expected_texts = round_trip["laneTexts"].as_object().expect("laneTexts object");
    assert_eq!(lanes.len(), expected_texts.len());
    for lane in &lanes {
        assert_eq!(Some(lane.payload.as_str()), expected_texts.get(lane.key).and_then(Value::as_str), "lane {} payload", lane.key);
        if World3dScene::overlay_lane(lane.key) {
            assert!(spine.lanes.iter().all(|reference| !lane.key.ends_with(&reference.lane)), "overlay lane {} has no manifest entry", lane.key);
            continue;
        }
        use std::hash::Hasher;
        let mut oracle=fnv::FnvHasher::default();oracle.write(lane.payload.as_bytes());let expected=spine.lanes.iter().find(|reference|lane.key.ends_with(&reference.lane)).unwrap();assert_eq!(expected.hash,format!("{:016x}",oracle.finish()));assert_eq!(expected.bytes as usize,lane.payload.as_bytes().len());
    }
    assert_eq!(serde_json::to_value(&spine).expect("serialize spine"), round_trip["spine"]);

    let mut merged = spine.clone();
    for lane in &lanes {
        assert!(merged.merge_lane(lane.key, lane.payload.clone()), "lane {} merges", lane.key);
    }
    assert!(!merged.merge_lane("puzzle3d-main-top", String::new()));
    merged.lanes = Vec::new();
    assert_eq!(merged, assembled);
}

#[test]
fn world3d_scene_spine_changes_only_for_the_lanes_that_changed() {
    let contract = world3d_lane_contract();
    let assembled = world3d_scene_from_json(&contract["roundTrip"]["assembled"]);
    let (first_spine, first_lanes) = assembled.split_lanes();

    let mut camera_moved = assembled.clone();
    camera_moved.camera_json = r#"{"position":[9,9,9],"target":[0,0,0]}"#.into();
    let (camera_spine, camera_lanes) = camera_moved.split_lanes();
    assert_ne!(camera_spine.camera_json, first_spine.camera_json);
    assert_eq!(camera_spine.lanes, first_spine.lanes, "no lane ref may change when only the camera moved");
    assert_eq!(camera_lanes, first_lanes, "no lane payload may change when only the camera moved");

    let mut instances_changed = assembled.clone();
    instances_changed.instances_json = r#"[{"id":"moved"}]"#.into();
    let (instances_spine, instances_lanes) = instances_changed.split_lanes();
    let changed: Vec<&str> = first_spine.lanes.iter().zip(&instances_spine.lanes).filter(|(before, after)| before != after).map(|(before, _)| before.lane.as_str()).collect();
    assert_eq!(changed, vec!["instances"]);
    let changed_payloads: Vec<&str> = first_lanes.iter().zip(&instances_lanes).filter(|(before, after)| before != after).map(|(before, _)| before.key).collect();
    assert_eq!(changed_payloads, vec![World3dSceneLane::Instances.body_key()]);
}

#[test]
fn a_selection_change_moves_no_spine_byte_and_publishes_only_the_overlay_lane() {
    let contract = world3d_lane_contract();
    let assembled = world3d_scene_from_json(&contract["roundTrip"]["assembled"]);
    let (first_spine, first_lanes) = assembled.split_lanes();
    let mut selection_changed = assembled.clone();
    selection_changed.selection_json = r#"{"method":"rectangle","mode":"replace","ids":["a"],"hoveredId":null}"#.into();
    let (selection_spine, selection_lanes) = selection_changed.split_lanes();
    assert_eq!(selection_spine, first_spine, "the selection is an overlay lane: no manifest entry, so the spine is byte-identical");
    assert_eq!(selection_spine.encode_pack().expect("spine packs"), first_spine.encode_pack().expect("spine packs"));
    let changed_payloads: Vec<&str> = first_lanes.iter().zip(&selection_lanes).filter(|(before, after)| before != after).map(|(before, _)| before.key).collect();
    assert_eq!(changed_payloads, vec![World3dSceneLane::Selection.body_key()]);
    let changed_carriers: Vec<&str> = first_lanes
        .iter()
        .zip(&selection_lanes)
        .filter(|(before, after)| World3dScene::carrier_text(before.key, before.payload.clone()) != World3dScene::carrier_text(after.key, after.payload.clone()))
        .map(|(before, _)| before.key)
        .collect();
    assert_eq!(changed_carriers, vec![World3dSceneLane::Selection.body_key()]);
    assert!(World3dScene::overlay_lane(World3dSceneLane::Selection.body_key()));
    assert!(World3dSceneLane::ALL.into_iter().filter(|lane| lane.overlay()).eq([World3dSceneLane::Selection]));
}

#[test]
fn an_overlay_carrier_is_self_describing_and_refuses_a_partial_arrival() {
    let contract = world3d_lane_contract();
    let assembled = world3d_scene_from_json(&contract["roundTrip"]["assembled"]);
    let (spine, lanes) = assembled.split_lanes();
    let selection = lanes.iter().find(|lane| lane.key == World3dSceneLane::Selection.body_key()).expect("the selection publishes a carrier");
    let text = World3dScene::carrier_text(selection.key, selection.payload.clone());
    assert_eq!(text, format!("{}\n{}", selection.payload.len(), selection.payload));
    assert_eq!(World3dScene::carrier_text(World3dSceneLane::Meshes.body_key(), "x".into()), "x", "a structure lane stays raw");
    let mut merged = spine.clone();
    assert!(merged.merge_carrier(selection.key, &text));
    assert_eq!(merged.selection_json, selection.payload);
    let mut torn = spine.clone();
    assert!(!torn.merge_carrier(selection.key, &text[..text.len() - 1]));
    assert!(!torn.merge_carrier(selection.key, &selection.payload), "an unwrapped text has no length header");
    assert_eq!(torn.selection_json, spine.selection_json);
}

#[test]
fn the_overlay_wire_matches_the_language_neutral_cases() {
    let contract = world3d_lane_contract();
    for case in contract["overlayWire"]["cases"].as_array().expect("wire cases") {
        let (payload, wire) = (case["payload"].as_str().expect("payload"), case["wire"].as_str().expect("wire"));
        assert_eq!(semio_ui_scene_doc::scene_overlay_wire(payload), wire);
        assert_eq!(semio_ui_scene_doc::scene_overlay_unwire(wire), Some(payload));
    }
    for refusal in contract["overlayWire"]["refusals"].as_array().expect("refusals") {
        assert_eq!(semio_ui_scene_doc::scene_overlay_unwire(refusal.as_str().expect("refusal")), None, "{refusal}");
    }
}

#[test]
fn scene_lane_hash_is_fnv1a64_hex_and_pins_the_declared_digests() {
    let contract = world3d_lane_contract();
    assert_eq!(contract["carrier"]["hash"].as_str(), Some("fnv1a64-hex"));
    assert_eq!(scene_lane_hash(""), "cbf29ce484222325");
    for entry in contract["roundTrip"]["spine"]["lanes"].as_array().expect("spine lanes") {
        let name = entry["lane"].as_str().expect("lane name");
        let lane = World3dSceneLane::from_name(name).expect("declared lane");
        let payload = contract["roundTrip"]["laneTexts"][lane.body_key()].as_str().expect("lane text");
        assert_eq!(scene_lane_hash(payload), entry["hash"].as_str().expect("hash"), "lane {name} hash");
        assert_eq!(payload.len() as u64, entry["bytes"].as_u64().expect("bytes"), "lane {name} bytes");
    }
}

#[test]
fn world3d_scene_spine_survives_the_pack_and_value_codecs_with_its_lane_manifest() {
    let contract = world3d_lane_contract();
    let assembled = world3d_scene_from_json(&contract["roundTrip"]["assembled"]);
    let (spine, _) = assembled.split_lanes();
    let packed = spine.encode_pack().expect("spine packs");
    assert!(packed.len() <= contract["carrier"]["docBytesMax"].as_u64().expect("docBytesMax") as usize);
    assert_eq!(World3dScene::decode_pack(&packed).expect("spine unpacks"), spine);
    assert_eq!(World3dScene::from_value(spine.to_value()).expect("spine round-trips as a value"), spine);
}

#[test]
fn a_nakagin_scale_world3d_scene_pages_per_lane_and_reassembles_losslessly() {
    let contract = world3d_lane_contract();
    let leaf_bytes = contract["carrier"]["leafBytes"].as_u64().expect("leafBytes") as usize;
    let doc_max = contract["carrier"]["docBytesMax"].as_u64().expect("docBytesMax") as usize;
    let instances = (0..720)
        .map(|index| format!(r#"{{"id":"capsule-{index:04}","meshId":"box","position":[{index},0,0],"rotation":[0,0,0,1],"scale":[1,1,1]}}"#))
        .collect::<Vec<_>>()
        .join(",");
    let vortices = (0..80)
        .map(|index| format!(r#"{{"id":"vortex-{index}","position":[0,{index},0],"strength":1}}"#))
        .collect::<Vec<_>>()
        .join(",");
    let references = (0..40).map(|index| format!(r#""ref-{index:03}""#)).collect::<Vec<_>>().join(",");
    let mut scene = World3dScene::base(
        r#"{"position":[4,4,4],"target":[0,0,0]}"#.into(),
        r#"[{"id":"box","kind":"box"}]"#.into(),
        format!("[{instances}]"),
        r#"{"method":"rectangle","mode":"replace","ids":[],"hoveredId":null}"#.into(),
    );
    scene.vortices_json = Some(format!("[{vortices}]"));
    scene.references_json = Some(format!("[{references}]"));
    scene.interaction_json = Some(r#"{"hoveredId":null,"gumball":null}"#.into());
    scene.lod_json = Some(r#"{"maxInstances":8000}"#.into());
    scene.chunking_json = Some(r#"{"chunkSize":64,"radius":8000}"#.into());
    scene.environment_json = Some(r#"{"exposure":1}"#.into());
    scene.domain_id = Some("puzzle3d".into());
    let packed = scene.encode_pack().expect("assembled packs");
    let measured_fault = contract["carrier"]["measuredFaultBytes"].as_u64().expect("measuredFaultBytes") as usize;
    assert!(packed.len() > measured_fault, "unsplit Nakagin-scale scene must exceed the measured {measured_fault}-byte fault, got {}", packed.len());

    let (spine, lanes) = scene.split_lanes();
    let spine_pack = spine.encode_pack().expect("spine packs");
    assert!(spine_pack.len() <= doc_max, "spine {} must fit the {}-byte fixed doc", spine_pack.len(), doc_max);
    assert!(!lanes.is_empty());
    for lane in &lanes {
        assert!(lane.payload.len() <= packed.len());
        let pages = lane.payload.as_bytes().chunks(leaf_bytes).count();
        assert!(pages >= 1);
        for page in lane.payload.as_bytes().chunks(leaf_bytes) {
            assert!(page.len() <= leaf_bytes, "lane {} page {} exceeds leafBytes", lane.key, page.len());
        }
    }
    let mut merged = spine.clone();
    for lane in &lanes {
        assert!(merged.merge_lane(lane.key, lane.payload.clone()));
    }
    merged.lanes = Vec::new();
    assert_eq!(merged, scene);
}

#[test]
fn world3d_empty_brush_preview_still_publishes_a_lane() {
    let mut assembled = World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into());
    assembled.brush_preview_json = Some(String::new());
    let (spine, lanes) = assembled.split_lanes();
    assert_eq!(spine.brush_preview_json.as_deref(), Some(""));
    let preview = lanes.iter().find(|lane| lane.key == World3dSceneLane::BrushPreview.body_key()).expect("empty preview still splits");
    assert_eq!(preview.payload, "");
    assert!(spine.lanes.iter().any(|lane| lane.lane == "brushPreview" && lane.bytes == 0));
}

#[test]
fn world3d_tool_run_trace_rides_its_own_optional_lane_and_merges_back() {
    let mut assembled = World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into());
    assembled.tool_run_trace = Some("AAQBDQQB".into());
    let (spine, lanes) = assembled.split_lanes();
    assert_eq!(spine.tool_run_trace, None);
    let trace = lanes.iter().find(|lane| lane.key == "framework.scene.world3d.toolRunTrace").expect("trace lane splits out");
    assert_eq!(trace.payload, "AAQBDQQB");
    assert!(spine.lanes.iter().any(|lane| lane.lane == "toolRunTrace" && lane.bytes == 8 && lane.hash == scene_lane_hash("AAQBDQQB")));
    let mut merged = spine.clone();
    for lane in &lanes {
        assert!(merged.merge_lane(lane.key, lane.payload.clone()));
    }
    merged.lanes = Vec::new();
    assert_eq!(merged, assembled);
    let idle = World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into());
    assert!(idle.split_lanes().1.iter().all(|lane| lane.key != World3dSceneLane::ToolRunTrace.body_key()), "an idle run publishes no trace carrier");
}
//#endregion 🚚️World3dSceneLanes

#[test]
fn committed_revision_round_trips_scene_codecs_and_validates_neutral_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🪪️committed-revision/🔣️.json")).expect("fixture");
    for row in fixture["cases"].as_array().unwrap() {
        let mut scene = World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into());
        scene.committed_revision = row["value"].as_str().map(str::to_owned);
        assert_eq!(scene.committed_revision_text().is_some(), row["valid"].as_bool().unwrap());
        let json = serde_json::to_value(&scene).unwrap();
        assert_eq!(serde_json::from_value::<World3dScene>(json).unwrap(), scene);
        assert_eq!(World3dScene::from_value(scene.to_value()).unwrap(), scene);
        assert_eq!(World3dScene::decode_pack(&scene.encode_pack().unwrap()).unwrap(), scene);
    }
}
