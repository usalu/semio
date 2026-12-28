//! 🧪️ The shared auto-pick fixture against the Rust picker.

use super::*;
use semio_framework_pixels::compositing::layers::{RasterStackContent, RasterStackLayer, RasterStackMask, RasterStackTransform};
use semio_framework_pixels::compositing::CompositeBlend;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/👆️auto-pick/🔣️.json")).unwrap()
}

fn number(value: &Value) -> u32 {
    value.as_u64().unwrap() as u32
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect()
}

fn pictures(fixture: &Value) -> HashMap<String, (u32, u32, Vec<u8>)> {
    fixture["images"].as_object().unwrap().iter().map(|(key, raw)| {
        let values = raw.get("alpha").or_else(|| raw.get("gray")).unwrap().as_array().unwrap();
        let pixels = values.iter().flat_map(|value| {
            let value = value.as_u64().unwrap() as u8;
            if raw.get("alpha").is_some() { [200, 40, 40, value] } else { [value, value, value, 255] }
        }).collect();
        (key.clone(), (number(&raw["width"]), number(&raw["height"]), pixels))
    }).collect()
}

fn transform(value: &Value) -> RasterStackTransform {
    let at = |key: &str, fallback: f64| value.get(key).and_then(Value::as_f64).unwrap_or(fallback);
    RasterStackTransform { x: at("x", 0.0), y: at("y", 0.0), a: at("a", 1.0), b: at("b", 0.0), c: at("c", 0.0), d: at("d", 1.0) }
}

fn flag(value: &Value, key: &str, fallback: bool) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(fallback)
}

fn extent(value: &Value, key: &str) -> Option<u32> {
    value.get(key).map(number)
}

fn key(value: &Value) -> Option<String> {
    value.get("imageKey").and_then(Value::as_str).map(str::to_owned)
}

fn stack(rows: &Value, locked: &mut HashSet<String>) -> Vec<RasterStackLayer> {
    rows.as_array().unwrap().iter().map(|row| {
        let id = row["id"].as_str().unwrap().to_owned();
        if flag(row, "locked", false) {
            locked.insert(id.clone());
        }
        let content = match row["kind"].as_str().unwrap() {
            "pixel" => RasterStackContent::Pixel { width: extent(row, "width"), height: extent(row, "height"), image_key: key(row) },
            "group" => RasterStackContent::Group(stack(&row["children"], locked)),
            _ => RasterStackContent::BrightnessContrast { brightness: 0.0, contrast: 0.0 },
        };
        let mask = row.get("mask").map(|mask| RasterStackMask { enabled: flag(mask, "enabled", true), linked: flag(mask, "linked", true), invert: flag(mask, "invert", false), transform: transform(&mask["transform"]), width: extent(mask, "width"), height: extent(mask, "height"), image_key: key(mask) });
        RasterStackLayer { id, visible: flag(row, "visible", true), clipping: flag(row, "clipping", false), opacity: row.get("opacity").and_then(Value::as_f64).unwrap_or(1.0), blend_mode: CompositeBlend::Normal, transform: transform(&row["transform"]), mask, content }
    }).collect()
}

fn hit(value: &Value) -> Option<PickHit> {
    (!value.is_null()).then(|| PickHit { id: value["id"].as_str().unwrap().to_owned(), groups: strings(&value["groups"]) })
}

#[test]
fn picks_match_the_shared_fixture() {
    let fixture = fixture();
    let pictures = pictures(&fixture);
    let image = |key: &str| pictures.get(key).map(|(width, height, pixels)| PickImage { width: *width, height: *height, pixels });
    for row in fixture["cases"].as_array().unwrap() {
        let mut locked = HashSet::new();
        let layers = stack(&row["layers"], &mut locked);
        for probe in row["probes"].as_array().unwrap() {
            let point = [probe["point"][0].as_f64().unwrap(), probe["point"][1].as_f64().unwrap()];
            assert_eq!(pick_layer(&layers, point, &image, &|id| locked.contains(id)), hit(&probe["hit"]), "{} at {point:?}", row["name"]);
        }
    }
}

#[test]
fn selection_after_a_pick_matches_the_shared_fixture() {
    let fixture = fixture();
    for row in fixture["selections"].as_array().unwrap() {
        let expected = (!row["expected"].is_null()).then(|| strings(&row["expected"]));
        assert_eq!(picked_selection(&strings(&row["current"]), hit(&row["hit"]).as_ref(), flag(row, "extend", false)), expected, "{}", row["name"]);
    }
    for row in fixture["armed"].as_array().unwrap() {
        assert_eq!(auto_select_armed(flag(row, "option", false), flag(row, "ctrlOrMeta", false)), flag(row, "expected", false));
    }
    for row in fixture["resolves"].as_array().unwrap() {
        let mut pending = (!row["pending"].is_null()).then(|| PendingSelection { previous: strings(&row["pending"]["previous"]), ids: strings(&row["pending"]["ids"]) });
        assert_eq!(resolve_selection(&mut pending, &strings(&row["incoming"])), strings(&row["ids"]));
        assert_eq!(pending.is_some(), flag(row, "waits", false));
    }
}

/// 📐️ LAW: every point of a document pixel the compositor draws hits the layer drawn there, at odd and even extents.
#[test]
fn every_point_of_a_drawn_pixel_hits_the_layer_drawn_there() {
    for (width, height) in [(9_u32, 7_u32), (8, 8), (9, 8), (5, 5)] {
        for [x, y] in [[0.0, 0.0], [2.5, -1.5], [-3.0, 4.0]] {
            let pixels = vec![255_u8; (width * height * 4) as usize];
            let layer = RasterStackLayer { id: "odd".into(), visible: true, clipping: false, opacity: 1.0, blend_mode: CompositeBlend::Normal, transform: RasterStackTransform { x, y, a: 1.0, b: 0.0, c: 0.0, d: 1.0 }, mask: None, content: RasterStackContent::Pixel { width: Some(width), height: Some(height), image_key: Some("odd".into()) } };
            let layers = [layer];
            let (left, top) = (x - f64::from(width) / 2.0, y - f64::from(height) / 2.0);
            for row in -12_i32..12 {
                for column in -12_i32..12 {
                    let centre = [f64::from(column) + 0.5, f64::from(row) + 0.5];
                    let drawn = (centre[0] - left + 1e-7).floor() >= 0.0 && (centre[0] - left + 1e-7).floor() < f64::from(width) && (centre[1] - top + 1e-7).floor() >= 0.0 && (centre[1] - top + 1e-7).floor() < f64::from(height);
                    for inside in [0.01, 0.5, 0.99] {
                        let hit = super::pick_layer(&layers, [f64::from(column) + inside, f64::from(row) + inside], &|_| Some(super::PickImage { width, height, pixels: &pixels }), &|_| false);
                        assert_eq!(hit.is_some(), drawn, "{width}x{height} at {x},{y}: pixel {column},{row} + {inside}");
                    }
                }
            }
        }
    }
}
