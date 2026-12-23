use super::*;

fn view(row: &serde_json::Value) -> RectangleView {
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let color = |value: &serde_json::Value| -> [f64; 4] { std::array::from_fn(|index| number(&value[index])) };
    let stroke = row["stroke"].as_object().map(|stroke| RectangleStroke {
        cap: serde_json::from_value(stroke["cap"].clone()).unwrap(),
        color: color(&stroke["color"]),
        dash: StrokeDash::new(&stroke["dash"].as_array().unwrap().iter().map(number).collect::<Vec<_>>()).unwrap(),
        join: serde_json::from_value(stroke["join"].clone()).unwrap(),
        width: number(&stroke["width"]),
    });
    RectangleView { x: number(&row["x"]), y: number(&row["y"]), width: number(&row["width"]), height: number(&row["height"]), fill: (!row["fill"].is_null()).then(|| color(&row["fill"])), stroke }
}

#[test]
fn projection_roundtrips_language_agnostic_cases_and_matches_the_json_library() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    assert_eq!(fixture["maxBytes"].as_u64().unwrap() as usize, RECTANGLE_PROJECTION_MAX_BYTES);
    for case in fixture["cases"].as_array().unwrap() {
        let expected = view(&case["view"]);
        let wire = encode_rectangle_projection(Some(expected));
        assert_eq!(wire, case["wire"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(decode_rectangle_projection(&wire).unwrap(), expected, "{}", case["name"]);
        let parsed: serde_json::Value = serde_json::from_str(&wire).unwrap();
        let members: Vec<_> = parsed.as_object().unwrap().keys().collect();
        assert!(members.windows(2).all(|pair| pair[0] < pair[1]), "members ascend");
    }
}

#[test]
fn projection_refuses_every_non_canonical_wire() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for wire in fixture["refused"].as_array().unwrap() {
        assert!(decode_rectangle_projection(wire.as_str().unwrap()).is_err(), "{wire}");
    }
    assert!(decode_rectangle_projection(&" ".repeat(RECTANGLE_PROJECTION_MAX_BYTES + 1)).is_err());
}

#[test]
fn absent_or_non_finite_rectangles_encode_as_the_empty_string() {
    assert_eq!(encode_rectangle_projection(None), "");
    assert_eq!(encode_rectangle_projection(Some(RectangleView { fill: None, height: 1.0, stroke: None, width: f64::NAN, x: 0.0, y: 0.0 })), "");
}
