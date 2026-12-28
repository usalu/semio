//! 🚧️ A new change past a limit is refused in words before it is published; replay, two writers, loading and shrinking are not.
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

fn refused(document: &DrawingSnapshot, mutations: &[DrawingMutation]) -> Option<(String, String)> {
    admit_growth(document, mutations).err().map(|fault| (fault.param("count").expect("count").to_string(), fault.param("limit").expect("limit").to_string()))
}

fn roots(count: usize) -> DrawingSnapshot {
    document(&serde_json::json!({ "roots": count, "groups": 0, "children": 0, "assets": 0, "segments": 0 }))
}

fn created(name: &str, count: usize) -> Vec<DrawingMutation> {
    (0..count).map(|at| create_layer(None, None, leaf(&format!("{name}{at}")))).collect()
}

fn replayed(base: &DrawingSnapshot, history: &[DrawingMutation]) -> DrawingSnapshot {
    history.iter().fold(base.clone(), |document, mutation| {
        let outcome = <DrawingMutation as protocol::ColdMutation<DrawingSnapshot>>::diff(mutation, &document);
        protocol::apply_diff_cold(outcome.diff(), &document).expect("a recorded mutation applies")
    })
}

#[test]
fn creations_are_refused_at_the_fixture_counts() {
    let mut witnessed = 0;
    for row in fixture()["cases"].as_array().expect("cases") {
        let (edit, name) = (&row["edit"], row["name"].as_str().expect("name"));
        if count(&edit["insert"]) == 0 || count(&edit["remove"]) != 0 {
            continue;
        }
        let expected = row["refusal"]["count"].as_u64().map(|total| (total.to_string(), row["refusal"]["limit"].to_string()));
        assert_eq!(refused(&document(&row["document"]), &created("n", count(&edit["insert"]))), expected, "{name}");
        witnessed += 1;
    }
    assert!(witnessed >= 3);
}

#[test]
fn copies_count_what_they_nest_and_a_replacement_that_does_not_grow_passes() {
    let base = document(&serde_json::json!({ "roots": 1, "groups": 1, "children": 1021, "assets": 0, "segments": 0 }));
    assert_eq!(refused(&base, &[duplicate_layer("g0".to_string().into(), Default::default(), "".into())]).map(|(_, limit)| limit), Some("1024".to_string()));
    let mut replacement = vec![delete_layer("r0".to_string().into())];
    replacement.extend(created("n", 1));
    assert_eq!(refused(&roots(1025), &replacement), None);
    assert_eq!(refused(&roots(1025), &[delete_layer("r0".to_string().into())]), None);
}

#[test]
fn two_copies_past_the_limit_together_replay_load_and_shrink() {
    let history = fixture()["history"].clone();
    let base = roots(count(&history["base"]));
    let first = created("a", count(&history["copies"][0]));
    let second = created("b", count(&history["copies"][1]));
    assert_eq!((refused(&base, &first), refused(&base, &second)), (None, None));
    let all: Vec<DrawingMutation> = first.iter().chain(&second).cloned().collect();
    let one = replayed(&base, &all);
    let other = replayed(&replayed(&base, &first), &second);
    assert!(one == other, "both copies replay one history to one drawing");
    assert_eq!(DrawingSize::of(&one).layers, count(&history["layers"]));
    let loaded: DrawingSnapshot = serde_json::from_value(serde_json::to_value(&one).expect("written")).expect("a drawing past the limit loads");
    assert!(loaded == one);
    assert_eq!(refused(&loaded, &created("late", count(&history["refused"]["create"]))).map(|(total, _)| total), Some(history["refused"]["count"].to_string()));
    let removed: Vec<DrawingMutation> = (0..count(&history["removed"])).map(|at| delete_layer(format!("r{at}").into())).collect();
    assert_eq!(refused(&loaded, &removed), None);
    assert_eq!(DrawingSize::of(&replayed(&loaded, &removed)).layers, count(&history["shrunk"]));
}
