//! 🧪️ LAS point data formats 0-10 against language-neutral fixtures and the `las` crate.
use super::*;
use semio_framework_test_fixtures::fixture_text;

fn fixtures() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../🧫️fixtures/🎚️point-formats/🔣️.json")).unwrap()
}

fn bytes(hex: &serde_json::Value) -> Vec<u8> {
    let hex = hex.as_str().unwrap();
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect()
}

fn project(point: &LasPoint) -> serde_json::Value {
    serde_json::json!({"x": point.x, "y": point.y, "z": point.z, "intensity": point.intensity, "returnNumber": point.return_number, "numberOfReturns": point.number_of_returns, "scanDirection": point.scan_direction_flag, "edgeOfFlightLine": point.edge_of_flight_line, "classification": point.classification, "scanAngle": point.scan_angle_rank, "userData": point.user_data, "pointSourceId": point.point_source_id, "gpsTime": point.gps_time, "rgb": point.rgb.map(|(r, g, b)| [r, g, b])})
}

fn oracle(data: Vec<u8>) -> Vec<las::Point> {
    let mut reader = las::Reader::new(std::io::Cursor::new(data)).expect("las crate reads the file");
    reader.read_all().expect("las crate reads the points").points().map(|point| point.expect("las crate reads the point")).collect()
}

fn assert_oracle(points: &[LasPoint], independent: &[las::Point], name: &str) {
    assert_eq!(points.len(), independent.len(), "{name}");
    for (ours, theirs) in points.iter().zip(independent) {
        assert!((ours.x - theirs.x).abs() < 1e-9 && (ours.y - theirs.y).abs() < 1e-9 && (ours.z - theirs.z).abs() < 1e-9, "{name}");
        assert_eq!((ours.intensity, ours.return_number, ours.number_of_returns, ours.user_data, ours.point_source_id), (theirs.intensity, theirs.return_number, theirs.number_of_returns, theirs.user_data, theirs.point_source_id), "{name}");
        assert_eq!(ours.classification, u8::from(theirs.classification), "{name}");
        assert_eq!(ours.gps_time, theirs.gps_time, "{name}");
        assert_eq!(ours.rgb, theirs.color.map(|color| (color.red, color.green, color.blue)), "{name}");
        assert!((f32::from(ours.scan_angle_rank) - theirs.scan_angle).abs() < 0.01, "{name}");
    }
}

#[test]
fn every_point_format_decodes_to_the_fixture_and_matches_the_las_crate() {
    for case in fixtures()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let data = bytes(&case["hex"]);
        let noticed = decode_las_noticed(&data).unwrap_or_else(|error| panic!("{name}: {error}"));
        let snapshot = &noticed.value;
        assert_eq!(serde_json::Value::Array(snapshot.points.iter().map(project).collect()), case["points"], "{name}");
        let codes: Vec<&str> = noticed.notices.iter().map(|notice| notice.code.as_str()).collect();
        assert_eq!(serde_json::json!(codes), case["notices"], "{name}");
        assert_oracle(&snapshot.points, &oracle(data), name);
    }
}

#[test]
fn what_is_written_reads_back_and_the_las_crate_agrees() {
    for case in fixtures()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let snapshot = decode_las(&bytes(&case["hex"])).unwrap();
        let written = encode_las(&snapshot).unwrap_or_else(|error| panic!("{name}: {error}"));
        let minor = snapshot.header.version_minor;
        assert_eq!(u16::from_le_bytes([written[94], written[95]]), if minor == 4 { 375 } else if minor == 3 { 235 } else { 227 }, "{name}");
        let again = decode_las_noticed(&written).unwrap();
        assert_eq!(again.value.points, snapshot.points, "{name}");
        assert_eq!(again.value.vlrs, snapshot.vlrs, "{name}");
        assert_eq!(again.notices, Vec::new(), "{name}");
        assert_oracle(&again.value.points, &oracle(written), name);
    }
}

#[test]
fn compressed_point_data_is_refused_with_its_name() {
    let error = decode_las(&bytes(&fixtures()["compressed"])).unwrap_err();
    assert!(error.contains("LAZ"), "{error}");
}

#[test]
fn more_than_seven_returns_need_las_1_4() {
    let mut snapshot = decode_las(&bytes(&fixtures()["cases"][0]["hex"])).unwrap();
    snapshot.points[0].return_number = 9;
    snapshot.points[0].number_of_returns = 12;
    assert!(encode_las(&snapshot).is_err());
    snapshot.header.version_minor = 4;
    let written = encode_las(&snapshot).unwrap();
    assert_eq!(written[104], 6);
    assert_eq!(oracle(written)[0].number_of_returns, 12);
}
