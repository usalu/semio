use super::*;

fn document() -> Wfc3dSnapshot {
    crate::examples::two_room_corridor::snapshot()
}

fn ids(records: &[Value]) -> Vec<String> {
    records.iter().map(|record| record["id"].as_str().unwrap().to_string()).collect()
}

fn open_marks(document: &Wfc3dSnapshot) -> PreviewMarks {
    PreviewMarks { counts: document.slots.iter().map(|slot| (slot.id.clone(), document.tiles.len() as u32)).collect(), ..PreviewMarks::default() }
}

fn label(annotation: &World3dAnnotation) -> (String, String) {
    match annotation {
        World3dAnnotation::Leader(leader) => (leader.id.clone(), leader.text.en.clone()),
        World3dAnnotation::Marker(marker) => (marker.id.clone(), marker.text.en.clone()),
        other => panic!("unexpected annotation {other:?}"),
    }
}

#[test]
fn the_committed_directions_are_reached_from_the_bar_axis() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🧭️rotation.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let direction: [f64; 3] = serde_json::from_value(case["direction"].clone()).unwrap();
        let turned = rotate(rotation_to(direction), [1.0, 0.0, 0.0]);
        for axis in 0..3 {
            assert!((turned[axis] - direction[axis]).abs() < law["tolerance"].as_f64().unwrap(), "{case}: {turned:?}");
        }
    }
}

#[test]
fn an_open_slot_is_a_frame_and_a_core_that_shrinks_with_its_count() {
    let document = document();
    let mut marks = open_marks(&document);
    let slot = document.slots[0].id.clone();
    let core = |marks: &PreviewMarks| records(&document, marks, &[], PreviewView::default()).into_iter().find(|record| record["id"] == slot.as_str()).unwrap();
    let wide = core(&marks);
    marks.counts.insert(slot.clone(), 1);
    let narrow = core(&marks);
    assert_eq!(wide["meshId"], CORE_MESH);
    assert!(wide["scale"][0].as_f64() > narrow["scale"][0].as_f64());
    let all = records(&document, &marks, &[], PreviewView::default());
    assert!(ids(&all).contains(&format!("{slot}#frame")));
    assert!(all.iter().all(|record| record["interactionId"].as_str().is_some_and(|target| target.starts_with("slot:") || target.starts_with("edge:"))));
}

#[test]
fn every_edge_is_a_pickable_bar_and_the_wave_thickens_it() {
    let document = document();
    let mut marks = open_marks(&document);
    let bars = |marks: &PreviewMarks| records(&document, marks, &[], PreviewView::default()).into_iter().filter(|record| record["meshId"] == EDGE_MESH).collect::<Vec<_>>();
    let calm = bars(&marks);
    assert_eq!(calm.len(), document.edges.len());
    assert!(calm.iter().all(|bar| bar["interactionGranularityId"] == "edge"));
    marks.wave.insert(document.edges[0].from_slot_id.clone());
    assert!(bars(&marks)[0]["scale"][1].as_f64() > calm[0]["scale"][1].as_f64());
}

#[test]
fn every_search_mark_has_its_own_shape_and_words() {
    let document = document();
    let mut marks = open_marks(&document);
    let [first, second, third] = [0, 1, 2].map(|index| document.slots[index].id.clone());
    marks.conflict = Some(first.clone());
    marks.counts.insert(first.clone(), 0);
    marks.active = Some(second.clone());
    marks.undone.insert(third.clone());
    let labels: BTreeMap<String, String> = annotations(&document, &marks, &[], PreviewView::default()).iter().map(label).collect();
    assert_eq!(labels[&format!("count:{first}")], "✕ 0");
    assert_eq!(labels[&format!("count:{second}")], format!("▶ {}", document.tiles.len()));
    assert_eq!(labels[&format!("count:{third}")], format!("↶ {}", document.tiles.len()));
    for id in [format!("conflict:{first}"), format!("active:{second}"), format!("undone:{third}")] {
        assert!(labels.contains_key(&id), "{id}");
    }
}

#[test]
fn a_selected_slot_is_named_on_the_surface() {
    let document = document();
    let marks = open_marks(&document);
    let slot = document.slots[0].id.clone();
    let labels = |marks: &PreviewMarks| -> BTreeMap<String, String> { annotations(&document, marks, &[slot_target(&slot)], PreviewView::default()).iter().map(label).collect() };
    assert_eq!(labels(&marks)[&format!("count:{slot}")], format!("{slot} · {}", document.tiles.len()));
    let mut decided = marks.clone();
    decided.counts.remove(&slot);
    decided.shown.insert(slot.clone(), document.tiles[0].id.clone());
    assert_eq!(labels(&decided)[&format!("count:{slot}")], slot);
}

#[test]
fn a_rewound_contradiction_names_the_candidates_possible_again() {
    let document = document();
    let mut marks = open_marks(&document);
    let slot = document.slots[0].id.clone();
    marks.conflict = Some(slot.clone());
    let said: BTreeMap<String, String> = annotations(&document, &marks, &[], PreviewView::default()).iter().map(label).collect();
    assert_eq!(said[&format!("count:{slot}")], format!("✕ ↶ {}", document.tiles.len()));
    assert_eq!(said[&format!("conflict:{slot}")], format!("Contradicted, taken back · {} possible again", document.tiles.len()));
    marks.counts.insert(slot.clone(), 0);
    let said: BTreeMap<String, String> = annotations(&document, &marks, &[], PreviewView::default()).iter().map(label).collect();
    assert_eq!(said[&format!("count:{slot}")], "✕ 0");
    assert_eq!(said[&format!("conflict:{slot}")], "Contradiction: no candidate left");
}

#[test]
fn a_view_on_the_selection_ghosts_or_drops_what_is_farther_away() {
    let document = document();
    let marks = open_marks(&document);
    let end = "room-a".to_string();
    let selected = vec![slot_target(&end)];
    let near = neighbourhood::within(&document, &BTreeSet::from([end]), Some(1));
    assert!(near.len() < document.slots.len(), "the fixture needs a slot beyond the first ring");
    let slots = |view: PreviewView| records(&document, &marks, &selected, view).into_iter().filter(|record| record["meshId"] == FRAME_MESH).collect::<Vec<_>>();
    let ghosted = slots(PreviewView { mode: ViewMode::Ghost, depth: 1 });
    assert_eq!(ghosted.len(), document.slots.len());
    assert_eq!(ghosted.iter().filter(|record| record["disabled"] != true).count(), near.len());
    assert_eq!(slots(PreviewView { mode: ViewMode::Isolate, depth: 1 }).len(), near.len());
    assert_eq!(records(&document, &marks, &[], PreviewView { mode: ViewMode::Isolate, depth: 1 }).len(), records(&document, &marks, &[], PreviewView::default()).len(), "no selection shows everything");
}

#[test]
fn an_unsolved_document_counts_only_the_consistent_candidates() {
    let mut document = document();
    let pinned = document.tiles[0].id.clone();
    document.slots[0].pinned_tile_id = Some(pinned.clone());
    let marks = PreviewMarks::from_transient(&document, &Wfc3dTransient::default());
    assert_eq!(marks.shown.get(&document.slots[0].id), Some(&pinned));
    assert_eq!(marks.shown.len() + marks.counts.len(), document.slots.len());
    assert!(marks.counts.values().all(|count| *count as usize <= document.tiles.len() && *count != 1));
}

#[test]
fn the_catalogue_adds_the_three_editor_meshes() {
    let meshes: Vec<Value> = serde_json::from_str(&meshes_json(&document())).unwrap();
    for id in [FRAME_MESH, CORE_MESH, EDGE_MESH] {
        assert!(meshes.iter().any(|mesh| mesh["id"] == id), "{id}");
    }
}

/// 📌️ A pinned slot whose tile is not drawn, as in a contradiction, never counts the whole catalogue as open.
#[test]
fn a_pinned_slot_without_a_tile_counts_one_candidate() {
    let mut document = crate::examples::two_room_corridor::snapshot();
    document.slots[0].pinned_tile_id = Some(document.tiles[0].id.clone());
    let marks = PreviewMarks::default();
    assert_eq!(marks.open_count(&document.slots[0], document.tiles.len()), 1);
    assert_eq!(marks.open_count(&document.slots[1], document.tiles.len()), document.tiles.len() as u32);
}
