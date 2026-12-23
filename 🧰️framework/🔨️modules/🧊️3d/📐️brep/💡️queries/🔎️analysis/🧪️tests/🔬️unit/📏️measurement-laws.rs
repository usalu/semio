//! 📏️ Measurement laws: volume, bounds, distance and their typed refusals against the neutral fixture.

use semio_framework_3d_brep_construction::primitives::{make_box, make_cone, make_cylinder, make_sphere, make_torus};
use semio_framework_3d_brep_construction::transform::transform_solid_in_place;
use semio_framework_3d_brep_queries::mass_properties::{SeparationJob, SeparationOperand, distance_solid_solid, solid_bounding_box, solid_mass_properties, solid_volume, solid_volume_oriented};
use semio_framework_3d_brep_representation::arena::SolidId;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::matrix::Affine3;
use semio_framework_3d_brep_vector::Vec3;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/measurement-laws.json")).unwrap()
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap()
}

fn triple(value: &Value) -> [f64; 3] {
    std::array::from_fn(|axis| number(&value[axis]))
}

fn build(body: &mut Body, shape: &Value) -> SolidId {
    let mut recorder = OpRecorder::new();
    let solid = match shape["kind"].as_str().unwrap() {
        "box" => {
            let [width, depth, height] = triple(&shape["size"]);
            make_box(body, width, depth, height, &mut recorder)
        }
        "sphere" => make_sphere(body, number(&shape["radius"]), &mut recorder),
        "cylinder" => make_cylinder(body, number(&shape["radius"]), number(&shape["height"]), &mut recorder),
        "cone" => make_cone(body, number(&shape["radius"]), number(&shape["height"]), &mut recorder),
        "torus" => make_torus(body, number(&shape["major"]), number(&shape["minor"]), &mut recorder),
        kind => panic!("unknown fixture shape {kind}"),
    }
    .unwrap();
    let [x, y, z] = triple(&shape["rotate"]).map(f64::to_radians);
    let turned = Affine3::rotation_axis_angle(Vec3::Z, z).compose(&Affine3::rotation_axis_angle(Vec3::Y, y).compose(&Affine3::rotation_axis_angle(Vec3::X, x)));
    let map = Affine3::translation(Vec3::from_array(triple(&shape["translate"]))).compose(&turned);
    transform_solid_in_place(body, solid, &map, &mut recorder).unwrap();
    solid
}

#[test]
fn volumes_and_bounds_match_the_analytic_fixture() {
    let data = fixture();
    let tolerance = number(&data["tolerance"]);
    for case in data["volumes"].as_array().unwrap() {
        let mut body = Body::new();
        let solid = build(&mut body, &case["shape"]);
        let volume = solid_volume(&body, solid, 1e-6).unwrap();
        assert!((volume - number(&case["volume"])).abs() < tolerance * number(&case["volume"]), "{}: {volume}", case["name"]);
    }
    for case in data["bounds"].as_array().unwrap() {
        let mut body = Body::new();
        let solid = build(&mut body, &case["shape"]);
        let bounds = solid_bounding_box(&body, solid).unwrap();
        for (actual, expected) in [(bounds.min, triple(&case["min"])), (bounds.max, triple(&case["max"]))] {
            for (value, wanted) in actual.to_array().into_iter().zip(expected) {
                assert!((value - wanted).abs() < tolerance, "{}: {value} != {wanted}", case["name"]);
            }
        }
    }
}

#[test]
fn distances_are_exact_in_both_orders() {
    let data = fixture();
    let tolerance = number(&data["tolerance"]);
    for case in data["distances"].as_array().unwrap() {
        let mut body = Body::new();
        let (a, b) = (build(&mut body, &case["a"]), build(&mut body, &case["b"]));
        for (first, second) in [(a, b), (b, a)] {
            let distance = distance_solid_solid(&body, first, second).unwrap();
            assert!((distance - number(&case["distance"])).abs() < tolerance, "{}: {distance}", case["name"]);
        }
    }
}

#[test]
fn curved_separations_are_bounded_around_the_analytic_value() {
    for case in fixture()["curved"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut body = Body::new();
        let (a, b) = (build(&mut body, &case["a"]), build(&mut body, &case["b"]));
        for (first, second) in [(a, b), (b, a)] {
            let found = SeparationJob::new(&body, SeparationOperand::solid(&body, first), SeparationOperand::solid(&body, second)).unwrap().run(&body).unwrap();
            let expected = number(&case["distance"]);
            assert!(found.lower <= expected + 1e-9 && found.upper >= expected - 1e-9, "{name}: {} .. {} misses {expected}", found.lower, found.upper);
            assert!(found.upper - found.lower < number(&case["within"]), "{name}: {} .. {}", found.lower, found.upper);
            assert!((distance_solid_solid(&body, first, second).unwrap() - expected).abs() < number(&case["within"]), "{name}");
        }
    }
}

#[test]
fn a_separation_search_is_stepped() {
    let case = fixture()["curved"][0].clone();
    let mut body = Body::new();
    let (a, b) = (build(&mut body, &case["a"]), build(&mut body, &case["b"]));
    let mut job = SeparationJob::new(&body, SeparationOperand::solid(&body, a), SeparationOperand::solid(&body, b)).unwrap();
    let mut turns = 0;
    while job.step(&body, 1).unwrap().is_none() {
        let (lower, upper) = job.bounds_so_far();
        assert!(lower <= number(&case["distance"]) + 1e-9 && upper >= number(&case["distance"]) - 1e-9);
        turns += 1;
    }
    assert!(turns > 0);
}

#[test]
fn inside_out_solids_measure_their_magnitude_and_say_so() {
    let data = fixture();
    let tolerance = number(&data["insideOutTolerance"]);
    for case in data["insideOut"].as_array().unwrap() {
        let mut body = Body::new();
        let solid = build(&mut body, &case["shape"]);
        for face in body.solid_faces(solid) {
            let face = body.faces.get_mut(face).unwrap();
            face.flipped = !face.flipped;
        }
        let close = |actual: f64, expected: f64| assert!((actual - expected).abs() < tolerance * expected.abs().max(1.0), "{}: {actual} != {expected}", case["name"]);
        let (volume, inside_out) = solid_volume_oriented(&body, solid, 1e-6).unwrap();
        assert!(inside_out, "{}", case["name"]);
        close(volume, number(&case["volume"]));
        let mass = solid_mass_properties(&body, solid, 1e-6).unwrap();
        assert!(mass.inside_out, "{}", case["name"]);
        close(mass.volume, number(&case["volume"]));
        for axis in 0..3 {
            close(mass.centroid.to_array()[axis], number(&case["centroid"][axis]));
            close(mass.inertia[axis][axis], number(&case["inertia"][axis]));
        }
    }
}
