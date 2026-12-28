//! 🚧️ The diff apply judges no limit, so replay and remote edits are accepted everywhere; the rule names what a new change passes.
use super::*;
use semio_s_artifact_draw_drawing_model::{create_drawing_group_layer, create_drawing_path_layer, identity::DrawingIdentity, limits::DrawingSize, DrawingImageAsset, DrawingLayerNode, PathSegment};

fn identity(name: &str) -> DrawingIdentity {
    DrawingIdentity::admit(name.to_string().into()).expect("identity")
}

fn line(segments: usize) -> semio_framework_value_persistent::list::PagedList<PathSegment, { usize::MAX }> {
    (0..segments).map(|at| if at == 0 { PathSegment::Move { to: [0.0, 0.0] } } else { PathSegment::Line { to: [at as f64, 0.0] } }).collect()
}

fn leaf(name: &str) -> DrawingLayerNode {
    create_drawing_path_layer(identity(name), "layer", line(0))
}

fn count(value: &serde_json::Value) -> usize {
    value.as_u64().expect("count") as usize
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../🚧️limits/🧫️fixtures/🔣️.json")).expect("limit fixture")
}

fn document(row: &serde_json::Value) -> DrawingSnapshot {
    let mut document = DrawingSnapshot::default();
    for at in 0..count(&row["roots"]) {
        let segments = if at == 0 { count(&row["segments"]) } else { 0 };
        document.layers.push(create_drawing_path_layer(identity(&format!("r{at}")), "layer", line(segments)));
    }
    for group in 0..count(&row["groups"]) {
        let mut node = create_drawing_group_layer(identity(&format!("g{group}")), "group");
        if let DrawingLayerNode::Group(body) = &mut node {
            for at in 0..count(&row["children"]) {
                body.children.push(leaf(&format!("g{group}c{at}")));
            }
        }
        document.layers.push(node);
    }
    for at in 0..count(&row["assets"]) {
        document.assets.insert(format!("a{at}").into(), semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(1,1,std::iter::once([0, 0, 0, 0]).collect::<Vec<_>>()).unwrap());
    }
    document
}

fn edit(row: &serde_json::Value) -> DrawingDiff {
    let (roots, groups, children) = (count(&row["document"]["roots"]), count(&row["document"]["groups"]), count(&row["document"]["children"]));
    let (insert, nest, remove, added) = (count(&row["edit"]["insert"]), count(&row["edit"]["nest"]), count(&row["edit"]["remove"]), count(&row["edit"]["assets"]));
    let grown = count(&row["edit"]["segments"]);
    if grown > 0 {
        return diff_set_path_geometry(&"r0", &line(count(&row["document"]["segments"]) + grown));
    }
    let mut layers = DrawingLayersDelta::default();
    layers.removed = (0..remove).map(|at| DrawingLayerRemoval { id: format!("r{at}"), parent_id: None, index: at }).collect();
    let end = roots + groups - remove;
    layers.inserted = (0..insert).map(|at| DrawingLayerInsertion { parent_id: None, index: end + at, layer: leaf(&format!("n{at}")) }).collect();
    layers.inserted.extend((0..nest).map(|at| DrawingLayerInsertion { parent_id: Some("g0".to_string()), index: children + at, layer: leaf(&format!("m{at}")) }));
    let entries: serde_json::Map<String, serde_json::Value> = (0..added).map(|at| (format!("new{at}"), serde_json::json!({ "width": 1, "height": 1, "samples": [[0, 0, 0, 0]] }))).collect();
    let mut diff: DrawingDiff = serde_json::from_value(serde_json::json!({ "assets": { "entries": entries } })).expect("asset delta");
    if added == 0 {
        diff.assets = None;
    }
    if layers.is_empty() && added == 0 {
        let first = if roots > 0 { "r0" } else { "g0" };
        layers.modified = vec![DrawingLayerModification { id: first.to_string(), patch: DrawingLayerPatch { name: Some("edited".to_string()), ..Default::default() } }];
    }
    diff.layers = (!layers.is_empty()).then_some(layers);
    diff
}

#[test]
fn every_fixture_edit_applies_and_the_rule_names_what_it_passes() {
    for row in fixture()["cases"].as_array().expect("cases") {
        let name = row["name"].as_str().expect("name");
        let base = document(&row["document"]);
        let mut next = base.clone();
        protocol::apply_diff_cold_into(&edit(row), &mut next).expect(name);
        let passed = DrawingSize::of(&base).excess(DrawingSize::of(&next)).map(|excess| (excess.code.to_string(), excess.count, excess.limit));
        let expected = row["refusal"]["code"].as_str().map(|code| (code.to_string(), count(&row["refusal"]["count"]), count(&row["refusal"]["limit"])));
        assert_eq!(passed, expected, "{name}");
    }
}
