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
    for row in fixture["extend"].as_array().unwrap() { let mut bounds = UNPAINTED; PaintPathCursor::default().extend(&mut bounds, numbers(&row["matrix"]), &segment(&row["segment"]), number(&row["pad"])); assert_eq!(bounds, numbers::<4>(&row["expected"])); }
    for row in fixture["apart"].as_array().unwrap() { assert_eq!(apart(numbers(&row["a"]), numbers(&row["b"])), row["expected"].as_bool().unwrap()); }
    for row in fixture["reach"].as_array().unwrap() { assert_eq!(ConicPathReach::default().include(&segment(&row["segment"]), 0.0, 0.0), number(&row["expected"])); }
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
fn conic_reach_follows_a_closed_subpath_through_radius_correction() {
    let law = fixture();
    let rows = law["conicReachPath"].as_array().unwrap();
    let mut path = ConicPathReach::default();
    for row in rows {
        let reach = path.include(&segment(&row["segment"]), 0.0, 0.0);
        assert!((reach - number(&row["expected"])).abs() < 1e-9);
    }
    let arc = segment(&rows.last().unwrap()["segment"]);
    assert_eq!(ConicPathReach::default().include(&arc, 0.0, 0.0), 20.0);
}

#[test]
fn path_bounds_contain_the_corrected_sweep_under_an_affine_transform() {
    let law = fixture();
    let row = &law["correctedBounds"];
    let mut bounds = UNPAINTED;
    let mut path = PaintPathCursor::default();
    for piece in law["conicReachPath"].as_array().unwrap() {
        path.extend(&mut bounds, numbers(&row["matrix"]), &segment(&piece["segment"]), number(&row["padding"]));
    }
    for (got, expected) in bounds.into_iter().zip(numbers::<4>(&row["expected"])) {
        assert!((got - expected).abs() < 1e-9);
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

#[test]
fn directional_reach_accumulates_shadows_on_opposite_sides() {
    let law = fixture();
    let row = &law["directionalEffects"];
    let mut bounds = [0.0; 4];
    for entry in row["stack"].as_array().unwrap() {
        add_effect_insets(&mut bounds, effect(entry));
    }
    assert_eq!(bounds, numbers::<4>(&row["expected"]));
}

#[test]
fn downsampled_effect_rasters_preserve_rounding_halo_within_pixel_cap() {
    let law = fixture();
    let row = &law["effectRaster"]["full"];
    let (origin, scale, width, height) = effect_raster_extent(numbers(&row["bounds"]), numbers(&row["page"]), 2.0, number(&row["limit"]), 2, 0.0).unwrap();
    assert_eq!(origin, numbers::<2>(&row["origin"]));
    assert_eq!(scale, 2.0);
    assert_eq!([f64::from(width), f64::from(height)], numbers::<2>(&row["extent"]));
    let row = &law["effectRaster"]["reduced"];
    let limit = number(&row["limit"]);
    let effects = row["effects"].as_u64().unwrap() as usize;
    let bounds = numbers::<4>(&row["bounds"]);
    let (origin, scale, width, height) = effect_raster_extent(bounds, numbers(&row["page"]), 2.0, limit, effects, 0.0).unwrap();
    assert!(scale < 1.0 && f64::from(width) * f64::from(height) <= limit);
    let halo = 2.0 * effects as f64;
    assert!(origin[0] + halo <= (bounds[0] * scale).floor());
    assert!(origin[0] + f64::from(width) - halo >= (bounds[2] * scale).ceil());
}

#[test]
fn thin_effect_raster_respects_the_child_image_side_limit() {
    let law = fixture();
    let row = &law["effectRaster"]["thin"];
    let (_, scale, width, height) = effect_raster_extent(numbers(&row["bounds"]), numbers(&row["page"]), 2.0, number(&row["limit"]), 1, 0.0).unwrap();
    let side = number(&row["maxSide"]);
    assert!(f64::from(width.max(height)) <= side && f64::from(width) * f64::from(height) <= number(&row["limit"]));
    assert!(scale > 1.6);
}

#[test]
fn effect_raster_sizing_includes_the_sample_halo_in_the_child_budget() {
    let law = fixture();
    let row = &law["effectRaster"]["deepHalo"];
    let effects = row["effects"].as_u64().unwrap() as usize;
    let halo = number(&row["halo"]);
    let (_, scale, width, height) = effect_raster_extent(numbers(&row["bounds"]), numbers(&row["page"]), 2.0, number(&row["limit"]), effects, halo).unwrap();
    let halo = 2 * ((halo * scale).ceil() as u32 + 3 * effects as u32);
    assert!(scale < 2.0 && semio_framework_pixels::editing::validate_extent(width + halo, height + halo).is_ok());
    assert!(f64::from(width) * f64::from(height) <= number(&row["limit"]));
}
