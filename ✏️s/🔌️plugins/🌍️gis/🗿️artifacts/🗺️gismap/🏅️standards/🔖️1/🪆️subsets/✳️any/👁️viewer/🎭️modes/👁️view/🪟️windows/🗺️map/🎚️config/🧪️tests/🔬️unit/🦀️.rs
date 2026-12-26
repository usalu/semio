use crate::viewer::gismap::modes::view::windows::map::config::*;
use protocol::{ColdMutation, Mutation, OpBinary, OpText};

fn camera() -> GisMapViewerCamera {
    GisMapViewerCamera { x: 1_250.5, y: -830.25, zoom: 3.5, ..Default::default() }
}

#[test]
fn the_default_camera_is_admissible_and_the_degenerate_ones_are_not() {
    assert!(GisMapViewerCamera::default().is_valid());
    assert!(camera().is_valid());
    assert!(!GisMapViewerCamera { zoom: 0.0, ..camera() }.is_valid(), "a zero zoom is not a camera");
    assert!(!GisMapViewerCamera { zoom: -1.0, ..camera() }.is_valid());
    assert!(!GisMapViewerCamera { x: f64::NAN, ..camera() }.is_valid());
    assert!(!GisMapViewerCamera { y: f64::INFINITY, ..camera() }.is_valid());
}

#[test]
fn a_camera_prints_the_scene_camera_json_the_tiled_map_host_reads() {
    let json = camera().scene_camera_json();
    let value: serde_json::Value = serde_json::from_str(&json).expect("the scene camera is JSON");
    assert_eq!(value, serde_json::json!({ "x": 1_250.5, "y": -830.25, "zoom": 3.5 }), "{json}");
}

#[test]
fn a_framed_camera_asks_the_host_to_frame_its_span_and_survives_the_codecs() {
    use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};
    let framed = GisMapViewerCamera { span_x: 0.001, span_y: 0.0005, framed: true, focus: true, ..camera() };
    let value: serde_json::Value = serde_json::from_str(&framed.scene_camera_json()).expect("the scene camera is JSON");
    assert_eq!(value, serde_json::json!({ "x": 1_250.5, "y": -830.25, "zoom": 3.5, "span": [0.001, 0.0005], "keep": false, "focus": true }));
    assert!(!GisMapViewerCamera { span_x: -1.0, ..framed }.is_valid());
    let config = GisMapViewerWindowConfig { camera: framed, ..Default::default() };
    assert_eq!(GisMapViewerWindowConfig::parse_dsl(&config.print_dsl()).expect("dsl round trip"), config);
    assert_eq!(GisMapViewerWindowConfig::decode_pack(&config.encode_pack()).expect("pack round trip"), config);
}

#[test]
fn set_camera_replaces_the_camera_and_inverts_back_to_the_base() {
    let base = GisMapViewerWindowConfig::default();
    let mutation = GisMapViewerWindowConfigMutation::SetCamera(SetCamera { camera: camera() });
    let next = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("the camera applies");
    assert_eq!(next.camera, camera());
    let mut restored = next;
    for inverse in mutation.inverse(&base).expect("valid retained mutation inverse fixture") {
        restored = protocol::apply_diff_cold(inverse.diff(&restored).diff(), &restored).expect("the inverse applies");
    }
    assert_eq!(restored, base, "panning back is exactly the inverse");
}

#[test]
fn re_setting_the_same_camera_is_a_declared_no_op() {
    let base = GisMapViewerWindowConfig { camera: camera(), ..Default::default() };
    let mutation = GisMapViewerWindowConfigMutation::SetCamera(SetCamera { camera: camera() });
    let outcome = mutation.diff(&base);
    assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.no-op"), "a debounced duplicate must not publish a change");
    assert_eq!(protocol::apply_diff_cold(outcome.diff(), &base).expect("the whole-record no-op applies"), base, "the no-op keeps the camera instead of resetting the record");
    assert!(mutation.inverse(&base).expect("valid retained mutation inverse fixture").is_empty(), "a no-op has no inverse");
}

#[test]
fn the_window_config_round_trips_through_its_text_and_binary_codecs() {
    use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};
    let config = GisMapViewerWindowConfig { camera: camera(), ..Default::default() };
    assert_eq!(GisMapViewerWindowConfig::parse_dsl(&config.print_dsl()).expect("dsl round trip"), config);
    assert_eq!(GisMapViewerWindowConfig::decode_pack(&config.encode_pack()).expect("pack round trip"), config);
    let mutation = GisMapViewerWindowConfigMutation::SetCamera(SetCamera { camera: camera() });
    assert_eq!(GisMapViewerWindowConfigMutation::parse_op(&mutation.print_op()).expect("text op"), mutation);
    assert_eq!(GisMapViewerWindowConfigMutation::decode_op(&mutation.encode_op().expect("encode")).expect("binary op"), mutation);
}

#[test]
fn the_owner_binds_the_viewer_map_window_kind() {
    use semio_plugin::WindowConfigOwner;
    assert_eq!(<GisMapViewerWindowConfigOwner as WindowConfigOwner>::WINDOW_KIND_ID, crate::viewer::gismap::modes::view::windows::map::WINDOW_KIND_ID);
    assert_eq!(<GisMapViewerWindowConfigOwner as WindowConfigOwner>::SCHEMA, "gis.mapviewerwindowcfg");
}

/// 🧫️ LAW: every committed neutral vector of every kind applies to its after-snapshot and inverts back to its before-snapshot.
#[test]
fn every_committed_vector_applies_and_inverts() {
    use semio_framework_value::ToValue as _;
    macro_rules! vector {
        ($folder:literal) => {
            (
                include_str!(concat!("../🧫️fixtures/", $folder, "/📸️snapshot/⬅️before/🔣️.json")),
                include_str!(concat!("../🧫️fixtures/", $folder, "/🦠️mutation/🔣️.json")),
                include_str!(concat!("../🧫️fixtures/", $folder, "/📸️snapshot/➡️after/🔣️.json")),
            )
        };
    }
    for (before, mutation, after) in [
        vector!("🎥️set-camera/✅️ok"),
        vector!("🎥️set-camera/🟰️nop"),
        vector!("👁️set-layer-visibility/✅️ok"),
        vector!("👁️set-layer-visibility/🟰️nop"),
        vector!("🖼️set-render-mode/✅️ok"),
        vector!("🖼️set-render-mode/🟰️nop"),
        vector!("🎨️set-vector-style/✅️ok"),
        vector!("🎨️set-vector-style/🟰️nop"),
        vector!("🔽️set-lod-mode/✅️ok"),
        vector!("🔽️set-lod-mode/🟰️nop"),
        vector!("↕️set-layer-order/✅️ok"),
        vector!("↕️set-layer-order/🟰️nop"),
    ] {
        let report: serde_json::Value = serde_json::from_str(&io::text::mutations::gis_map_viewer_window_config_mutation_report_json(before, mutation, after).expect("report")).expect("json");
        assert_eq!(report["snapshot"], report["expectedSnapshot"], "{mutation}");
        assert_eq!(report["inverseSnapshot"], report["base"], "{mutation}");
    }
    assert_eq!(GisMapViewerWindowConfig::default().to_value().get("renderMode").and_then(semio_framework_value::DslValue::as_str), Some("combined"));
}
