//! 🧪️ The shared line rules of snapping; the TypeScript twin replays the same rows.
use super::*;
use serde_json::Value;

const FIXTURE: &str = include_str!("🧫️fixtures/🔣️.json");

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn boxed(value: &Value) -> SnapBox {
    SnapBox { x: number(&value["x"]), y: number(&value["y"]), width: number(&value["width"]), height: number(&value["height"]) }
}

#[test]
fn lines_catch_as_the_shared_rows_say() {
    for row in serde_json::from_str::<Value>(FIXTURE).expect("fixture")["lines"].as_array().expect("lines") {
        let guides: Vec<Guide> = row["guides"].as_array().into_iter().flatten().map(|guide| Guide { axis: GuideAxis::from_name(guide["axis"].as_str().expect("axis")).expect("known axis"), position: number(&guide["position"]) }).collect();
        let layers: Vec<SnapBox> = row["layers"].as_array().into_iter().flatten().map(boxed).collect();
        let scene = SnapScene { canvas: (!row["canvas"].is_null()).then(|| boxed(&row["canvas"])), guides: &guides, layers: &layers, grid: row["grid"].as_f64() };
        let snapped = Snapper::new(&scene, number(&row["zoom"])).resolve([number(&row["point"][0]), number(&row["point"][1])]);
        assert_eq!(snapped.point, [number(&row["expected"][0]), number(&row["expected"][1])], "{}", row["name"]);
        assert_eq!(snapped.lines, [row["caught"][0].as_f64(), row["caught"][1].as_f64()], "{}", row["name"]);
    }
}

#[test]
fn a_snapper_that_is_off_leaves_every_point() {
    assert_eq!(Snapper::off().snap([0.25, -3.5]), [0.25, -3.5]);
}
