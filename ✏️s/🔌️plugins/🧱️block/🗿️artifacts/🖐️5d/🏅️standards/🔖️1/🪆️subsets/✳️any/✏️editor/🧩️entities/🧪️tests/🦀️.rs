//! 🧪️ The shared editing law of the 5D block: framing, cascade delete, new ids and patch refusals.

use super::*;
use semio_s_artifact_block_5d_model::{canvas_scene_with_selection, plan_bounds, world_scene_with_camera};
use serde_json::{from_str, Value};

fn law() -> Value {
    from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_string()
}

fn texts(value: &Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(text).collect()
}

fn document() -> Block5dSnapshot {
    let law = law();
    let mut document = Block5dSnapshot::default();
    document.part_2d.radius = law["document"]["partRadius"].as_f64();
    for kind in law["document"]["gripKinds"].as_array().unwrap() {
        document.grip_kinds.push(Block5dGripKind { id: text(&kind["id"]), name: text(&kind["id"]), label: text(&kind["label"]), color: text(&kind["color"]), default_rope_kind: String::new() });
    }
    for (index, grip) in law["document"]["grips"].as_array().unwrap().iter().enumerate() {
        document.grips.push(Block5dGripTemplate { id: text(&grip["id"]), grip_kind: text(&grip["gripKind"]), angle: grip["angle"].as_f64().unwrap(), radius_2d: grip["radius"].as_f64().unwrap(), position: [index as f64, 0.0, 0.0], direction: [0.0, 0.0, 1.0], radius_3d: 0.5 });
    }
    document
}

#[test]
fn the_plan_is_framed_on_its_content() {
    let expected: Vec<f64> = law()["framingBounds"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
    for (actual, expected) in plan_bounds(&document()).into_iter().zip(expected) {
        assert!((actual - expected).abs() < 1e-9);
    }
    let scene = canvas_scene_with_selection(&document(), true, &["gripKind:socket".to_string()], None);
    assert_eq!(scene.framing.as_ref().map(|framing| framing.bounds), Some(plan_bounds(&document())));
    let layers: Value = from_str(&scene.layers_json).unwrap();
    let selected: Vec<_> = layers.as_array().unwrap().iter().filter(|layer| layer["selected"] == true).map(|layer| text(&layer["id"])).collect();
    assert_eq!(selected, vec!["grip:g0", "grip:g2"]);
}

#[test]
fn the_part_name_stands_below_the_plan_as_in_2d() {
    let expected = &law()["label"];
    let mut document = document();
    document.part_kind.label = text(&expected["text"]);
    let layers: Value = from_str(&canvas_scene_with_selection(&document, true, &[], None).layers_json).unwrap();
    let layers = layers.as_array().unwrap();
    assert_eq!(layers.iter().find(|layer| layer["id"] == "part").unwrap()["name"], "", "the body draws no label across its edge");
    let label = layers.iter().find(|layer| layer["id"] == "part-label").expect("the name is drawn");
    assert_eq!(label["text"]["content"], expected["text"]);
    assert!(label["y"].as_f64().unwrap() > expected["bottom"].as_f64().unwrap(), "{label}");
    assert!(plan_bounds(&document)[3] > label["y"].as_f64().unwrap(), "the framing holds the name");
}

#[test]
fn the_world_keeps_the_camera_it_was_given() {
    let mut document = document();
    document.camera3d.zoom = 3.0;
    let authored: Value = from_str(&world_scene_with_camera(&document, true, &[], None).camera_json).unwrap();
    assert_eq!(authored["zoom"], 1.0);
    let kept = semio_s_plugin_block::BlockCamera3d { position: [1.0, 2.0, 3.0], target: [0.0, 0.0, 1.0], zoom: 2.0 };
    let camera: Value = from_str(&world_scene_with_camera(&document, true, &[], Some(&kept)).camera_json).unwrap();
    assert_eq!(camera["zoom"], 2.0);
    assert_eq!(camera["position"], serde_json::json!([1.0, 2.0, 3.0]));
}

#[test]
fn deleting_a_grip_kind_takes_its_grips_with_it() {
    for row in law()["delete"].as_array().unwrap() {
        let mut grips = Vec::new();
        let mut kinds = Vec::new();
        for mutation in delete_selection(&document(), &texts(&row["ids"])) {
            match mutation {
                Block5dMutation::DeleteGrip(value) => grips.push(value.id),
                Block5dMutation::DeleteGripKind(value) => kinds.push(value.id),
                other => panic!("unexpected {other:?}"),
            }
        }
        let remaining: Vec<_> = document().grips.into_iter().map(|grip| grip.id).filter(|id| !grips.contains(id)).collect();
        let remaining_kinds: Vec<_> = document().grip_kinds.into_iter().map(|kind| kind.id).filter(|id| !kinds.contains(id)).collect();
        assert_eq!(remaining, texts(&row["grips"]));
        assert_eq!(remaining_kinds, texts(&row["gripKinds"]));
    }
}

#[test]
fn created_entities_take_the_first_unused_numbered_id() {
    for row in law()["create"].as_array().unwrap() {
        let ids = texts(&row["ids"]);
        let created = match row["verb"].as_str().unwrap() {
            "duplicate" => duplicate_selection(&document(), &ids),
            "paste" => paste(&document(), &fragment(&document(), &ids).expect("a copy")),
            _ => create_grip(&document()),
        };
        let grips: Vec<_> = texts(&row["grips"]).into_iter().map(|id| format!("{GRIP_TARGET}{id}")).collect();
        let kinds: Vec<_> = texts(&row["gripKinds"]).into_iter().map(|id| format!("{GRIP_KIND_TARGET}{id}")).collect();
        assert_eq!(created.grips, grips);
        assert_eq!(created.kinds, kinds);
    }
}

#[test]
fn localized_vectors_patch_the_exact_values() {
    use protocol::ColdMutation as _;
    for row in law()["vectors"].as_array().unwrap() {
        let field = text(&row["field"]);
        let base = document();
        let result = patch(&base, "grip", "g0", &field, &text(&row["text"]));
        if row["expected"].is_null() {
            assert_eq!(result.err(), Some(REFUSAL_INVALID_VALUE), "{row}");
        } else {
            let after = result.unwrap().iter().fold(base, |base, mutation| protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).unwrap());
            let grip = after.grips.iter().find(|grip| grip.id == "g0").unwrap();
            let actual = if field == "position" { grip.position } else { grip.direction };
            assert_eq!(actual, axes(&row["expected"]), "{row}");
        }
    }
}

#[test]
fn patch_refusals_follow_the_field_rules() {
    for row in law()["patch"].as_array().unwrap() {
        let result = patch(&document(), &text(&row["entity"]), &text(&row["id"]), &text(&row["field"]), &text(&row["value"]));
        assert_eq!(result.err(), row["refusal"].as_str(), "{row}");
    }
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|number| number.as_f64().unwrap()).collect()
}

fn axes(value: &Value) -> [f64; 3] {
    <[f64; 3]>::try_from(numbers(value)).unwrap()
}

#[test]
fn a_gesture_moves_and_turns_the_selection_as_one_edit() {
    use protocol::ColdMutation as _;
    for row in law()["transform"].as_array().unwrap() {
        let ids = texts(&row["ids"]);
        let mode = text(&row["mode"]);
        let mutations = if row["operation"] == "translate" {
            translate(&document(), &mode, &ids, axes(&row["delta"]))
        } else {
            rotate(&document(), &mode, &ids, axes(&row["axis"]), row["angle"].as_f64().unwrap())
        }
        .unwrap();
        let after = mutations.iter().fold(document(), |base, mutation| protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).unwrap());
        for expected in row["expected"].as_array().unwrap() {
            let grip = after.grips.iter().find(|grip| grip.id == text(&expected["id"])).unwrap();
            let actual = [&[grip.angle, grip.radius_2d][..], &grip.position, &grip.direction].concat();
            let wanted = [vec![expected["angle"].as_f64().unwrap(), expected["radius"].as_f64().unwrap()], numbers(&expected["position"]), numbers(&expected["direction"])].concat();
            assert!(actual.iter().zip(&wanted).all(|(left, right)| (left - right).abs() < 1e-7), "{row}: {actual:?} != {wanted:?}");
        }
    }
    for row in law()["transformRefusals"].as_array().unwrap() {
        assert_eq!(translate(&document(), "", &texts(&row["ids"]), axes(&row["delta"])).err(), row["refusal"].as_str(), "{row}");
    }
}
