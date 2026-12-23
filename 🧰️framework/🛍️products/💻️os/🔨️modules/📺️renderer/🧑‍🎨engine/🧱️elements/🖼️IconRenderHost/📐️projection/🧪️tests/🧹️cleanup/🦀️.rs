//! 🧪️ Shared line-cleanup fixtures for the native geometry owner.

use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🧹️cleanup/🔣️.json")).expect("line cleanup fixture")
}

fn class(value: &Value) -> Class {
    match value.as_str() {
        Some("outline") => Class::Outline,
        Some("visible") => Class::Visible,
        Some("hidden") => Class::Hidden,
        other => panic!("unknown class {other:?}"),
    }
}

fn segments(value: &Value) -> Vec<([[f64; 2]; 2], Class, u32)> {
    value.as_array().unwrap().iter().map(|segment| {
        let number = |index: usize| segment[index].as_f64().unwrap();
        ([[number(0), number(1)], [number(2), number(3)]], class(&segment[4]), segment[5].as_u64().unwrap() as u32)
    }).collect()
}

fn run(segments: &[([[f64; 2]; 2], Class, u32)], options: Options) -> Vec<Polyline> {
    let mut cleanup = Cleanup::new(options);
    for &(points, class, source) in segments {
        cleanup.insert(points, class, source);
    }
    let mut output = Vec::new();
    let mut progress = 0.0;
    loop {
        assert!(cleanup.progress() >= progress);
        progress = cleanup.progress();
        match cleanup.step() {
            Step::Pending => {}
            Step::Polyline(polyline) => output.push(polyline),
            Step::Complete => break,
        }
    }
    while !cleanup.close_step() {}
    output
}

/// 🔀️ Every other segment reversed and the whole list in a scrambled order.
fn scrambled(segments: &[([[f64; 2]; 2], Class, u32)]) -> Vec<([[f64; 2]; 2], Class, u32)> {
    let mut result: Vec<_> = segments.iter().copied().enumerate().map(|(index, (points, class, source))| {
        (if index % 2 == 0 { [points[1], points[0]] } else { points }, class, source)
    }).collect();
    let mut state = 1_u64;
    for index in (1..result.len()).rev() {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        result.swap(index, (state >> 33) as usize % (index + 1));
    }
    result
}

fn length(polyline: &Polyline) -> f64 {
    let points = &polyline.points;
    let edges = points.len() - usize::from(!polyline.closed);
    (0..edges).map(|index| {
        let (a, b) = (points[index], points[(index + 1) % points.len()]);
        (b[0] - a[0]).hypot(b[1] - a[1])
    }).sum()
}

#[test]
fn shared_cases_are_order_and_direction_independent() {
    for case in fixture()["cases"].as_array().unwrap() {
        let options = Options { healing_length: case["healing"].as_f64().unwrap(), minimum_length: case["minimum"].as_f64().unwrap(), hidden: case["hidden"].as_bool().unwrap() };
        let expected: Vec<Polyline> = case["polylines"].as_array().unwrap().iter().map(|polyline| Polyline {
            class: class(&polyline["class"]),
            source: polyline["source"].as_u64().unwrap() as u32,
            points: polyline["points"].as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()]).collect(),
            closed: polyline["closed"].as_bool().unwrap(),
        }).collect();
        let input = segments(&case["segments"]);
        assert_eq!(run(&input, options), expected, "{}", case["name"]);
        assert_eq!(run(&scrambled(&input), options), expected, "{} scrambled", case["name"]);
    }
}

#[test]
fn tessellated_circle_is_one_smooth_closed_chain() {
    let fixture = fixture();
    let radius = fixture["circle"]["radius"].as_f64().unwrap();
    let input = segments(&fixture["circle"]["segments"]);
    let output = run(&input, Options { healing_length: 1.0, minimum_length: 1.0, ..Options::default() });
    assert_eq!(output.len(), 1);
    assert!(output[0].closed);
    assert_eq!(output, run(&scrambled(&input), Options { healing_length: 1.0, minimum_length: 1.0, ..Options::default() }));
    let points = &output[0].points;
    for (segment, _, _) in input {
        let vertex = segment[0];
        let deviation = (0..points.len()).map(|index| {
            let (a, b) = (points[index], points[(index + 1) % points.len()]);
            let direction = [b[0] - a[0], b[1] - a[1]];
            let t = (((vertex[0] - a[0]) * direction[0] + (vertex[1] - a[1]) * direction[1]) / (direction[0] * direction[0] + direction[1] * direction[1])).clamp(0.0, 1.0);
            (vertex[0] - a[0] - t * direction[0]).hypot(vertex[1] - a[1] - t * direction[1])
        }).fold(f64::INFINITY, f64::min);
        assert!(deviation < 1.0 / 512.0, "{deviation}");
    }
    assert!((length(&output[0]) - std::f64::consts::TAU * radius).abs() < 0.01);
}

#[test]
fn long_tessellated_line_does_not_drift() {
    let point = |index: u32| [f64::from(index) * 0.01, f64::from(index) * 0.003_7];
    let input: Vec<_> = (0..20_000).map(|index| ([point(index), point(index + 1)], Class::Visible, 0)).collect();
    let output = run(&input, Options::default());
    assert_eq!(output.len(), 1);
    assert_eq!(output[0].points.len(), 2);
}

#[test]
fn covered_length_per_class_matches_the_interval_oracle() {
    let fixture = fixture();
    let output = run(&segments(&fixture["coverage"]["segments"]), Options::default());
    for name in ["outline", "visible", "hidden"] {
        let actual: f64 = output.iter().filter(|polyline| polyline.class == class(&Value::from(name))).map(length).sum();
        assert!((actual - fixture["coverage"]["lengths"][name].as_f64().unwrap()).abs() < 1e-9, "{name} {actual}");
    }
}

#[test]
fn jittered_overlaps_collapse_to_one_line_per_carrier() {
    let fixture = fixture();
    let output = run(&segments(&fixture["jittered"]["segments"]), Options::default());
    assert_eq!(output.len() as u64, fixture["jittered"]["carriers"].as_u64().unwrap());
    assert!(output.iter().all(|polyline| !polyline.closed && polyline.points.len() <= 3));
}

#[test]
fn cancellation_releases_every_phase() {
    let input = segments(&fixture()["coverage"]["segments"]);
    for steps in 0..40 {
        let mut cleanup = Cleanup::new(Options::default());
        for &(points, class, source) in &input {
            assert!(cleanup.insert(points, class, source));
        }
        for _ in 0..steps {
            cleanup.step();
        }
        while !cleanup.close_step() {}
        assert_eq!(cleanup.step(), Step::Complete);
        assert!(!cleanup.insert([[0.0, 0.0], [1.0, 0.0]], Class::Visible, 0));
    }
}

#[test]
fn invalid_input_is_rejected() {
    let mut cleanup = Cleanup::new(Options::default());
    assert!(!cleanup.insert([[0.0, 0.0], [f64::NAN, 0.0]], Class::Visible, 0));
    assert!(!cleanup.insert([[0.0, 0.0], [f64::INFINITY, 0.0]], Class::Visible, 0));
    assert!(!cleanup.insert([[1.0, 1.0], [1.0, 1.0]], Class::Visible, 0));
    assert!(std::iter::from_fn(|| (cleanup.step() == Step::Pending).then_some(())).count() < 100);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timing requires an optimized build")]
fn two_hundred_thousand_segments_stay_under_one_second() {
    let mut state = 1_u64;
    let mut random = move |limit: f64| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (state >> 33) as f64 / f64::from(u32::MAX >> 1) * limit
    };
    let soup: Vec<_> = (0..200_000).map(|index| {
        let a = [random(4000.0), random(4000.0)];
        let b = [a[0] + random(16.0) - 8.0, a[1] + random(16.0) - 8.0];
        ([a, b], [Class::Outline, Class::Visible, Class::Hidden][index % 3], (index % 8) as u32)
    }).collect();
    let chains: Vec<_> = (0..200_000_u32).map(|index| {
        let ring = f64::from(index / 200);
        let angle = f64::from(index % 200) / 200.0 * std::f64::consts::TAU;
        let at = |angle: f64| [ring % 40.0 * 100.0 + 45.0 * angle.cos(), (ring / 40.0).floor() * 100.0 + 45.0 * angle.sin()];
        ([at(angle), at(angle + std::f64::consts::TAU / 200.0)], Class::Visible, 0)
    }).collect();
    let straight: Vec<_> = (0..200_000_u32).map(|index| {
        let x = f64::from(index % 500) * 4.0;
        let y = f64::from(index / 500) * 4.0;
        ([[x, y], [x + 6.0, y]], if index % 7 == 0 { Class::Hidden } else { Class::Visible }, 0)
    }).collect();
    for (name, input) in [("soup", soup), ("circles", chains), ("overlapping lines", straight)] {
        let mut cleanup = Cleanup::new(Options { healing_length: 1.0, minimum_length: 1.0, ..Options::default() });
        let started = std::time::Instant::now();
        for &(points, class, source) in &input {
            cleanup.insert(points, class, source);
        }
        let (mut count, mut longest) = (0, std::time::Duration::ZERO);
        let mut slowest = Phase::Collect;
        loop {
            let phase = cleanup.phase;
            let before = std::time::Instant::now();
            let step = cleanup.step();
            if before.elapsed() > longest {
                longest = before.elapsed();
                slowest = phase;
            }
            match step {
                Step::Pending => {}
                Step::Polyline(_) => count += 1,
                Step::Complete => break,
            }
        }
        let elapsed = started.elapsed();
        while !cleanup.close_step() {}
        println!("{name}: {} segments, {count} polylines, {elapsed:?}, longest step {longest:?} in {slowest:?}", input.len());
        assert!(elapsed.as_secs_f64() < 1.0, "{name} {elapsed:?}");
    }
}
