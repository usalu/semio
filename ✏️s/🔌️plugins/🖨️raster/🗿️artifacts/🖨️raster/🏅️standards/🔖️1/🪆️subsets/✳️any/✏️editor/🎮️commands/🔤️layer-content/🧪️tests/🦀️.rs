//! 🧪️ The command planning against the shared cases of `🧫️fixtures`.

use super::*;
use rasterize_layer::RasterizeLayer;
use serde_json::Value;

const CASES: &str = include_str!("🧫️fixtures/🔣️.json");

fn decode<T: semio_framework_value::FromValue>(value: &Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture decodes")
}

/// 🧩️ A payload from its JSON members over the defaults, so that absent members stay absent.
fn payload<T: semio_framework_value::FromValue + semio_framework_value::ToValue + Default>(value: &Value) -> T {
    let mut full: Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&T::default())).expect("default payload encodes");
    for (key, member) in value.as_object().expect("payload") {
        full[key] = member.clone();
    }
    decode(&full)
}

fn cases(group: &str) -> Vec<Value> {
    serde_json::from_str::<Value>(CASES).expect("cases decode")[group].as_array().expect("group").clone()
}

fn paint() -> String {
    serde_json::from_str::<Value>(CASES).expect("cases decode")["paint"].as_str().expect("paint").to_owned()
}

fn planned(case: &Value) -> PlannedContent {
    let anchor = &case["anchor"];
    PlannedContent { content: decode(&case["content"]), anchor: [anchor[0].as_f64().expect("x"), anchor[1].as_f64().expect("y")] }
}

fn extent(value: &Value) -> ContentExtent {
    let pair = |key: &str| [value[key][0].as_f64().expect("first"), value[key][1].as_f64().expect("second")];
    ContentExtent { offset: pair("offset"), size: pair("size") }
}

#[test]
fn every_text_and_shape_payload_means_the_committed_content() {
    for case in cases("texts") {
        assert_eq!(text_content(&payload(&case["payload"]), &paint()), Ok(planned(&case)), "{}", case["name"]);
    }
    for case in cases("shapes") {
        assert_eq!(shape_content(&payload(&case["payload"]), &paint(), DEFAULT_POLYGON_SIDES), Ok(planned(&case)), "{}", case["name"]);
    }
}

#[test]
fn every_edit_keeps_what_it_does_not_name() {
    for case in cases("edits") {
        assert_eq!(edited_content(&payload(&case["payload"]), &decode(&case["current"])), Ok(decode(&case["content"])), "{}", case["name"]);
    }
}

#[test]
fn every_refusal_answers_its_code() {
    for case in cases("refusals") {
        let refused = match case["command"].as_str().expect("command") {
            "addTextLayer" => text_content(&payload(&case["payload"]), &paint()).map(drop),
            "addShapeLayer" => shape_content(&payload(&case["payload"]), &paint(), DEFAULT_POLYGON_SIDES).map(drop),
            _ => edited_content(&payload(&case["payload"]), &decode(&case["current"])).map(drop),
        };
        assert_eq!(refused.err(), case["code"].as_str(), "{}", case["name"]);
    }
}

#[test]
fn every_replaced_image_keeps_the_content_origin() {
    for case in cases("placements") {
        let side = |value: &Value| [value[0].as_u64().expect("width") as u32, value[1].as_u64().expect("height") as u32];
        let (transform, size) = replaced_placement(&decode(&case["transform"]), side(&case["size"]), extent(&case["before"]), extent(&case["after"]));
        assert_eq!((transform, size), (decode(&case["expected"]["transform"]), side(&case["expected"]["size"])), "{}", case["name"]);
    }
}

#[test]
fn every_regular_polygon_fills_its_box() {
    for case in cases("polygons") {
        let sides = case["sides"].as_u64().expect("sides") as u32;
        let [width, height] = [case["box"][0].as_f64().expect("width"), case["box"][1].as_f64().expect("height")];
        let shape = RasterShape::regular_polygon(sides, [0.0, 0.0, width, height]).expect("polygon");
        assert_eq!(shape.parts().1.len(), sides as usize * 2, "{}", case["name"]);
        assert_eq!(shape.bounds(), [0.0, 0.0, width, height], "{}", case["name"]);
    }
}

#[test]
fn a_rasterize_payload_round_trips_through_the_wire_names() {
    assert_eq!(payload::<RasterizeLayer>(&serde_json::json!({"layerId": "a"})), RasterizeLayer { layer_id: "a".into() });
}

#[test]
fn every_committed_edit_names_its_target() {
    for case in cases("commits") {
        let expected = &case["expected"];
        let expected = match (expected.get("add"), expected.get("edit")) {
            (Some(add), _) => TextCommit::Add(payload(add)),
            (_, Some(edit)) => TextCommit::Edit(payload(edit)),
            _ => TextCommit::Nothing,
        };
        assert_eq!(text_commit(&payload(&case["payload"])), Ok(expected), "{}", case["name"]);
    }
}
