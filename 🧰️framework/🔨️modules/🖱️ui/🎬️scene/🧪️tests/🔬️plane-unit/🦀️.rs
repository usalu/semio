//! 🪧️ Unit proofs of the flat-surface scenes: canvas, board, tiled map, ink canvas and paint lane contracts and spine bounds.

use super::*;
use serde_json::Value;

//#region 🚚️World3dSceneLanes

#[test]
fn a_scene_without_lanes_still_publishes_its_whole_doc() {
    let scene = Canvas2dScene::base(1.0, 2.0, 3.0, "[]".into());
    let (spine, lanes) = scene.split_lanes();
    assert!(lanes.is_empty());
    assert_eq!(spine, scene);
}

//#endregion 🚚️World3dSceneLanes

//#region 🚚️Canvas2dSceneLanes
/// 🚚️ The canvas-2d twin of [`WORLD3D_SCENE_LANE_CONTRACT`].
const CANVAS2D_SCENE_LANE_CONTRACT: &str = include_str!("../🧫️fixtures/🚚️canvas2d-scene-lanes/🔣️.json");

fn canvas2d_lane_contract() -> Value {
    serde_json::from_str(CANVAS2D_SCENE_LANE_CONTRACT).expect("canvas-2d lane contract parses")
}

#[test]
fn canvas2d_scene_lanes_mirror_the_language_neutral_declaration() {
    let contract = canvas2d_lane_contract();
    assert_eq!(contract["schema"].as_str(), Some(Canvas2dScene::SCHEMA));
    assert_eq!(contract["laneKeyPrefix"].as_str(), Some(CANVAS2D_SCENE_LANE_KEY_PREFIX));
    let declared = contract["lanes"].as_array().expect("lanes array");
    assert_eq!(declared.len(), Canvas2dSceneLane::ALL.len());
    for (lane, entry) in Canvas2dSceneLane::ALL.into_iter().zip(declared) {
        assert_eq!(entry["lane"].as_str(), Some(lane.name()));
        assert_eq!(entry["field"].as_str(), Some(lane.field()));
        assert_eq!(entry["bodyKey"].as_str(), Some(lane.body_key()));
        assert_eq!(entry["optional"].as_bool(), Some(lane.optional()));
        assert_eq!(entry["overlay"].as_bool().unwrap_or(false), lane.overlay());
        assert_eq!(lane.body_key(), format!("{CANVAS2D_SCENE_LANE_KEY_PREFIX}{}", lane.name()));
        assert_eq!(Canvas2dSceneLane::from_body_key(lane.body_key()), Some(lane));
        assert_eq!(Canvas2dSceneLane::from_name(lane.name()), Some(lane));
    }
    assert_eq!(Canvas2dSceneLane::from_body_key("framework.scene.world3d.toolRunTrace"), None);
    let spine_fields: Vec<&str> = contract["spineFields"].as_array().expect("spineFields").iter().map(|field| field.as_str().expect("spine field")).collect();
    let mut probe = Canvas2dScene::base(0.0, 0.0, 1.0, "[]".into());
    probe.snapshot = Some(Canvas2dSnapshotLease::default());
    probe.tool_run_trace = Some(String::new());
    probe.lanes = vec![SceneLaneRef::default()];
    for key in serde_json::to_value(&probe).expect("serialize probe").as_object().expect("object").keys() {
        assert!(spine_fields.contains(&key.as_str()) || CANVAS2D_SCENE_LANE_FIELDS.contains(&key.as_str()), "scene field {key} is declared neither spine nor lane");
    }
}

#[test]
fn canvas2d_scene_splits_into_the_declared_lanes_and_merges_back() {
    let contract = canvas2d_lane_contract();
    let round_trip = &contract["roundTrip"];
    let assembled: Canvas2dScene = serde_json::from_value(round_trip["assembled"].clone()).expect("assembled scene");
    let (spine, lanes) = assembled.split_lanes();
    let expected_texts = round_trip["laneTexts"].as_object().expect("laneTexts object");
    assert_eq!(lanes.len(), expected_texts.len());
    for lane in &lanes {
        assert_eq!(Some(lane.payload.as_str()), expected_texts.get(lane.key).and_then(Value::as_str), "lane {} payload", lane.key);
    }
    assert_eq!(serde_json::to_value(&spine).expect("serialize spine"), round_trip["spine"]);
    assert_eq!(Canvas2dScene::decode_pack(&spine.encode_pack().expect("spine packs")).expect("spine unpacks"), spine);
    let mut merged = spine.clone();
    for lane in &lanes {
        assert!(merged.merge_lane(lane.key, lane.payload.clone()));
    }
    assert!(!merged.merge_lane("framework.scene.world3d.toolRunTrace", String::new()));
    merged.lanes = Vec::new();
    assert_eq!(merged, assembled);
}

#[test]
fn canvas2d_outline_pages_preserve_the_drawing_lane() {
    let contract = canvas2d_lane_contract();
    let paging = &contract["outlinePaging"];
    let layers = paging["layers"].as_str().expect("layers");
    let base = Canvas2dScene::base(0.0, 0.0, 1.0, layers.into());
    let (base_spine, _) = base.split_lanes();
    for outline in paging["pages"].as_array().expect("outline pages") {
        let text = serde_json::to_string(outline).expect("outline encodes");
        let mut scene = base.clone();
        scene.selection_outline_json = Some(text.clone());
        assert_eq!(Canvas2dScene::decode_pack(&scene.encode_pack().unwrap()).unwrap(), scene);
        assert_eq!(Canvas2dScene::from_value(scene.to_value()).unwrap(), scene);
        let (mut spine, lanes) = scene.split_lanes();
        assert_eq!(spine.lanes[0], base_spine.lanes[0]);
        assert_eq!(spine.selection_outline_json, None);
        assert_eq!(lanes.len(), 2);
        assert_eq!(lanes[0].payload, layers);
        assert_eq!(lanes[1].key, Canvas2dSceneLane::SelectionOutline.body_key());
        assert_eq!(lanes[1].payload, text);
        for lane in lanes {
            assert!(spine.merge_lane(lane.key, lane.payload));
        }
        spine.lanes.clear();
        assert_eq!(spine, scene);
    }
}

#[test]
fn canvas2d_diagram_layers_that_exceed_the_surface_doc_round_trip() {
    use std::hash::Hasher;

    let contract = canvas2d_lane_contract();
    let large = &contract["largeLayers"];
    let count = large["count"].as_u64().unwrap() as usize;
    let layer = large["layerJson"].as_str().unwrap();
    let layers = format!("[{}]", vec![layer; count].join(","));
    assert_eq!(serde_json::from_str::<Vec<Value>>(&layers).unwrap().len(), count);
    let expected: SceneLaneRef = serde_json::from_value(large["reference"].clone()).unwrap();
    let mut reference_hash = fnv::FnvHasher::default();
    reference_hash.write(layers.as_bytes());
    assert_eq!(format!("{:016x}", reference_hash.finish()), expected.hash);
    let scene = Canvas2dScene::base(0.0, 0.0, 1.0, layers.clone());
    assert!(ui_contract::UiFixedBytes::try_from_vec(scene.encode_pack().unwrap()).is_err());

    let (spine, lanes) = scene.split_lanes();
    assert_eq!(spine.lanes, [expected]);
    assert_eq!(spine.layers_json, "[]");
    assert!(ui_contract::UiFixedBytes::try_from_vec(spine.encode_pack().unwrap()).is_ok());
    let [lane] = lanes.try_into().unwrap();
    let SceneLanePayload { key, payload } = lane;
    let mut restored = spine;
    assert!(restored.merge_lane(key, payload));
    assert_eq!(restored.layers_json, layers);
}

#[test]
fn the_overlay_layers_fold_onto_the_structure_layers_and_move_no_spine_byte() {
    let contract = canvas2d_lane_contract();
    for case in contract["foldedLayers"]["cases"].as_array().expect("fold cases") {
        let mut scene = Canvas2dScene::base(0.0, 0.0, 1.0, case["layers"].as_str().expect("layers").into());
        scene.overlay_layers_json = case["overlay"].as_str().map(str::to_owned);
        assert_eq!(scene.folded_layers_json(), case["folded"].as_str().expect("folded"), "fold of {case}");
    }
    let base = Canvas2dScene::base(0.0, 0.0, 1.0, r#"[{"id":"a"}]"#.into());
    let (base_spine, base_lanes) = base.split_lanes();
    let mut picked = base.clone();
    picked.overlay_layers_json = Some(r#"[{"id":"sel-node-n1","overlay":true}]"#.into());
    let (picked_spine, picked_lanes) = picked.split_lanes();
    assert_eq!(picked_spine, base_spine, "an overlay carries no manifest entry, so the spine is byte-identical");
    assert_eq!(base_lanes.len() + 1, picked_lanes.len());
    let overlay = picked_lanes.iter().find(|lane| lane.key == Canvas2dSceneLane::OverlayLayers.body_key()).expect("the overlay publishes one carrier");
    assert!(Canvas2dScene::overlay_lane(overlay.key));
    assert!(!Canvas2dScene::overlay_lane(Canvas2dSceneLane::Layers.body_key()));
    let mut cleared = picked.clone();
    cleared.overlay_layers_json = Some("[]".into());
    assert!(cleared.split_lanes().1.iter().all(|lane| lane.key != overlay.key), "an empty overlay publishes no carrier");
    let mut merged = picked_spine;
    for lane in &picked_lanes {
        assert!(merged.merge_carrier(lane.key, &Canvas2dScene::carrier_text(lane.key, lane.payload.clone())));
    }
    assert_eq!(merged.folded_layers_json(), r#"[{"id":"a"},{"id":"sel-node-n1","overlay":true}]"#);
    let torn = Canvas2dScene::carrier_text(overlay.key, overlay.payload.clone());
    let mut fresh = Canvas2dScene::base(0.0, 0.0, 1.0, "[]".into());
    assert!(!fresh.merge_carrier(overlay.key, &torn[..torn.len() - 1]), "a partial arrival is refused");
    assert_eq!(fresh.overlay_layers_json, None);
}
//#endregion 🚚️Canvas2dSceneLanes

//#region 🚚️Board2dSceneLanes
/// 📜️ The board-2d twin of [`CANVAS2D_SCENE_LANE_CONTRACT`].
const BOARD2D_SCENE_LANE_CONTRACT: &str = include_str!("../🧫️fixtures/🚚️board2d-scene-lanes/🔣️.json");

fn board2d_lane_contract() -> Value {
    serde_json::from_str(BOARD2D_SCENE_LANE_CONTRACT).expect("board-2d lane contract parses")
}

#[test]
fn board2d_scene_lanes_mirror_the_language_neutral_declaration() {
    let contract = board2d_lane_contract();
    assert_eq!(contract["schema"].as_str(), Some(Board2dScene::SCHEMA));
    assert_eq!(contract["laneKeyPrefix"].as_str(), Some(BOARD2D_SCENE_LANE_KEY_PREFIX));
    let declared = contract["lanes"].as_array().expect("lanes array");
    assert_eq!(declared.len(), Board2dSceneLane::ALL.len());
    for (lane, entry) in Board2dSceneLane::ALL.into_iter().zip(declared) {
        assert_eq!(entry["lane"].as_str(), Some(lane.name()));
        assert_eq!(entry["field"].as_str(), Some(lane.field()));
        assert_eq!(entry["bodyKey"].as_str(), Some(lane.body_key()));
        assert_eq!(entry["optional"].as_bool(), Some(lane.optional()));
        assert_eq!(lane.body_key(), format!("{BOARD2D_SCENE_LANE_KEY_PREFIX}{}", lane.name()));
        assert_eq!(Board2dSceneLane::from_body_key(lane.body_key()), Some(lane));
        assert_eq!(Board2dSceneLane::from_name(lane.name()), Some(lane));
    }
    assert_eq!(Board2dSceneLane::from_body_key(Canvas2dSceneLane::ToolRunTrace.body_key()), None);
    let spine_fields: Vec<&str> = contract["spineFields"].as_array().expect("spineFields").iter().map(|field| field.as_str().expect("spine field")).collect();
    let mut probe = Board2dScene::base("{}".into(), "{}".into(), true);
    probe.hovered_id = Some(String::new());
    probe.active_utility = Some(String::new());
    probe.placement_naming = Some(String::new());
    probe.tool_run_trace = Some(String::new());
    probe.lanes = vec![SceneLaneRef::default()];
    for key in serde_json::to_value(&probe).expect("serialize probe").as_object().expect("object").keys() {
        assert!(spine_fields.contains(&key.as_str()) || BOARD2D_SCENE_LANE_FIELDS.contains(&key.as_str()), "scene field {key} is declared neither spine nor lane");
    }
}

#[test]
fn board2d_scene_splits_into_the_declared_lanes_and_merges_back() {
    let contract = board2d_lane_contract();
    let round_trip = &contract["roundTrip"];
    let assembled: Board2dScene = serde_json::from_value(round_trip["assembled"].clone()).expect("assembled scene");
    let (spine, lanes) = assembled.split_lanes();
    let expected_texts = round_trip["laneTexts"].as_object().expect("laneTexts object");
    assert_eq!(lanes.len(), expected_texts.len());
    for lane in &lanes {
        assert_eq!(Some(lane.payload.as_str()), expected_texts.get(lane.key).and_then(Value::as_str), "lane {} payload", lane.key);
    }
    assert_eq!(serde_json::to_value(&spine).expect("serialize spine"), round_trip["spine"]);
    assert_eq!(Board2dScene::decode_pack(&spine.encode_pack().expect("spine packs")).expect("spine unpacks"), spine);
    assert_eq!(Board2dScene::from_value(assembled.to_value()).expect("value round trip"), assembled);
    let mut merged = spine.clone();
    for lane in &lanes {
        assert!(merged.merge_lane(lane.key, lane.payload.clone()));
    }
    assert!(!merged.merge_lane(Canvas2dSceneLane::ToolRunTrace.body_key(), String::new()));
    merged.lanes = Vec::new();
    assert_eq!(merged, assembled);
    let idle = Board2dScene::base("{}".into(), "{}".into(), false);
    let idle_lanes = idle.split_lanes().1;
    assert_eq!(idle_lanes.len(), 1, "an idle board publishes its fixture carrier and no trace carrier");
    assert_eq!(idle_lanes[0].key, Board2dSceneLane::Snapshot.body_key());
}
#[test]
fn board2d_selection_uses_a_lane_only_above_the_utf8_limit() {
    let contract = board2d_lane_contract();
    let limit = contract["selectionInlineByteLimit"].as_u64().unwrap() as usize;
    for row in contract["selectionCases"].as_array().unwrap() {
        let stem = row["stem"].as_str().unwrap();
        let count = row["count"].as_u64().unwrap();
        let ids: Vec<_> = (0..count).map(|index| format!("{stem}:{index}")).collect();
        let selection = serde_json::to_string(&ids).unwrap();
        let paged = row["paged"].as_bool().unwrap();
        assert_eq!(selection.len() > limit, paged);
        let mut scene = Board2dScene::base("{}".into(), "{}".into(), true);
        scene.selection_json = selection.clone();
        let (mut spine, lanes) = scene.split_lanes();
        let lane = lanes.iter().find(|lane| lane.key == Board2dSceneLane::Selection.body_key());
        assert_eq!(lane.is_some(), paged);
        if let Some(lane) = lane {
            assert_eq!(spine.selection_json, "[]");
            assert_eq!(lane.payload, selection);
            assert!(spine.merge_lane(lane.key, lane.payload.clone()));
        }
        assert_eq!(spine.selection_json, selection);
    }
    for length in [limit, limit + 1] {
        let mut scene = Board2dScene::base("{}".into(), "{}".into(), true);
        scene.selection_json = format!("[\"{}\"]", "x".repeat(length - 4));
        assert_eq!(scene.selection_json.len(), length);
        let (spine, lanes) = scene.split_lanes();
        assert_eq!(lanes.iter().any(|lane| lane.key == Board2dSceneLane::Selection.body_key()), length > limit);
        assert_eq!(spine.selection_json.len(), if length > limit { 2 } else { length });
    }
}

//#endregion 🚚️Board2dSceneLanes

//#region 🚚️TiledMapSceneLanes
/// 🀄️ The tiled-map twin of [`BOARD2D_SCENE_LANE_CONTRACT`].
const TILEDMAP_SCENE_LANE_CONTRACT: &str = include_str!("../🧫️fixtures/🚚️tiledmap-scene-lanes/🔣️.json");

fn tiledmap_lane_contract() -> Value {
    serde_json::from_str(TILEDMAP_SCENE_LANE_CONTRACT).expect("tiled-map lane contract parses")
}

#[test]
fn tiledmap_scene_lanes_mirror_the_language_neutral_declaration() {
    let contract = tiledmap_lane_contract();
    assert_eq!(contract["schema"].as_str(), Some(TiledMapScene::SCHEMA));
    assert_eq!(contract["laneKeyPrefix"].as_str(), Some(TILEDMAP_SCENE_LANE_KEY_PREFIX));
    let declared = contract["lanes"].as_array().expect("lanes array");
    assert_eq!(declared.len(), TiledMapSceneLane::ALL.len());
    for (lane, entry) in TiledMapSceneLane::ALL.into_iter().zip(declared) {
        assert_eq!(entry["lane"].as_str(), Some(lane.name()));
        assert_eq!(entry["field"].as_str(), Some(lane.field()));
        assert_eq!(entry["bodyKey"].as_str(), Some(lane.body_key()));
        assert_eq!(entry["optional"].as_bool(), Some(lane.optional()));
        assert_eq!(lane.body_key(), format!("{TILEDMAP_SCENE_LANE_KEY_PREFIX}{}", lane.name()));
        assert_eq!(TiledMapSceneLane::from_body_key(lane.body_key()), Some(lane));
        assert_eq!(TiledMapSceneLane::from_name(lane.name()), Some(lane));
    }
    assert_eq!(TiledMapSceneLane::from_body_key(Board2dSceneLane::Snapshot.body_key()), None);
    let spine_fields: Vec<&str> = contract["spineFields"].as_array().expect("spineFields").iter().map(|field| field.as_str().expect("spine field")).collect();
    let mut probe = TiledMapScene::base("{}".into(), "{}".into());
    probe.lanes = vec![SceneLaneRef::default()];
    for key in serde_json::to_value(&probe).expect("serialize probe").as_object().expect("object").keys() {
        assert!(spine_fields.contains(&key.as_str()) || TILEDMAP_SCENE_LANE_FIELDS.contains(&key.as_str()), "scene field {key} is declared neither spine nor lane");
    }
}

/// 🗺️ The gis `demo` map is 59 667 bytes of descriptor — the surface doc is a hard 32 KiB that cannot
/// page, so before this lane `scene_surface.encode` refused the whole surface and the gis window
/// never published. The spine has to stay bounded no matter how large the fixture gets.
#[test]
fn tiledmap_scene_splits_into_the_declared_lanes_and_merges_back() {
    let contract = tiledmap_lane_contract();
    let round_trip = &contract["roundTrip"];
    let assembled: TiledMapScene = serde_json::from_value(round_trip["assembled"].clone()).expect("assembled scene");
    let (spine, lanes) = assembled.split_lanes();
    let expected_texts = round_trip["laneTexts"].as_object().expect("laneTexts object");
    assert_eq!(lanes.len(), expected_texts.len());
    for lane in &lanes {
        assert_eq!(Some(lane.payload.as_str()), expected_texts.get(lane.key).and_then(Value::as_str), "lane {} payload", lane.key);
    }
    assert_eq!(serde_json::to_value(&spine).expect("serialize spine"), round_trip["spine"]);
    assert_eq!(TiledMapScene::decode_pack(&spine.encode_pack().expect("spine packs")).expect("spine unpacks"), spine);
    assert_eq!(TiledMapScene::from_value(assembled.to_value()).expect("value round trip"), assembled);
    let mut merged = spine.clone();
    for lane in &lanes {
        assert!(merged.merge_lane(lane.key, lane.payload.clone()));
    }
    assert!(!merged.merge_lane(Board2dSceneLane::Snapshot.body_key(), String::new()));
    merged.lanes = Vec::new();
    assert_eq!(merged, assembled);
    let mut huge = TiledMapScene::base("x".repeat(ui_contract::UI_FIXED_BYTES * 2), "{}".into());
    huge.selection_json = "s".repeat(ui_contract::UI_FIXED_BYTES * 2);
    let (huge_spine, huge_lanes) = huge.split_lanes();
    assert_eq!(huge_lanes.len(), 2);
    assert!(huge_spine.encode_pack().expect("spine packs").len() < ui_contract::UI_FIXED_BYTES, "the spine stays admissible however large the map fixture is");
}
//#endregion 🚚️TiledMapSceneLanes

/// ⚖️ Law: `InkCanvasScene`'s TWO encoders — serde (`rename_all = "camelCase"`, the pack wire every
/// producer actually travels) and its hand-written `ToValue`/`FromValue` — must spell the document
/// payload identically. They did not: `ToValue` wrote `"snapshotJson"` while serde wrote
/// `"documentJson"`, which is the key React's `InkCanvasHost` reads (`parseInkScene(scene?.documentJson)`,
/// `🖋️InkCanvasHost/🟦️.tsx:971`). A scene handed to the DSL-value transport therefore carried a key
/// nothing read, and the document silently vanished.
#[test]
fn ink_canvas_document_payload_is_document_json_on_both_encoders() {
    let mut scene = InkCanvasScene::base("{\"items\":[]}".into(), "selectDirect".into(), "composite".into(), true);
    scene.interaction_domain = Some(InkCanvasInteractionDomain { id: "blocks".into(), granularity_id: "block".into() });
    let json = serde_json::to_value(&scene).expect("serialize");
    assert_eq!(json.get("documentJson").and_then(Value::as_str), Some("{\"items\":[]}"), "serde must spell React's own key");
    assert!(json.get("snapshotJson").is_none(), "the camelCase holdout must be gone from the serde wire");
    let value = scene.to_value();
    let entries = match &value {
        DslValue::Object(entries) => entries.clone(),
        other => panic!("ink canvas scene encodes as an object, got {other:?}"),
    };
    assert!(entries.iter().any(|(key, _)| key == "documentJson"), "ToValue must spell the same key as serde: {:?}", entries.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>());
    assert!(!entries.iter().any(|(key, _)| key == "snapshotJson"));
    assert_eq!(InkCanvasScene::from_value(value).expect("value round trip"), scene);
    assert_eq!(json["interactionDomain"], serde_json::json!({ "id": "blocks", "granularityId": "block" }));
    assert_eq!(serde_json::from_value::<InkCanvasScene>(json).expect("serde round trip"), scene);

    let bare = InkCanvasScene::base("{}".into(), "selectDirect".into(), "composite".into(), true);
    assert!(serde_json::to_value(&bare).expect("serialize bare").get("interactionDomain").is_none());
    for invalid in [
        serde_json::json!({ "id": "blocks" }),
        serde_json::json!({ "granularityId": "block" }),
        serde_json::json!({ "id": "", "granularityId": "block" }),
        serde_json::json!({ "id": "blocks", "granularityId": "" }),
        serde_json::json!({ "id": "blocks", "granularityId": "block", "domainId": "legacy" }),
    ] {
        assert!(serde_json::from_value::<InkCanvasInteractionDomain>(invalid).is_err());
    }
    for invalid in [
        DslValue::Object(vec![("id".into(), DslValue::String("blocks".into()))]),
        DslValue::Object(vec![("id".into(), DslValue::String(String::new())), ("granularityId".into(), DslValue::String("block".into()))]),
        DslValue::Object(vec![("id".into(), DslValue::String("blocks".into())), ("granularityId".into(), DslValue::String("block".into())), ("domainId".into(), DslValue::String("legacy".into()))]),
        DslValue::Object(vec![("id".into(), DslValue::String("blocks".into())), ("id".into(), DslValue::String("duplicate".into())), ("granularityId".into(), DslValue::String("block".into()))]),
    ] {
        assert!(InkCanvasInteractionDomain::from_value(invalid).is_err());
    }
}

//#region 🚚️Paint2dSceneLanes
/// 🖌️ The paint-2d twin of [`CANVAS2D_SCENE_LANE_CONTRACT`].
const PAINT2D_SCENE_LANE_CONTRACT: &str = include_str!("../🧫️fixtures/🚚️paint2d-scene-lanes/🔣️.json");

#[test]
fn paint2d_editing_options_preserve_the_neutral_carrier(){
    let fixture:Value=serde_json::from_str(include_str!("../🧫️fixtures/🎚️paint2d-editing/🔣️.json")).unwrap();
    let options:Paint2dEditingOptions=serde_json::from_value(fixture["options"].clone()).unwrap();
    assert!(options.paint_tools.magic_contiguous);
    assert_eq!(serde_json::to_value(&options).unwrap(),fixture["options"]);
    assert_eq!(Paint2dEditingOptions::from_value(options.to_value()).unwrap(),options);
    let mut scene=paint2d_probe_scene();scene.editing_options=options.clone();
    let (spine,_)=scene.split_lanes();assert_eq!(spine.editing_options,options);
    assert_eq!(Paint2dScene::from_value(scene.to_value()).unwrap(),scene);
    let edge:Paint2dEditingOptions=serde_json::from_value(fixture["edge"].clone()).unwrap();assert!(!edge.paint_tools.magic_contiguous);assert_eq!(serde_json::to_value(&edge).unwrap(),fixture["edge"]);assert_eq!(Paint2dEditingOptions::from_value(edge.to_value()).unwrap(),edge);
    let mut missing=fixture["edge"].clone();missing["paintTools"].as_object_mut().unwrap().remove("magicContiguous");assert!(serde_json::from_value::<Paint2dEditingOptions>(missing).is_err());
    let DslValue::Object(mut tools)=edge.paint_tools.to_value() else { panic!("paint tools object") };tools.retain(|(field,_)|field!="magicContiguous");assert!(Paint2dPaintTools::from_value(DslValue::Object(tools)).is_err());
    let mut invalid_type=fixture["edge"].clone();invalid_type["paintTools"]["magicContiguous"]=Value::String("false".into());assert!(serde_json::from_value::<Paint2dEditingOptions>(invalid_type).is_err());
    let DslValue::Object(mut tools)=edge.paint_tools.to_value() else { panic!("paint tools object") };tools.iter_mut().find(|(field,_)|field=="magicContiguous").unwrap().1=DslValue::String("false".into());assert!(Paint2dPaintTools::from_value(DslValue::Object(tools)).is_err());
    for invalid in fixture["invalid"].as_array().unwrap(){assert!(serde_json::from_value::<Paint2dEditingOptions>(invalid.clone()).is_err());}
    let DslValue::Object(entries)=options.to_value()else{panic!("options object")};
    let mut unknown=entries.clone();unknown.push(("extra".into(),DslValue::Bool(true)));assert!(Paint2dEditingOptions::from_value(DslValue::Object(unknown)).is_err());
    let mut duplicate=entries.clone();duplicate.push(entries[0].clone());assert!(Paint2dEditingOptions::from_value(DslValue::Object(duplicate)).is_err());
    let mut invalid=options.clone();invalid.image_grid.width=0;assert!(Paint2dEditingOptions::from_value(invalid.to_value()).is_err());
    let schema: Value = serde_json::from_str(include_str!("../../🎬️scenes/🖼️plane/🎨️paint2d-scene/🎚️editing/🧬️schema/🔣️.json")).unwrap();
    for kind in schema["properties"]["filterKind"]["enum"].as_array().unwrap() {
        let mut supported = options.clone();
        supported.filter_kind = kind.as_str().unwrap().to_string();
        assert_eq!(Paint2dEditingOptions::from_value(supported.to_value()).unwrap(), supported);
    }
    invalid=options.clone();invalid.filter_kind="sepia".into();assert!(Paint2dEditingOptions::from_value(invalid.to_value()).is_err());
}

#[test]
fn paint2d_selection_cancellation_preserves_exact_scoped_authority(){
    let fixture:Value=serde_json::from_str(include_str!("../🧫️fixtures/⎋️paint2d-selection/🔣️.json")).unwrap();
    let authority:Paint2dSelectionCancellation=serde_json::from_value(fixture.clone()).unwrap();
    assert_eq!(serde_json::to_value(&authority).unwrap(),fixture);
    assert_eq!(Paint2dSelectionCancellation::from_value(authority.to_value()).unwrap(),authority);
    let mut scene=paint2d_probe_scene();scene.selection_cancellation=Some(authority);
    let(spine,_)=scene.split_lanes();assert_eq!(spine.selection_cancellation,scene.selection_cancellation);
    assert_eq!(Paint2dScene::from_value(scene.to_value()).unwrap(),scene);
}

#[test]
fn paint2d_selection_cancellation_codecs_refuse_the_same_invalid_authorities(){
    let valid:Value=serde_json::from_str(include_str!("../🧫️fixtures/⎋️paint2d-selection/🔣️.json")).unwrap();
    let invalid:Value=serde_json::from_str(include_str!("../🧫️fixtures/⎋️paint2d-selection/invalid.json")).unwrap();
    let authority:Paint2dSelectionCancellation=serde_json::from_value(valid.clone()).unwrap();let DslValue::Object(entries)=authority.to_value()else{panic!("cancellation object")};
    let refuse=|value:Value,entries:Vec<(String,DslValue)>|{assert!(serde_json::from_value::<Paint2dSelectionCancellation>(value).is_err());assert!(Paint2dSelectionCancellation::from_value(DslValue::Object(entries)).is_err());};
    for row in invalid["cases"].as_array().unwrap(){let field=row["field"].as_str().unwrap();let mut value=valid.clone();value.as_object_mut().unwrap().insert(field.into(),row["value"].clone());let mut entries=entries.clone();entries.retain(|(key,_)|key!=field);let scalar=match &row["value"]{Value::Null=>DslValue::Null,Value::Bool(value)=>value.to_value(),Value::String(value)=>value.to_value(),Value::Number(value)=>value.as_i64().map_or_else(||value.as_f64().unwrap().to_value(),|value|value.to_value()),_=>panic!("scalar cancellation fixture")};entries.push((field.into(),scalar));refuse(value,entries);}
    for field in invalid["missing"].as_array().unwrap(){let field=field.as_str().unwrap();let mut value=valid.clone();value.as_object_mut().unwrap().remove(field);let mut entries=entries.clone();entries.retain(|(key,_)|key!=field);refuse(value,entries);}
    for field in invalid["duplicate"].as_array().unwrap(){let mut duplicate=entries.clone();duplicate.push(entries.iter().find(|(key,_)|key==field.as_str().unwrap()).unwrap().clone());assert!(Paint2dSelectionCancellation::from_value(DslValue::Object(duplicate)).is_err());}
}

fn paint2d_lane_contract() -> Value {
    serde_json::from_str(PAINT2D_SCENE_LANE_CONTRACT).expect("paint-2d lane contract parses")
}

#[test]
fn paint2d_scene_lanes_mirror_the_language_neutral_declaration() {
    let contract = paint2d_lane_contract();
    assert_eq!(contract["schema"].as_str(), Some(Paint2dScene::SCHEMA));
    assert_eq!(contract["laneKeyPrefix"].as_str(), Some(PAINT2D_SCENE_LANE_KEY_PREFIX));
    let declared = contract["lanes"].as_array().expect("lanes array");
    assert_eq!(declared.len(), Paint2dSceneLane::ALL.len());
    for (lane, entry) in Paint2dSceneLane::ALL.into_iter().zip(declared) {
        assert_eq!(entry["lane"].as_str(), Some(lane.name()));
        assert_eq!(entry["field"].as_str(), Some(lane.field()));
        assert_eq!(entry["bodyKey"].as_str(), Some(lane.body_key()));
        assert_eq!(entry["optional"].as_bool(), Some(lane.optional()));
        assert_eq!(lane.body_key(), format!("{PAINT2D_SCENE_LANE_KEY_PREFIX}{}", lane.name()));
        assert_eq!(Paint2dSceneLane::from_body_key(lane.body_key()), Some(lane));
        assert_eq!(Paint2dSceneLane::from_name(lane.name()), Some(lane));
    }
    assert_eq!(Paint2dSceneLane::from_body_key(Canvas2dSceneLane::ToolRunTrace.body_key()), None);
    let spine_fields: Vec<&str> = contract["spineFields"].as_array().expect("spineFields").iter().map(|field| field.as_str().expect("spine field")).collect();
    let mut probe = paint2d_probe_scene();
    probe.hovered_id = Some(String::new());
    probe.composite_viewport_json = Some(String::new());
    probe.lanes = vec![SceneLaneRef::default()];
    for key in serde_json::to_value(&probe).expect("serialize probe").as_object().expect("object").keys() {
        assert!(spine_fields.contains(&key.as_str()) || PAINT2D_SCENE_LANE_FIELDS.contains(&key.as_str()), "scene field {key} is declared neither spine nor lane");
    }
}

fn paint2d_probe_scene() -> Paint2dScene {
    Paint2dScene {
        document_sync_json: "{}".into(),
        assets_json: "[]".into(),
        camera_json: "{}".into(),
        selection_json: "[]".into(),
        hovered_id: None,
        active_utility: "brush".into(),
        brush_size: 4.0,
        brush_opacity: 1.0,
        brush_color: "#e07020".into(),
        brush_hardness: 0.25,
        paint_target:"pixels".into(),mask_value:255,fill_tolerance:24,pixel_selection_json:None,
        editing_options: Paint2dEditingOptions { filter_kind: "brightness".into(), filter_amount: 0.0, image_grid: Paint2dImageGrid { x: 0, y: 0, width: 512, height: 512, bilinear: true }, view_aids: Default::default(), paint_tools: Default::default() },selection_cancellation:None, selection_merge: None, composite_window_id: None, composite_camera_json: None,
        view_mode: "composite".into(),
        composite_viewport_json: None,
        text_edit: None,
        lanes: Vec::new(),
    }
}

/// ✂️ Document, assets and optional pixel coverage preserve their exact paged payloads.
#[test]
fn paint2d_scene_splits_into_the_declared_lanes_and_merges_back() {
    let contract = paint2d_lane_contract();
    let round_trip = &contract["roundTrip"];
    let assembled: Paint2dScene = serde_json::from_value(round_trip["assembled"].clone()).expect("assembled scene");
    let (spine, lanes) = assembled.split_lanes();
    let expected_texts = round_trip["laneTexts"].as_object().expect("laneTexts object");
    assert_eq!(lanes.len(), expected_texts.len());
    for lane in &lanes {
        assert_eq!(Some(lane.payload.as_str()), expected_texts.get(lane.key).and_then(Value::as_str), "lane {} payload", lane.key);
        use std::hash::Hasher;
        let mut oracle=fnv::FnvHasher::default();oracle.write(lane.payload.as_bytes());let expected=spine.lanes.iter().find(|reference|lane.key.ends_with(&reference.lane)).unwrap();assert_eq!(expected.hash,format!("{:016x}",oracle.finish()));assert_eq!(expected.bytes as usize,lane.payload.as_bytes().len());
    }
    assert_eq!(serde_json::to_value(&spine).expect("serialize spine"), round_trip["spine"]);
    assert_eq!(Paint2dScene::decode_pack(&spine.encode_pack().expect("spine packs")).expect("spine unpacks"), spine);
    assert_eq!(Paint2dScene::from_value(assembled.to_value()).expect("value round trip"), assembled);
    let mut merged = spine.clone();
    for lane in &lanes {
        assert!(merged.merge_lane(lane.key, lane.payload.clone()));
    }
    assert!(!merged.merge_lane(Canvas2dSceneLane::ToolRunTrace.body_key(), String::new()));
    merged.lanes = Vec::new();
    assert_eq!(merged, assembled);
}

/// 📕️ The defect this lane set closes: a raster document larger than the fixed surface doc used to
/// refuse admission entirely, because `Paint2dScene` had no `split_lanes` override at all.
#[test]
fn paint2d_spine_stays_inside_the_fixed_surface_doc_for_an_oversized_document() {
    let mut oversized = paint2d_probe_scene();
    oversized.document_sync_json = "x".repeat(64 * 1024);
    oversized.assets_json = "y".repeat(64 * 1024);
    oversized.pixel_selection_json=Some("s".repeat(40000));
    let (spine, lanes) = oversized.split_lanes();
    assert_eq!(lanes.len(), 3);
    let packed = spine.encode_pack().expect("oversized spine still packs");
    assert!(packed.len() < 4096, "the paint-2d spine must stay tiny whatever the document size, got {} bytes", packed.len());
    assert!(ui_contract::UiFixedBytes::try_from_vec(packed).is_ok(), "the spine must fit the fixed surface doc");
}
//#endregion 🚚️Paint2dSceneLanes

#[test]
fn paint2d_absent_pixel_selection_emits_no_coverage_lane(){
    let (spine,lanes)=paint2d_probe_scene().split_lanes();
    assert!(spine.pixel_selection_json.is_none());
    assert_eq!(lanes.len(),2);
    assert!(!spine.lanes.iter().any(|lane|lane.lane=="pixelSelection"));
}

#[test]
fn paint2d_window_selection_merge_is_projected_and_validated() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("../../🎬️scenes/🖼️plane/🎨️paint2d-scene/🎯️selection-merge/🧬️schema/🔣️.json")).unwrap();
    let mut scene = paint2d_probe_scene();
    for mode in contract["enum"].as_array().unwrap() {
        let mode = mode.as_str().unwrap();
        scene.selection_merge = Some(mode.into());
        let value = scene.to_value();
        assert_eq!(Paint2dScene::from_value(value).unwrap(), scene);
        let wire = serde_json::to_value(&scene).unwrap();
        assert_eq!(wire["selectionMerge"], mode);
        assert_eq!(serde_json::from_value::<Paint2dScene>(wire).unwrap(), scene);
        assert_eq!(scene.split_lanes().0.selection_merge.as_deref(), Some(mode));
    }
    scene.selection_merge = Some("toggle".into());
    assert!(Paint2dScene::from_value(scene.to_value()).is_err());
    assert!(serde_json::from_value::<Paint2dScene>(serde_json::to_value(&scene).unwrap()).is_err());
}

//#region 🧱️Canvas2dLayerChunks
#[test]
fn canvas2d_layer_chunks_patched_by_key_equal_the_full_picture_after_random_edits() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧱️canvas2d-layer-chunks/🔣️.json")).expect("chunk fixture");
    let number = |key: &str| contract[key].as_u64().expect("number") as usize;
    let capacity = number("capacity");
    for seed in contract["seeds"].as_array().expect("seeds") {
        let mut state = seed.as_u64().expect("seed");
        let mut word = move |bound: usize| { state = state * 48271 % 2_147_483_647; state as usize % bound };
        let mut next = 0usize;
        let mut record = |word: &mut dyn FnMut(usize) -> usize| {
            next += 1;
            (next, word(1000), word(40))
        };
        let mut records: Vec<(usize, usize, usize)> = (0..number("records")).map(|_| record(&mut word)).collect();
        let mut held = std::collections::BTreeMap::<String, String>::new();
        let (mut resent, mut total) = (0usize, 0usize);
        for step in 0..number("steps") {
            match if records.len() < 2 { 0 } else { word(4) } {
                0 => { let at = word(records.len() + 1); let added = record(&mut word); records.insert(at, added); }
                1 => { let at = word(records.len()); records[at].1 = word(1000); records[at].2 = word(40); }
                2 => { let at = word(records.len()); records.remove(at); }
                _ => { let from = word(records.len()); let moved = records.remove(from); let to = word(records.len() + 1); records.insert(to, moved); }
            }
            let payload = format!("[{}]", records.iter().map(|(id, value, label)| format!(r#"{{"id":"layer-{id}","value":{value},"label":"{}"}}"#, "x".repeat(*label))).collect::<Vec<_>>().join(","));
            let chunks = canvas2d_layer_chunks(&payload, capacity);
            let mut order = Vec::new();
            for (key, text) in &chunks {
                assert!(text.len() <= capacity, "a chunk fits its leaf");
                assert!(!order.contains(key), "chunk keys are unique");
                if held.get(key).map(String::as_str) != Some(*text) {
                    if step > 0 { resent += text.len(); }
                    held.insert(key.clone(), (*text).to_owned());
                }
                order.push(key.clone());
            }
            held.retain(|key, _| order.contains(key));
            let assembled: String = order.iter().map(|key| held[key].as_str()).collect();
            assert_eq!(assembled, payload);
            assert_eq!(serde_json::from_str::<Vec<serde_json::Value>>(&assembled).expect("array").len(), records.len());
            if step > 0 { total += payload.len(); }
        }
        assert!((resent as f64) < total as f64 * contract["maximumMeanResentShare"].as_f64().expect("share"), "resent {resent} of {total}");
    }
}
//#endregion 🧱️Canvas2dLayerChunks

/// ⏱️ Guest frame cost of a chunked canvas picture whose records are already encoded per layer.
#[test]
#[ignore = "latency bench: run in release with --ignored --nocapture"]
fn canvas2d_frame_bench() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/⏱️canvas2d-frames/🔣️.json")).unwrap();
    let capacity = fixture["chunkCapacity"].as_u64().unwrap() as usize;
    let samples = fixture["samples"].as_u64().unwrap() as usize;
    let record = |index: usize, x: usize, replaces: bool| format!(r#"{{"id":"layer-{index}","transform":[1,0,0,1,{x},{index}],"segments":[{{"kind":"move","to":[0,0]}},{{"kind":"line","to":[8,0]}},{{"kind":"line","to":[8,8]}},{{"kind":"close"}}],"fill":[0,0,0,1]{}}}"#, if replaces { r#","replaces":true"# } else { "" });
    for layers in fixture["layers"].as_array().unwrap().iter().map(|layers| layers.as_u64().unwrap() as usize) {
        let held = (0..layers).map(|index| record(index, 0, false)).collect::<Vec<_>>();
        for gesture in ["pan", "zoom", "dragOne", "dragAll", "selectAll"] {
            let mut spent = (0..samples).map(|frame| {
                let start = std::time::Instant::now();
                let picture = format!("[{}]", held.join(","));
                let overlay = match gesture {
                    "dragOne" => format!("[{}]", record(layers / 2, frame, true)),
                    "dragAll" => format!("[{}]", (0..layers).map(|index| record(index, frame, true)).collect::<Vec<_>>().join(",")),
                    _ => format!(r#"[{{"id":"meta","role":"meta","frame":{frame}}}]"#),
                };
                std::hint::black_box(canvas2d_layer_chunks(&picture, capacity).len() + canvas2d_layer_chunks(&overlay, capacity).len());
                start.elapsed().as_secs_f64() * 1000.0
            }).collect::<Vec<_>>();
            spent.sort_by(f64::total_cmp);
            let p95 = spent[(samples * 95 / 100).min(samples - 1)];
            println!("{layers} {gesture} {p95:.3} ms");
            let budget = &fixture["budget"];
            if !cfg!(debug_assertions) && layers as u64 == budget["layers"].as_u64().unwrap() && gesture == budget["gesture"].as_str().unwrap() {
                assert!(p95 <= budget["frameMs"].as_f64().unwrap(), "{p95}");
            }
        }
    }
}

fn ink_signature(input: &serde_json::Value) -> InkSignature {
    let text = |value: &serde_json::Value| value.as_str().expect("text").to_string();
    InkSignature {
        label: text(&input["label"]),
        locale: text(&input["locale"]),
        disabled: input["disabled"].as_bool().expect("disabled"),
        value: serde_json::from_value::<Option<serde_json::Value>>(input["value"].clone()).expect("value").map(|value| InkSignatureValue {
            width: value["width"].as_u64().expect("width") as u32,
            height: value["height"].as_u64().expect("height") as u32,
            strokes: serde_json::from_value(value["strokes"].clone()).expect("strokes"),
        }),
        commit: input["commit"].as_object().map(|commit| InkSignatureCommit {
            controller_id: text(&commit["controllerId"]),
            action: text(&commit["action"]),
            argument: text(&commit["argument"]),
            arguments: commit["arguments"].as_object().expect("arguments").iter().map(|(key, value)| (key.clone(), text(value))).collect(),
        }),
    }
}

/// ⚖️ Law: the signature scene carries exactly the shared fixture document, which the TypeScript control reads.
#[test]
fn ink_signature_scenes_match_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../✒️ink-signature/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["documents"].as_array().unwrap() {
        let scene = InkCanvasScene::signature(&ink_signature(&row["input"]));
        assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.document_json).unwrap(), row["document"], "{}", row["name"]);
        assert_eq!((scene.view_mode.as_str(), scene.active_utility.as_str()), ("signature", "pencil"));
        assert_eq!(scene.interactive, row["interactive"].as_bool().unwrap(), "{}", row["name"]);
    }
}

/// ⚖️ Law: a stored signature larger than one scene document can carry is thinned and says so instead of failing the render.
#[test]
fn ink_signature_scenes_stay_inside_one_surface_document() {
    let strokes = (0..512).map(|stroke| (0..78).map(|point| (stroke + point * 7) % 4096).collect::<Vec<u32>>()).collect::<Vec<_>>();
    let scene = InkCanvasScene::signature(&InkSignature { label: "Signature".into(), locale: "en".into(), disabled: false, value: Some(InkSignatureValue { width: 4096, height: 4096, strokes }), commit: None });
    let document: serde_json::Value = serde_json::from_str(&scene.document_json).unwrap();
    assert_eq!(document["reduced"], true);
    assert!(serde_json::to_string(&document["value"]).unwrap().len() <= INK_SIGNATURE_MAX_BYTES);
    assert!(scene.encode_pack().unwrap().len() <= ui_contract::UiFixedBytes::default().capacity());
    for stroke in document["value"]["strokes"].as_array().unwrap() {
        assert_eq!(stroke.as_array().unwrap().len() % 2, 0);
    }
}
