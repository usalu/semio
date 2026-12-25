use super::*;
use semio_framework_3d_brep_analysis::{manifold_report, mass_properties, ShapeScope, Watertightness};
use semio_framework_3d_brep_construction::primitives::{make_cone, make_cylinder, make_sphere, make_torus};
use serde_json::Value;

fn number(value: &Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn triple(value: &Value) -> Vec3 {
    Vec3::new(number(&value[0]), number(&value[1]), number(&value[2]))
}

fn solid(body: &mut Body, rec: &mut OpRecorder, spec: &Value) -> SolidId {
    let (built, turn, place) = match spec["kind"].as_str().expect("solid kind") {
        "box" => (make_box(body, number(&spec["size"][0]), number(&spec["size"][1]), number(&spec["size"][2]), rec), 0.0, triple(&spec["min"])),
        "cylinder" => (make_cylinder(body, number(&spec["radius"]), number(&spec["height"]), rec), 0.0, triple(&spec["base"])),
        "cone" => (make_cone(body, number(&spec["radius"]), number(&spec["height"]), rec), 0.0, triple(&spec["base"])),
        "sphere" => (make_sphere(body, number(&spec["radius"]), rec), number(&spec["turnDegrees"]), triple(&spec["centre"])),
        _ => (make_torus(body, number(&spec["major"]), number(&spec["minor"]), rec), 0.0, triple(&spec["centre"])),
    };
    let turn = Affine3::rotation_axis_angle(Vec3::Z, turn.to_radians());
    transform_solid(body, built.unwrap(), &Affine3::translation(place).compose(&turn), rec).unwrap()
}

/// 📏️ Volume and area of `op` applied to a case's two solids, `None` for an empty result.
fn measured(case: &Value, op: BooleanOp) -> Result<Option<(f64, f64)>, String> {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let a = solid(&mut body, &mut rec, &case["a"]);
    let b = solid(&mut body, &mut rec, &case["b"]);
    let tol = model_tolerance(&body, &[a, b]).map_err(|error| error.to_string())?;
    let result = match boolean_solid(&mut body, a, b, op, tol, &mut rec) {
        Ok(result) => result,
        Err(KernelError::Boolean(BooleanError::EmptyResult)) => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let scope = ShapeScope::solid(result);
    let mass = mass_properties(&body, &scope, 1e-4).map_err(|error| error.to_string())?;
    let verdict = manifold_report(&body, &scope).map_err(|error| error.to_string())?.verdict;
    if verdict != Watertightness::Watertight {
        return Err(format!("{verdict:?}"));
    }
    Ok(Some((mass.volumetric.map_or(f64::NAN, |v| v.volume), mass.area)))
}

/// 🧪️ Every pair of the language-agnostic `ground-pairs` fixture (solids standing on one ground plane) has the volume and
/// area of the OpenCASCADE oracle under union, difference and intersection.
#[test]
fn solids_on_one_ground_plane_combine() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/ground-pairs/🔣️.json")).unwrap();
    let tolerance = number(&fixture["tolerance"]["relative"]);
    let mut failures = Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        for (name, op) in [("fuse", BooleanOp::Unite), ("cut", BooleanOp::Cut), ("intersect", BooleanOp::Intersect)] {
            let want = (!case[name].is_null()).then(|| (number(&case[name]["volume"]), number(&case[name]["area"])));
            let outcome = std::panic::catch_unwind(|| measured(case, op)).unwrap_or_else(|_| Err("panicked".into()));
            let agrees = match (&outcome, want) {
                (Ok(None), None) => true,
                (Ok(Some(got)), Some(want)) => (got.0 - want.0).abs() <= tolerance * want.0 && (got.1 - want.1).abs() <= tolerance * want.1,
                _ => false,
            };
            if !agrees {
                failures.push(format!("{id} {name}: {outcome:?} want {want:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}
