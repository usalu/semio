use super::imprint_face_pairs::transverse_curves;
use super::*;
use semio_framework_3d_brep_analysis::{manifold_report, mass_properties, validity, ShapeScope, Watertightness};
use semio_framework_3d_brep_construction::primitives::{make_cylinder, make_planar_face_from_points, make_sphere};
use semio_framework_3d_brep_queries::mass_properties::face_area;
use semio_framework_3d_brep_sweep::extrude_face;
use serde_json::Value;

const FIXTURE: &str = include_str!("../🧫️fixtures/plane-cuts/🔣️.json");

fn number(value: &Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn triple(value: &Value) -> [f64; 3] {
    [number(&value[0]), number(&value[1]), number(&value[2])]
}

fn build(body: &mut Body, rec: &mut OpRecorder, spec: &Value) -> SolidId {
    match spec["kind"].as_str().expect("fixture kind") {
        "box" => {
            let [w, d, h] = triple(&spec["size"]);
            make_box(body, w, d, h, rec).unwrap()
        }
        "cylinder" => make_cylinder(body, number(&spec["radius"]), number(&spec["height"]), rec).unwrap(),
        "sphere" => make_sphere(body, number(&spec["radius"]), rec).unwrap(),
        "prism" => {
            let points: Vec<Pnt3> = spec["polygon"].as_array().expect("polygon").iter().map(|p| Pnt3::new(number(&p[0]), number(&p[1]), 0.0)).collect();
            let face = make_planar_face_from_points(body, &points, rec).unwrap();
            extrude_face(body, face, Vec3::Z, number(&spec["height"]), rec).unwrap()
        }
        other => panic!("unknown fixture kind {other}"),
    }
}

fn close(id: &str, what: &str, got: f64, want: f64, tolerance: f64) {
    assert!((got - want).abs() <= tolerance * want.abs().max(1.0), "{id}: {what} {got} vs {want}");
}

/// 🧪️ Every case of the language-agnostic `plane-cuts` fixture: the split yields watertight sides with the analytic volume and
/// area, an empty side with its notice when the plane
/// misses or touches, and the section yields one face per material region, never a hull or a single region.
#[test]
fn plane_cuts_match_the_analytic_and_manifold_fixture() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let tolerance = number(&fixture["tolerance"]["relative"]);
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let origin = triple(&case["origin"]);
        let origin = Pnt3::new(origin[0], origin[1], origin[2]);
        let normal = triple(&case["normal"]);
        let normal = Vec3::new(normal[0], normal[1], normal[2]);
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let solid = build(&mut body, &mut rec, &case["solid"]);
        let tol = model_tolerance(&body, &[solid]).unwrap();
        let (positive, negative) = split_solid_by_plane(&mut body, solid, origin, normal, tol, &mut rec).unwrap_or_else(|error| panic!("{id}: {error}"));
        let adjustment = BooleanAdjustment::of_sides(&positive, &negative);
        assert_eq!(adjustment.is_some(), case["positive"].is_null() || case["negative"].is_null(), "{id}: notice");
        if let Some(adjustment) = adjustment {
            let expected = |key: &str| fixture["adjustment"][key].as_str().unwrap();
            assert_eq!((adjustment.code(), adjustment.text()), (expected("code"), (expected("en"), expected("de"))), "{id}");
        }
        for (side, result) in [("positive", positive), ("negative", negative)] {
            assert_eq!(result.is_none(), case[side].is_null(), "{id}: {side} side");
            let Some(result) = result else { continue };
            let scope = ShapeScope::solid(result);
            let mass = mass_properties(&body, &scope, 1e-4).unwrap();
            close(id, side, mass.volumetric.map_or(f64::NAN, |v| v.volume), number(&case[side]["volume"]), tolerance);
            close(id, side, mass.area, number(&case[side]["area"]), tolerance);
            assert!(validity(&body, &scope).unwrap().ok, "{id}: {side} is invalid");
            assert_eq!(manifold_report(&body, &scope).unwrap().verdict, Watertightness::Watertight, "{id}: {side}");
        }
        let mut body = Body::new();
        let solid = build(&mut body, &mut rec, &case["solid"]);
        let faces = section_solid_by_plane(&mut body, solid, origin, normal, tol, &mut rec).unwrap_or_else(|error| panic!("{id}: {error}"));
        assert_eq!(faces.len(), case["section"]["faces"].as_u64().unwrap() as usize, "{id}: section regions");
        let area: f64 = faces.iter().map(|&face| face_area(&body, face, 1e-4).unwrap()).sum();
        close(id, "section area", area, number(&case["section"]["area"]), tolerance);
    }
}

/// 🧪️ Only a tangency has nothing to imprint; every other surface-intersection failure refuses the boolean in both languages.
#[test]
fn surface_intersection_failures_are_refused_not_skipped() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    for case in fixture["surfaceIntersection"].as_array().unwrap() {
        let error = match case["error"].as_str().unwrap() {
            "tangent" => IntersectError::Tangent,
            "unresolved" => IntersectError::Unresolved("case".into()),
            _ => IntersectError::Degenerate("case".into()),
        };
        let outcome = transverse_curves(Err(error));
        assert_eq!(outcome.is_err(), case["refused"].as_bool().unwrap(), "{case}");
        if let Err(refusal) = outcome {
            let text = refusal.to_string();
            let refusal = BooleanRefusal::SurfaceIntersection;
            for part in [refusal.code(), refusal.text().0, refusal.text().1] {
                assert!(text.contains(part), "{text}");
            }
        }
    }
}

/// 🧪️ The language-agnostic `split-sphere` fixture: faces on one sphere are one support, so the halves of a split sphere unite
/// to the sphere again and combine with the whole sphere.
#[test]
fn faces_on_one_sphere_are_combined_not_refused() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/split-sphere/🔣️.json")).unwrap();
    let tolerance = number(&fixture["tolerance"]["relative"]);
    let [x, y, z] = triple(&fixture["origin"]);
    let [i, j, k] = triple(&fixture["normal"]);
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let sphere = make_sphere(&mut body, number(&fixture["radius"]), &mut rec).unwrap();
        let tol = model_tolerance(&body, &[sphere]).unwrap();
        let (positive, negative) = split_solid_by_plane(&mut body, sphere, Pnt3::new(x, y, z), Vec3::new(i, j, k), tol, &mut rec).unwrap();
        let (positive, negative) = (positive.unwrap(), negative.unwrap());
        let (a, b, op) = match case["operation"].as_str().unwrap() {
            "fuse" => (positive, negative, BooleanOp::Unite),
            "cut" => (sphere, negative, BooleanOp::Cut),
            _ => (sphere, positive, BooleanOp::Intersect),
        };
        let result = boolean_solid(&mut body, a, b, op, tol, &mut rec).unwrap_or_else(|error| panic!("{id}: {error}"));
        let scope = ShapeScope::solid(result);
        let mass = mass_properties(&body, &scope, 1e-4).unwrap();
        close(id, "volume", mass.volumetric.map_or(f64::NAN, |v| v.volume), number(&case["volume"]), tolerance);
        close(id, "area", mass.area, number(&case["area"]), tolerance);
        assert_eq!(manifold_report(&body, &scope).unwrap().verdict, Watertightness::Watertight, "{id}");
    }
}
