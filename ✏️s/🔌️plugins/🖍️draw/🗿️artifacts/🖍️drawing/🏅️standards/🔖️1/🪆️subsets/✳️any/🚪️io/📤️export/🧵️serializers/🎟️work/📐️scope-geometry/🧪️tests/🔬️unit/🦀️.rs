//! 🧪️ Scope geometry against the fixture the TypeScript twin reads.
use super::*;
use serde_json::Value;

fn fixture() -> Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap() }
fn numbers<const N: usize>(value: &Value) -> [f64; N] { std::array::from_fn(|at| value[at].as_f64().unwrap()) }
fn number(value: &Value) -> f64 { value.as_f64().unwrap() }
fn segment(value: &Value) -> PathSegment {
    match value["kind"].as_str().unwrap() {
        "move" => PathSegment::Move { to: numbers(&value["to"]) },
        "line" => PathSegment::Line { to: numbers(&value["to"]) },
        "quad" => PathSegment::Quad { ctrl: numbers(&value["ctrl"]), to: numbers(&value["to"]) },
        "cubic" => PathSegment::Cubic { ctrl1: numbers(&value["ctrl1"]), ctrl2: numbers(&value["ctrl2"]), to: numbers(&value["to"]) },
        "arc" => PathSegment::Arc { rx: number(&value["rx"]), ry: number(&value["ry"]), rotation: number(&value["rotation"]), large_arc: value["largeArc"].as_bool().unwrap(), sweep: value["sweep"].as_bool().unwrap(), to: numbers(&value["to"]) },
        _ => PathSegment::Close,
    }
}
fn effect(value: &Value) -> DrawingSceneEffect {
    DrawingSceneEffect { blur: number(&value["blur"]), shadow: value.get("shadow").map(|shadow| DrawingSceneShadow { dx: number(&shadow["dx"]), dy: number(&shadow["dy"]), blur: number(&shadow["blur"]), color: numbers(&shadow["color"]) }) }
}

#[test]
fn scope_geometry_places_extends_and_measures() {
    let fixture = fixture();
    for row in fixture["place"].as_array().unwrap() { assert_eq!(place(numbers(&row["matrix"]), numbers(&row["point"])), numbers::<2>(&row["expected"])); }
    for row in fixture["extend"].as_array().unwrap() { let mut bounds = UNPAINTED; extend(&mut bounds, numbers(&row["matrix"]), &segment(&row["segment"]), number(&row["pad"])); assert_eq!(bounds, numbers::<4>(&row["expected"])); }
    for row in fixture["apart"].as_array().unwrap() { assert_eq!(apart(numbers(&row["a"]), numbers(&row["b"])), row["expected"].as_bool().unwrap()); }
    for row in fixture["reach"].as_array().unwrap() { assert_eq!(reach(&segment(&row["segment"]), 0.0, 0.0), number(&row["expected"])); }
    let wanted = &fixture["scaled"];
    assert_eq!(scaled(effect(&wanted["effect"]), number(&wanted["k"])), effect(&wanted["expected"]));
    let original = effect(&wanted["effect"]);
    let composite = CompositeEffect { blur: original.blur, shadow: original.shadow.map(|shadow| CompositeShadow { dx: shadow.dx, dy: shadow.dy, blur: shadow.blur, color: shadow.color }) };
    assert_eq!(spread(original), effect_spread(&composite));
}

#[test]
fn only_an_opaque_unfaded_unstroked_outline_clips_hard() {
    for row in fixture()["hardOutline"].as_array().unwrap() {
        let node = &row["node"];
        let groups = node["groups"].as_array().unwrap().iter().map(|group| semio_s_artifact_draw_drawing_model::DrawingSceneGroup { id: group["id"].as_str().unwrap().into(), opacity: number(&group["opacity"]), blend_mode: group["blendMode"].as_str().unwrap().into(), effect: group.get("effect").map(effect) }).collect();
        let stroke = node["strokeWidth"].as_f64().map(|width| serde_json::from_value(serde_json::json!({ "color": [0, 0, 0, 1], "width": width, "cap": "butt", "join": "miter" })).unwrap());
        let content = DocumentSceneContent::Path { segments: Vec::new(), fill_rule: semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero, fill: Some(FillStyle::Solid { color: numbers(&node["color"]) }), stroke };
        let scene = DocumentSceneNode { source_path: vec![0], locked_ancestors: 0, id: "m".into(), groups, transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: number(&node["opacity"]), blend_mode: node["blendMode"].as_str().unwrap().into(), visible: true, content };
        assert_eq!(hard_outline(&scene, 0), row["expected"].as_bool().unwrap(), "{node}");
    }
}

#[test]
fn conic_wedges_turn_once_around_the_centre() {
    let fixture = fixture();
    let wanted = &fixture["conic"];
    let stops: PagedList<GradientStop, {usize::MAX}> = serde_json::from_value(wanted["stops"].clone()).unwrap();
    for wedge in wanted["wedges"].as_array().unwrap() {
        let (corners, color) = conic_wedge(numbers(&wanted["center"]), number(&wanted["angle"]), number(&wanted["reach"]), wedge["part"].as_u64().unwrap() as usize, &stops, &[0, 1]);
        for (at, corner) in corners.iter().enumerate() { for axis in 0..2 { assert!((corner[axis] - number(&wedge["corners"][at][axis])).abs() < number(&fixture["tolerance"])); } }
        for channel in 0..4 { assert!((color[channel] - number(&wedge["color"][channel])).abs() < number(&fixture["tolerance"])); }
    }
}
