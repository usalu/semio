//! 🧪️ The shared view-aid fixture against the Rust snapping and ruler math.

use super::*;
use semio_framework_surface_paint_snapping::{SnapBox, SnapScene};
use serde_json::Value;

const FIXTURE: &str = include_str!("../../🧫️fixtures/🧲️view-aids/🔣️.json");

fn rows(name: &str) -> Vec<Value> {
    serde_json::from_str::<Value>(FIXTURE).unwrap()[name].as_array().unwrap().clone()
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap()
}

fn point(value: &Value) -> [f64; 2] {
    [number(&value[0]), number(&value[1])]
}

fn guides(value: &Value) -> Vec<Guide> {
    value.as_array().map(|list| list.iter().map(|guide| Guide { axis: GuideAxis::from_name(guide["axis"].as_str().unwrap()).unwrap(), position: number(&guide["position"]) }).collect()).unwrap_or_default()
}

fn boxed(value: &Value) -> SnapBox {
    SnapBox { x: number(&value["x"]), y: number(&value["y"]), width: number(&value["width"]), height: number(&value["height"]) }
}

#[test]
fn snaps() {
    for row in rows("snaps") {
        let guides = guides(&row["guides"]);
        let layers: Vec<SnapBox> = row["layers"].as_array().map(|list| list.iter().map(boxed).collect()).unwrap_or_default();
        let scene = SnapScene { canvas: (!row["canvas"].is_null()).then(|| boxed(&row["canvas"])), guides: &guides, layers: &layers, grid: row["grid"].as_f64() };
        assert_eq!(Snapper::new(&scene, number(&row["zoom"])).snap(point(&row["point"])), point(&row["expected"]), "{}", row["name"]);
    }
}

#[test]
fn rulers_lines_grid_and_picks() {
    for row in rows("rulers") {
        let step = ruler_step(number(&row["zoom"]));
        assert_eq!(step, number(&row["step"]), "{row}");
        assert_eq!(f64::from(ruler_minor_count(step)), number(&row["minor"]), "{row}");
    }
    for row in rows("lines") {
        let expected: Vec<f64> = row["expected"].as_array().unwrap().iter().map(number).collect();
        assert_eq!(line_positions(number(&row["low"]), number(&row["high"]), number(&row["step"])), expected);
    }
    for row in rows("grid") {
        assert_eq!(grid_step(number(&row["spacing"]), number(&row["zoom"])), number(&row["step"]));
    }
    for row in rows("picks") {
        assert_eq!(guide_at(&guides(&row["guides"]), point(&row["point"]), number(&row["zoom"])), row["index"].as_u64().map(|index| index as usize));
    }
}

#[test]
fn drags() {
    for row in rows("drags") {
        let scene = SnapScene { grid: row["grid"].as_f64(), ..SnapScene::default() };
        let mut drag = GuideDrag { index: row["index"].as_u64().map(|index| index as usize), axis: GuideAxis::from_name(row["axis"].as_str().unwrap()).unwrap(), position: 0.0 };
        drag.follow(point(&row["point"]), &Snapper::new(&scene, 1.0));
        let expected = &row["expected"];
        let edit = expected["action"].as_str().map(|action| match action {
            "addGuide" => GuideEdit::Add { axis: GuideAxis::from_name(expected["axis"].as_str().unwrap()).unwrap(), position: number(&expected["position"]) },
            "moveGuide" => GuideEdit::Move { index: expected["index"].as_u64().unwrap() as usize, position: number(&expected["position"]) },
            _ => GuideEdit::Remove { index: expected["index"].as_u64().unwrap() as usize },
        });
        assert_eq!(drag.release(point(&row["screen"]), true), edit, "{}", row["name"]);
    }
}
