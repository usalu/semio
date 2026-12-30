use super::*;
use semio_s_artifact_block_2d_model::{block2d_marker_radius, canvas_scene};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("edits fixture")
}

fn close(actual: f64, expected: &Value) -> bool {
    (actual - expected.as_f64().expect("number")).abs() < 1e-6
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().expect("array").iter().map(|item| item.as_f64().expect("number")).collect()
}

fn block(handle: &Value) -> Block2dSnapshot {
    let mut document = Block2dSnapshot::default();
    document.handle_kinds.push(Block2dHandleKind { id: "k".into(), name: "k".into(), label: "k".into(), color: "#112233".into(), default_wire_kind: "cable.link".into() });
    document.handles.push(Block2dHandleTemplate { id: "h0".into(), handle_kind: "k".into(), angle: handle["angle"].as_f64().unwrap(), radius: handle["radius"].as_f64().unwrap() });
    document.presentation.radius = Some(0.36);
    document
}

fn assert_moved(edits: Edits, expected: &Value, name: &str) {
    let edits = edits.expect(name);
    let [Block2dMutation::MoveHandle(moved)] = &edits[..] else { panic!("{name}: one move") };
    assert!(close(moved.new_angle, &expected["angle"]) && close(moved.new_radius, &expected["radius"]), "{name}: {moved:?}");
}

#[test]
fn the_widest_free_gap_takes_the_next_handle() {
    for case in fixture()["freeAngle"].as_array().unwrap() {
        assert!(close(free_angle(&numbers(&case["occupied"])), &case["angle"]), "{case}");
    }
}

#[test]
fn drags_and_turns_move_handles_and_snap_to_the_rim() {
    let targets = ["handle:h0".to_string()];
    for case in fixture()["translate"].as_array().unwrap() {
        let offset = numbers(&case["offset"]);
        assert_moved(translate(&block(&case["handle"]), &targets, offset[0], offset[1], false), &case["expected"], case["name"].as_str().unwrap());
    }
    for case in fixture()["nudge"].as_array().unwrap() {
        let offset = numbers(&case["offset"]);
        assert_moved(translate(&block(&case["handle"]), &targets, offset[0], offset[1], true), &case["expected"], case["name"].as_str().unwrap());
    }
    for case in fixture()["rotate"].as_array().unwrap() {
        assert_moved(rotate(&block(&case["handle"]), &targets, case["delta"].as_f64().unwrap()), &case["expected"], case["name"].as_str().unwrap());
    }
}

#[test]
fn authored_hsl_colours_are_read() {
    for case in fixture()["color"].as_array().unwrap() {
        let rgb = block2d_color(case["text"].as_str().unwrap()).expect("colour");
        for (channel, expected) in rgb.iter().zip(numbers(&case["rgb"])) {
            assert!((channel - expected).abs() < 1e-6, "{case}");
        }
    }
}

#[test]
fn every_handle_of_the_forest_block_is_drawn_apart_and_on_the_shape() {
    let forest = &fixture()["forest"];
    let mut document = Block2dSnapshot::default();
    for at in 0..forest["handles"].as_u64().unwrap() {
        let angle = forest["start"].as_f64().unwrap() + at as f64 * forest["step"].as_f64().unwrap();
        document.handles.push(Block2dHandleTemplate { id: format!("h{at}"), handle_kind: "k".into(), angle, radius: forest["radius"].as_f64().unwrap() });
    }
    let marker = block2d_marker_radius(&document);
    let layers: Value = serde_json::from_str(&canvas_scene(&document, true).layers_json).expect("layers");
    let centres: Vec<[f64; 2]> = layers.as_array().unwrap().iter().filter(|layer| layer["role"] == "handle").map(|layer| [layer["x"].as_f64().unwrap() + marker, layer["y"].as_f64().unwrap() + marker]).collect();
    assert_eq!(centres.len(), 11);
    for (at, a) in centres.iter().enumerate() {
        assert!((a[0].hypot(a[1]) - layers[0]["width"].as_f64().unwrap() / 2.0).abs() < 1e-6, "handle {at} sits on the outline");
        for b in &centres[at + 1..] {
            assert!((a[0] - b[0]).hypot(a[1] - b[1]) > marker * 2.0, "handle markers overlap");
        }
    }
    let outline: Vec<&str> = layers[0]["segments"].as_array().unwrap().iter().filter_map(|segment| segment["kind"].as_str()).collect();
    assert_eq!(outline, ["move", "cubic", "cubic", "cubic", "cubic", "close"], "a circle stays smooth at every zoom");
    let mut crowded = document.clone();
    crowded.handles.push(Block2dHandleTemplate { id: "near".into(), handle_kind: "k".into(), angle: crowded.handles[0].angle + 0.05, radius: crowded.handles[0].radius });
    assert_eq!(block2d_marker_radius(&crowded), marker, "a close neighbour resizes no handle");
}

#[test]
fn deleting_a_handle_kind_takes_its_handles_and_rules_in_one_step() {
    let mut document = block(&fixture()["rotate"][0]["handle"]);
    document.compatibility.push(BlockCompatibilityRule { id: "compat-0".into(), source: "k".into(), target: "k".into(), bidirectional: true });
    let edits = remove_handle_kind(&document, "k").expect("cascade");
    assert!(matches!(edits[..], [Block2dMutation::DeleteHandle(_), Block2dMutation::RemoveCompatibilityRule(_), Block2dMutation::DeleteHandleKind(_)]), "{edits:?}");
}

#[test]
fn refused_gestures_say_why_in_both_languages() {
    let empty = Block2dSnapshot::default();
    assert_eq!(delete_selection(&empty, &Selection::default()), Err(Refusal::NothingSelected));
    assert_eq!(add_compatibility_rule(&empty, "", ""), Err(Refusal::MissingRuleKind));
    assert_eq!(patch_node_kind(&empty, "nope", ""), Err(Refusal::UnknownField));
    assert_eq!(add_handle(&empty, &Selection::default()).expect("a kind comes along").len(), 2);
    assert_ne!(Refusal::InvalidNumber.message(Language::En), Refusal::InvalidNumber.message(Language::De));
}
