use super::{Curve, TrimmedCurve};
use serde_json::Value;

fn point(v: &Value) -> [f64; 3] { std::array::from_fn(|i| v[i].as_f64().unwrap()) }

#[test]
fn evaluates_trimmed_curve_vectors() {
    let data: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in data["cases"].as_array().unwrap() {
        let curve = match case["kind"].as_str().unwrap() {
            "line" => Curve::Line { origin: point(&case["origin"]), direction: point(&case["direction"]) },
            "ellipse" => Curve::Ellipse { center: point(&case["center"]), major_axis: point(&case["majorAxis"]), minor_axis: point(&case["minorAxis"]) },
            "nurbs" => Curve::Nurbs { control_points: case["controlPoints"].as_array().unwrap().iter().map(point).collect(), weights: case["weights"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect(), degree: case["degree"].as_u64().unwrap() as usize, knots: case["knots"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect() },
            _ => panic!("unknown curve"),
        };
        let trimmed = TrimmedCurve { curve, range: [case["range"][0].as_f64().unwrap(), case["range"][1].as_f64().unwrap()] };
        let actual = trimmed.evaluate(case["parameter"].as_f64().unwrap()).unwrap();
        let expected = point(&case["expected"]);
        for i in 0..3 { assert!((actual[i] - expected[i]).abs() < 1e-12); }
        assert!(trimmed.evaluate(-100.0).is_none());
    }
}

#[test]
fn samples_ordered_arc_and_refuses_exhausted_budget() {
    use super::{Sampler, SampleStep};
    let curve = TrimmedCurve { curve: Curve::Ellipse { center: [0.0; 3], major_axis: [2.0, 0.0, 0.0], minor_axis: [0.0, 1.0, 0.0] }, range: [0.0, std::f64::consts::PI] };
    let project = |p: [f64; 4]| [p[0]*0.25, p[1]*0.25, p[2], p[3]];
    let mut sampler = Sampler::new(curve.clone(), 0.01, 1024);
    let mut segments = Vec::new();
    loop { match sampler.step(project, [100.0,100.0]) { SampleStep::Pending => {}, SampleStep::Segment(segment) => segments.push(segment), SampleStep::Done => break, SampleStep::Fault(_) => panic!("sampling failed") } }
    assert!(segments.len() > 2);
    assert!((segments[0][0][0] - 2.0).abs() < 1e-12);
    assert!((segments.last().unwrap()[1][0] + 2.0).abs() < 1e-12);
    let mut limited = Sampler::new(curve, 1e-12, 1);
    loop { match limited.step(project, [100.0,100.0]) { SampleStep::Pending => {}, SampleStep::Fault(_) => break, _ => panic!("expected exhausted budget") } }
}

#[test]
fn validates_payload_and_rejects_duplicate_or_unknown_fields() {
    let input = br#"{"version":1,"edges":[{"id":"e","curve":{"kind":"line","origin":[0,0,0],"direction":[1,0,0],"range":[0,1]}}]}"#;
    assert_eq!(super::decode_payload(input).unwrap().edges.len(), 1);
    let duplicate = br#"{"version":1,"edges":[{"id":"e","curve":{"kind":"line","origin":[0,0,0],"direction":[1,0,0],"range":[0,1]}},{"id":"e","curve":{"kind":"line","origin":[0,0,0],"direction":[1,0,0],"range":[0,1]}}]}"#;
    assert!(super::decode_payload(duplicate).is_err());
    assert!(super::decode_payload(br#"{"version":1,"edges":[],"extra":true}"#).is_err());
    assert!(super::decode_payload(&vec![0; 262145]).is_err());
}

#[test]
fn edge_layers_follow_the_shared_vectors() {
    let data: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in data["layers"].as_array().unwrap() {
        let input = serde_json::to_vec(&serde_json::json!({"version": 1, "edges": [case["edge"]]})).unwrap();
        let decoded = super::decode_payload(&input);
        assert_eq!(decoded.is_ok(), case["valid"].as_bool().unwrap(), "{case}");
        if let Ok(payload) = decoded {
            assert_eq!(payload.edges[0].layer, case["edge"]["layer"].as_str().unwrap_or(""));
        }
    }
}

#[test]
fn line_crossing_eye_does_not_require_projection() {
    use super::{Sampler, SampleStep};
    let curve = TrimmedCurve { curve: Curve::Line { origin: [0.0, 0.0, -1.0], direction: [0.0, 0.0, 1.0] }, range: [0.0, 2.0] };
    let mut sampler = Sampler::new(curve, 0.1, 1);
    assert!(matches!(sampler.step(|_| [f64::NAN;4], [100.0,100.0]), SampleStep::Segment([[0.0, 0.0, -1.0], [0.0, 0.0, 1.0]])));
    assert!(matches!(sampler.step(|_| [f64::NAN;4], [100.0,100.0]), SampleStep::Done));
}

#[test]
fn rational_spans_preserve_trimmed_curve() {
    let curve = TrimmedCurve { curve: Curve::Nurbs { control_points: vec![[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]], weights: vec![1.0,2.0_f64.sqrt()/2.0,1.0], degree: 2, knots: vec![0.0,0.0,0.0,1.0,1.0,1.0] }, range: [0.2,0.8] };
    let mut decomposer = super::hull::Decomposer::new(curve.clone()).unwrap();
    let mut spans = Vec::new();
    loop { match decomposer.step() { super::hull::DecomposeStep::Pending => {}, super::hull::DecomposeStep::Span(span) => spans.push(span), super::hull::DecomposeStep::Done => break, super::hull::DecomposeStep::Fault(_) => panic!("decomposition failed") } }
    assert_eq!(spans.len(),1);
    for (h,t) in [(spans[0][0],0.2), (*spans[0].last().unwrap(),0.8), (*super::hull::split(&spans[0],0.5).unwrap().0.last().unwrap(),0.5)] {
        let expected = curve.evaluate(t).unwrap();
        for i in 0..3 { assert!((h[i]/h[3]-expected[i]).abs() < 1e-12); }
    }
}

#[test]
fn retains_depth_of_a_projected_straight_nurbs() {
    use super::{Sampler, SampleStep, decode_payload};
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let payload = serde_json::json!({"version":1,"edges":[{"id":"depth","curve":fixture["depth"]}]});
    let curve = decode_payload(&serde_json::to_vec(&payload).unwrap()).unwrap().edges.pop().unwrap().curve;
    let project = |[x, y, z, w]: [f64; 4]| [x, y, z, w + z];
    let mut sampler = Sampler::new(curve.clone(), 0.125, 16_384);
    let mut spans = Vec::new();
    let point = |[x, y, z]: [f64; 3]| { let [x, y, z, w] = project([x, y, z, 1.0]); [x / w, y / w, z / w] };
    loop {
        match sampler.step(project, [120.0, 80.0]) {
            SampleStep::Pending => {}
            SampleStep::Segment(points) => spans.push(points.map(point)),
            SampleStep::Done => break,
            SampleStep::Fault(fault) => panic!("{fault}"),
        }
    }
    assert!(spans.len() > 1);
    let mut index = 0;
    for sample in 0..=100 {
        let expected = point(curve.evaluate(f64::from(sample) / 100.0).unwrap());
        while index + 1 < spans.len() && spans[index][1][0] < expected[0] { index += 1; }
        let [a, b] = spans[index];
        let t = (expected[0] - a[0]) / (b[0] - a[0]);
        assert!((a[2] + t * (b[2] - a[2]) - expected[2]).abs() < 2e-8);
    }
}

#[test]
fn clips_rational_controls_before_coarse_chord_sampling() {
    use super::{Sampler, SampleStep, decode_payload};
    let fixture: Value = serde_json::from_str(include_str!("✂️half-space.json")).unwrap();
    let payload = serde_json::json!({"version":1,"edges":[{"id":"near-tangent","curve":fixture["curve"]}]});
    let curve = decode_payload(&serde_json::to_vec(&payload).unwrap()).unwrap().edges.pop().unwrap().curve;
    let distance = |p: [f64;4]| p[1];
    let project = |p: [f64;4]| p;
    for reversed in [false, true] {
        let mut curve = curve.clone();
        if reversed { curve.range.swap(0, 1); }
        let mut sampler = Sampler::new(curve, fixture["samplingTolerance"].as_f64().unwrap(), 16_384);
        let mut segments = Vec::new();
        loop {
            match sampler.step_with_half_space(project, [1.0, 1.0], Some((&distance, 0.0))) {
                SampleStep::Pending => {},
                SampleStep::Segment(points) => segments.push(points),
                SampleStep::Done => break,
                SampleStep::Fault(fault) => panic!("{fault}"),
            }
        }
        assert!(!segments.is_empty());
        let expected = [point(&fixture["expectedEndpoints"][0]), point(&fixture["expectedEndpoints"][1])];
        let [first, last] = if reversed { [expected[1], expected[0]] } else { expected };
        for (actual, expected) in [(segments[0][0], first), (segments.last().unwrap()[1], last)] {
            for axis in 0..3 { assert!((actual[axis] - expected[axis]).abs() < 1e-10); }
        }
        for segment in segments { assert!(segment.iter().all(|point| point[1] <= 1e-12)); }
    }
}

#[test]
fn clips_lines_without_requiring_projection_and_rejects_bad_half_space() {
    use super::{Sampler, SampleStep};
    let curve = TrimmedCurve { curve: Curve::Line { origin: [-1.0, 0.0, 0.0], direction: [2.0, 0.0, 0.0] }, range: [0.0, 1.0] };
    let plane = |p: [f64;4]| p[0];
    let mut sampler = Sampler::new(curve.clone(), 0.1, 16);
    match sampler.step_with_half_space(|_| [f64::NAN;4], [100.0,100.0], Some((&plane, 0.0))) {
        SampleStep::Segment([a,b]) => { assert_eq!(a, [-1.0,0.0,0.0]); assert_eq!(b, [0.0,0.0,0.0]); },
        _ => panic!("line clipping failed"),
    }
    let mut invalid = Sampler::new(curve, 0.1, 16);
    assert!(matches!(invalid.step_with_half_space(|p| p, [1.0,1.0], Some((&plane, f64::NAN))), SampleStep::Fault(_)));
}
