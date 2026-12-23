use super::*;
use semio_framework_3d_brep_analysis::{manifold_report, mass_properties, validity, ShapeScope, Watertightness};
use semio_framework_3d_brep_construction::primitives::make_sphere;
use serde_json::Value;

fn number(value: &Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn triple(value: &Value) -> Vec3 {
    Vec3::new(number(&value[0]), number(&value[1]), number(&value[2]))
}

fn ball(body: &mut Body, rec: &mut OpRecorder, spec: &Value) -> SolidId {
    let solid = make_sphere(body, number(&spec["radius"]), rec).unwrap();
    let turn = triple(&spec["turnDegrees"]);
    let turn = Affine3::rotation_axis_angle(Vec3::Z, turn.z.to_radians())
        .compose(&Affine3::rotation_axis_angle(Vec3::Y, turn.y.to_radians()).compose(&Affine3::rotation_axis_angle(Vec3::X, turn.x.to_radians())));
    transform_solid(body, solid, &Affine3::translation(triple(&spec["centre"])).compose(&turn), rec).unwrap()
}

/// 🧪️ Every case of the language-agnostic `whole-spheres` fixture: union, difference and intersection of two whole spheres in
/// every position and seam orientation have the analytic (lens formula) volume and area, or are empty.
#[test]
fn whole_spheres_combine_in_every_position() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/whole-spheres/🔣️.json")).unwrap();
    let tolerance = number(&fixture["tolerance"]["relative"]);
    for case in fixture["cases"].as_array().unwrap() {
        for (name, op) in [("fuse", BooleanOp::Unite), ("cut", BooleanOp::Cut), ("intersect", BooleanOp::Intersect)] {
            let id = format!("{} {name}", case["id"].as_str().unwrap());
            let mut body = Body::new();
            let mut rec = OpRecorder::new();
            let a = ball(&mut body, &mut rec, &case["a"]);
            let b = ball(&mut body, &mut rec, &case["b"]);
            let tol = model_tolerance(&body, &[a, b]).unwrap();
            let outcome = boolean_solid(&mut body, a, b, op, tol, &mut rec);
            let want = &case[name];
            if want.is_null() {
                assert!(matches!(outcome, Err(KernelError::Boolean(BooleanError::EmptyResult))), "{id}: {outcome:?}");
                continue;
            }
            let result = outcome.unwrap_or_else(|error| panic!("{id}: {error}"));
            let scope = ShapeScope::solid(result);
            let mass = mass_properties(&body, &scope, 1e-4).unwrap();
            for (what, got) in [("volume", mass.volumetric.map_or(f64::NAN, |v| v.volume)), ("area", mass.area)] {
                let expected = number(&want[what]);
                assert!((got - expected).abs() <= tolerance * expected, "{id}: {what} {got} vs {expected}");
            }
            assert_eq!(manifold_report(&body, &scope).unwrap().verdict, Watertightness::Watertight, "{id}");
            if case["crossing"].as_bool() == Some(true) {
                assert!(validity(&body, &scope).unwrap().ok, "{id}: invalid");
            }
        }
    }
}
