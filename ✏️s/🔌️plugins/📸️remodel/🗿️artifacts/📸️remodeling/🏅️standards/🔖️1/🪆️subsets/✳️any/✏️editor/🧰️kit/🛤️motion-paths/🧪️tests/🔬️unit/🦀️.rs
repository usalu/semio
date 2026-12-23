use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture parses")
}

fn paths() -> MotionPaths {
    semio_framework_pack_json::from_json_str(&fixture()["paths"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture paths decode")
}

#[test]
fn the_asset_text_round_trips_the_fixture() {
    let written: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&paths())).expect("json");
    let expected = fixture()["paths"].clone();
    assert_eq!(written["tracks"][0]["samples"].as_array().map(Vec::len), expected["tracks"][0]["samples"].as_array().map(Vec::len));
    assert!(written["tracks"][0]["samples"][2].get("position").is_none());
    assert_eq!(written["tracks"][0]["streamId"], expected["tracks"][0]["streamId"]);
}

#[test]
fn the_trail_is_scaled_to_the_frame_and_ends_at_the_cursor() {
    let fixture = fixture();
    let trail = &fixture["trail"];
    let path = &paths().tracks[0];
    let (width, height) = (trail["image"][0].as_u64().unwrap() as u32, trail["image"][1].as_u64().unwrap() as u32);
    let at = trail["frameIndex"].as_u64().unwrap() as u32;
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    let expected: Vec<[f64; 2]> = trail["segments"].as_array().unwrap().iter().map(point).collect();
    assert_eq!(path.trail(at, width, height), expected);
    assert_eq!(path.scaled(path.sample(at).expect("sample"), width, height), point(&trail["marker"]));
}

#[test]
fn playback_steps_follow_the_timestamps_within_bounds() {
    let fixture = fixture();
    let frames: Vec<FrameRef> = fixture["playback"]["frames"].as_array().unwrap().iter().map(|frame| FrameRef { index: frame["index"].as_u64().unwrap() as u32, timestamp_ms: frame["timestampMs"].as_f64().unwrap(), asset_id: String::new() }).collect();
    for step in fixture["playback"]["steps"].as_array().unwrap() {
        let expected = step["to"].as_u64().map(|to| (to as u32, step["delayMs"].as_u64().unwrap()));
        assert_eq!(playback_step(&frames, step["from"].as_u64().unwrap() as u32), expected, "{step}");
    }
}

#[test]
fn a_document_without_the_asset_has_no_paths_and_no_metric_scale() {
    let scene = default_remodeling_scene();
    assert!(motion_paths(&scene).is_empty());
    assert!(!is_metric(&scene));
    assert!(frame_camera(&scene, "missing", 0).is_none());
}
