/// 🏷️ Fill label laws: the incremental label index equals the peer scan on a large synthetic peer set, stays equal across retractions, and the typed object conversions equal the value-tree detour they replaced.

fn label_law_peer(kind: Option<&str>, label: Option<&str>) -> semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dObject {
    semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dObject { representation_id: None, id: "peer".into(), anchor: Default::default(), label: label.map(str::to_string), object_kind: kind.map(str::to_string), origin: [0.0; 3], orientation: None, scale: None, mesh_url: None, vortices: Vec::new(), hidden: false, locked: false }
}

fn label_law_next(state: &mut u64, bound: u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*state >> 33) % bound
}

#[test]
fn label_index_equals_the_peer_scan_on_a_large_synthetic_peer_set() {
    let kinds = ["wall", "Floor Slab", "door", "roof", "pillar", "window", "stair"];
    let catalog = serde_catalog_snapshot(&[("wall", "Wall"), ("Floor Slab", "Floor Slab"), ("door", "Door")]);
    let mut index = semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dLabelIndex::new();
    let mut peers = Vec::new();
    let mut state = 7u64;
    for step in 0..20_000u32 {
        let kind = kinds[label_law_next(&mut state, kinds.len() as u64) as usize];
        if step < 64 || step % 97 == 0 {
            for probe in kinds.iter().chain(&["missing"]) {
                assert_eq!(index.next_label(&catalog, probe), semio_s_artifact_puzzle_3d_editor_snapshot::puzzle3d_next_object_label(&peers, &catalog, probe), "step {step} kind {probe}");
            }
        }
        let label = match label_law_next(&mut state, 6) {
            0 => None,
            1 => Some(String::new()),
            2 => Some(index.next_label(&catalog, kind)),
            3 => Some(format!("Custom {}", label_law_next(&mut state, 40))),
            4 => Some(format!("{kind} {}", label_law_next(&mut state, 400))),
            _ => Some(format!("Solo {kind}")),
        };
        index.push(kind, label.as_deref());
        peers.push(label_law_peer(Some(kind), label.as_deref()));
        if step % 11 == 0 {
            index.push("kindless", None);
            peers.push(label_law_peer(None, None));
        }
    }
}

#[test]
fn fill_labels_follow_appended_placements_through_retraction() {
    let catalog = serde_catalog_snapshot(&[("wall", "Wall")]);
    let engine = |id: usize, kind: Option<&str>| EngineSceneObject { id: format!("o{id}"), object_kind: kind.map(str::to_string), anchor: Default::default(), mesh_url: None, origin: [0.0; 3], orientation: None, scale: None, vortices: Vec::new() };
    let base: Vec<EngineSceneObject> = (0..50).map(|id| engine(id, Some(if id % 2 == 0 { "wall" } else { "door" }))).collect();
    let mut appended: Vec<EngineSceneObject> = Vec::new();
    let mut labels = FillLabels::new(catalog.clone());
    labels.index_base(&base);
    labels.index_base(&base);
    let mut state = 3u64;
    for step in 0..3_000usize {
        if label_law_next(&mut state, 4) == 0 {
            let keep = label_law_next(&mut state, appended.len() as u64 + 1) as usize;
            appended.truncate(keep);
        } else {
            appended.push(engine(1000 + step, Some(if label_law_next(&mut state, 2) == 0 { "wall" } else { "door" })));
        }
        labels.sync_appended(&appended);
        let peers: Vec<_> = base.iter().chain(&appended).map(|object| label_law_peer(object.object_kind.as_deref(), None)).collect();
        for kind in ["wall", "door", "roof"] {
            assert_eq!(labels.next(kind), semio_s_artifact_puzzle_3d_editor_snapshot::puzzle3d_next_object_label(&peers, &catalog, kind), "step {step} kind {kind}");
        }
    }
}

#[test]
fn typed_object_conversions_equal_the_value_tree_detour() {
    let value = |scale: Option<semio_framework_value::DslValue>| EngineSceneObject {
        id: "o".into(),
        object_kind: Some("wall".into()),
        anchor: Default::default(),
        mesh_url: Some("mesh://wall".into()),
        origin: [1.0, 2.0, 3.0],
        orientation: Some([0.0, 0.0, 0.0, 1.0]),
        scale,
        vortices: vec![VortexProps { id: "v0".into(), vortex_kind: Some("pipe".into()), position: [0.5, 0.0, 0.0], direction: Some([0.0, 1.0, 0.0]) }, VortexProps { id: "v1".into(), vortex_kind: None, position: [0.0; 3], direction: None }],
    };
    for scale in [None, Some(semio_framework_value::ToValue::to_value(&2.5f64)), Some(semio_framework_value::ToValue::to_value(&[1.0f64, 2.0, 3.0]))] {
        let object = value(scale);
        let detour: semio_s_artifact_puzzle_3d_model::Puzzle3dObject = semio_framework_value::FromValue::from_value(semio_framework_value::ToValue::to_value(&object)).expect("detour decodes");
        let document = fill_document_object(&object).expect("typed conversion");
        assert_eq!(document, detour);
        assert_eq!(fill_engine_object(&document), object);
    }
    assert!(fill_document_object(&value(Some(semio_framework_value::ToValue::to_value(&[1.0f64, 2.0])))).is_none());
}

fn serde_catalog_snapshot(rows: &[(&str, &str)]) -> semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dSceneSnapshot {
    let mut snapshot = semio_s_artifact_puzzle_3d_editor_snapshot::empty_scene_snapshot();
    let objects: Vec<semio_framework_value::DslValue> = rows
        .iter()
        .map(|(id, name)| {
            let mut row = std::collections::BTreeMap::new();
            row.insert("id".to_string(), semio_framework_value::ToValue::to_value(&id.to_string()));
            row.insert("name".to_string(), semio_framework_value::ToValue::to_value(&name.to_string()));
            semio_framework_value::ToValue::to_value(&row)
        })
        .collect();
    let mut catalogs = std::collections::BTreeMap::new();
    catalogs.insert("objects".to_string(), semio_framework_value::ToValue::to_value(&objects));
    snapshot.meta.kind_catalogs = Some(semio_framework_value::ToValue::to_value(&catalogs));
    snapshot
}
