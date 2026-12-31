//! 🧪️ Alignment laws over the language-neutral cloud (`🧫️fixtures/🔣️.json`): a tilted ground with an object on it.

use semio_framework_value::DslValue;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::alignment::{
    Similarity, Vec3, add, dot, enclosing_box, fit_plane, ground_of, inside_box,
    proposed_region, rotate, rotation_between, sub,
};

fn table() -> DslValue {
    semio_framework_pack_json::from_json_str(include_str!("../../🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture")
}

fn point(value: &DslValue) -> Vec3 {
    let part = |index: usize| value.as_array().and_then(|items| items[index].as_f64()).expect("number");
    [part(0), part(1), part(2)]
}

fn points(table: &DslValue, key: &str) -> Vec<Vec3> {
    table.get(key).and_then(DslValue::as_array).expect("points").iter().map(point).collect()
}

fn close(a: Vec3, b: Vec3, tolerance: f64) -> bool {
    dot(sub(a, b), sub(a, b)).sqrt() <= tolerance
}

#[test]
fn a_known_distance_sets_the_scale_and_keeps_the_first_point() {
    let table = table();
    let case = table.get("distance").expect("distance");
    let (a, b) = (point(case.get("a").expect("a")), point(case.get("b").expect("b")));
    let frame = Similarity::default().with_distance(a, b, case.get("metres").and_then(DslValue::as_f64).expect("metres")).expect("frame");
    assert_eq!(Some(frame.scale), case.get("scale").and_then(DslValue::as_f64));
    assert!(close(frame.apply(a), a, 1e-12));
    assert!(Similarity::default().with_distance(a, a, 1.0).is_none() && Similarity::default().with_distance(a, b, 0.0).is_none());
}

#[test]
fn the_ground_is_found_and_becomes_height_zero_with_the_cameras_above() {
    let table = table();
    let cloud = [points(&table, "ground"), points(&table, "object")].concat();
    let cameras = points(&table, "cameras");
    let (centre, up) = ground_of(&cloud, &cameras).expect("ground");
    assert!(close(up, point(table.get("up").expect("up")), 0.01), "{up:?}");
    let frame = Similarity::default().with_ground(centre, up).expect("frame");
    assert!(points(&table, "ground").iter().all(|found| frame.apply(*found)[2].abs() < 0.02));
    assert!(cameras.iter().all(|camera| frame.apply(*camera)[2] > 1.0));
    assert!(close(frame.invert(frame.apply(cloud[7])), cloud[7], 1e-9));
}

#[test]
fn the_origin_moves_and_frames_compose() {
    let origin = point(table().get("origin").expect("origin"));
    let turned = Similarity { scale: 2.0, rotation: rotation_between([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).expect("turn"), translation: [5.0, 0.0, 0.0] };
    assert!(close(turned.with_origin(origin).apply(origin), [0.0; 3], 1e-12));
    assert!(close(rotate(turned.rotation, [0.0, 0.0, 1.0]), [1.0, 0.0, 0.0], 1e-12));
}

#[test]
fn the_proposed_region_holds_the_object_and_ignores_stray_points() {
    let table = table();
    let cloud = [points(&table, "ground"), points(&table, "object"), points(&table, "outliers")].concat();
    let (low, high) = proposed_region(&cloud).expect("region");
    assert!(points(&table, "object").iter().all(|found| (0..3).all(|axis| found[axis] >= low[axis] && found[axis] <= high[axis])));
    assert!(points(&table, "outliers").iter().all(|found| (0..3).any(|axis| found[axis] < low[axis] || found[axis] > high[axis])));
}

#[test]
fn a_turned_box_holds_its_corners_inside_its_enclosing_box() {
    let turn = rotation_between([1.0, 0.0, 0.0], [1.0, 1.0, 0.0]).expect("turn");
    let (center, half) = ([1.0, 2.0, 3.0], [2.0, 1.0, 0.5]);
    let (low, high) = enclosing_box(center, turn, half);
    for corner in 0..8 {
        let signed = |axis: usize| if corner >> axis & 1 == 0 { -0.999 * half[axis] } else { 0.999 * half[axis] };
        let point = add(center, rotate(turn, [signed(0), signed(1), signed(2)]));
        assert!(inside_box(center, turn, half, point));
        assert!((0..3).all(|axis| point[axis] >= low[axis] && point[axis] <= high[axis]));
    }
    assert!(!inside_box(center, turn, half, add(center, [2.0, -2.0, 0.0])));
}

#[test]
fn a_plane_is_fitted_when_its_first_point_is_the_centroid() {
    let table = table();
    let case = table.get("centroidFirst").expect("case");
    let (centre, normal) = fit_plane(&points(case, "points")).expect("plane");
    assert!(close(centre, point(case.get("centre").expect("centre")), 1e-12));
    assert!(dot(normal, point(case.get("normal").expect("normal"))).abs() > 1.0 - 1e-9);
    assert_eq!(fit_plane(&points(case, "line")), None);
}

#[test]
fn a_flat_cloud_gets_a_region_with_a_least_thickness() {
    let table = table();
    let case = table.get("flat").expect("case");
    let (low, high) = proposed_region(&points(case, "points")).expect("region");
    assert!(close(low, point(case.get("low").expect("low")), 1e-12), "{low:?}");
    assert!(close(high, point(case.get("high").expect("high")), 1e-12), "{high:?}");
    assert_eq!(proposed_region(&points(case, "spot")), None);
}
