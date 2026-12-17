// ⚡️ Hot path cost laws: the 2d board projection, kind catalogs and entity index derive once per immutable snapshot root, and fill checkpoints append instead of re-encode

//#region 🔖️ProjectionLaws
fn hot_path_play_snapshot() -> Puzzle2dPlaySnapshot {
    Puzzle2dPlaySnapshot::new(set_active_example::target(PUZZLE2D_PLAY_EXAMPLE_NAKAGIN_ID).clone())
}

fn hot_path_cloned_projection(snapshot: &Value) -> String {
    let mut board = snapshot.clone();
    if let Some(nodes) = board.get_mut("nodes").and_then(Value::as_array_mut) {
        for node in nodes.iter_mut().filter_map(Value::as_object_mut) {
            node.remove("anchor");
        }
    }
    if let Some(edges) = board.get_mut("edges").and_then(Value::as_array_mut) {
        for edge in edges.iter_mut().filter_map(Value::as_object_mut) {
            for field in ["gap", "shift", "rise", "rotation", "turn", "tilt", "x", "y"] {
                edge.remove(field);
            }
        }
    }
    board.to_string()
}

/// 🎲️ LAW: the by-reference projection is byte-identical to the clone-and-strip reference and to the serde_json rendering of it, for both shipped examples.
#[test]
fn by_reference_board_projection_matches_the_clone_and_strip_reference() {
    for id in [PUZZLE2D_PLAY_EXAMPLE_NAKAGIN_ID, PUZZLE2D_PLAY_EXAMPLE_CONCRETE_FOREST_ID] {
        let play = Puzzle2dPlaySnapshot::new(set_active_example::target(id).clone());
        let projected = crate::editor::puzzle2d::snapshot::puzzle2d_board_snapshot_json(play.value());
        assert_eq!(projected, hot_path_cloned_projection(play.value()), "{id} projection must equal the reference bytes");
        let third_party: serde_json::Value = serde_json::from_str(&projected).expect("projection is valid json");
        assert!(third_party["nodes"].as_array().expect("nodes").iter().all(|node| node.get("anchor").is_none()), "{id} nodes must not carry an anchor");
        assert!(third_party["edges"].as_array().expect("edges").iter().all(|edge| edge.get("gap").is_none() && edge.get("x").is_none()), "{id} edges must not carry placement members");
    }
}

/// 🧊️ LAW: scenes built from one immutable root share one projection, one kind-catalog derivation and one entity index; the second scene derives nothing.
#[test]
fn scenes_of_one_snapshot_root_share_projection_catalogs_and_index() {
    let play = hot_path_play_snapshot();
    assert!(!play.board_projection().is_projected() && !play.board_projection().catalogs_resolved(), "nothing is derived before the first read");
    let first = crate::editor::puzzle2d::snapshot::puzzle2d_scene_of(&play, Default::default(), "select", Default::default());
    let board = first.board_json().as_ptr();
    let catalogs = first.kind_catalogs_json().expect("nakagin resolves catalogs").as_ptr();
    let second = crate::editor::puzzle2d::snapshot::puzzle2d_scene_of(&play, Default::default(), "select", Default::default());
    assert!(second.projection.is_projected() && second.projection.catalogs_resolved(), "the second scene must find both derived");
    assert_eq!(second.board_json().as_ptr(), board, "an unchanged snapshot must project once");
    assert_eq!(second.kind_catalogs_json().expect("catalogs").as_ptr(), catalogs, "an unchanged snapshot must resolve its catalogs once");
    assert!(std::sync::Arc::ptr_eq(&first.board_snapshot, &second.board_snapshot), "a scene must borrow the root value, not clone it");
    let cloned = play.clone();
    assert!(cloned.board_projection().is_projected(), "a clone of an immutable root keeps the derived projection");
    assert!(std::ptr::eq(play.entity_index(), play.entity_index()), "the entity index is built once");
    assert!(std::ptr::eq(play.entity_index(), cloned.entity_index()), "a clone shares the entity index");
}

/// 🧹️ LAW: a root that changed in place forgets every derived form while an untouched clone keeps serving its own, so the board a scene paints is never the previous document's. The in-place `apply` calls it; `every_corpus_scenario_edits_its_leaves_in_history_and_overwrites_to_a_fresh_fold` pins the painted preview end to end.
#[test]
fn a_root_changed_in_place_forgets_its_derived_forms_and_leaves_clones_untouched() {
    let mut play = hot_path_play_snapshot();
    let first = crate::editor::puzzle2d::snapshot::puzzle2d_scene_of(&play, Default::default(), "select", Default::default());
    let board = first.board_json().as_ptr();
    let _ = play.entity_index();
    let kept = play.clone();
    play.forget_derived();
    assert!(!play.board_projection().is_projected() && !play.board_projection().catalogs_resolved(), "the changed root derives nothing yet");
    assert!(!std::ptr::eq(play.entity_index(), kept.entity_index()), "the changed root rebuilds its own index");
    assert!(kept.board_projection().is_projected(), "the clone keeps its derived projection");
    assert_eq!(crate::editor::puzzle2d::snapshot::puzzle2d_scene_of(&kept, Default::default(), "select", Default::default()).board_json().as_ptr(), board, "the clone still serves the projection it derived");
}

/// 🗂️ LAW: the indexed entity label equals the label the display-label rules give for every node, handle and edge id of Nakagin.
#[test]
fn indexed_entity_labels_match_the_display_label_rules() {
    let play = hot_path_play_snapshot();
    let snapshot = play.value();
    let index = play.entity_index();
    let resolve = |label: Option<LocalizedLabel>| label.map(|label| label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string());
    let mut checked = 0;
    for node in board_snapshot_nodes(snapshot) {
        let id = node.get("id").and_then(Value::as_str).expect("node id");
        let expected = crate::editor::puzzle2d::snapshot::puzzle2d_node_display_label(node, snapshot);
        let want = (expected != id).then_some(expected);
        assert_eq!(resolve(index.label(snapshot, &[], id)), want, "node {id}");
        assert_eq!(resolve(crate::editor::puzzle2d::snapshot::puzzle2d_entity_label(snapshot, &[], id)), want, "node {id} through the throwaway index");
        for handle in node.get("handles").and_then(Value::as_array).into_iter().flatten() {
            let handle_id = handle.get("id").and_then(Value::as_str).expect("handle id");
            let want = format!("{} \u{b7} {}", crate::editor::puzzle2d::snapshot::puzzle2d_node_display_label(node, snapshot), handle.get("handleKind").and_then(Value::as_str).unwrap_or(handle_id));
            assert_eq!(resolve(index.label(snapshot, &[PUZZLE2D_GRANULARITY_HANDLE.to_string()], handle_id)), Some(want), "handle {handle_id}");
            checked += 1;
        }
    }
    for edge in board_snapshot_edges(snapshot) {
        let id = edge.get("id").and_then(Value::as_str).expect("edge id");
        assert!(resolve(index.label(snapshot, &[PUZZLE2D_GRANULARITY_EDGE.to_string()], id)).is_some_and(|label| label.contains(" → ")), "edge {id} names its two endpoints");
        checked += 1;
    }
    assert!(checked > 0, "the fixture must exercise handles and edges");
    assert_eq!(index.label(snapshot, &[], "no-such-id"), None);
}
//#endregion 🔖️ProjectionLaws

//#region 🔖️CheckpointLaws
/// 📸️ LAW: a checkpoint framed around append-only placement bytes equals the full re-encode, byte for byte, at every prefix, and its decode returns the placements.
#[test]
fn append_only_checkpoint_bytes_equal_the_full_encode_at_every_prefix() {
    use fill_run::{FillRunCheckpoint, FillRunPlacementKey};
    let all: Vec<FillRunPlacementKey> = (0..64u64).map(|index| FillRunPlacementKey { key: index * 7 + 3, shape: if index % 5 == 0 { u32::MAX } else { (index % 3) as u32 } }).collect();
    let mut bytes = Vec::new();
    for (count, placement) in all.iter().enumerate() {
        FillRunCheckpoint::append_placement(&mut bytes, *placement);
        let header = [64, 100 + count as u64, 5, 9, 200];
        let framed = FillRunCheckpoint::encode_with_placement_bytes(header, &bytes);
        let reference = FillRunCheckpoint { requested: 64, tested: 100 + count as u64, collisions: 5, rejected: 9, next_key: 200, placements: all[..=count].to_vec() };
        assert_eq!(framed, reference.encode(), "prefix {count}");
        assert_eq!(FillRunCheckpoint::decode(&framed), Some(reference), "prefix {count} decodes");
        assert_eq!(bytes.len(), FillRunCheckpoint::PLACEMENT_BYTES * (count + 1), "appending costs exactly one placement of bytes");
    }
}

/// 🔢️ LAW: the redraw extent counts exactly the handles every node carries, via the one shared counter.
#[test]
fn redraw_board_extent_counts_the_handles_of_every_node() {
    let play = hot_path_play_snapshot();
    let expected = board_snapshot_nodes(play.value()).iter().map(|node| node.get("handles").and_then(Value::as_array).map_or(0, Vec::len)).sum::<usize>();
    assert_eq!(crate::editor::puzzle2d::retained::Puzzle2dRedrawHandlesWork::board_extent(&play), (board_snapshot_nodes(play.value()).len(), expected));
}
/// 🔢️ LAW: the root-cached handle count equals the per-node recount of the value view for both examples and is shared by clones; and the typed handle the force layout and the redraw edit equals the handle decoded from the value view, at every node and handle position.
#[test]
fn cached_handle_count_and_typed_handles_equal_the_value_view_references() {
    for id in [PUZZLE2D_PLAY_EXAMPLE_NAKAGIN_ID, PUZZLE2D_PLAY_EXAMPLE_CONCRETE_FOREST_ID] {
        let play = Puzzle2dPlaySnapshot::new(set_active_example::target(id).clone());
        let reference = board_snapshot_nodes(play.value()).iter().map(|node| node.get("handles").and_then(Value::as_array).map_or(0, Vec::len)).sum::<usize>();
        assert_eq!(play.handle_count(), reference, "{id} handle count");
        assert_eq!(play.clone().handle_count(), reference, "{id} clone handle count");
        let mut compared = 0;
        for (node_index, node) in board_snapshot_nodes(play.value()).iter().enumerate() {
            for (handle_index, handle) in node.get("handles").and_then(Value::as_array).into_iter().flatten().enumerate() {
                let decoded = <crate::standards::v1::subsets::any::schema::records::Puzzle2dHandle as semio_framework_value::FromValue>::from_value(semio_framework_value::ToValue::to_value(handle)).expect("handle decodes");
                assert_eq!(Some(&decoded), play.typed().nodes.get(node_index).and_then(|typed| typed.handles.get(handle_index)), "{id} node {node_index} handle {handle_index}");
                compared += 1;
            }
        }
        assert_eq!(compared, reference);
    }
    let mut play = hot_path_play_snapshot();
    let count = play.handle_count();
    play.forget_derived();
    assert_eq!(play.handle_count(), count, "a forgotten root recounts to the same total");
}

//#endregion 🔖️CheckpointLaws
