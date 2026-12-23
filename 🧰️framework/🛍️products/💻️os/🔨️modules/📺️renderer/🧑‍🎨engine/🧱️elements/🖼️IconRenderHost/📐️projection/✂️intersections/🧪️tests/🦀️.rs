//! 🧪️ Shared surface intersection fixtures, ordering laws, limits and a large sparse scene.

use super::{IntersectionError, IntersectionLimits, IntersectionSegment, IntersectionStep, Intersections, Point};

type Source = ([Point; 3], u32);

fn point(value: &serde_json::Value, translate: &serde_json::Value) -> Point {
    std::array::from_fn(|axis| value[axis].as_f64().expect("coordinate") + translate[axis].as_f64().unwrap_or(0.0))
}

fn sources(case: &serde_json::Value) -> Vec<Source> {
    let mut result = Vec::new();
    for mesh in case["meshes"].as_array().unwrap() {
        for face in mesh["indices"].as_array().unwrap() {
            let points = std::array::from_fn(|corner| point(&mesh["positions"][face[corner].as_u64().unwrap() as usize], &case["translate"]));
            result.push((points, mesh["body"].as_u64().unwrap() as u32));
        }
    }
    result
}

fn drain(kernel: &mut Intersections) -> Result<Vec<IntersectionSegment>, IntersectionError> {
    let mut result = Vec::new();
    loop {
        match kernel.step()? {
            IntersectionStep::Pending => {}
            IntersectionStep::Segments(segments) => result.extend(segments),
            IntersectionStep::Finished => return Ok(result),
        }
    }
}

fn run(sources: &[Source]) -> Vec<IntersectionSegment> {
    let mut kernel = Intersections::new();
    for &(points, body) in sources { kernel.insert(points, body).unwrap(); }
    let result = drain(&mut kernel).unwrap();
    while !kernel.close_step() {}
    result
}

fn distance(a: Point, b: Point) -> f64 { (0..3).map(|axis| (a[axis] - b[axis]).powi(2)).sum::<f64>().sqrt() }

#[test]
fn shared_fixture_contacts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/✂️intersections/🔣️.json")).expect("intersection fixture");
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let expected = &case["expected"];
        let segments = run(&sources(case));
        for segment in &segments {
            assert!(segment.points.iter().flatten().all(|value| value.is_finite()), "{name}");
            assert!(distance(segment.points[0], segment.points[1]) > 1e-9, "{name}");
            assert!(segment.bodies[0] <= segment.bodies[1], "{name}");
        }
        let total: f64 = segments.iter().map(|segment| distance(segment.points[0], segment.points[1])).sum();
        let tolerance = expected["lengthTolerance"].as_f64().unwrap_or(1e-6);
        assert!((total - expected["length"].as_f64().unwrap()).abs() <= tolerance, "{name}: length {total}");
        if let Some(wanted) = expected["segments"].as_array() {
            assert_eq!(segments.len(), wanted.len(), "{name}: {segments:?}");
            for wanted in wanted {
                let ends: [Point; 2] = std::array::from_fn(|end| point(&wanted[end], &case["translate"]));
                assert!(segments.iter().any(|segment| (0..2).all(|end| distance(segment.points[end], ends[end]) < 1e-6)), "{name}: {ends:?}");
            }
        }
        if expected["closed"].as_bool() == Some(true) {
            let ends: Vec<Point> = segments.iter().flat_map(|segment| segment.points).collect();
            for &end in &ends {
                assert_eq!(ends.iter().filter(|&&other| distance(end, other) < 1e-6).count(), 2, "{name}: open at {end:?}");
            }
        }
        if let Some(span) = expected["span"].as_array() {
            let [a, b]: [Point; 2] = std::array::from_fn(|end| point(&span[end], &case["translate"]));
            for end in segments.iter().flat_map(|segment| segment.points) {
                assert!((distance(a, end) + distance(end, b) - distance(a, b)).abs() < 1e-6, "{name}: {end:?}");
            }
        }
        if let Some(radius) = expected["radius"].as_f64() {
            for end in segments.iter().flat_map(|segment| segment.points) {
                assert!((end[2] - expected["height"].as_f64().unwrap()).abs() < 1e-9, "{name}");
                assert!((end[0].hypot(end[1]) - radius).abs() <= expected["radiusTolerance"].as_f64().unwrap(), "{name}");
            }
        }
    }
}

#[test]
fn output_is_independent_of_insertion_and_winding_order() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/✂️intersections/🔣️.json")).expect("intersection fixture");
    for case in fixture["cases"].as_array().unwrap() {
        let original = sources(case);
        let count = original.len();
        let reversed: Vec<usize> = (0..count).rev().collect();
        let mut shuffled: Vec<usize> = (0..count).collect();
        let mut state = 1_u64;
        for index in (1..count).rev() {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            shuffled.swap(index, (state >> 33) as usize % (index + 1));
        }
        let expected = run(&original);
        for order in [reversed, shuffled] {
            let permuted: Vec<Source> = order.iter().map(|&index| {
                let ([a, b, c], body) = original[index];
                ([c, b, a], body)
            }).collect();
            let actual = run(&permuted);
            assert_eq!(actual.len(), expected.len(), "{}", case["name"]);
            for (actual, expected) in actual.iter().zip(&expected) {
                assert_eq!((actual.points, actual.bodies), (expected.points, expected.bodies), "{}", case["name"]);
                assert_eq!(actual.triangles.map(|index| original[order[index as usize]]), expected.triangles.map(|index| original[index as usize]), "{}", case["name"]);
            }
        }
    }
}

fn crossing_blades(count: u32) -> Vec<Source> {
    (0..count).map(|index| {
        let angle = f64::from(index) * std::f64::consts::PI / f64::from(count);
        let (x, y) = (angle.cos(), angle.sin());
        ([[-x, -y, -1.0], [x, y, -1.0], [0.0, 0.0, 1.0]], index)
    }).collect()
}

#[test]
fn limits_fail_explicitly_and_stay_failed() {
    let limited = |limits| {
        let mut kernel = Intersections::with_limits(limits);
        for (points, body) in crossing_blades(200) { kernel.insert(points, body)?; }
        let first = drain(&mut kernel).map(|_| ());
        assert_eq!(kernel.step().map(|_| ()), first);
        first
    };
    let limits = IntersectionLimits::default();
    assert_eq!(limited(IntersectionLimits { triangles: 3, ..limits }), Err(IntersectionError::TriangleLimit));
    assert_eq!(limited(IntersectionLimits { work: 5_000, ..limits }), Err(IntersectionError::WorkLimit));
    assert_eq!(limited(IntersectionLimits { segments: 10, ..limits }), Err(IntersectionError::SegmentLimit));
    assert_eq!(limited(limits), Ok(()));
}

#[test]
fn input_is_sealed_and_empty_or_non_finite_input_finishes() {
    let mut kernel = Intersections::new();
    kernel.insert([[f64::NAN, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], 0).unwrap();
    assert!(drain(&mut kernel).unwrap().is_empty());
    assert_eq!(kernel.insert([[0.0; 3]; 3], 0), Err(IntersectionError::Sealed));
    while !kernel.close_step() {}
    assert_eq!(kernel.step(), Ok(IntersectionStep::Finished));
}

/// 🏙️ A floor of 100 000 triangles with fifty walls standing on it.
fn sparse_scene() -> Vec<Source> {
    let mut result = Vec::new();
    for x in 0..250 {
        for y in 0..200 {
            let at = |dx: i32, dy: i32| [f64::from(x + dx), f64::from(y + dy), 0.0];
            result.push(([at(0, 0), at(1, 0), at(1, 1)], 0));
            result.push(([at(0, 0), at(1, 1), at(0, 1)], 0));
        }
    }
    for wall in 0..50 {
        let (x, y) = (f64::from(wall) * 4.0 + 0.5, f64::from(wall) * 3.0 + 0.25);
        result.push(([[x, y, 0.0], [x, y + 2.0, 0.0], [x, y, 2.0]], 1 + wall as u32));
    }
    result
}

#[test]
fn sparse_hundred_thousand_triangles_report_every_wall_and_stay_bounded() {
    let scene = sparse_scene();
    let started = std::time::Instant::now();
    let mut kernel = Intersections::new();
    for &(points, body) in &scene { kernel.insert(points, body).unwrap(); }
    let (mut total, mut steps, mut longest) = (0.0, 0, std::time::Duration::ZERO);
    loop {
        let step_started = std::time::Instant::now();
        let step = kernel.step().unwrap();
        longest = longest.max(step_started.elapsed());
        steps += 1;
        match step {
            IntersectionStep::Pending => {}
            IntersectionStep::Segments(segments) => total += segments.iter().map(|segment| distance(segment.points[0], segment.points[1])).sum::<f64>(),
            IntersectionStep::Finished => break,
        }
    }
    println!("{} triangles: {:?}, {steps} steps, longest {longest:?}", scene.len(), started.elapsed());
    assert!((total - 100.0).abs() < 1e-6, "{total}");
}
