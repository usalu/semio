//! 🧪️ The shared gesture fixture against the Rust math, with `kurbo` as the independent oracle for the controls.
use super::*;
use serde_json::Value;

fn numbers<const N: usize>(value: &Value) -> [f64; N] {
    let list = value.as_array().unwrap();
    std::array::from_fn(|index| list[index].as_f64().unwrap())
}

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔄️transform-gesture/🔣️.json")).unwrap()
}

fn frame(value: &Value) -> Frame {
    let number = |key: &str| value[key].as_f64().unwrap();
    Frame { x: number("x"), y: number("y"), width: number("width"), height: number("height"), placement: numbers(&value["placement"]) }
}

fn handle(value: &Value) -> Handle {
    let index = value["index"].as_u64().unwrap_or(0) as usize;
    match value["kind"].as_str().unwrap() { "move" => Handle::Move, "rotate" => Handle::Rotate, "pivot" => Handle::Pivot, "scale" => Handle::Scale(index), _ => Handle::Skew(index) }
}

fn modifiers(value: &Value) -> Modifiers {
    let flag = |key: &str| value[key].as_bool().unwrap_or(false);
    Modifiers { shift: flag("shift"), ctrl: flag("ctrl"), alt: flag("alt") }
}

fn close(actual: &[f64], expected: &[f64]) {
    for (value, wanted) in actual.iter().zip(expected) {
        assert!((value - wanted).abs() < 1e-9, "{actual:?} != {expected:?}");
    }
}

fn oracle(frame: &Frame, state: &FreeState) -> [f64; 6] {
    let c = controls(frame, state).unwrap();
    (kurbo::Affine::translate((c.pivot_x + c.translate_x, c.pivot_y + c.translate_y))
        * kurbo::Affine::rotate(c.rotation_degrees.to_radians())
        * kurbo::Affine::new([1.0, 0.0, c.skew_x_degrees.to_radians().tan(), 1.0, 0.0, 0.0])
        * kurbo::Affine::scale_non_uniform(c.scale_x, c.scale_y)
        * kurbo::Affine::translate((-c.pivot_x, -c.pivot_y)))
    .as_coeffs()
}

#[test]
fn drags_and_keys_match_the_shared_fixture_and_kurbo() {
    let fixture = fixture();
    let frame = frame(&fixture["frame"]);
    for row in fixture["drags"].as_array().unwrap() {
        let grid = row["grid"].as_f64();
        let snap = move |p: Point2| match grid { Some(g) => [(p[0] / g + 0.5).floor() * g, (p[1] / g + 0.5).floor() * g], None => p };
        let state = drag(&frame, &initial_state(&frame), handle(&row["handle"]), numbers(&row["from"]), numbers(&row["to"]), modifiers(&row["modifiers"]), &snap).unwrap();
        close(&state.delta, &numbers::<6>(&row["delta"]));
        if row["pivot"].is_array() { close(&state.pivot, &numbers::<2>(&row["pivot"])); }
        close(&oracle(&frame, &state), &state.delta);
    }
    for row in fixture["keys"].as_array().unwrap() {
        let state = key_step(&frame, &initial_state(&frame), row["focus"].as_u64().unwrap() as usize, row["key"].as_str().unwrap(), modifiers(&row["modifiers"])).unwrap();
        close(&state.delta, &numbers::<6>(&row["delta"]));
        if row["pivot"].is_array() { close(&state.pivot, &numbers::<2>(&row["pivot"])); }
        close(&oracle(&frame, &state), &state.delta);
    }
}

#[test]
fn hits_moves_crop_and_announcements_match_the_shared_fixture() {
    let fixture = fixture();
    let frame = frame(&fixture["frame"]);
    for row in fixture["hits"].as_array().unwrap() {
        let expected = row["handle"].is_object().then(|| handle(&row["handle"]));
        assert_eq!(hit_test(&frame, &initial_state(&frame), IDENTITY, numbers(&row["screen"]), row["ctrl"].as_bool().unwrap()), expected);
    }
    for row in fixture["moves"].as_array().unwrap() {
        assert_eq!(move_delta(numbers(&row["from"]), numbers(&row["to"]), row["shift"].as_bool().unwrap(), [0.0, 0.0], &unsnapped), numbers::<2>(&row["delta"]));
    }
    let rect = |value: &Value| CropRect { x: value["x"].as_f64().unwrap(), y: value["y"].as_f64().unwrap(), width: value["width"].as_f64().unwrap(), height: value["height"].as_f64().unwrap() };
    let start = rect(&fixture["crop"]["rect"]);
    for row in fixture["crop"]["drags"].as_array().unwrap() {
        let grabbed = match row["handle"]["kind"].as_str().unwrap() { "move" => CropHandle::Move, "new" => CropHandle::New, _ => CropHandle::Resize(row["handle"]["index"].as_u64().unwrap() as usize) };
        assert_eq!(crop_drag(start, grabbed, numbers(&row["from"]), numbers(&row["to"]), row["shift"].as_bool().unwrap(), &unsnapped), rect(&row["rect"]));
    }
    for row in fixture["crop"]["keys"].as_array().unwrap() {
        assert_eq!(crop_key_step(start, row["key"].as_str().unwrap(), modifiers(&row["modifiers"])), Some(rect(&row["rect"])));
    }
    for row in fixture["surrounds"].as_array().unwrap() {
        let (inner, size) = (numbers::<4>(&row["inner"]), numbers::<2>(&row["size"]));
        let rects = surround(inner, size);
        assert_eq!(rects.map(|rect| rect.to_vec()).to_vec(), row["rects"].as_array().unwrap().iter().map(|rect| numbers::<4>(rect).to_vec()).collect::<Vec<_>>());
        let viewport = kurbo::Rect::new(0.0, 0.0, size[0], size[1]);
        let inside = viewport.intersect(kurbo::Rect::new(inner[0], inner[1], inner[2], inner[3])).area();
        assert_eq!(rects.iter().map(|[x0, y0, x1, y1]| kurbo::Rect::new(*x0, *y0, *x1, *y1).area()).sum::<f64>(), viewport.area() - inside);
    }
    let row = &fixture["announcements"];
    let focus = row["focus"].as_u64().unwrap() as usize;
    assert_eq!(focus_name("en", focus), row["en"].as_str().unwrap());
    assert_eq!(focus_name("de", focus), row["de"].as_str().unwrap());
    assert_eq!(describe("en", &frame, &initial_state(&frame)), row["describeEn"].as_str().unwrap());
    assert_eq!(describe("de", &frame, &initial_state(&frame)), row["describeDe"].as_str().unwrap());
}
