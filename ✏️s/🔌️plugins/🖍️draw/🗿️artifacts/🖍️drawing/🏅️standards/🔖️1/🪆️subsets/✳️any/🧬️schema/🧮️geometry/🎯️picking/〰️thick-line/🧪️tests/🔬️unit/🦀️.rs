//! 🔬️ The thick line against the shared cases and against tiny-skia, an independent stroker and rasterizer.

use super::*;
use semio_framework_test_fixtures::fixture_text;

struct Case {
    name: String,
    points: Vec<Point>,
    row: serde_json::Value,
}

impl Case {
    fn line(&self) -> ThickLine<'_> {
        ThickLine {
            points: &self.points,
            closed: self.row["closed"].as_bool().unwrap(),
            half: self.row["half"].as_f64().unwrap(),
            cap: match self.row["cap"].as_str().unwrap() {
                "butt" => StrokeGeometryCap::Butt,
                "round" => StrokeGeometryCap::Round,
                "square" => StrokeGeometryCap::Square,
                other => panic!("unknown cap {other}"),
            },
            join: match self.row["join"].as_str().unwrap() {
                "miter" => StrokeGeometryJoin::Miter,
                "round" => StrokeGeometryJoin::Round,
                "bevel" => StrokeGeometryJoin::Bevel,
                other => panic!("unknown join {other}"),
            },
            miter_limit: self.row["miterLimit"].as_f64().unwrap(),
        }
    }
}

fn point(value: &serde_json::Value) -> Point {
    [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()]
}

fn polygon(value: &serde_json::Value) -> Vec<Point> {
    value.as_array().unwrap().iter().map(point).collect()
}

fn cases() -> Vec<Case> {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../🧫️fixtures/🔣️.json")).unwrap();
    fixture["cases"].as_array().unwrap().iter().map(|row| Case { name: row["name"].as_str().unwrap().to_owned(), points: polygon(&row["points"]), row: row.clone() }).collect()
}

#[test]
fn the_shared_cases_hold() {
    for case in cases() {
        let line = case.line();
        for probe in case.row["probes"].as_array().unwrap() {
            assert_eq!(line.contains(point(&probe["point"]), 0.0), probe["inside"].as_bool().unwrap(), "{}: {probe}", case.name);
        }
        for rectangle in case.row["rectangles"].as_array().unwrap() {
            assert_eq!(line.meets_rectangle(point(&rectangle["min"]), point(&rectangle["max"])), rectangle["meets"].as_bool().unwrap(), "{}: {rectangle}", case.name);
        }
        for lasso in case.row["lassos"].as_array().unwrap() {
            assert_eq!(line.inside(&polygon(&lasso["polygon"])), lasso["inside"].as_bool().unwrap(), "{}: {lasso}", case.name);
        }
    }
}

/// 🖼️ Away from the edge by half a unit, a point is on the thick line exactly where tiny-skia paints the same stroke.
#[test]
fn the_region_is_what_tiny_skia_strokes() {
    const SCALE: f32 = 8.0;
    const FROM: f64 = -8.0;
    const SIDE: u32 = 224;
    let zigzag: Vec<Point> = (0..40).map(|at| [f64::from(at) * 0.45, 5.0 + 4.0 * (f64::from(at) / 3.0).sin()]).collect();
    let mut all = cases();
    let wavy = serde_json::json!({ "closed": false, "half": 1.5, "cap": "round", "join": "miter", "miterLimit": 4.0 });
    all.push(Case { name: "a wavy stroke".to_owned(), points: zigzag, row: wavy });
    for case in all.iter().filter(|case| case.points.iter().any(|p| *p != case.points[0])) {
        let line = case.line();
        let mut path = tiny_skia::PathBuilder::new();
        for (index, p) in line.points.iter().enumerate() {
            if index == 0 {
                path.move_to(p[0] as f32, p[1] as f32);
            } else {
                path.line_to(p[0] as f32, p[1] as f32);
            }
        }
        if line.closed {
            path.close();
        }
        let stroke = tiny_skia::Stroke {
            width: (line.half * 2.0) as f32,
            miter_limit: line.miter_limit as f32,
            line_cap: match line.cap { StrokeGeometryCap::Butt => tiny_skia::LineCap::Butt, StrokeGeometryCap::Round => tiny_skia::LineCap::Round, StrokeGeometryCap::Square => tiny_skia::LineCap::Square },
            line_join: match line.join { StrokeGeometryJoin::Miter => tiny_skia::LineJoin::Miter, StrokeGeometryJoin::Round => tiny_skia::LineJoin::Round, StrokeGeometryJoin::Bevel => tiny_skia::LineJoin::Bevel },
            dash: None,
        };
        let mut pixmap = tiny_skia::Pixmap::new(SIDE, SIDE).expect("a pixmap");
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(0, 0, 0, 255);
        paint.anti_alias = false;
        let shift = tiny_skia::Transform::from_row(SCALE, 0.0, 0.0, SCALE, -FROM as f32 * SCALE, -FROM as f32 * SCALE);
        pixmap.stroke_path(&path.finish().expect("a path"), &paint, &stroke, shift, None);
        let mut compared = 0;
        for y in (0..SIDE).step_by(3) {
            for x in (0..SIDE).step_by(3) {
                let p = [(f64::from(x) + 0.5) / f64::from(SCALE) + FROM, (f64::from(y) + 0.5) / f64::from(SCALE) + FROM];
                let around = [p, [p[0] - 0.5, p[1]], [p[0] + 0.5, p[1]], [p[0], p[1] - 0.5], [p[0], p[1] + 0.5]].map(|q| line.contains(q, 0.0));
                if around.iter().any(|&inside| inside != around[0]) {
                    continue;
                }
                compared += 1;
                assert_eq!(pixmap.pixel(x, y).unwrap().alpha() > 0, around[0], "{}: {p:?}", case.name);
            }
        }
        assert!(compared > 1_000, "{}: {compared} points compared", case.name);
    }
}
