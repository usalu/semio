//! 🔀️ Unit proofs of the node-graph scene: hover and interaction records, highlighted ids and the neutral lane contract.

use super::*;
use serde_json::Value;

#[test]
fn node_graph_hover_port_id_round_trips_as_camel_case_and_omits_when_none() {
    let hover = NodeGraphHover { edge_id: None, node_id: Some("combine".into()), port_id: Some("b".into()), port_ids: Vec::new(), hover_source_window_id: None };
    let value = serde_json::to_value(&hover).expect("serialize");
    assert_eq!(value.get("nodeId").and_then(Value::as_str), Some("combine"));
    assert_eq!(value.get("portId").and_then(Value::as_str), Some("b"));
    let back: NodeGraphHover = serde_json::from_value(value).expect("deserialize");
    assert_eq!(back, hover);

    let bare = NodeGraphHover { edge_id: None, node_id: Some("combine".into()), port_id: None, port_ids: Vec::new(), hover_source_window_id: None };
    let bare_value = serde_json::to_value(&bare).expect("serialize");
    assert!(bare_value.get("portId").is_none());
    let edge=NodeGraphHover{node_id:None,port_id:None,port_ids:Default::default(),edge_id:Some("wire-1".into()), hover_source_window_id: None };
    let wire=serde_json::to_value(&edge).unwrap();
    assert_eq!(wire,serde_json::json!({"edgeId":"wire-1"}));
    assert_eq!(NodeGraphHover::from_value(edge.to_value()).unwrap(),edge);
}

#[test]
fn node_graph_hover_round_trips_missing_panel_and_window_source() {
    for source in [None, Some(None), Some(Some("preview:1".into()))] {
        let hover = NodeGraphHover { edge_id: None, node_id: Some("combine".into()), port_id: Some("b".into()), port_ids: Vec::new(), hover_source_window_id: source.clone() };
        let json = serde_json::to_value(&hover).unwrap();
        assert_eq!(json.get("hoverSourceWindowId"), source.as_ref().map(|window| serde_json::json!(window)).as_ref());
        assert_eq!(serde_json::from_value::<NodeGraphHover>(json).unwrap(), hover);
        assert_eq!(NodeGraphHover::from_value(hover.to_value()).unwrap(), hover);
    }
}

#[test]
fn node_graph_interaction_domain_is_closed_non_empty_and_identical_on_both_encoders() {
    let mut scene = NodeGraphScene::base(Vec::new(), Vec::new(), Viewport2d::default());
    scene.interaction_domain = Some(NodeGraphInteractionDomain {
        id: "graph".into(),
        node_target_prefix: "flow-play-document.widget.".into(),
        edge_target_prefix: "flow-play-document.synapse.".into(),
        handle_target_prefix: "flow-play-document.handle.".into(),
    });
    let json = serde_json::to_value(&scene).expect("serialize");
    assert_eq!(
        json["interactionDomain"],
        serde_json::json!({
            "id": "graph",
            "nodeTargetPrefix": "flow-play-document.widget.",
            "edgeTargetPrefix": "flow-play-document.synapse.",
            "handleTargetPrefix": "flow-play-document.handle."
        })
    );
    assert_eq!(serde_json::from_value::<NodeGraphScene>(json).expect("serde round trip"), scene);
    assert_eq!(NodeGraphScene::from_value(scene.to_value()).expect("value round trip"), scene);
    assert!(serde_json::to_value(NodeGraphScene::base(Vec::new(), Vec::new(), Viewport2d::default())).expect("serialize bare").get("interactionDomain").is_none());
    for invalid in [
        serde_json::json!({ "id": "graph", "nodeTargetPrefix": "", "edgeTargetPrefix": "edge.", "handleTargetPrefix": "handle." }),
        serde_json::json!({ "id": "graph", "nodeTargetPrefix": "node.", "edgeTargetPrefix": "edge." }),
        serde_json::json!({ "id": "graph", "nodeTargetPrefix": "node.", "edgeTargetPrefix": "edge.", "handleTargetPrefix": "handle.", "legacyPrefix": "legacy." }),
    ] {
        assert!(serde_json::from_value::<NodeGraphInteractionDomain>(invalid).is_err());
    }
}

#[test]
fn node_graph_scene_highlighted_round_trips_and_omits_when_empty() {
    let viewport = semio_ui_viewport::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 };
    let mut scene = NodeGraphScene { highlighted: vec!["a".into(), "b@out".into()], ..NodeGraphScene::base(Vec::new(), Vec::new(), viewport.clone()) };
    let value = serde_json::to_value(&scene).expect("serialize");
    assert_eq!(value.get("highlighted").and_then(Value::as_array).map(Vec::len), Some(2));
    let back: NodeGraphScene = serde_json::from_value(value).expect("deserialize");
    assert_eq!(back, scene);

    scene.highlighted = Vec::new();
    let bare_value = serde_json::to_value(&scene).expect("serialize");
    assert!(bare_value.get("highlighted").is_none());
}

#[test]
fn node_graph_lanes_pin_the_neutral_contract_and_restore_oversized_documents() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🚚️node-graph-scene-lanes/🔣️.json")).unwrap();
    let definitions = fixture["lanes"].as_array().unwrap();
    assert_eq!(definitions.len(), NodeGraphSceneLane::ALL.len());
    for (lane, definition) in NodeGraphSceneLane::ALL.into_iter().zip(definitions) {
        assert_eq!(lane.name(), definition["lane"].as_str().unwrap());
        assert_eq!(lane.field(), definition["field"].as_str().unwrap());
        assert_eq!(lane.body_key(), definition["bodyKey"].as_str().unwrap());
        assert_eq!(NodeGraphSceneLane::from_body_key(lane.body_key()), Some(lane));
    }
    let sample: NodeGraphScene = serde_json::from_value(fixture["sample"].clone()).unwrap();
    let (sample_spine, sample_lanes) = sample.split_lanes();
    assert_eq!(sample_lanes.len(), NodeGraphSceneLane::ALL.len());
    let mut sample_restored = sample_spine;
    for lane in sample_lanes { assert!(sample_restored.merge_lane(lane.key, lane.payload)); }
    sample_restored.lanes.clear();
    assert_eq!(sample_restored, sample);
    let count = fixture["nodeCount"].as_u64().unwrap() as usize;
    let node: NodeGraphNodeRecord = serde_json::from_value(fixture["node"].clone()).unwrap();
    let nodes = (0..count).map(|index| NodeGraphNodeRecord { id: index.to_string(), ..node.clone() }).collect();
    let mut scene = NodeGraphScene::base(nodes, Vec::new(), Viewport2d::default());
    scene.host_snapshot_json = Some(serde_json::json!({ "label": fixture["hostSnapshotLabel"].as_str().unwrap().repeat(fixture["repeatCount"].as_u64().unwrap() as usize) }).to_string());
    scene.selection = vec!["4095".into()];
    let original_bytes = scene.encode_pack().unwrap().len();
    assert!(original_bytes > ui_contract::UI_FIXED_BYTES);
    let (spine, lanes) = scene.split_lanes();
    let spine_bytes = spine.encode_pack().unwrap().len();
    assert!(spine_bytes < ui_contract::UI_FIXED_BYTES);
    assert!(spine.nodes.is_empty());
    assert!(spine.host_snapshot_json.is_none());
    assert_eq!(NodeGraphScene::from_value(spine.to_value()).unwrap(), spine);
    assert_eq!(NodeGraphScene::decode_pack(&spine.encode_pack().unwrap()).unwrap(), spine);
    let mut restored = spine.clone();
    for lane in &lanes {
        let reference = spine.lanes.iter().find(|reference| NodeGraphSceneLane::from_body_key(lane.key).unwrap().name() == reference.lane).unwrap();
        assert_eq!(reference.bytes as usize, lane.payload.len());
        assert_eq!(reference.hash, scene_lane_hash(&lane.payload));
        let definition = definitions.iter().find(|definition| definition["bodyKey"] == lane.key).unwrap();
        if definition["encoding"] == "json" {
            let oracle: Value = serde_json::from_str(&lane.payload).unwrap();
            let mut expected = serde_json::to_value(&scene).unwrap();
            expected[definition["field"].as_str().unwrap()] = oracle;
            assert_eq!(serde_json::from_value::<NodeGraphScene>(expected).unwrap(), scene);
        }
        assert!(restored.merge_lane(lane.key, lane.payload.clone()));
    }
    restored.lanes.clear();
    assert_eq!(restored, scene);
    assert!(!restored.merge_lane("framework.scene.nodeGraph.nodes", "[truncated".into()));
    assert!(!restored.merge_lane("framework.scene.world3d.meshes", "[]".into()));
    assert_eq!(restored, scene);
}

#[test]
fn marks_round_trip_through_every_codec_and_are_omitted_when_empty() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🎨️node-graph-marks/🔣️.json")).unwrap();
    let scene: NodeGraphScene = serde_json::from_value(fixture["scene"].clone()).unwrap();
    assert_eq!(serde_json::to_value(&scene).unwrap()["marks"], fixture["scene"]["marks"]);
    assert_eq!(NodeGraphScene::from_value(scene.to_value()).unwrap(), scene);
    assert_eq!(NodeGraphScene::decode_pack(&scene.encode_pack().unwrap()).unwrap(), scene);
    let bare = NodeGraphScene::base(Vec::new(), Vec::new(), Viewport2d::default());
    assert!(serde_json::to_value(&bare).unwrap().get("marks").is_none());
    assert!(bare.to_value().get("marks").is_none());
    assert_eq!(NodeGraphScene::from_value(bare.to_value()).unwrap(), bare);
    let (_, lanes) = bare.split_lanes();
    assert!(lanes.iter().all(|lane| lane.key != NodeGraphSceneLane::Marks.body_key()));
    let tones: Vec<&str> = NodeGraphMarkTone::ALL.iter().map(|tone| tone.code()).collect();
    assert_eq!(serde_json::to_value(&tones).unwrap(), fixture["tones"]);
    assert!(NodeGraphMarkTone::ALL.windows(2).all(|pair| pair[0] < pair[1]));
}
