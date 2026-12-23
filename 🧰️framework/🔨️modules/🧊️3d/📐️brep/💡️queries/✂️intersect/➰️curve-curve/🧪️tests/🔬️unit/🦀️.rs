use super::*;
use semio_framework_3d_brep_representation::contract::CurveStretch;

#[semio_framework_async_macros::async_test]
async fn perpendicular_lines_meet_at_origin() {
    let a = Curve3::Line { origin: Pnt3::new(-1.0, 0.0, 0.0), dir: Vec3::new(1.0, 0.0, 0.0) };
    let b = Curve3::Line { origin: Pnt3::new(0.0, -1.0, 0.0), dir: Vec3::new(0.0, 1.0, 0.0) };
    let hits = intersect_curve_curve(&a, &b, 1e-9).unwrap().hits;
    assert_eq!(hits.len(), 1);
    assert!(hits[0].point.distance(Pnt3::new(0.0, 0.0, 0.0)) < 1e-9);
    assert!((hits[0].t_a - 1.0).abs() < 1e-9);
    assert!((hits[0].t_b - 1.0).abs() < 1e-9);
    assert!(!hits[0].tangent);
}

#[semio_framework_async_macros::async_test]
async fn unit_circle_with_diameter_line() {
    let circle = Curve3::Circle { frame: Frame3::WORLD, radius: 1.0 };
    let line = Curve3::Line { origin: Pnt3::new(0.0, 0.0, 0.0), dir: Vec3::new(1.0, 0.0, 0.0) };
    let hits = intersect_curve_curve(&circle, &line, 1e-9).unwrap().hits;
    assert_eq!(hits.len(), 2);
    let mut xs: Vec<f64> = hits.iter().map(|h| h.point.x).collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!((xs[0] + 1.0).abs() < 1e-9);
    assert!((xs[1] - 1.0).abs() < 1e-9);
    for h in &hits {
        assert!(h.point.y.abs() < 1e-9);
        assert!(h.point.z.abs() < 1e-9);
        assert!((h.point.x * h.point.x + h.point.y * h.point.y - 1.0).abs() < 1e-9);
        assert!(!h.tangent);
    }
}

#[semio_framework_async_macros::async_test]
async fn line_circle_order_preserves_parameters() {
    let circle = Curve3::Circle { frame: Frame3::WORLD, radius: 1.0 };
    let line = Curve3::Line { origin: Pnt3::new(-2.0, 0.0, 0.0), dir: Vec3::new(1.0, 0.0, 0.0) };
    let hits = intersect_curve_curve(&line, &circle, 1e-9).unwrap().hits;
    assert_eq!(hits.len(), 2);
    for h in &hits {
        let on_line = line.eval(h.t_a);
        let on_circle = circle.eval(h.t_b);
        assert!(on_line.distance(h.point) < 1e-8);
        assert!(on_circle.distance(h.point) < 1e-8);
    }
}

#[semio_framework_async_macros::async_test]
async fn line_tangent_to_circle_reports_single_tangent_hit() {
    let circle = Curve3::Circle { frame: Frame3::WORLD, radius: 1.0 };
    let line = Curve3::Line { origin: Pnt3::new(-2.0, 1.0, 0.0), dir: Vec3::X };
    let hits = intersect_curve_curve(&line, &circle, 1e-7).unwrap().hits;
    assert_eq!(hits.len(), 1);
    assert!(hits[0].tangent);
    assert!(hits[0].point.distance(Pnt3::new(0.0, 1.0, 0.0)) < 1e-6);
}

#[semio_framework_async_macros::async_test]
async fn externally_tangent_circles_report_single_tangent_hit() {
    let a = Curve3::Circle { frame: Frame3::WORLD, radius: 1.0 };
    let b = Curve3::Circle { frame: Frame3 { origin: Pnt3::new(3.0, 0.0, 0.0), ..Frame3::WORLD }, radius: 2.0 };
    let hits = intersect_curve_curve(&a, &b, 1e-7).unwrap().hits;
    assert_eq!(hits.len(), 1);
    assert!(hits[0].tangent);
    assert!(hits[0].point.distance(Pnt3::new(1.0, 0.0, 0.0)) < 1e-6);
}

mod quick {
    use super::*;

    #[semio_framework_async_macros::async_test]
    async fn skew_lines_do_not_intersect() {
        let a = Curve3::Line { origin: Pnt3::new(0.0, 0.0, 0.0), dir: Vec3::X };
        let b = Curve3::Line { origin: Pnt3::new(0.0, 1.0, 1.0), dir: Vec3::Y };
        let hits = intersect_curve_curve(&a, &b, 1e-9).unwrap().hits;
        assert!(hits.is_empty());
    }
}

/// 🧫️ Builds the line, circle or single-span quadratic spline a fixture row names.
fn fixture_curve(row: &serde_json::Value) -> Curve3 {
    let point = |value: &serde_json::Value| Pnt3::new(value[0].as_f64().unwrap(), value[1].as_f64().unwrap(), value[2].as_f64().unwrap());
    if let Some(radius) = row["circle"].as_f64() {
        return Curve3::Circle { frame: Frame3::WORLD, radius };
    }
    if let Some(ends) = row["line"].as_array() {
        return Curve3::Line { origin: point(&ends[0]), dir: point(&ends[1]) - point(&ends[0]) };
    }
    let controls: Vec<Pnt3> = row["quadratic"].as_array().unwrap().iter().map(point).collect();
    let knots = semio_framework_3d_brep_curve::bspline::KnotVector::new(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2, 3).unwrap();
    Curve3::Nurbs { knots, controls, weights: vec![1.0; 3] }
}

#[semio_framework_async_macros::async_test]
async fn spline_contacts_match_the_analytic_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️spline-contacts.json")).unwrap();
    let close = fixture["pointTolerance"].as_f64().unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let (a, b) = (fixture_curve(&row["a"]), fixture_curve(&row["b"]));
        let outcome = intersect_curve_curve(&a, &b, row["tolerance"].as_f64().unwrap());
        let found = outcome.unwrap();
        let intervals = |stretches: &[CurveStretch]| stretches.iter().map(|stretch| (stretch.a, stretch.b)).collect::<Vec<_>>();
        if let Some(expected) = row["overlaps"].as_array() {
            assert_eq!(found.overlaps.len(), expected.len(), "{}: {:?}", row["name"], found.overlaps);
            for ((on_a, on_b), expected) in intervals(&found.overlaps).into_iter().zip(expected) {
                for (actual, side, at) in [(on_a.0, "a", 0), (on_a.1, "a", 1), (on_b.0, "b", 0), (on_b.1, "b", 1)] {
                    assert!((actual - expected[side][at].as_f64().unwrap()).abs() < 1e-3, "{}: {on_a:?} {on_b:?}", row["name"]);
                }
            }
            assert!(found.unresolved.is_empty(), "{}", row["name"]);
        }
        if row["incomplete"].as_bool() == Some(true) {
            assert!(!found.unresolved.is_empty(), "{}", row["name"]);
            let covered = found.overlaps.iter().chain(&found.unresolved);
            let (lo, hi) = covered.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), stretch| (lo.min(stretch.a.0), hi.max(stretch.a.1)));
            assert!(lo < 1e-3 && hi > 1.0 - 1e-3, "{}: {lo} {hi}", row["name"]);
            continue;
        }
        let mut hits = found.hits;
        hits.sort_by(|left, right| left.point.x.total_cmp(&right.point.x));
        let expected = row["hits"].as_array().unwrap();
        assert_eq!(hits.len(), expected.len(), "{}: {hits:?}", row["name"]);
        for (hit, expected) in hits.iter().zip(expected) {
            let at = |axis: usize| expected["point"][axis].as_f64().unwrap();
            assert!(hit.point.distance(Pnt3::new(at(0), at(1), at(2))) < close, "{}: {hit:?}", row["name"]);
            assert_eq!(hit.tangent, expected["tangent"].as_bool().unwrap(), "{}", row["name"]);
            if let Some(parameter) = expected["parameterB"].as_f64() {
                assert!((hit.t_b - parameter).abs() < close, "{}: {hit:?}", row["name"]);
            }
        }
    }
}
