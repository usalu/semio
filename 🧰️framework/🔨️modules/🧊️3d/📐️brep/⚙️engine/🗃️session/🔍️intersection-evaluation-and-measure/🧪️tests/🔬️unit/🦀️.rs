//! 🧪️ Evaluation domain, unit tangent, empty section and typed contact laws over the shared analytic fixture.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️evaluation-and-sections.json")).unwrap()
}

fn xyz(value: &serde_json::Value) -> EVec3 {
    std::array::from_fn(|axis| value[axis].as_f64().unwrap())
}

fn close(actual: EVec3, expected: EVec3, tolerance: f64) -> bool {
    actual.into_iter().zip(expected).all(|(a, b)| (a - b).abs() <= tolerance)
}

#[semio_framework_async_macros::async_test]
async fn curve_tangents_are_unit_length_and_parameters_are_admitted() {
    let fixture = fixture();
    let tolerance = fixture["tolerance"].as_f64().unwrap();
    let mut kernel = BrepSession::new();
    for row in fixture["tangents"].as_array().unwrap() {
        let line = kernel.line_curve_sync(xyz(&row["start"]), xyz(&row["end"])).unwrap();
        let parameter = row["parameter"].as_f64().unwrap();
        assert!(close(kernel.original_curve_sample(line.as_str(), parameter, true).unwrap().0, xyz(&row["tangent"]), tolerance));
        assert!(close(kernel.curve_tangent_sync(&line, parameter).unwrap().0, xyz(&row["tangent"]), tolerance));
    }
    let row = &fixture["arc"];
    let [radius, start, end] = ["radius", "start", "end"].map(|key| row[key].as_f64().unwrap());
    let arc = kernel.arc_curve_sync([0.0; 3], [0.0, 0.0, 1.0], radius, start, end).unwrap();
    for parameter in row["inside"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()) {
        let tangent = kernel.original_curve_sample(arc.as_str(), parameter, true).unwrap().0;
        assert!((tangent[0].hypot(tangent[1]).hypot(tangent[2]) - 1.0).abs() <= tolerance);
        assert!(kernel.curve_point_sync(&arc, parameter).is_ok());
    }
    for case in row["outside"].as_array().unwrap() {
        let [requested, used] = [0, 1].map(|at| case[at].as_f64().unwrap());
        let expected = [radius * used.cos(), radius * used.sin(), 0.0];
        for (point, adjusted) in [kernel.original_curve_sample(arc.as_str(), requested, false).unwrap(), kernel.curve_point_sync(&arc, requested).unwrap()] {
            let Some(EvaluationAdjustment::ParameterClamped { used: reported }) = adjusted else { panic!("{requested}: {adjusted:?}") };
            assert!((reported - used).abs() <= tolerance && close(point, expected, tolerance), "{requested}: {point:?}");
        }
        assert!(kernel.original_curve_curvature(arc.as_str(), requested).unwrap().1.is_some());
    }
    assert!(format!("{:?}", kernel.curve_point_sync(&arc, f64::NAN).unwrap_err()).contains(EvaluationRefusal::NonFiniteParameter.message()));
    let circle = kernel.circle_curve_sync([0.0; 3], [0.0, 0.0, 1.0], radius).unwrap();
    assert!(kernel.curve_point_sync(&circle, row["circleParameter"].as_f64().unwrap()).is_ok());
}

#[semio_framework_async_macros::async_test]
async fn a_plane_that_misses_or_touches_a_solid_has_an_empty_section() {
    let mut kernel = BrepSession::new();
    for row in fixture()["sections"].as_array().unwrap() {
        let size = |key: &str, at: usize| row["solid"][key][at].as_f64().unwrap();
        let solid = if let Some(radius) = row["solid"]["sphere"].as_f64() {
            kernel.sphere_prim_sync(radius)
        } else if row["solid"]["cylinder"].is_array() {
            kernel.cylinder_prim_sync(size("cylinder", 0), size("cylinder", 1))
        } else if row["solid"]["torus"].is_array() {
            kernel.torus_prim_sync(size("torus", 0), size("torus", 1))
        } else {
            kernel.box_prim_sync(size("box", 0), size("box", 1), size("box", 2))
        }.unwrap();
        let actual = kernel.original_section_is_empty(solid.as_str(), xyz(&row["origin"]), xyz(&row["normal"])).unwrap();
        assert_eq!(actual, row["empty"].as_bool().unwrap(), "{}", row["name"]);
    }
    let cuboid = kernel.box_prim_sync(2.0, 3.0, 4.0).unwrap();
    let centre = kernel.center_of_mass_sync(&cuboid).unwrap();
    assert!(!kernel.original_section_is_empty(cuboid.as_str(), centre, [1.0, 1.0, 1.0]).unwrap());
    assert!(kernel.original_section_is_empty(cuboid.as_str(), centre, [0.0; 3]).is_err());
}

#[semio_framework_async_macros::async_test]
async fn contacts_carry_their_parameters_and_disjoint_supports_are_empty() {
    let fixture = fixture();
    let tolerance = fixture["tolerance"].as_f64().unwrap();
    let mut kernel = BrepSession::new();
    let row = &fixture["lineContact"];
    let a = kernel.line_curve_sync(xyz(&row["a"][0]), xyz(&row["a"][1])).unwrap();
    let b = kernel.line_curve_sync(xyz(&row["b"][0]), xyz(&row["b"][1])).unwrap();
    let [first, second, ..] = kernel.original_curve_curve_hits(a.as_str(), b.as_str(), tolerance).unwrap();
    let (point, on_a, on_b, tangent) = first.unwrap();
    assert!(second.is_none() && !tangent && close(point, xyz(&row["point"]), tolerance));
    assert!((on_a - row["parameterA"].as_f64().unwrap()).abs() <= tolerance && (on_b - row["parameterB"].as_f64().unwrap()).abs() <= tolerance);
    let row = &fixture["planeContact"];
    let line = kernel.line_curve_sync(xyz(&row["line"][0]), xyz(&row["line"][1])).unwrap();
    let plane = kernel.plane_surface_sync(xyz(&row["origin"]), xyz(&row["normal"])).unwrap();
    let [first, ..] = kernel.original_curve_plane_hits(line.as_str(), plane.as_str(), tolerance).unwrap();
    let (point, parameter, _, _) = first.unwrap();
    assert!(close(point, xyz(&row["point"]), tolerance) && (parameter - row["parameter"].as_f64().unwrap()).abs() <= tolerance);
    for row in fixture["planePairs"].as_array().unwrap() {
        let mut plane = |side: &str| kernel.plane_surface_sync(xyz(&row[side]["origin"]), xyz(&row[side]["normal"])).unwrap();
        let (a, b) = (plane("a"), plane("b"));
        assert_eq!(kernel.original_surfaces_are_disjoint(a.as_str(), b.as_str(), tolerance).unwrap(), row["disjoint"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_cusp_has_a_one_sided_tangent_and_a_point_curve_has_none() {
    let fixture = fixture();
    let row = &fixture["cusp"];
    let spline = |controls: &serde_json::Value| Curve3::Nurbs {
        knots: semio_framework_3d_brep_curve::bspline::KnotVector::new(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3, 4).unwrap(),
        controls: controls.as_array().unwrap().iter().map(|point| pnt(xyz(point))).collect(),
        weights: vec![1.0; 4],
    };
    let (tangent, one_sided) = tangent_at(&spline(&row["controls"]), row["parameter"].as_f64().unwrap()).unwrap();
    assert!(one_sided && close(tangent, xyz(&row["tangent"]), row["tolerance"].as_f64().unwrap()), "{tangent:?}");
    assert_eq!(tangent_at(&spline(&row["point"]), 0.5), Err(EvaluationRefusal::UndefinedTangent));
}
