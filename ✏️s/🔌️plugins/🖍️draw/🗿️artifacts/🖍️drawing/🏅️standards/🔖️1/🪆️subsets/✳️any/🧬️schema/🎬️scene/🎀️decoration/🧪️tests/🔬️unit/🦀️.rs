use super::{arrowheads, decorated_outline, preview_decoration, DocumentDecorationJob, Point, CEILING, DECORATION_PREVIEW_STEPS};
use crate::preparation::{DocumentSceneContent, DocumentSceneNode, DocumentScenePlan};
use semio_framework_2d::retirement::{BlockingTurns, EffectTurns};
use semio_framework_value_persistent::work::RetainedWorkLedger;
use semio_s_artifact_draw_drawing_model::{fill_rule::FillRule, PathSegment, StrokeStyle};

fn signed(ring: &[Point]) -> f64 {
    (0..ring.len()).map(|at| { let (a, b) = (ring[at], ring[(at + 1) % ring.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>() / 2.0
}

fn painted(rings: &[Vec<Point>], [x, y]: Point) -> bool {
    let mut winding = 0;
    for ring in rings {
        for at in 0..ring.len() {
            let (a, b) = (ring[at], ring[(at + 1) % ring.len()]);
            if (a[1] <= y) != (b[1] <= y) && x < a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                winding += if b[1] > a[1] { 1 } else { -1 };
            }
        }
    }
    winding != 0
}

#[test]
fn shared_decoration_vectors() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let segments: Vec<PathSegment> = serde_json::from_value(row["segments"].clone()).unwrap();
        let stroke: StrokeStyle = serde_json::from_value(row["stroke"].clone()).unwrap();
        let rings = decorated_outline(&segments, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &FillRule::Nonzero, &stroke).unwrap();
        if let Some(area) = row["area"].as_f64() {
            assert!((rings.iter().map(|ring| signed(ring)).sum::<f64>().abs() - area).abs() < 1e-6, "{}", row["name"]);
        }
        for (key, expected) in [("painted", true), ("clear", false)] {
            for point in serde_json::from_value::<Vec<Point>>(row[key].clone()).unwrap() {
                assert_eq!(painted(&rings, point), expected, "{} {point:?}", row["name"]);
            }
        }
    }
}

#[test]
fn a_decorated_plan_node_gains_one_outline_fill_under_the_same_identity() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let segments: Vec<PathSegment> = serde_json::from_value(row["segments"].clone()).unwrap();
        let stroke: StrokeStyle = serde_json::from_value(row["stroke"].clone()).unwrap();
        let decorated = stroke.decorated();
        let content = DocumentSceneContent::Path { segments, fill_rule: FillRule::Nonzero, fill: None, stroke: Some(stroke) };
        let node = DocumentSceneNode { source_path: vec![0], locked_ancestors: 0, id: "layer".into(), groups: Vec::new(), transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: 1.0, blend_mode: "normal".into(), visible: true, content };
        let mut turns = BlockingTurns::new(1_000_000_000);
        let mut job = DocumentDecorationJob::new(DocumentScenePlan { assets: Vec::new(), nodes: vec![node] });
        for _ in 0..100_000 {
            if turns.turn(CEILING, |effect| job.advance(1, &mut RetainedWorkLedger::new(effect.grant()), effect)).unwrap().unwrap().done {
                break;
            }
        }
        let (_retired, plan) = job.into_retirement();
        let nodes = plan.expect("completed decoration").nodes;
        assert_eq!(nodes.len(), if decorated { 2 } else { 1 }, "{}", row["name"]);
        assert!(nodes.iter().all(|node| node.id == "layer"));
        if decorated {
            assert!(matches!(&nodes[0].content, DocumentSceneContent::Path { stroke: None, .. }));
            assert!(matches!(&nodes[1].content, DocumentSceneContent::Path { stroke: None, fill: Some(_), segments, .. } if !segments.is_empty()));
        }
    }
}

#[test]
fn a_drag_preview_matches_the_resolved_decoration_and_falls_back_when_its_steps_run_out() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let segments: Vec<PathSegment> = serde_json::from_value(row["segments"].clone()).unwrap();
        let stroke: StrokeStyle = serde_json::from_value(row["stroke"].clone()).unwrap();
        let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
        let mut steps = DECORATION_PREVIEW_STEPS;
        let (centred, overlay) = preview_decoration(&segments, identity, &FillRule::Nonzero, &stroke, &mut steps).unwrap();
        assert_eq!(centred, stroke.align.is_none(), "{}", row["name"]);
        assert_eq!(overlay.is_empty(), stroke.align.is_none() && arrowheads(&segments, &stroke).is_empty(), "{}", row["name"]);
        let mut exhausted = 0;
        assert!(preview_decoration(&segments, identity, &FillRule::Nonzero, &stroke, &mut exhausted).unwrap().0);
    }
}
