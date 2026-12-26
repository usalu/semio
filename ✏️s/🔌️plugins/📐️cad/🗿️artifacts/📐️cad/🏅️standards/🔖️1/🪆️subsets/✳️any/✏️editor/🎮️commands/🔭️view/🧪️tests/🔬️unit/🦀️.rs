use super::*;
use semio_framework_value::DslValue;

fn fixture() -> DslValue {
    semio_framework_pack_json::from_json_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🔭️view-commands/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("view command fixture")
}

fn rows<'a>(value: &'a DslValue, key: &str) -> &'a [DslValue] {
    value.get(key).and_then(DslValue::as_array).expect("fixture rows")
}

fn number(value: &DslValue) -> f64 {
    value.as_f64().expect("fixture number")
}

fn point(value: &DslValue) -> [f64; 3] {
    let row = value.as_array().expect("fixture point");
    [0, 1, 2].map(|axis| number(&row[axis]))
}

fn close(left: [f64; 3], right: [f64; 3]) {
    assert!((0..3).all(|axis| (left[axis] - right[axis]).abs() < 1e-9), "{left:?} != {right:?}");
}

#[test]
fn placed_points_match_the_neutral_fixture() {
    let fixture = fixture();
    for row in rows(&fixture, "placed") {
        let turn = rows(row, "orientation");
        let placed = cad_placed_point(point(row.get("point").unwrap()), point(row.get("origin").unwrap()), [0, 1, 2, 3].map(|index| number(&turn[index])), point(row.get("scale").unwrap()));
        close(placed, point(row.get("expected").unwrap()));
    }
}

#[test]
fn standard_views_stand_on_their_axis_at_the_held_distance() {
    let fixture = fixture();
    let views = fixture.get("standardViews").expect("standard views");
    let held = views.get("camera").unwrap();
    let camera = CadCamera { position: point(held.get("position").unwrap()), target: point(held.get("target").unwrap()), ..CadCamera::default() };
    let target = point(views.get("target").unwrap());
    for row in rows(views, "views") {
        let next = cad_standard_camera(&camera, row.get("view").and_then(DslValue::as_str).unwrap(), target).expect("standard view");
        close(next.target, target);
        close(next.position, point(row.get("position").unwrap()));
        assert_eq!(cad_camera_projection_config(&next).kind, "orthographic");
    }
    assert_eq!(cad_camera_projection_config(&cad_standard_camera(&camera, "isometric", target).unwrap()).kind, "axonometric");
    assert!(cad_standard_camera(&camera, "sideways", target).is_err());
}

#[test]
fn construction_plane_views_preserve_distance_and_use_plane_coordinates() {
    use semio_s_artifact_cad_cad_model::snapshot::CadConstructionPlane;

    let fixture = fixture();
    let views = fixture.get("constructionPlaneViews").unwrap();
    let held = views.get("camera").unwrap();
    let camera = CadCamera {
        position: point(held.get("position").unwrap()),
        target: point(held.get("target").unwrap()),
        zoom: number(held.get("zoom").unwrap()),
        ..Default::default()
    };
    let focus = point(views.get("focus").unwrap());
    for row in rows(views, "views") {
        let id = row.get("id").and_then(DslValue::as_str).unwrap();
        let origin = point(row.get("origin").unwrap());
        let x_axis = point(row.get("xAxis").unwrap());
        let y_axis = point(row.get("yAxis").unwrap());
        let planes = if id.starts_with("world.") {
            Vec::new()
        } else {
            vec![CadConstructionPlane { id: id.into(), label: id.into(), origin, x_axis, y_axis, layer: String::new() }]
        };
        let next = cad_construction_plane_camera(&camera, WorkPlane::resolve(id, &planes), focus);
        close(next.target, point(row.get("target").unwrap()));
        close(next.position, point(row.get("position").unwrap()));
        close(next.up.expect("plane up"), y_axis);
        assert_eq!(next.zoom, camera.zoom);
        assert_eq!(next.projection.kind, "orthographic");
        let json = semio_s_artifact_cad_cad_kit::camera_json(&next);
        let json: DslValue = semio_framework_pack_json::from_json_str(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(json.get("projection").unwrap().get("orientation").unwrap().get("type").and_then(DslValue::as_str), Some("free"));
        assert_eq!(json.get("projectionFrame").and_then(DslValue::as_str), Some("preserveCamera"));
        close(point(json.get("up").unwrap()), y_axis);
        assert!(cad_standard_camera(&next, "top", focus).unwrap().up.is_none());
    }
}

#[test]
fn section_planes_clip_the_side_the_fixture_names() {
    let fixture = fixture();
    for row in rows(&fixture, "sections") {
        let view = CadWindowView { section_axis: row.get("axis").and_then(DslValue::as_str).unwrap().into(), section_offset: number(row.get("offset").unwrap()), section_flipped: row.get("flipped").and_then(DslValue::as_bool).unwrap(), ..CadWindowView::default() };
        let plane = view.section().expect("cutting plane").clip_plane();
        let expected = rows(row, "plane");
        assert!((0..4).all(|index| (plane[index] - number(&expected[index])).abs() < 1e-9), "{plane:?}");
        let distance = |at: [f64; 3]| plane[0] * at[0] + plane[1] * at[1] + plane[2] * at[2] + plane[3];
        assert!(rows(row, "kept").iter().all(|at| distance(point(at)) >= 0.0));
        assert!(rows(row, "removed").iter().all(|at| distance(point(at)) < 0.0));
    }
    assert!(CadWindowView::default().section().is_none());
}

#[test]
fn section_operations_move_cut_and_clamp_as_the_fixture_says() {
    let fixture = fixture();
    let operations = fixture.get("sectionOperations").expect("section operations");
    let bounds = rows(operations, "bounds");
    let bounds = (point(&bounds[0]), point(&bounds[1]));
    let mut view = CadWindowView::default();
    for step in rows(operations, "steps") {
        view = cad_section_applied(view, step.get("operation").and_then(DslValue::as_str), step.get("value").and_then(DslValue::as_f64), Some(bounds)).expect("section operation");
        assert_eq!(view.section_axis, step.get("axis").and_then(DslValue::as_str).unwrap());
        assert!((view.section_offset - number(step.get("offset").unwrap())).abs() < 1e-9, "{}", view.section_offset);
        assert_eq!(view.section_flipped, step.get("flipped").and_then(DslValue::as_bool).unwrap());
    }
    assert!(cad_section_applied(view, Some("diagonal"), None, None).is_err());
}

#[test]
fn display_modes_publish_the_renderer_flags() {
    let fixture = fixture();
    for row in rows(&fixture, "displayModes") {
        let view = CadWindowView { display_mode: row.get("mode").and_then(DslValue::as_str).unwrap().into(), ..CadWindowView::default() };
        assert_eq!(view.show_edges(), row.get("showEdges").and_then(DslValue::as_bool).unwrap());
        assert_eq!(view.shading(), row.get("shading").and_then(DslValue::as_str));
    }
}

#[test]
fn framing_holds_only_for_the_object_set_it_framed() {
    let mut view = CadWindowView::default();
    assert_eq!(view.framing(7), None);
    request_framing(&mut view, 7, ([0.0; 3], [1.0; 3]));
    assert_eq!(view.framing(7), Some((8, ([0.0; 3], [1.0; 3]))));
    assert_eq!(view.framing(9), None);
}
