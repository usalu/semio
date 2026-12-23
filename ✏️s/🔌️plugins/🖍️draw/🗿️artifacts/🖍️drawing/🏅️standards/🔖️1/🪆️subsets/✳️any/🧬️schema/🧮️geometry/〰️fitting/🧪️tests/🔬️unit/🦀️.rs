use super::*;
use semio_framework_test_fixtures::fixture_text;

fn coordinates(segment: &serde_json::Value) -> Vec<f64> {
    ["to", "ctrl1", "ctrl2"].iter().filter_map(|key| segment.get(key)).flat_map(|point| point.as_array().unwrap().iter().map(|value| value.as_f64().unwrap())).collect()
}

/// 📏️ The distance of a sample to a fitted path, measured over a dense tessellation independent of the fitter.
fn distance(point: [f64; 2], segments: &[PathSegment]) -> f64 {
    let (mut previous, mut best) = ([0.0, 0.0], f64::INFINITY);
    for segment in segments {
        match segment {
            PathSegment::Move { to } => previous = *to,
            PathSegment::Cubic { ctrl1, ctrl2, to } => {
                let curve = [previous, *ctrl1, *ctrl2, *to];
                let mut from = previous;
                for step in 1..=512 {
                    let next = curve_point(&curve, f64::from(step) / 512.0);
                    let edge = sub(next, from);
                    let at = if dot(edge, edge) > 0.0 { (dot(sub(point, from), edge) / dot(edge, edge)).clamp(0.0, 1.0) } else { 0.0 };
                    best = best.min(length(sub(point, add(from, scale(edge, at)))));
                    from = next;
                }
                previous = *to;
            }
            _ => {}
        }
    }
    best
}

#[test]
fn a_stroke_beyond_the_curve_capacity_keeps_every_sample_at_a_doubled_tolerance() {
    let samples: Vec<[f64; 2]> = (0..2600).map(|index| [f64::from(index) * 40.0, f64::from(index % 2) * 30.0]).collect();
    let fitted = fit_stroke(&samples, 1.0, 0.0).expect("a long zigzag is a stroke");
    let curves = fitted.len() - 1;
    assert!(curves > STROKE_CURVE_CAPACITY * 2, "{curves}");
    let Some(PathSegment::Cubic { to, .. }) = fitted.last() else { panic!("a cubic ends the stroke") };
    assert_eq!(*to, samples[samples.len() - 1]);
    for &point in samples.iter().step_by(97) {
        assert!(distance(point, &fitted) <= 4.0, "{point:?}");
    }
}

#[test]
fn closing_trims_the_overshoot_only_within_tolerance() {
    for drift in [0.0, 40.0] {
        let samples: Vec<[f64; 2]> = (0..=160).map(|index| {
            let angle = f64::from(index) * 0.04;
            let radius = 50.0 + (angle - std::f64::consts::TAU).max(0.0) * drift;
            [radius * angle.cos(), radius * angle.sin()]
        }).collect();
        let fitted = fit_stroke(&samples, 1.0, 8.0).expect("a loop is a stroke");
        assert!(matches!(fitted.last(), Some(PathSegment::Close)), "{drift}");
        for &point in &samples {
            assert!(distance(point, &fitted) <= 1.0, "{drift}: {point:?}");
        }
    }
}

#[test]
fn the_release_sample_is_reached_exactly() {
    let mut fitter = StrokeFitter::new(4.0);
    for index in 0..=20 { fitter.push([f64::from(index) * 5.0, 0.0]); }
    fitter.end([100.5, 0.25]);
    let fitted = fitter.finish(0.0).expect("a line is a stroke");
    let Some(PathSegment::Cubic { to, .. }) = fitted.last() else { panic!("a cubic ends the stroke") };
    assert_eq!(*to, [100.5, 0.25]);
}

#[test]
fn neutral_strokes_fit_within_tolerance() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/〰️fitting/🔣️.json")).unwrap();
    for sample in cases.as_array().unwrap() {
        let name = sample["name"].as_str().unwrap();
        let samples: Vec<[f64; 2]> = serde_json::from_value(sample["samples"].clone()).unwrap();
        let tolerance = sample["tolerance"].as_f64().unwrap();
        let fitted = fit_stroke(&samples, tolerance, sample["closeRadius"].as_f64().unwrap());
        let Some(expected) = sample["expected"].as_array() else {
            assert!(fitted.is_none(), "{name}");
            continue;
        };
        let fitted = fitted.unwrap_or_else(|| panic!("{name} fitted nothing"));
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&fitted)).unwrap();
        let actual = actual.as_array().unwrap();
        assert_eq!(actual.len(), expected.len(), "{name}");
        for (actual, expected) in actual.iter().zip(expected) {
            assert_eq!(actual["kind"], expected["kind"], "{name}");
            coordinates(actual).iter().zip(coordinates(expected)).for_each(|(a, b)| assert!((a - b).abs() < 1e-6, "{name}: {a} {b}"));
        }
        for point in samples {
            assert!(distance(point, &fitted) <= tolerance, "{name}: {point:?}");
        }
    }
}

/// 🧵️ A dense tessellation of a fitted path, independent of the fitter's parameters.
fn tessellation(segments: &[PathSegment]) -> Vec<[[f64; 2]; 2]> {
    let (mut start, mut previous, mut edges) = ([0.0, 0.0], [0.0, 0.0], Vec::new());
    for segment in segments {
        match segment {
            PathSegment::Move { to } => { start = *to; previous = *to; }
            PathSegment::Line { to } => { edges.push([previous, *to]); previous = *to; }
            PathSegment::Cubic { ctrl1, ctrl2, to } => {
                let curve = [previous, *ctrl1, *ctrl2, *to];
                for step in 1..=256 {
                    let next = curve_point(&curve, f64::from(step) / 256.0);
                    edges.push([previous, next]);
                    previous = next;
                }
            }
            PathSegment::Close => { edges.push([previous, start]); previous = start; }
            _ => panic!("unexpected fitted segment"),
        }
    }
    edges
}

fn nearest(point: [f64; 2], edges: &[[[f64; 2]; 2]]) -> f64 {
    edges.iter().map(|[from, to]| {
        let edge = sub(*to, *from);
        let at = if dot(edge, edge) > 0.0 { (dot(sub(point, *from), edge) / dot(edge, edge)).clamp(0.0, 1.0) } else { 0.0 };
        length(sub(point, add(*from, scale(edge, at))))
    }).fold(f64::INFINITY, f64::min)
}

#[test]
fn fitted_contours_stay_within_tolerance_in_both_directions() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/〰️fitting/⭕️rings/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let rings: Vec<Vec<[f64; 2]>> = serde_json::from_value(case["rings"].clone()).unwrap();
        let tolerance = case["tolerance"].as_f64().unwrap();
        let fitted = fit_rings(&rings, tolerance);
        assert!(fitted.len() <= case["maximumSegments"].as_u64().unwrap() as usize, "{}: {}", case["name"], fitted.len());
        if let Some(kinds) = case["kinds"].as_array() {
            assert_eq!(fitted.iter().map(|segment| serde_json::to_value(segment).unwrap()["kind"].clone()).collect::<Vec<_>>(), *kinds, "{}", case["name"]);
        }
        if fitted.is_empty() { continue; }
        let curve = tessellation(&fitted);
        let source = rings.iter().flat_map(|ring| (0..ring.len()).map(|index| [ring[index], ring[(index + 1) % ring.len()]])).collect::<Vec<_>>();
        for [from, to] in &source {
            for step in 0..8 {
                let point = add(*from, scale(sub(*to, *from), f64::from(step) / 8.0));
                assert!(nearest(point, &curve) <= tolerance * 1.5, "{}: {point:?}", case["name"]);
            }
        }
        for [from, _] in &curve { assert!(nearest(*from, &source) <= tolerance * 1.5, "{}: {from:?}", case["name"]); }
    }
}

#[test]
fn flattening_plus_fitting_stays_within_a_tenth_of_the_true_circle() {
    let (radius, flatten, fit) = (50.0_f64, 0.02_f64, 0.05_f64);
    let count = (std::f64::consts::PI / (1.0 - flatten / radius).acos()).ceil() as usize;
    let ring = (0..count).map(|at| { let angle = std::f64::consts::TAU * at as f64 / count as f64; [radius * angle.cos(), radius * angle.sin()] }).collect::<Vec<_>>();
    for [point, _] in tessellation(&fit_rings(&[ring], fit)) {
        assert!((length(point) - radius).abs() <= 0.1, "{point:?}");
    }
}

/// 📉️ Corners sharper than [`RING_CORNER_ANGLE`] stay anchors; a tangential join of line and arc may merge.
#[test]
fn simplify_keeps_every_corner_and_needs_fewer_segments() {
    let (radius, count, tolerance) = (60.0_f64, 90, 0.5);
    let arc = (1..=count).map(|index| { let angle = std::f64::consts::PI * f64::from(index) / f64::from(count); PathSegment::Line { to: [radius * angle.cos(), radius * angle.sin()] } }).collect::<Vec<_>>();
    let anchored = |segments: &[PathSegment], corner: [f64; 2]| segments.iter().any(|segment| match segment { PathSegment::Line { to } | PathSegment::Cubic { to, .. } | PathSegment::Move { to } => (to[0] - corner[0]).hypot(to[1] - corner[1]) < 1e-6, _ => false });
    let mut authored = vec![PathSegment::Move { to: [radius, 0.0] }];
    authored.extend(arc.iter().cloned());
    authored.extend([PathSegment::Line { to: [-radius, -40.0] }, PathSegment::Line { to: [radius, -40.0] }, PathSegment::Close]);
    let simplified = simplify_path(&authored, tolerance);
    assert!(simplified.len() < 12);
    assert!(matches!(simplified.last(), Some(PathSegment::Close)));
    for corner in [[-radius, -40.0], [radius, -40.0]] { assert!(anchored(&simplified, corner)); }
    let mut sharp = vec![PathSegment::Move { to: [radius, 0.0] }];
    sharp.extend(arc);
    sharp.extend([PathSegment::Line { to: [-radius - 40.0, 0.0] }, PathSegment::Line { to: [-radius - 80.0, 0.0] }]);
    assert!(anchored(&simplify_path(&sharp, tolerance), [-radius, 0.0]));
}
