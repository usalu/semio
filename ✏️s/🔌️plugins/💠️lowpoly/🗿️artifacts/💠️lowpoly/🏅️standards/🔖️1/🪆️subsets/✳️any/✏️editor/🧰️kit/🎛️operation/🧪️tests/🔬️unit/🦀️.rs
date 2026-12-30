use super::*;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("operation fixture")
}

fn operation(row: &Value) -> LowpolyOperation {
    LowpolyOperation::new(OperationKind::from_id(row["kind"].as_str().expect("kind")).expect("known kind"), "obj-1".into(), &[])
}

#[test]
fn parameters_clamp_and_step_as_the_fixture_states() {
    for row in fixture()["clamp"].as_array().expect("clamp rows") {
        assert_eq!(operation(row).with_value(row["value"].as_f64().expect("value")).value, row["expected"].as_f64().expect("expected"), "{row}");
    }
    for row in fixture()["step"].as_array().expect("step rows") {
        let stepped = operation(row).with_value(row["value"].as_f64().expect("value")).stepped(row["steps"].as_f64().expect("steps"));
        assert_eq!(stepped.value, row["expected"].as_f64().expect("expected"), "{row}");
    }
}

#[test]
fn the_effective_selection_follows_the_fixture() {
    let ids = |value: &Value| value.as_array().map(|ids| ids.iter().filter_map(Value::as_u64).map(|id| id as u32).collect::<Vec<_>>());
    for row in fixture()["effective"].as_array().expect("effective rows") {
        let mut operation = operation(row);
        operation.selection = SelectionStamp::of(&ids(&row["opened"]).expect("opened"));
        let effective = operation.effective_ids(&ids(&row["selected"]).expect("selected"), row["hovered"].as_u64().map(|id| id as u32));
        assert_eq!(effective, ids(&row["expected"]), "{row}");
    }
}

#[test]
fn an_operation_round_trips_through_the_utility_params_and_leaves_no_trace_when_removed() {
    let before = json!({ "snapGrid": 0.5 });
    let open = LowpolyOperation::new(OperationKind::Bevel, "obj-2".into(), &[4, 9]).with_value(0.2).with_segments(3);
    let stored: Value = serde_json::from_str(&params_with(&before, &[(OPERATION_PARAM, Some(&open))])).expect("params json");
    assert_eq!(LowpolyOperation::read(&stored, OPERATION_PARAM), Some(open));
    let cleared: Value = serde_json::from_str(&params_with(&stored, &[(OPERATION_PARAM, None)])).expect("params json");
    assert_eq!(cleared, before);
}

#[test]
fn typed_transforms_read_as_the_fixture_states() {
    let triple = |value: &Value| -> [f32; 3] { std::array::from_fn(|axis| value[axis].as_f64().expect("number") as f32) };
    for row in fixture()["typed"].as_array().expect("typed rows") {
        let expected = &row["expected"];
        let expected = (!expected.is_null()).then(|| {
            if !expected["move"].is_null() {
                TypedTransform::Move(triple(&expected["move"]))
            } else if !expected["scale"].is_null() {
                TypedTransform::Scale(triple(&expected["scale"]))
            } else {
                TypedTransform::Turn { axis: triple(&expected["turn"]), radians: (expected["degrees"].as_f64().expect("degrees") as f32).to_radians() }
            }
        });
        assert_eq!(typed_transform(row["text"].as_str().expect("text")), expected, "{row}");
    }
}

#[test]
fn drags_change_the_value_and_a_still_release_is_a_click_as_the_fixture_states() {
    for row in fixture()["drags"].as_array().expect("drag rows") {
        let position: [f64; 3] = std::array::from_fn(|axis| row["position"][axis].as_f64().expect("coordinate"));
        let units = row["unitsPerPixel"].as_f64().expect("units");
        let start = operation(row);
        assert!(start.clone().cancel_drag().is_none());
        let initial = start.value;
        let pressed = start.pressed([0.0; 3]);
        assert!(pressed.is_click([units * 3.0, 0.0, 0.0], units) && !pressed.is_click([units * 5.0, 0.0, 0.0], units));
        let dragged = pressed.dragged(position, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], units, row["fine"] == true, row["stepped"] == true);
        assert!((dragged.value - row["expected"].as_f64().expect("expected")).abs() < 1e-9, "{} != {row}", dragged.value);
        let cancelled = dragged.cancel_drag().expect("active drag");
        assert_eq!(cancelled.value, initial);
        assert!(cancelled.drag.is_none());
    }
}

#[test]
fn cancelling_a_drag_restores_the_fixture_value() {
    for row in fixture()["cancelDrag"].as_array().expect("cancel rows") {
        let mut operation = operation(row).with_value(row["start"].as_f64().expect("start"));
        if row["active"] == true { operation = operation.pressed([0.0; 3]); }
        let result = operation.with_value(row["dragged"].as_f64().expect("dragged")).cancel_drag();
        assert_eq!(result.as_ref().map(|operation| operation.value), row["expected"].as_f64());
        assert!(result.is_none_or(|operation| operation.drag.is_none()));
    }
}

#[test]
fn a_huge_selection_and_a_mirror_plane_survive_the_utility_params_in_little_space() {
    let row = &fixture()["compact"];
    let ids: Vec<u32> = (0..row["selected"].as_u64().expect("selected") as u32).map(|id| id * 2).collect();
    let open = LowpolyOperation::new(OperationKind::Extrude, "obj-1".into(), &ids);
    let stored = params_with(&json!({}), &[(OPERATION_PARAM, Some(&open))]);
    assert!(stored.len() <= row["maximumBytes"].as_u64().expect("bytes") as usize, "{}", stored.len());
    let read = LowpolyOperation::read(&serde_json::from_str(&stored).expect("params json"), OPERATION_PARAM).expect("stored operation");
    let mut shuffled = ids.clone();
    shuffled.reverse();
    assert_eq!(read.effective_ids(&shuffled, None), Some(shuffled.clone()));
    assert_eq!(read.effective_ids(&ids[1..], None), None);
    for row in fixture()["mirror"].as_array().expect("mirror rows") {
        let open = LowpolyOperation::new(OperationKind::Mirror, "obj-1".into(), &[])
            .with_mirror_origin(MirrorOrigin::from_id(row["origin"].as_str().expect("origin")).expect("known origin"))
            .with_mirror_offset(row["offset"].as_f64().expect("offset"));
        assert_eq!(open.mirror.offset, row["expected"].as_f64().expect("expected"), "{row}");
        let stored = serde_json::from_str(&params_with(&json!({}), &[(OPERATION_PARAM, Some(&open))])).expect("params json");
        assert_eq!(LowpolyOperation::read(&stored, OPERATION_PARAM), Some(open), "{row}");
    }
}
