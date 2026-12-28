//! 🧪️ Outline mapping and stroke-distance picking against the shared cases.

use super::*;
use serde_json::Value;

fn array<const N: usize>(value: &Value) -> [f64; N] {
    std::array::from_fn(|at| value[at].as_f64().unwrap())
}

fn segments(value: &Value) -> Vec<PathSegment> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|segment| match segment["kind"].as_str().unwrap() {
            "move" => PathSegment::Move { to: array(&segment["to"]) },
            "line" => PathSegment::Line { to: array(&segment["to"]) },
            "cubic" => PathSegment::Cubic { ctrl1: array(&segment["ctrl1"]), ctrl2: array(&segment["ctrl2"]), to: array(&segment["to"]) },
            _ => PathSegment::Close,
        })
        .collect()
}

#[test]
fn outlines_and_picks_match_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let nodes: Vec<OutlineNode> = fixture["sources"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|row| {
            let path = segments(&row["segments"]);
            let image = (!row["image"].is_null()).then(|| array(&row["image"]));
            outline_node(&OutlineSource { id: row["id"].as_str().unwrap(), transform: array(&row["transform"]), segments: &path, image, visible: row["visible"].as_bool().unwrap() })
        })
        .collect();
    assert_eq!(nodes.iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), fixture["shown"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>());
    assert_eq!(image_outline(array(&fixture["image"]["size"])), segments(&fixture["image"]["segments"]));
    assert_eq!(OUTLINE_WIDTH_PX, fixture["width"].as_f64().unwrap());
    for row in fixture["picks"].as_array().unwrap() {
        for grant in [1, 7, 100_000] {
            let mut job = OutlinePick::new(array(&row["point"]), row["tolerance"].as_f64().unwrap(), nodes.len());
            let mut turns = 0;
            while !job.advance(&nodes, grant) {
                turns += 1;
                assert!(turns < 10_000);
            }
            assert_eq!(job.found().map(|at| nodes[at].id.as_str()), row["hit"].as_str(), "{row}");
        }
    }
    for row in fixture["picks"].as_array().unwrap() {
        let topmost = nodes.iter().rev().find(|node| {
            let mut probe = OutlineProbe::point(array(&row["point"]), row["tolerance"].as_f64().unwrap(), node.transform);
            loop {
                if let Some(answer) = probe.advance(node.transform, &node.segments) {
                    break answer;
                }
            }
        });
        assert_eq!(topmost.map(|node| node.id.as_str()), row["hit"].as_str(), "{row}");
    }
    for row in fixture["regions"].as_array().unwrap() {
        let polygon: Vec<[f64; 2]> = row["polygon"].as_array().unwrap().iter().map(array).collect();
        let hits: Vec<&str> = nodes
            .iter()
            .filter(|node| {
                let mut probe = OutlineProbe::polygon(polygon.clone());
                loop {
                    if let Some(answer) = probe.advance(node.transform, &node.segments) {
                        break answer;
                    }
                }
            })
            .map(|node| node.id.as_str())
            .collect();
        assert_eq!(hits, row["hits"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>(), "{row}");
    }
}
