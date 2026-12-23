use super::*;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture parses")
}

fn lens() -> StreamLensEstimate {
    let estimates: LensEstimates = semio_framework_pack_json::from_json_str(&fixture()["estimates"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture estimates decode");
    estimates.lenses[0].clone()
}

#[test]
fn an_estimate_scales_to_the_stored_raster() {
    let expected = fixture()["onRaster"].clone();
    let scaled = lens().on_raster(expected["raster"][0].as_u64().unwrap() as u32, expected["raster"][1].as_u64().unwrap() as u32);
    let pair = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    assert_eq!((scaled.focal, scaled.principal), (pair(&expected["focal"]), pair(&expected["principal"])));
    assert_eq!((scaled.focal_sigma, scaled.rms_px), (expected["focalSigma"].as_f64().unwrap(), expected["rmsPx"].as_f64().unwrap()));
}

#[test]
fn the_calibration_takes_the_refined_values_and_keeps_the_rest() {
    let fixture = fixture();
    let numbers = |value: &serde_json::Value| -> [f32; 5] { std::array::from_fn(|index| value[index].as_f64().unwrap() as f32) };
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    let held = CameraCalibration { id: text(&fixture["held"]["id"]), label: text(&fixture["held"]["label"]), model: text(&fixture["held"]["model"]), fx: 300.0, fy: 300.0, cx: 0.0, cy: 0.0, skew: 0.0, distortion: numbers(&fixture["held"]["distortion"]), rms_reprojection_px: None, locked: false };
    let written = lens().calibration(&held.id, Some(&held));
    let expected = &fixture["calibration"];
    assert_eq!((written.model, written.label, written.distortion), (text(&expected["model"]), text(&expected["label"]), numbers(&expected["distortion"])));
    assert_eq!((written.fx, written.rms_reprojection_px), (lens().focal[0], Some(0.5)));
}
