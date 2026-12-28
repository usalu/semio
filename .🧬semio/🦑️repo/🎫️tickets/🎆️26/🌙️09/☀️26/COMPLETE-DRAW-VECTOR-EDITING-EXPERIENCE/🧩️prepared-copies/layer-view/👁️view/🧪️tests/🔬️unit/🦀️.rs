//! 👁️ The layer view and the paint-order cursor against the fixture, which d3-hierarchy orders a second time, and against the recursive walk.

use super::*;
use crate::identity::DrawingIdentity;
use crate::snapshot::DrawingSnapshot;
use crate::{create_layer_by_kind, flatten_drawing_layers, layer_id, mutate_drawing_layer};
use semio_framework_test_fixtures::fixture_text;
use serde_json::{json, Value};

fn fixture() -> Value {
    serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🌳️layer-view/🔣️.json")).unwrap()
}

fn row(step: DrawingLayerStep<'_>) -> Value {
    let view = step.view;
    json!({ "id": view.id().to_string_owner(), "kind": view.kind().tag(), "depth": step.depth, "index": step.index, "visible": view.visible(), "locked": view.locked(), "children": view.child_count() })
}

fn steps(layers: &SharedList<DrawingLayerNode>) -> impl Iterator<Item = DrawingLayerStep<'_>> {
    let mut cursor = DrawingLayerCursor::new();
    std::iter::from_fn(move || cursor.step(layers))
}

fn generated(count: usize, roots: usize, fanout: usize) -> SharedList<DrawingLayerNode> {
    let mut built: Vec<Option<DrawingLayerNode>> = (0..count).map(|_| None).collect();
    for at in (0..count).rev() {
        let first = roots + at * fanout;
        let kind = if first < count { "group" } else { ["shape:rect", "path", "text", "image", "boolean", "trace"][at % 6] };
        let mut layer = create_layer_by_kind(DrawingIdentity::admit(format!("layer-{at}").into()).unwrap(), kind);
        if let DrawingLayerNode::Group(group) = &mut layer {
            for child in first..count.min(first + fanout) {
                group.children.push(built[child].take().unwrap());
            }
        }
        built[at] = Some(layer);
    }
    built.into_iter().take(roots.min(count)).map(Option::unwrap).collect()
}

#[test]
fn every_kind_is_visited_in_paint_order_with_its_fields() {
    let fixture = fixture();
    let document: DrawingSnapshot = serde_json::from_value(fixture["document"].clone()).unwrap();
    let rows: Vec<Value> = steps(&document.layers).map(row).collect();
    assert_eq!(Value::Array(rows), fixture["rows"]);
    for (step, layer) in steps(&document.layers).zip(flatten_drawing_layers(&document.layers)) {
        let view = step.view;
        assert_eq!(view.id(), layer_id(layer));
        assert_eq!(view.name(), &crate::layer_base(layer).name);
        match view.content() {
            DrawingLayerContent::Path(segments) => {
                assert_eq!(segments.iter_from(0).collect::<Vec<_>>(), serde_json::from_value::<Vec<PathSegment>>(fixture["segments"].clone()).unwrap());
                assert_eq!(segments.iter_from(1).count(), segments.len() - 1);
                assert_eq!(segments.iter_from(segments.len() + 1).count(), 0);
            }
            DrawingLayerContent::Boolean { operation, operands } => {
                assert_eq!(operation.to_string_owner(), "union");
                assert_eq!(operands.len(), 2);
            }
            content => assert_eq!(content.kind(), view.kind()),
        }
        for index in 0..view.child_count() {
            assert!(view.child(index).is_some());
        }
        assert!(view.child(view.child_count()).is_none());
    }
}

#[test]
fn a_revision_changes_with_the_layer_and_its_ancestors_only() {
    let document: DrawingSnapshot = serde_json::from_value(fixture()["document"].clone()).unwrap();
    let before: Vec<(String, DrawingLayerRevision)> = steps(&document.layers).map(|step| (step.view.id().to_string_owner(), step.view.revision())).collect();
    let next = mutate_drawing_layer(&document, "circle", |layer| crate::layer_base_mut(layer).opacity = 0.25);
    let changed: Vec<&str> = steps(&next.layers).zip(&before).filter(|(step, (_, held))| step.view.revision() != *held).map(|(_, (id, _))| id.as_str()).collect();
    assert_eq!(json!(changed), fixture()["changedWhenCircleChanges"]);
    assert!(steps(&document.layers).zip(&before).all(|(step, (_, held))| step.view.revision() == *held));
}

#[test]
fn stepping_in_grants_equals_the_recursive_walk() {
    for case in fixture()["generated"].as_array().unwrap() {
        let count = |key: &str| case[key].as_u64().unwrap() as usize;
        let layers = generated(count("layers"), count("roots"), count("fanout"));
        let expected: Vec<String> = flatten_drawing_layers(&layers).into_iter().map(|layer| layer_id(layer).to_string_owner()).collect();
        let (mut cursor, mut seen, mut turns, mut deepest) = (DrawingLayerCursor::new(), Vec::new(), 0, 0);
        loop {
            let before = seen.len();
            for _ in 0..count("grant") {
                let Some(step) = cursor.step(&layers) else { break };
                deepest = deepest.max(step.depth);
                seen.push(step.view.id().to_string_owner());
            }
            if seen.len() == before {
                break;
            }
            turns += 1;
        }
        assert_eq!(seen, expected, "{}", case["name"]);
        let order = seen.iter().fold(0x811c_9dc5_u32, |hash, id| (hash ^ id["layer-".len()..].parse::<u32>().unwrap()).wrapping_mul(0x0100_0193));
        assert_eq!((seen.len(), turns, deepest, u64::from(order)), (count("layers"), count("turns"), count("deepest"), case["order"].as_u64().unwrap()), "{}", case["name"]);
    }
}
