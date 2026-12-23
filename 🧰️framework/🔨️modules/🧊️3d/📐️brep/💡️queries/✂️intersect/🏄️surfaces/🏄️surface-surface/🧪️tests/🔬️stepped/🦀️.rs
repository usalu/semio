//! ⏱️ Laws of the stepped intersection over the shared fixture, whose lengths three measures independently (`🟦️.ts`).

use super::*;
use serde_json::Value;

fn triple(value: &Value) -> [f64; 3] {
    std::array::from_fn(|i| value[i].as_f64().expect("coordinate"))
}

fn surface(row: &Value) -> Surface {
    let ([x, y, z], [i, j, k]) = (triple(&row["origin"]), triple(&row["axis"]));
    let frame = Frame3::from_normal(Pnt3::new(x, y, z), Vec3::new(i, j, k)).expect("axis");
    let size = |key: &str| row[key].as_f64().expect("size");
    match row["kind"].as_str().expect("kind") {
        "plane" => Surface::Plane { frame },
        "cylinder" => Surface::Cylinder { frame, radius: size("radius") },
        "sphere" => Surface::Sphere { frame, radius: size("radius") },
        "torus" => Surface::Torus { frame, major_radius: size("majorRadius"), minor_radius: size("minorRadius") },
        other => panic!("unknown surface {other}"),
    }
}

fn length(curve: &IntCurve) -> f64 {
    const SEGMENTS: usize = 1 << 14;
    let at = |i: usize| curve.curve3.eval(curve.domain.min + (curve.domain.max - curve.domain.min) * i as f64 / SEGMENTS as f64);
    (0..SEGMENTS).map(|i| at(i).distance(at(i + 1))).sum()
}

fn run(job: &mut SurfaceIntersection) -> (Vec<IntCurve>, usize) {
    let mut before = job.progress();
    for units in 1.. {
        let result = job.advance();
        let now = job.progress();
        assert_eq!(now.done, before.done + 1, "one unit per advance");
        assert!(now.total >= before.total && now.total >= now.done, "total only grows");
        before = now;
        if let Some(result) = result {
            assert_eq!(now.done, now.total);
            return (result.expect("intersection"), units);
        }
    }
    unreachable!()
}

#[semio_framework_async_macros::async_test]
async fn stepped_intersection_obeys_the_fixture_and_its_unit_cancel_and_close_laws() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    let tol = fixture["tolerance"].as_f64().expect("tolerance");
    let allowed = fixture["lengthTolerance"].as_f64().expect("length tolerance");
    for row in fixture["cases"].as_array().expect("cases") {
        let name = row["name"].as_str().expect("name");
        let (a, b) = (surface(&row["a"]), surface(&row["b"]));
        let mut job = SurfaceIntersection::new(&a, &b, tol);
        let (curves, units) = run(&mut job);
        assert_eq!(curves, intersect_surface_surface(&a, &b, tol).expect(name), "{name}: stepped equals one-shot");
        assert_eq!(units > 1, row["marched"].as_bool().expect("marched"), "{name}: {units} units");
        assert_eq!(curves.len() as u64, row["branches"].as_u64().expect("branches"), "{name}");
        for (curve, expected) in curves.iter().zip(row["lengths"].as_array().expect("lengths")) {
            assert!((length(curve) - expected.as_f64().expect("length")).abs() < allowed, "{name}: length {}", length(curve));
            let t = 0.5 * (curve.domain.min + curve.domain.max);
            let (on_a, on_b) = (curve.pcurve_a.eval(t), curve.pcurve_b.eval(t));
            assert!(a.eval(on_a.x, on_a.y).distance(curve.curve3.eval(t)) < allowed, "{name}: first support");
            assert!(b.eval(on_b.x, on_b.y).distance(curve.curve3.eval(t)) < allowed, "{name}: second support");
        }
        assert!(matches!(job.advance(), Some(Err(_))), "{name}: an ended intersection refuses");

        let mut halfway = SurfaceIntersection::new(&a, &b, tol);
        for _ in 0..units / 2 {
            assert!(halfway.advance().is_none());
        }
        halfway.cancel();
        assert!(matches!(halfway.advance(), Some(Err(_))), "{name}: a cancelled intersection refuses");
        assert!((0..1024).any(|_| halfway.close()), "{name}: close finishes");
        assert!(halfway.close());
    }
}

#[semio_framework_async_macros::async_test]
async fn stepped_intersection_reports_an_unusable_tolerance_on_its_first_unit() {
    let mut job = SurfaceIntersection::new(&Surface::Plane { frame: Frame3::WORLD }, &Surface::Plane { frame: Frame3::WORLD }, 0.0);
    assert!(matches!(job.advance(), Some(Err(IntersectError::Degenerate(_)))));
}
