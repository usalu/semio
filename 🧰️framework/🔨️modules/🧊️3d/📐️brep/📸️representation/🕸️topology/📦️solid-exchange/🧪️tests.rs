use super::*;

#[test]
fn admitted_neutral_fixtures_and_malformed_ownership() {
    let cube = include_bytes!("../🧬️schema/solid-exchange/unit-cube.json");
    let cylinder = include_bytes!("../🧬️schema/solid-exchange/unit-cylinder.json");
    assert_eq!(decode_json(cube).unwrap().recognized_axis_box(), Some([1.0, 1.0, 1.0]));
    assert_eq!(decode_json(cylinder).unwrap().recognized_axis_box(), None);
    let mut broken: serde_json::Value = serde_json::from_slice(cube).unwrap();
    broken["faces"][0]["outer"] = serde_json::json!(9999);
    assert!(decode_json(serde_json::to_string(&broken).unwrap().as_bytes()).is_err());
    let mut duplicate_label: serde_json::Value = serde_json::from_slice(cube).unwrap();
    duplicate_label["edges"][0]["label"] = duplicate_label["vertices"][0]["label"].clone();
    assert!(decode_json(serde_json::to_string(&duplicate_label).unwrap().as_bytes()).is_err());
    let mut frame: serde_json::Value = serde_json::from_slice(cube).unwrap();
    frame["surfaces"][0]["frame"]["x"][0] = serde_json::json!(42);
    assert!(decode_json(serde_json::to_string(&frame).unwrap().as_bytes()).is_err());
    let mut manifold: serde_json::Value = serde_json::from_slice(cube).unwrap();
    manifold["loops"][2]["coedges"][0]["forward"] = serde_json::json!(true);
    assert!(decode_json(serde_json::to_string(&manifold).unwrap().as_bytes()).is_err());
    let mut overflow: serde_json::Value = serde_json::from_slice(cube).unwrap();
    overflow["curves3"][0]["direction"][0] = serde_json::json!(1e308);
    overflow["edges"][0]["range"][1] = serde_json::json!(1e308);
    assert_eq!(decode_json(serde_json::to_string(&overflow).unwrap().as_bytes()).unwrap().recognized_axis_box(), None);
    let mut repeated: serde_json::Value = serde_json::from_slice(cube).unwrap();
    repeated["edges"][1]["start"] = repeated["edges"][0]["start"].clone();
    repeated["edges"][1]["end"] = repeated["edges"][0]["end"].clone();
    let repeated = semio_framework_pack_json::parse(&repeated.to_string(), JsonMemberPolicy::Replace).unwrap();
    assert_eq!(SolidExchange { value: repeated }.recognized_axis_box(), None);
    let mut backtrack: serde_json::Value = serde_json::from_slice(cube).unwrap();
    backtrack["loops"][0]["coedges"][1] = backtrack["loops"][0]["coedges"][0].clone();
    let backtrack = semio_framework_pack_json::parse(&backtrack.to_string(), JsonMemberPolicy::Replace).unwrap();
    assert_eq!(SolidExchange { value: backtrack }.recognized_axis_box(), None);
    assert!(decode_json(&vec![b' '; 262145]).is_err());
    let duplicate = std::str::from_utf8(cube).unwrap().replacen("\"format\":", "\"format\": \"ignored\", \"format\":", 1);
    assert!(decode_json(duplicate.as_bytes()).is_ok());
}
