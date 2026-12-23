//! 🔬️ The primitive and curve constructors against the shared analytic fixture, which `../🔬️unit/🟦️.ts`
//! reproduces with three.js.

use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn point(value: &Value) -> EVec3 {
    std::array::from_fn(|axis| value[axis].as_f64().unwrap())
}

fn points(value: &Value) -> Vec<EVec3> {
    value.as_array().unwrap().iter().map(point).collect()
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap()
}

fn count(value: &Value) -> usize {
    value.as_u64().unwrap() as usize
}

#[test]
fn helices_stay_within_their_stated_tolerance() {
    let fixture = fixture();
    let tolerance = number(&fixture["tolerance"]);
    for case in fixture["helices"].as_array().unwrap() {
        let mut kernel = Brep::new();
        let (radius, pitch, turns) = (number(&case["radius"]), number(&case["pitch"]), number(&case["turns"]));
        let curve = kernel.helix_curve_sync(point(&case["origin"]), point(&case["axis"]), radius, pitch, turns).unwrap();
        let domain = kernel.curve_domain_sync(&curve).unwrap();
        assert!(domain.min.abs() < 1e-12 && (domain.max - turns.abs() * std::f64::consts::TAU).abs() < 1e-9, "{case}");
        for sample in case["samples"].as_array().unwrap() {
            let actual = kernel.curve_point_sync(&curve, domain.max * number(&sample[0])).unwrap().0;
            let expected = point(&sample[1]);
            let distance = (0..3).map(|axis| (actual[axis] - expected[axis]).powi(2)).sum::<f64>().sqrt();
            assert!(distance <= tolerance + 1e-12, "{case}: {actual:?} is {distance} from {expected:?}");
        }
        let length = kernel.length_sync(&curve).unwrap();
        assert!((length - number(&case["length"])).abs() <= 1e-5 * number(&case["length"]), "{case}: length {length}");
    }
}

#[test]
fn planar_faces_measure_their_area() {
    for case in fixture()["faces"].as_array().unwrap() {
        let mut kernel = Brep::new();
        let face = kernel.planar_face_from_points_sync(&points(&case["points"])).unwrap();
        assert!((kernel.area_sync(&face).unwrap() - number(&case["area"])).abs() < 1e-6, "{case}");
    }
}

#[test]
fn an_approximation_reports_its_fit_error() {
    let fixture = fixture();
    let case = &fixture["approximation"];
    let (samples, degree) = (points(&case["points"]), count(&case["degree"]));
    let mut kernel = Brep::new();
    let (_, exact) = kernel.approximate_curve_fit_sync(&samples, degree, count(&case["exactControlPoints"])).unwrap();
    let (_, reduced) = kernel.approximate_curve_fit_sync(&samples, degree, count(&case["reducedControlPoints"])).unwrap();
    assert!(exact < 1e-9, "{exact}");
    assert!(reduced > 1e-3, "{reduced}");
}

#[test]
fn short_point_lists_interpolate_at_the_highest_possible_degree_and_say_so() {
    let fixture = fixture();
    let tolerance = number(&fixture["tolerance"]);
    for case in fixture["interpolations"].as_array().unwrap() {
        let mut kernel = Brep::new();
        let (curve, adjustments) = kernel.interpolate_curve_fit_sync(&points(&case["points"]), count(&case["degree"])).unwrap();
        let mut expected = Vec::new();
        if count(&case["merged"]) > 0 {
            expected.push(PrimitiveAdjustment::RepeatedPointsMerged { count: count(&case["merged"]) });
        }
        if count(&case["usedDegree"]) < count(&case["degree"]) {
            expected.push(PrimitiveAdjustment::SplineDegreeReduced { degree: count(&case["usedDegree"]) });
        }
        assert_eq!(adjustments, expected, "{case}");
        let domain = kernel.curve_domain_sync(&curve).unwrap();
        for sample in case["samples"].as_array().unwrap() {
            let actual = kernel.curve_point_sync(&curve, domain.min + (domain.max - domain.min) * number(&sample[0])).unwrap().0;
            let expected = point(&sample[1]);
            assert!((0..3).all(|axis| (actual[axis] - expected[axis]).abs() <= tolerance), "{case}: {actual:?}");
        }
    }
}

#[test]
fn degenerate_inputs_are_refused_with_both_languages() {
    for case in fixture()["refusals"].as_array().unwrap() {
        let mut kernel = Brep::new();
        let inputs = &case["inputs"];
        let origin = [0.0; 3];
        let up = [0.0, 0.0, 1.0];
        let result = match case["operator"].as_str().unwrap() {
            "line" => kernel.line_curve_sync(point(&inputs["start"]), point(&inputs["end"])),
            "circle" => kernel.circle_curve_sync(origin, up, number(&inputs["radius"])),
            "ellipse" => kernel.ellipse_curve_sync(origin, up, number(&inputs["semiMajor"]), number(&inputs["semiMinor"])),
            "polygon" => kernel.regular_polygon_wire_sync(number(&inputs["radius"]), count(&inputs["sides"])),
            "interpolate" => kernel.interpolate_curve_sync(&points(&inputs["points"]), count(&inputs["degree"])),
            "approximate" => kernel.approximate_curve_sync(&points(&inputs["points"]), count(&inputs["degree"]), count(&inputs["controlPoints"])),
            "polyline" => kernel.polyline_wire_sync(&points(&inputs["points"])),
            "helix" => kernel.helix_curve_sync(origin, point(&inputs["axis"]), number(&inputs["radius"]), number(&inputs["pitch"]), number(&inputs["turns"])),
            "planarFace" => kernel.planar_face_from_points_sync(&points(&inputs["points"])),
            other => panic!("unknown operator {other}"),
        };
        let message = result.err().unwrap_or_else(|| panic!("{case} was accepted")).to_string();
        let code = case["code"].as_str().unwrap();
        assert!(message.contains(code) && message.contains(" / "), "{case}: {message}");
        assert_eq!(kernel.registry_len(), 0, "{case}");
    }
}

#[test]
fn adjusted_inputs_build_and_say_what_was_adjusted() {
    for case in fixture()["adjustments"].as_array().unwrap() {
        let mut kernel = Brep::new();
        let inputs = &case["inputs"];
        let (shape, adjustments) = match case["operator"].as_str().unwrap() {
            "planarFace" => kernel.planar_face_from_points_fit_sync(&points(&inputs["points"])),
            "polyline" => kernel.polyline_wire_fit_sync(&points(&inputs["points"])),
            "smooth" => kernel.smooth_curve_fit_sync(&points(&inputs["points"]), false).map(|(handle, _, adjustments)| (handle, adjustments)),
            "polygon" => kernel.regular_polygon_wire_fit_sync(number(&inputs["radius"]), count(&inputs["sides"])),
            "helix" => kernel.helix_curve_fit_sync([0.0; 3], [0.0, 0.0, 1.0], number(&inputs["radius"]), number(&inputs["pitch"]), number(&inputs["turns"])),
            other => panic!("unknown operator {other}"),
        }
        .unwrap_or_else(|error| panic!("{case}: {error}"));
        let codes: Vec<&str> = adjustments.iter().map(|adjustment| adjustment.code()).collect();
        assert_eq!(serde_json::json!(codes), case["codes"], "{case}");
        for adjustment in &adjustments {
            let (english, german) = adjustment.text();
            assert!(!english.is_empty() && !german.is_empty() && english != german, "{case}");
            match adjustment {
                PrimitiveAdjustment::PointsFlattened { deviation } | PrimitiveAdjustment::FaceBilinear { deviation } => {
                    assert!((deviation - number(&case["deviation"])).abs() < 1e-9, "{case}: {deviation}");
                }
                _ => {}
            }
        }
        if let Some(area) = case["area"].as_f64() {
            let measured = kernel.area_sync(&shape).unwrap();
            assert!((measured - area).abs() < 1e-3, "{case}: area {measured}");
        }
        if let Some(length) = case["length"].as_f64() {
            let measured = kernel.length_sync(&shape).unwrap();
            assert!((measured - length).abs() <= 1e-6 * length, "{case}: length {measured}");
        }
    }
}

#[test]
fn a_helix_of_too_many_turns_states_the_tolerance_it_keeps() {
    let fixture = fixture();
    let case = &fixture["coarseHelix"];
    let turns = number(&case["turns"]);
    let mut kernel = Brep::new();
    let (curve, adjustments) = kernel.helix_curve_fit_sync([0.0; 3], [0.0, 0.0, 1.0], number(&case["radius"]), number(&case["pitch"]), turns).unwrap();
    let [PrimitiveAdjustment::HelixCoarsened { tolerance }] = adjustments[..] else { panic!("{adjustments:?}") };
    assert!((tolerance - number(&case["tolerance"])).abs() < 1e-12, "{tolerance}");
    for sample in case["samples"].as_array().unwrap() {
        let actual = kernel.curve_point_sync(&curve, turns * std::f64::consts::TAU * number(&sample[0])).unwrap().0;
        let expected = point(&sample[1]);
        assert!((0..3).all(|axis| (actual[axis] - expected[axis]).abs() <= tolerance + 1e-9), "{sample}: {actual:?}");
    }
}

#[test]
fn a_pattern_ignores_the_direction_it_does_not_step_along() {
    for case in fixture()["unusedDirections"].as_array().unwrap() {
        let mut kernel = Brep::new();
        let solid = kernel.box_prim_sync(1.0, 1.0, 1.0).unwrap();
        let (x, y, columns, rows) = (point(&case["dirX"]), point(&case["dirY"]), count(&case["countX"]), count(&case["countY"]));
        let pattern = kernel.grid_pattern_sync(&solid, x, y, (1.0, 1.0), columns, rows).unwrap();
        assert!((kernel.volume_sync(&pattern).unwrap() - number(&case["volume"])).abs() < 1e-6, "{case}");
        assert!(SolidPatternRecipe::grid(x, y, 1.0, 1.0, columns, rows).is_ok(), "{case}");
    }
}
