use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("primitive fixture")
}

fn number(value: &Value) -> f32 {
    value.as_f64().expect("number") as f32
}

fn stated(case: &Value) -> PrimitiveParams {
    let kind = PrimitiveKind::from_name(case["kind"].as_str().expect("kind")).expect("known primitive");
    let mut params = PrimitiveParams::of(kind);
    let count = |value: &Value| value.as_u64().expect("count") as u32;
    for (key, value) in case.as_object().expect("case") {
        match key.as_str() {
            "width" => params.width = number(value),
            "height" => params.height = number(value),
            "depth" => params.depth = number(value),
            "radius" => params.radius = number(value),
            "innerRadius" => params.inner_radius = number(value),
            "segments" => params.segments = count(value),
            "rings" => params.rings = count(value),
            _ => {}
        }
    }
    params
}

fn assert_states(params: PrimitiveParams, case: &Value) {
    assert_eq!(params.kind.name(), case["kind"].as_str().expect("kind"));
    for (key, value) in case.as_object().expect("case") {
        let held = match key.as_str() {
            "width" => params.width,
            "height" => params.height,
            "depth" => params.depth,
            "radius" => params.radius,
            "innerRadius" => params.inner_radius,
            "segments" => params.segments as f32,
            "rings" => params.rings as f32,
            _ => continue,
        };
        assert!((held - number(value)).abs() < 1e-5, "{case}: {key} is {held}");
    }
}

fn handmade(points: &Value, faces: &Value) -> HalfedgeMesh {
    let points: Vec<[f32; 3]> = serde_json::from_value(points.clone()).expect("points");
    let faces: Vec<Vec<u32>> = serde_json::from_value(faces.clone()).expect("faces");
    HalfedgeMesh::from_faces(&points, &faces).expect("mesh")
}

#[test]
fn every_primitive_states_the_parameters_it_was_built_with() {
    let fixture = fixture();
    let cases = fixture["cases"].as_array().expect("cases");
    for kind in PrimitiveKind::ALL {
        assert!(cases.iter().any(|case| case["kind"] == kind.name()), "{} has a case", kind.name());
        assert_eq!(recognised(&operations::primitive(&PrimitiveParams::of(kind)).expect("primitive")).map(|params| params.kind), Some(kind), "{}", kind.name());
    }
    for case in cases {
        let mesh = operations::primitive(&stated(case)).expect("primitive");
        assert_states(recognised(&mesh).unwrap_or_else(|| panic!("{case} is recognised")), case);
    }
}

#[test]
fn a_mesh_made_elsewhere_is_a_primitive_until_a_corner_moves() {
    let fixture = fixture();
    let case = &fixture["handmade"];
    assert_states(recognised(&handmade(&case["points"], &case["faces"])).expect("a box"), &case["is"]);
    let mut points = case["points"].clone();
    points[case["moved"]["vertex"].as_u64().expect("vertex") as usize] = case["moved"]["to"].clone();
    assert!(recognised(&handmade(&points, &case["faces"])).is_none());
}
