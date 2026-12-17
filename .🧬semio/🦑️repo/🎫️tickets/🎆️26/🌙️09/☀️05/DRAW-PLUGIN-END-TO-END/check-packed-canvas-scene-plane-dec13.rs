use semio_ui_scene_doc::{SceneDoc,scene_overlay_unwire,scene_overlay_wire};
use semio_ui_scene_plane::{Canvas2dScene,Canvas2dSceneLane};

#[test]
fn overlay_transport_keeps_persisted_spine_independent(){
    let base=r#"[{"id":"base"}]"#;
    let overlay=r#"[{"id":"über"}]"#;
    let mut scene=Canvas2dScene::base(2.0,3.0,4.0,base.to_owned());
    let stable=scene.split_lanes().0.encode_pack().unwrap();
    scene.overlay_layers_json=Some(overlay.to_owned());
    let (mut spine,lanes)=scene.split_lanes();
    assert_eq!(spine.encode_pack().unwrap(),stable);
    assert_eq!(spine.lanes.len(),1);
    assert_eq!(spine.lanes[0].lane,"layers");
    assert_eq!(lanes.len(),2);
    for lane in lanes {
        let wire=scene_overlay_wire(&lane.payload);
        if Canvas2dScene::overlay_lane(lane.key) {
            assert_eq!(lane.key,Canvas2dSceneLane::OverlayLayers.body_key());
            assert_eq!(scene_overlay_unwire(&wire),Some(overlay));
            assert_eq!(scene_overlay_unwire(&wire[..wire.len()-1]),None);
        }
        assert!(spine.merge_lane(lane.key,lane.payload));
    }
    assert_eq!(spine.layers_json,base);
    assert_eq!(spine.overlay_layers_json.as_deref(),Some(overlay));
    assert_eq!(spine.folded_layers_json(),r#"[{"id":"base"},{"id":"über"}]"#);
}
