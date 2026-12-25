//! 🧪️ Capture metadata against the fixture written by sharp, fast-xml-parser and the QuickTime layout.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📷️photos/🔣️capture-metadata.json")).expect("fixture")
}

fn bytes(case: &serde_json::Value) -> Vec<u8> {
    let hex = case.as_str().expect("hex");
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex")).collect()
}

fn assert_metadata(metadata: &CaptureMetadata, expected: &serde_json::Value, name: &str) {
    let fields = [
        ("latitudeDeg", metadata.latitude_deg),
        ("longitudeDeg", metadata.longitude_deg),
        ("altitudeM", metadata.altitude_m),
        ("horizontalSigmaM", metadata.horizontal_sigma_m),
        ("yawDeg", metadata.yaw_deg),
        ("pitchDeg", metadata.pitch_deg),
        ("rollDeg", metadata.roll_deg),
        ("capturedAtMs", metadata.captured_at_ms),
        ("focalLength35mm", metadata.focal_length_35mm),
    ];
    for (key, found) in fields {
        match expected[key].as_f64() {
            Some(value) => assert!(found.is_some_and(|found| (found - value).abs() < 1e-6), "{name} {key}: {found:?} instead of {value}"),
            None => assert_eq!(found, None, "{name} {key}"),
        }
    }
}

#[test]
fn photos_state_their_position_time_and_attitude() {
    for case in fixture()["photos"].as_array().expect("photos") {
        assert_metadata(&read_capture_metadata(&bytes(&case["bytes"])), &case["expected"], case["name"].as_str().expect("name"));
    }
}

#[test]
fn videos_state_their_location_time_and_lens() {
    for case in fixture()["videos"].as_array().expect("videos") {
        assert_metadata(&read_video_capture_metadata(&bytes(&case["bytes"])), &case["expected"], case["name"].as_str().expect("name"));
    }
}

#[test]
fn unreadable_still_formats_are_named() {
    for case in fixture()["unsupported"].as_array().expect("unsupported") {
        assert_eq!(unsupported_still_format(&bytes(&case[1])), case[0].as_str());
    }
}

#[test]
fn damaged_input_never_panics() {
    for case in fixture()["videos"].as_array().expect("videos").iter().chain(fixture()["photos"].as_array().expect("photos")) {
        let whole = bytes(&case["bytes"]);
        for length in 0..whole.len() {
            let _ = read_capture_metadata(&whole[..length]);
            let _ = read_video_capture_metadata(&whole[..length]);
        }
    }
}
