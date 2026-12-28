use super::*;
use serde_json::Value;

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap()
}

fn pose(value: &Value) -> Pose {
    Pose { x: number(&value["x"]), y: number(&value["y"]), pressure: number(&value["pressure"]) as u8, tilt: [number(&value["tilt"][0]) as i8, number(&value["tilt"][1]) as i8] }
}

fn tip(value: &Value) -> Tip {
    let flag = |name: &str| value[name].as_bool().unwrap();
    let shape = match value["shape"].as_str().unwrap() {
        "square" => TipShape::Square,
        "diamond" => TipShape::Diamond,
        _ => TipShape::Round,
    };
    Tip { shape, size: number(&value["size"]), hardness: number(&value["hardness"]), roundness: number(&value["roundness"]), angle: number(&value["angle"]), spacing: number(&value["spacing"]), flow: number(&value["flow"]), pressure_size: flag("pressureSize"), pressure_flow: flag("pressureFlow"), tilt: flag("tilt") }
}

#[test]
fn stamps_stabiliser_and_coverage_match_the_shared_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let brush = tip(&case["tip"]);
        let (width, height) = (number(&case["width"]) as u32, number(&case["height"]) as u32);
        let points = stabilise(&case["points"].as_array().unwrap().iter().map(pose).collect::<Vec<_>>(), number(&case["stabiliser"]));
        assert_eq!(points, case["stabilised"].as_array().unwrap().iter().map(pose).collect::<Vec<_>>());
        let mut list = stamps(&brush, &points).unwrap();
        if case["mirror"].as_bool().unwrap() {
            list = replicate(&list, |drawn| vec![drawn.to_vec(), drawn.iter().map(|point| [f64::from(width) - point[0], point[1]]).collect()]).unwrap();
        }
        assert_eq!(list.len() as f64, number(&case["stampCount"]));
        let mut plane = vec![0.0; (width * height) as usize];
        accumulate(&list, brush.shape, brush.hardness, 0, 0, width, &mut plane).unwrap();
        let bytes: Vec<f64> = plane.iter().map(|value| (value * 255.0).round()).collect();
        assert_eq!(bytes, case["expected"].as_array().unwrap().iter().map(number).collect::<Vec<_>>(), "{}", case["name"]);
    }
}
