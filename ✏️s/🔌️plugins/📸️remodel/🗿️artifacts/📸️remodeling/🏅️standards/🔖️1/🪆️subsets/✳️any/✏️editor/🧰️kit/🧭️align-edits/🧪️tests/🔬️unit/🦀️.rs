//! 🧪️ Placement and region edits over the language-neutral fixture `🧫️fixtures/🔣️.json`.

use super::*;
use semio_framework_value::DslValue;

fn table() -> DslValue {
    semio_framework_pack_json::from_json_str(include_str!("../../🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture")
}

fn at<'a>(value: &'a DslValue, path: &str) -> &'a DslValue {
    path.split('.').fold(value, |value, key| value.get(key).expect("member"))
}

fn numbers<const N: usize>(value: &DslValue) -> [f64; N] {
    let items = value.as_array().expect("array");
    std::array::from_fn(|index| items[index].as_f64().expect("number"))
}

fn number(value: &DslValue) -> f64 {
    value.as_f64().expect("number")
}

fn stated(value: &DslValue) -> Placement {
    Placement { scale: number(at(value, "scale")), rotation_wxyz: numbers(at(value, "rotationWxyz")), translation: numbers(at(value, "translation")) }
}

fn close<const N: usize>(a: [f64; N], b: [f64; N]) {
    for (a, b) in a.iter().zip(b) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }
}

fn same(a: &Placement, b: &Placement) {
    close([a.scale], [b.scale]);
    close(a.rotation_wxyz, b.rotation_wxyz);
    close(a.translation, b.translation);
}

#[test]
fn typed_angles_are_intrinsic_xyz_euler_angles_and_read_back() {
    for case in at(&table(), "euler").as_array().expect("cases") {
        let degrees: [f64; 3] = numbers(at(case, "degrees"));
        let quaternion = euler_quaternion(degrees);
        close(quaternion, numbers(at(case, "quaternion")));
        close(euler_quaternion(quaternion_euler(quaternion)), quaternion);
    }
}

#[test]
fn picks_scale_and_move_the_placement() {
    let table = table();
    let start = stated(at(&table, "start"));
    let (a, b) = (numbers(at(&table, "scale.a")), numbers(at(&table, "scale.b")));
    same(&scaled_placement(&start, a, b, number(at(&table, "scale.metres"))).expect("scale"), &stated(at(&table, "scale.placement")));
    assert_eq!(scaled_placement(&start, a, a, 1.0), None);
    same(&origin_placement(&start, numbers(at(&table, "origin.point"))), &stated(at(&table, "origin.placement")));
}

#[test]
fn three_ground_points_level_the_model_with_the_cameras_above() {
    let table = table();
    let start = stated(at(&table, "start"));
    let points: [Vec3; 3] = std::array::from_fn(|index| numbers(&at(&table, "ground.points").as_array().expect("points")[index]));
    let cameras: Vec<Vec3> = at(&table, "ground.cameras").as_array().expect("cameras").iter().map(numbers).collect();
    for order in [points, [points[1], points[0], points[2]]] {
        let frame = similarity(&ground_placement(&start, order, &cameras).expect("ground"));
        for point in order {
            assert!(frame.apply(point)[2].abs() < 1e-9);
        }
        assert!(frame.apply(cameras[0])[2] > 0.0);
    }
    assert_eq!(ground_placement(&start, [[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]], &cameras), None);
}

#[test]
fn a_world_box_is_stored_before_the_placement_and_crops_what_lies_outside() {
    let table = table();
    let start = stated(at(&table, "start"));
    let region = region_from_world(&start, numbers(at(&table, "region.world.center")), numbers(at(&table, "region.world.rotation")), numbers(at(&table, "region.world.size"))).expect("region");
    close(region.center, numbers(at(&table, "region.stored.center")));
    close(region.rotation_wxyz, numbers(at(&table, "region.stored.rotationWxyz")));
    close(region.half_extents, numbers(at(&table, "region.stored.halfExtents")));
    let (center, _, size) = region_world(&start, &region);
    close(center, numbers(at(&table, "region.world.center")));
    close(size, numbers(at(&table, "region.world.size")));
    let inside: Vec<bool> = at(&table, "crop.points").as_array().expect("points").iter().map(|point| inside_region(&region, numbers(point))).collect();
    let expected: Vec<bool> = at(&table, "crop.inside").as_array().expect("flags").iter().map(|flag| flag.as_bool().expect("flag")).collect();
    assert_eq!(inside, expected);
    assert_eq!(region_from_world(&start, [0.0; 3], [0.0, 0.0, 0.0, 1.0], [0.0; 3]), None);
}

#[test]
fn typed_values_change_one_property() {
    let start = Placement::default();
    let turned = typed_placement(&start, "rz", 90.0).expect("turned");
    close(turned.rotation_wxyz, [std::f64::consts::FRAC_1_SQRT_2, 0.0, 0.0, std::f64::consts::FRAC_1_SQRT_2]);
    assert_eq!(typed_placement(&turned, "y", 2.0).expect("moved").translation, [0.0, 2.0, 0.0]);
    assert_eq!(typed_placement(&start, "scale", -1.0), None);
    assert_eq!(typed_placement(&start, "w", 1.0), None);
    let region = region_from_world(&start, [0.0; 3], [0.0, 0.0, 0.0, 1.0], [2.0; 3]).expect("region");
    close(typed_region(&start, &region, "wx", 6.0).expect("wider").half_extents, [3.0, 1.0, 1.0]);
    assert_eq!(typed_region(&start, &region, "wx", -6.0), None);
    assert_eq!(typed_region(&start, &region, "qx", 1.0), None);
}

#[test]
fn a_running_reconstruction_is_drawn_where_the_finished_one_will_stand() {
    let table = table();
    let case = at(&table, "instance");
    let (position, rotation, scale) = (numbers::<3>(at(case, "position")).map(|value| value as f32), numbers::<4>(at(case, "rotation")).map(|value| value as f32), number(at(case, "scale")) as f32);
    let (position, rotation, scale) = placed_instance(&stated(at(&table, "start")), position, rotation, scale);
    for (got, expected) in position.iter().zip(numbers::<3>(at(case, "placed.position"))).chain(rotation.iter().zip(numbers::<4>(at(case, "placed.rotation")))).chain(std::iter::once(&scale).zip([number(at(case, "placed.scale"))])) {
        assert!((f64::from(*got) - expected).abs() < 1e-5, "{got} != {expected}");
    }
}

#[test]
fn nearly_collinear_ground_points_are_refused_at_every_size() {
    let table = table();
    let start = stated(at(&table, "start"));
    for case in at(&table, "groundShapes").as_array().expect("cases") {
        let points: [Vec3; 3] = std::array::from_fn(|index| numbers(&at(case, "points").as_array().expect("points")[index]));
        assert_eq!(ground_placement(&start, points, &[]).is_some(), at(case, "accepted").as_bool().expect("flag"), "{points:?}");
    }
}
