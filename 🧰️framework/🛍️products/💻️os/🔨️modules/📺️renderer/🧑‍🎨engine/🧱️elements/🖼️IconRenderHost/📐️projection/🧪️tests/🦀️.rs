//! 🧪️ Shared projection and hidden-line fixtures for the native geometry owner.

use super::{frustum::clip_line, visibility::{Occluders, LineStep}};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🕶️line-visibility/🔣️.json")).expect("projection and line visibility fixture")
}

fn point(value: &serde_json::Value) -> [f32; 3] {
    std::array::from_fn(|axis| value[axis].as_f64().expect("fixture coordinate") as f32)
}

#[test]
fn clip_edge_to_frustum_before_divide() {
    for case in fixture()["frustum"].as_array().unwrap() {
        let parse = |value: &serde_json::Value| {
            std::array::from_fn(|endpoint| std::array::from_fn(|axis| value[endpoint][axis].as_f64().unwrap() as f32))
        };
        let expected = (!case["clipped"].is_null()).then(|| parse(&case["clipped"]));
        assert_eq!(clip_line(parse(&case["input"])), expected, "{}", case["id"]);
    }
}

#[test]
fn classify_and_coalesce_visible_and_hidden_spans() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().unwrap() {
        let mut occluders = Occluders::new((fixture["width"].as_u64().unwrap() as u32, fixture["height"].as_u64().unwrap() as u32));
        for triangle in case["triangles"].as_array().unwrap() {
            occluders.insert(std::array::from_fn(|index| point(&triangle[index])));
        }
        let points = std::array::from_fn(|index| point(&case["line"][index]));
        let mut line = occluders.line(points);
        let mut spans = [Vec::new(), Vec::new()];
        for _ in 0..100 {
            match line.next(&occluders) {
                LineStep::Segment { points: segment, hidden } => {
                    spans[usize::from(hidden)].push(segment.map(|point| (point[0] - points[0][0]) / (points[1][0] - points[0][0])));
                }
                LineStep::Pending => {}
                LineStep::Complete => break,
            }
        }
        for (actual, kind) in spans.iter().zip(["visible", "hidden"]) {
            let expected = case[kind].as_array().unwrap();
            assert_eq!(actual.len(), expected.len(), "{} {kind}", case["id"]);
            for (actual, expected) in actual.iter().zip(expected) {
                for endpoint in 0..2 {
                    assert!((f64::from(actual[endpoint]) - expected[endpoint].as_f64().unwrap()).abs() < 1e-6, "{} {kind}", case["id"]);
                }
            }
        }
        while !occluders.close_step() {}
    }
}

type Precise = [[f64; 3]; 3];

fn spans(occluders: &Occluders, points: [[f64; 3]; 2]) -> Vec<([[f32; 3]; 2], bool)> {
    let mut line = occluders.line_precise(points);
    let mut spans = Vec::new();
    loop {
        match line.next(occluders) {
            LineStep::Segment { points, hidden } => spans.push((points, hidden)),
            LineStep::Pending => {}
            LineStep::Complete => return spans,
        }
    }
}

#[test]
fn depth_tolerance_follows_depth_magnitude_and_sliver_conditioning() {
    let fixture = fixture();
    let precise = |value: &serde_json::Value| -> [f64; 3] { std::array::from_fn(|axis| value[axis].as_f64().expect("fixture coordinate")) };
    for case in fixture["depthCases"].as_array().unwrap() {
        let mut occluders = Occluders::new((240, 160));
        for triangle in case["triangles"].as_array().unwrap() {
            occluders.insert_precise(std::array::from_fn(|corner| precise(&triangle[corner])));
        }
        let points: [[f64; 3]; 2] = std::array::from_fn(|end| precise(&case["line"][end]));
        let found = spans(&occluders, points);
        let axis = usize::from(points[0][0] == points[1][0]);
        for (hidden, kind) in [(false, "visible"), (true, "hidden")] {
            let actual: Vec<_> = found.iter().filter(|span| span.1 == hidden).map(|span| span.0.map(|point| (f64::from(point[axis]) - points[0][axis]) / (points[1][axis] - points[0][axis]))).collect();
            let expected = case[kind].as_array().unwrap();
            assert_eq!(actual.len(), expected.len(), "{} {kind} {found:?}", case["id"]);
            for (actual, expected) in actual.iter().zip(expected) {
                for end in 0..2 {
                    assert!((actual[end] - expected[end].as_f64().unwrap()).abs() < 1e-5, "{} {kind} {actual:?}", case["id"]);
                }
            }
        }
    }
}

/// 🎲️ The deterministic scene of the shared fixture, with faces and lines inside and beyond the frame.
fn index_scene(case: &serde_json::Value) -> (Vec<Precise>, Vec<[[f64; 3]; 2]>) {
    let mut state = case["seed"].as_u64().unwrap();
    let mut random = move || {
        state = state * 48_271 % 2_147_483_647;
        state as f64 / 2_147_483_647.0
    };
    let triangles = (0..case["triangles"].as_u64().unwrap())
        .map(|index| {
            let size = if index % 10 == 0 { 60.0 } else { 6.0 };
            let center = [random() * 140.0 - 70.0, random() * 100.0 - 50.0, random()];
            std::array::from_fn(|_| [center[0] + (random() - 0.5) * size, center[1] + (random() - 0.5) * size, center[2] + (random() - 0.5) * 0.1])
        })
        .collect();
    let lines = (0..case["lines"].as_u64().unwrap())
        .map(|index| {
            let from = [random() * 140.0 - 70.0, random() * 100.0 - 50.0, random()];
            let to = match index % 5 {
                0 => [from[0], random() * 100.0 - 50.0, random()],
                1 => [random() * 140.0 - 70.0, from[1], random()],
                2 => [random() * 140.0 - 70.0, random() * 100.0 - 50.0, random()],
                _ => [from[0] + (random() - 0.5) * 10.0, from[1] + (random() - 0.5) * 10.0, random()],
            };
            [from, to]
        })
        .collect();
    (triangles, lines)
}

#[test]
fn screen_grid_matches_an_index_that_barely_partitions() {
    let fixture = fixture();
    let case = &fixture["indexScene"];
    let (triangles, lines) = index_scene(case);
    let mut fine = Occluders::new((case["width"].as_u64().unwrap() as u32, case["height"].as_u64().unwrap() as u32));
    let mut coarse = Occluders::new((1, 1));
    for triangle in &triangles {
        fine.insert_precise(*triangle);
    }
    for triangle in triangles.iter().rev() {
        coarse.insert_precise(*triangle);
    }
    let mut hidden = 0;
    for line in lines {
        let found = spans(&fine, line);
        hidden += found.iter().filter(|span| span.1).count();
        assert_eq!(found, spans(&coarse, line), "{line:?}");
    }
    assert!(hidden > 100, "{hidden}");
}
