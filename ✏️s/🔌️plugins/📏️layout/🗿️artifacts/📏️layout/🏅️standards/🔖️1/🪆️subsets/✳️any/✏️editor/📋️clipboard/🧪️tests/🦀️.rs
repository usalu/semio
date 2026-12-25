//! 🧪️ Layout Clipboard laws over the shared neutral fixture.
use super::*;
use semio_s_artifact_layout_layout_editor_commands::config::LayoutConfig;

fn operation(document: &str, seed: &str) -> AppOperationContext {
    AppOperationContext {
        app_instance_id: 1,
        parent_document_id: document.into(),
        operation_id: 1,
        generation: 1,
        canonical_base_revision: [0; 32],
        retained: Default::default(),
        authoring_seed: seed.into(),
    }
}

#[test]
fn copied_frames_keep_content_and_paste_with_fresh_identities() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let ids = fixture["sourceFrames"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let fragment = copy(&document, "page-1", &ids).expect("copy selected frames");
    let packet = decode(&fragment).expect("decode self-contained selection");
    assert_eq!(packet.frames.iter().map(|frame| frame.kind_str()).collect::<Vec<_>>(), ["image", "rect"]);
    assert_eq!(packet.links[0].path, fixture["expectedLink"].as_str().unwrap());
    let contract = &fixture["pasteIdentity"];
    let mut previous = Vec::new();
    for row in contract["rows"].as_array().unwrap() {
        let operation = operation(contract["document"].as_str().unwrap(), row["seed"].as_str().unwrap());
        let target = fixture["pastePage"].as_str().unwrap();
        let paste_ids = |snapshot| {
            let operations = paste(snapshot, target, &fragment, &Default::default(), &operation, None).unwrap();
            let frames = operations.iter().filter_map(|mutation| match mutation {
                LayoutMutation::CreateFrame(create) => Some(create.frame.id().to_owned()),
                _ => None,
            }).collect::<Vec<_>>();
            let link = operations.iter().find_map(|mutation| match mutation {
                LayoutMutation::CreateLink(create) => Some(create.link.id.clone()),
                _ => None,
            }).unwrap();
            (frames, link)
        };
        let (frames, link) = paste_ids(&document);
        assert_eq!(frames, row["frames"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>());
        assert_eq!(link, row["link"].as_str().unwrap());
        let mut unrelated = document.clone();
        unrelated.pages[0].frames.reverse();
        assert_eq!(paste_ids(&unrelated), (frames.clone(), link));
        assert!(frames.iter().all(|id| !previous.contains(id)));
        previous.extend(frames);
    }
    let operation = operation(contract["document"].as_str().unwrap(), contract["rows"][0]["seed"].as_str().unwrap());
    let operations = paste(&document, fixture["pastePage"].as_str().unwrap(), &fragment, &Default::default(), &operation, None).expect("paste");
    let frames: Vec<_> = operations.iter().filter_map(|operation| match operation { LayoutMutation::CreateFrame(create) => Some(&create.frame), _ => None }).collect();
    assert_eq!(frames.len(), fixture["expectedCount"].as_u64().unwrap() as usize);
    assert!(frames.iter().all(|frame| !ids.iter().any(|id| id == frame.id())));
    assert_eq!(frames.iter().map(|frame| frame.kind_str()).collect::<Vec<_>>(), ["image", "rect"]);
    use protocol::{ColdMutation as _, ColdMutationDiff as _};
    let mut result = document.clone();
    for operation in &operations { result = protocol::apply_diff_cold(operation.diff(&result).diff(), &result).expect("paste mutation applies"); }
    assert_eq!(result.pages[0].frames.len(), document.pages[0].frames.len() + 2);
    let image = result.pages[0].frames.iter().find(|frame| frame.id() == frames[0].id()).unwrap();
    let Frame::Image { link_id, .. } = image else { panic!("image frame") };
    assert_eq!(result.links.iter().find(|link| link.id == *link_id).unwrap().path, fixture["expectedLink"].as_str().unwrap());
}

#[test]
fn empty_and_invalid_fragments_are_refused() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    assert!(matches!(copy(&document, "page-1", &[]), Err(ClipboardError::EmptySelection)));
    let mut fragment = copy(&document, "page-1", &["frame-1".into()]).unwrap();
    fragment.dsl_text = "{}".into();
    assert!(decode(&fragment).is_err());
}

#[test]
fn copied_text_threads_and_styles_are_self_contained() {
    use protocol::{ColdMutation as _, ColdMutationDiff as _};
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut second = document.pages[0].frames.iter().find(|frame| frame.id() == "frame-text-1").unwrap().clone();
    let Frame::Text { id, .. } = &mut second else { panic!("text frame") };
    *id = "frame-text-2".into();
    let first = document.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-text-1").unwrap();
    let Frame::Text { thread_next, .. } = first else { panic!("text frame") };
    *thread_next = Some("frame-text-2".into());
    document.pages[0].frames.push(second);
    document.stories[0].style_runs.push(semio_s_artifact_layout_layout_model::TextStyleRun { start: 0, end: 5, paragraph_style_id: Some("paragraph.body".into()), character_style_id: None });
    let fragment = copy(&document, "page-1", &["frame-text-1".into(), "frame-text-2".into()]).unwrap();
    let operation = operation("layout-a", "clipboard:17");
    let operations = paste(&document, "page-1", &fragment, &Default::default(), &operation, None).unwrap();
    let mut result = document.clone();
    for operation in &operations { result = protocol::apply_diff_cold(operation.diff(&result).diff(), &result).expect("paste mutation applies"); }
    let first_id = operation.entity_id("frame", "paste-0").unwrap();
    let second_id = operation.entity_id("frame", "paste-1").unwrap();
    let first = result.pages[0].frames.iter().find(|frame| frame.id() == first_id).unwrap();
    let Frame::Text { story_id, thread_next, .. } = first else { panic!("pasted text") };
    assert_eq!(thread_next.as_deref(), Some(second_id.as_str()));
    assert_ne!(story_id, "story-1");
    let story = result.stories.iter().find(|story| story.id == *story_id).unwrap();
    assert_eq!(story.content, "Hello layout");
    assert!(story.style_runs[0].paragraph_style_id.as_deref().is_some_and(|id| id != "paragraph.body" && result.paragraph_styles.iter().any(|style| style.id == id)));
}

#[test]
fn placement_targets_the_invoking_page_and_requested_anchor() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.pages[1].layer_ids.push("target-layer".into());
    document.pages[1].layers.push(semio_s_artifact_layout_layout_model::Layer { id: "target-layer".into(), name: "Target".into(), visible: true, locked: false, object_ids: Vec::new() });
    let fragment = copy(&document, "page-1", &["frame-1".into()]).unwrap();
    let placement = PastePlacement { anchor: PasteAnchor::TopLeft, position: Some([100.0, 200.0, 0.0]) };
    let operations = paste(&document, "page-2", &fragment, &placement, &operation("layout-a", "clipboard:17"), None).unwrap();
    let create = operations.iter().find_map(|operation| match operation { LayoutMutation::CreateFrame(create) => Some(create), _ => None }).unwrap();
    assert_eq!(create.page_id, "page-2");
    assert_eq!((create.frame.bounds().x, create.frame.bounds().y), (100.0, 200.0));
    assert!(copy(&document, "page-2", &["frame-1".into()]).is_err());
}

#[test]
fn placement_matches_the_shared_geometry_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["geometry"].as_array().unwrap() {
        let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
        let frame = document.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-1").unwrap();
        let Frame::Rect { bounds, .. } = frame else { panic!("rectangle") };
        bounds.x = row["origin"][0].as_f64().unwrap();
        bounds.y = row["origin"][1].as_f64().unwrap();
        bounds.width = row["size"][0].as_f64().unwrap();
        bounds.height = row["size"][1].as_f64().unwrap();
        let fragment = copy(&document, "page-1", &["frame-1".into()]).unwrap();
        let anchor = match row["anchor"].as_str().unwrap() { "topLeft" => PasteAnchor::TopLeft, "middle" => PasteAnchor::Middle, "original" => PasteAnchor::Original, _ => panic!("unknown anchor") };
        let position = row["position"].as_array().map(|position| [position[0].as_f64().unwrap(), position[1].as_f64().unwrap(), 0.0]);
        let operations = paste(&document, "page-1", &fragment, &PastePlacement { anchor, position }, &operation("layout-a", "clipboard:17"), None).unwrap();
        let create = operations.iter().find_map(|operation| match operation { LayoutMutation::CreateFrame(create) => Some(create), _ => None }).unwrap();
        assert_eq!([create.frame.bounds().x, create.frame.bounds().y], [row["expected"][0].as_f64().unwrap(), row["expected"][1].as_f64().unwrap()]);
    }
}

#[test]
fn cut_fragment_and_removal_share_only_editable_frames() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let frame = document.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-1").unwrap();
    let Frame::Rect { locked, .. } = frame else { panic!("rectangle") };
    *locked = Some(true);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let selected = fixture["cutSelection"].as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let ids = editable_selection(&document, "page-1", &selected).unwrap();
    assert_eq!(ids, fixture["expectedCutIds"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>());
    let packet = decode(&copy(&document, "page-1", &ids).unwrap()).unwrap();
    assert_eq!(packet.frames.iter().map(Frame::id).collect::<Vec<_>>(), ["frame-image-1"]);
    assert!(matches!(editable_selection(&document, "page-1", &["frame-1".into()]), Err(ClipboardError::EmptySelection)));
}

#[test]
fn paste_to_empty_page_creates_one_editable_layer() {
    use protocol::{ColdMutation as _, ColdMutationDiff as _};
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let fragment = copy(&document, "page-1", &["frame-1".into()]).unwrap();
    let operations = paste(&document, "page-2", &fragment, &Default::default(), &operation("layout-a", "clipboard:17"), None).unwrap();
    let mut result = document.clone();
    for operation in &operations { result = protocol::apply_diff_cold(operation.diff(&result).diff(), &result).expect("paste mutation applies"); }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    assert_eq!(result.pages[1].layers.len(), 1);
    assert_eq!(result.pages[1].layers[0].id, fixture["emptyPageLayer"]["id"].as_str().unwrap());
    assert_eq!(result.pages[1].layers[0].name, fixture["emptyPageLayer"]["name"].as_str().unwrap());
    assert!(!result.pages[1].layers[0].locked);
    assert_eq!(result.pages[1].frames.len(), 1);
    assert_eq!(result.pages[1].frames[0].layer_id(), result.pages[1].layers[0].id);
}

#[test]
fn selection_scan_advances_one_frame_per_step() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let selected = ["frame-1", "frame-image-1"];
    let mut scan = SelectionScan::default();
    let mut hits = Vec::new();
    let mut turns = 0;
    loop {
        turns += 1;
        match scan.step(&document.pages[0], &selected) {
            SelectionStep::Progress => {},
            SelectionStep::Selected(index) => hits.push(index),
            SelectionStep::Complete => break,
        }
        assert!(turns < 32);
    }
    assert!(turns > document.pages[0].frames.len());
    assert_eq!(hits.iter().map(|index| document.pages[0].frames[*index].id()).collect::<Vec<_>>(), ["frame-image-1", "frame-1"]);
}

#[test]
fn selection_scan_obeys_one_unit_fuel() {
    use semio_framework_job::{allocate_operation_id, root_cancel_token, Generation, StepBudget, StepContext};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn now() -> Option<u64> { Some(0) }
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let ids = ["frame-image-1"];
    let mut scan = SelectionScan::default();
    let mut sequence = 0;
    let mut progress = RetainedCloneProgress::default();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<SelectionScan>() + std::mem::size_of::<Option<SelectionStep>>(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let budget = StepBudget::from_duration(fixture["scanFuel"].as_u64().unwrap(), 0, 100, grant).unwrap();
    let mut cx = StepContext::new(allocate_operation_id(), Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
    assert!(matches!(scan.step_funded(&document.pages[0], &ids, &mut cx).unwrap(), Some(SelectionStep::Progress)));
    assert!(scan.step_funded(&document.pages[0], &ids, &mut cx).unwrap().is_none());
}

#[test]
fn packet_encoder_yields_and_matches_existing_fragment() {
    use semio_framework_job::{allocate_operation_id, root_cancel_token, Generation, StepBudget, StepContext};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn now() -> Option<u64> { Some(0) }
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let fragment = copy(&document, "page-1", &["frame-image-1".into()]).unwrap();
    let mut encoder = PacketEncoder::new(decode(&fragment).unwrap());
    let grant = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    let operation = allocate_operation_id();
    let mut sequence = 0;
    let mut turns = 0;
    let encoded = loop {
        turns += 1;
        let mut progress = RetainedCloneProgress::default();
        let budget = StepBudget::from_duration(32, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        if let Some(output) = encoder.step(&mut cx).unwrap() { break output; }
        assert!(turns < 10000);
    };
    assert!(turns > 1);
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&encoded).unwrap(), serde_json::from_str::<serde_json::Value>(&fragment.dsl_text).unwrap());
    assert!(encoder.terminal_is_empty());
}

#[test]
fn packet_encoder_cancellation_closes_partial_ownership() {
    use semio_framework_job::{allocate_operation_id, root_cancel_token, Generation, StepBudget, StepContext};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn now() -> Option<u64> { Some(0) }
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let fragment = copy(&document, "page-1", &["frame-image-1".into()]).unwrap();
    let mut encoder = PacketEncoder::new(decode(&fragment).unwrap());
    let grant = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    let operation = allocate_operation_id();
    let mut sequence = 0;
    let mut progress = RetainedCloneProgress::default();
    let budget = StepBudget::from_duration(32, 0, 100, grant).unwrap();
    let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
    assert!(encoder.step(&mut cx).unwrap().is_none());
    drop(cx);
    encoder.begin_close();
    for _ in 0..10000 {
        if encoder.terminal_is_empty() { break; }
        let mut progress = RetainedCloneProgress::default();
        let budget = StepBudget::from_duration(32, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        encoder.close_step(&mut cx).unwrap();
    }
    assert!(encoder.terminal_is_empty());
}

#[test]
fn paste_accepts_valid_noncanonical_fragment_json() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut fragment = copy(&document, "page-1", &["frame-1".into()]).unwrap();
    let value: serde_json::Value = serde_json::from_str(&fragment.dsl_text).unwrap();
    fragment.dsl_text = serde_json::to_string_pretty(&value).unwrap();
    assert!(paste(&document, "page-1", &fragment, &Default::default(), &operation("layout-a", "clipboard:17"), None).is_ok());
}


#[test]
fn clipboard_requires_the_originating_window_authority() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    assert!(window_page(&document, None).is_err());
}

#[test]
fn page_scan_visits_one_page_at_a_time() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut scan = PageScan::default();
    assert!(matches!(scan.step(&document, "page-2"), PageStep::Progress));
    assert!(matches!(scan.step(&document, "page-2"), PageStep::Found(1)));
}

#[test]
fn layer_lock_scan_matches_layout_lock_policy() {
    use semio_s_artifact_layout_layout_model::{LayerLockScan, LayerLockStep};
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.pages[0].layers[0].locked = true;
    let page = &document.pages[0];
    let frame = page.frames.iter().find(|frame| frame.id() == "frame-1").unwrap();
    let mut scan = LayerLockScan::default();
    let result = loop { match scan.step(&document, page, frame.layer_id()) { LayerLockStep::Progress => {}, LayerLockStep::Locked => break true, LayerLockStep::Editable => break false } };
    assert!(result);
    assert!(semio_s_artifact_layout_layout_model::frame_edits_blocked(&document, page, frame));
}

#[test]
fn layer_lock_scan_visits_the_exact_parent_page() {
    use semio_s_artifact_layout_layout_model::{LayerLockScan, LayerLockStep};
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.parent_pages[0].layers[0].locked = true;
    let page = &document.pages[0];
    let mut scan = LayerLockScan::default();
    let result = loop { match scan.step(&document, page, "layer-parent") { LayerLockStep::Progress => {}, LayerLockStep::Locked => break true, LayerLockStep::Editable => break false } };
    assert!(result);
    assert!(semio_s_artifact_layout_layout_model::layer_locked(&document, page, "layer-parent"));
    assert!(!semio_s_artifact_layout_layout_model::layer_locked(&document, &document.pages[1], "layer-parent"));
}

#[test]
fn selection_order_sorts_original_indices_over_funded_turns() {
    use semio_framework_job::{allocate_operation_id, root_cancel_token, Generation, StepBudget, StepContext};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn now() -> Option<u64> { Some(0) }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let ids = fixture["cutSelection"].as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 256, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let operation = allocate_operation_id();
    let mut sequence = 0;
    let mut order = SelectionOrder::default();
    let mut turns = 0;
    loop {
        turns += 1;
        let mut progress = RetainedCloneProgress::default();
        let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        if order.step_funded(&ids, &mut cx).unwrap() == Some(true) { break; }
        assert!(turns < 1000);
    }
    assert!(turns > ids.len());
    assert_eq!(order.indices(), fixture["expectedSelectionOrder"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u16).collect::<Vec<_>>());
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut scan = SelectionScan::default();
    let mut matched = Vec::new();
    let mut scan_turns = 0;
    loop {
        scan_turns += 1;
        assert!(scan_turns < 1000);
        let mut progress = RetainedCloneProgress::default();
        let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        match scan.step_indexed_funded(&document.pages[0], &ids, &order, &mut cx).unwrap() {
            Some(SelectionStep::Selected(index)) => matched.push(document.pages[0].frames[index].id()),
            Some(SelectionStep::Complete) => break,
            _ => {},
        }
    }
    assert_eq!(matched, ["frame-image-1", "frame-1"]);
}

#[test]
fn funded_cut_plan_matches_the_shared_selection_policy() {
    use semio_framework_job::{allocate_operation_id, root_cancel_token, Generation, StepBudget, StepContext};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn now() -> Option<u64> { Some(0) }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let frame = document.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-1").unwrap();
    let Frame::Rect { locked, .. } = frame else { panic!("rectangle") };
    *locked = Some(true);
    let ids = fixture["cutSelection"].as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 256, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let operation = allocate_operation_id();
    let mut sequence = 0;
    let mut plan = SelectionPlan::new(true);
    for _ in 0..10000 {
        let mut progress = RetainedCloneProgress::default();
        let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        if plan.step(&document, "page-1", &ids, &mut cx).unwrap() { break; }
    }
    assert!(plan.complete);
    let actual = plan.selected().iter().map(|index| document.pages[plan.page.unwrap()].frames[*index].id()).collect::<Vec<_>>();
    let expected = fixture["expectedCutIds"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>();
    assert_eq!(actual, expected);

    let locked_ids = vec!["frame-1".to_owned()];
    let mut locked = SelectionPlan::new(true);
    for _ in 0..10000 {
        let mut progress = RetainedCloneProgress::default();
        let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        if locked.step(&document, "page-1", &locked_ids, &mut cx).unwrap() { break; }
    }
    assert!(locked.complete);
    assert!(locked.selected().is_empty());
}


#[test]
fn frame_reference_orders_find_original_dependencies() {
    use semio_framework_job::{allocate_operation_id, root_cancel_token, Generation, StepBudget, StepContext};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn now() -> Option<u64> { Some(0) }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let page = &document.pages[0];
    let selected = [0usize, 1, 2];
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 256, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let operation = allocate_operation_id();
    let mut sequence = 0;
    for (kind, fixture_key) in [(FrameReferenceKind::Story, "expectedStoryRefs"), (FrameReferenceKind::Link, "expectedImageRefs")] {
        let mut order = FrameReferenceOrder::new(kind);
        for _ in 0..10000 {
            let mut progress = RetainedCloneProgress::default();
            let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
            let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
            if order.step(page, &selected, &mut cx).unwrap() { break; }
        }
        assert!(order.complete);
        let expected = fixture[fixture_key].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(order.unique, expected.len());
        for id in &expected { assert!(order.contains(page, &selected, id).unwrap()); }
        assert!(!order.contains(page, &selected, "missing-reference").unwrap());
        let mut scan = ContentScan::default();
        let mut found = Vec::new();
        for _ in 0..10000 {
            let mut progress = RetainedCloneProgress::default();
            let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
            let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
            match scan.step(&document, page, &selected, &order, &mut cx).unwrap() {
                Some(ContentStep::Found(index)) => found.push(match kind { FrameReferenceKind::Story => document.stories[index].id.as_str(), FrameReferenceKind::Link => document.links[index].id.as_str() }),
                Some(ContentStep::Complete) => break,
                _ => {},
            }
        }
        assert_eq!(found, expected);
    }
}

#[test]
fn style_reference_index_deduplicates_and_preserves_document_order() {
    use semio_framework_job::{allocate_operation_id, root_cancel_token, Generation, StepBudget, StepContext};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn now() -> Option<u64> { Some(0) }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut alternative = document.paragraph_styles[0].clone();
    alternative.id = "paragraph.alt".into();
    document.paragraph_styles.push(alternative);
    for id in fixture["paragraphRefs"].as_array().unwrap() {
        document.stories[0].style_runs.push(semio_s_artifact_layout_layout_model::TextStyleRun { start: 0, end: 5, paragraph_style_id: Some(id.as_str().unwrap().into()), character_style_id: None });
    }
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 256, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let operation = allocate_operation_id();
    let mut sequence = 0;
    let mut index = StyleReferenceIndex::new(StyleReferenceKind::Paragraph);
    for run in 0..document.stories[0].style_runs.len() {
        let mut done = false;
        for _ in 0..10000 {
            let mut progress = RetainedCloneProgress::default();
            let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
            let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
            if index.step(&document, 0, run, &mut cx).unwrap() { done = true; break; }
        }
        assert!(done);
    }
    assert_eq!(index.count, fixture["expectedParagraphRefs"].as_array().unwrap().len());
    assert!(index.contains(&document, "paragraph.body").unwrap());
    assert!(index.contains(&document, "paragraph.alt").unwrap());
    assert!(!index.contains(&document, "not-present").unwrap());
    let mut scan = StyleScan::default();
    let mut found = Vec::new();
    for _ in 0..10000 {
        let mut progress = RetainedCloneProgress::default();
        let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        match scan.step(&document, &index, &mut cx).unwrap() { Some(ContentStep::Found(at)) => found.push(document.paragraph_styles[at].id.as_str()), Some(ContentStep::Complete) => break, _ => {} }
    }
    assert_eq!(found, fixture["expectedParagraphRefs"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>());
}

#[test]
fn clipboard_references_follow_selected_frames_and_deduplicate_styles() {
    use semio_framework_job::{allocate_operation_id, root_cancel_token, Generation, StepBudget, StepContext};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn now() -> Option<u64> { Some(0) }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut alternative = document.paragraph_styles[0].clone(); alternative.id = "paragraph.alt".into(); document.paragraph_styles.push(alternative);
    for id in fixture["paragraphRefs"].as_array().unwrap() { document.stories[0].style_runs.push(semio_s_artifact_layout_layout_model::TextStyleRun { start: 0, end: 5, paragraph_style_id: Some(id.as_str().unwrap().into()), character_style_id: None }); }
    let selected = [0usize, 1, 2];
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 256, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let operation = allocate_operation_id(); let mut sequence = 0;
    let mut refs = ClipboardReferences::new();
    for _ in 0..10000 {
        let mut progress = RetainedCloneProgress::default();
        let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        if refs.step(&document, &document.pages[0], &selected, &mut cx).unwrap() { break; }
    }
    assert!(refs.complete);
    assert_eq!(refs.stories.unique, 1);
    assert_eq!(refs.links.unique, 1);
    assert_eq!(refs.paragraph.count, fixture["expectedParagraphRefs"].as_array().unwrap().len());
    assert_eq!(refs.character.count, 0);
}

#[test]
fn copy_traversal_emits_original_rows_in_packet_order() {
    use semio_framework_job::{allocate_operation_id, root_cancel_token, Generation, StepBudget, StepContext};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn now() -> Option<u64> { Some(0) }
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let selected = [0usize, 1, 2];
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 256, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let operation = allocate_operation_id(); let mut sequence = 0;
    let mut refs = ClipboardReferences::new();
    for _ in 0..10000 {
        let mut progress = RetainedCloneProgress::default(); let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        if refs.step(&document, &document.pages[0], &selected, &mut cx).unwrap() { break; }
    }
    assert!(refs.complete);
    let mut traversal = CopyTraversal::default(); let mut rows = Vec::new(); let mut punctuation = Vec::new(); let mut done = false;
    for _ in 0..10000 {
        let mut progress = RetainedCloneProgress::default(); let budget = StepBudget::from_duration(1, 0, 100, grant).unwrap();
        let mut cx = StepContext::new(operation, Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
        match traversal.step(&document, &document.pages[0], &selected, &refs, &mut cx).unwrap() {
            Some(CopyItem::Row(row)) => rows.push(row), Some(CopyItem::Bytes(delimiter)) => punctuation.extend_from_slice(delimiter.bytes()), Some(CopyItem::Complete) => { done = true; break; }, None => {},
        }
    }
    assert!(done);
    assert_eq!(rows, [RowAddress::Frame(0), RowAddress::Frame(1), RowAddress::Frame(2), RowAddress::Story(0), RowAddress::Link(0)]);
    assert!(std::str::from_utf8(&punctuation).unwrap().starts_with("{\"schema\":\"layout.clipboard.v1\",\"frames\":["));
}

#[test]
fn borrowed_copy_packet_matches_the_existing_fragment_and_retires() {
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step, receive_original_retained_work};
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, retained_clone::RetainedCloneSource};
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    let stock = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.stories[0].content = "a💠λ".repeat(300);
    let ids = vec!["frame-text-1".into(), "frame-image-1".into(), "frame-1".into()];
    let expected = copy(&document, "page-1", &ids).unwrap();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(715), Generation(1), stock, default_now_us, u64::MAX, u64::MAX);
    let mut admission = RetainedCloneSource::<LayoutSnapshot>::admission_owned(document, ()); let mut source = None;
    for _ in 0..128 {
        if admission.terminal_is_empty() { break; }
        caller.turn(grant, |cx| {
            let granted = cx.retained_grant();
            if let Some((turn, work)) = cx.with_original_effect(granted, |_, effect| match admission.phase() { "projectionStart" => admission.project_owned(effect), "ready" => admission.take_output(&mut source, effect), _ => admission.advance(effect) })? { receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?; }
            Ok(())
        }).unwrap();
    }
    assert!(admission.terminal_is_empty()); let mut source = source.unwrap();
    let selected = [0usize, 1, 2]; let mut references = ClipboardReferences::new();
    for _ in 0..10000 {
        let borrowed = source.try_borrow().unwrap();
        if caller.turn(grant, |cx| references.step(borrowed.get(), &borrowed.get().pages[0], &selected, cx).map_err(Into::into)).unwrap() { break; }
    }
    assert!(references.complete);
    let mut packet = CopyPacket::default(); let mut output = None;
    for _ in 0..100000 {
        let borrowed = source.try_borrow().unwrap();
        if let Some(text) = caller.turn(grant, |cx| packet.step(borrowed, 0, &selected, &references, cx)).unwrap() { output = Some(text); break; }
    }
    let output = output.expect("packet must complete");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&output).unwrap(), serde_json::from_str::<serde_json::Value>(&expected.dsl_text).unwrap());
    packet.begin_close();
    for _ in 0..100000 { if packet.terminal_is_empty() { break; } caller.retirement_turn(grant, |cx| packet.close_step(cx)).unwrap(); }
    assert!(packet.terminal_is_empty());
    for _ in 0..100000 {
        if source.terminal_is_empty() { break; }
        caller.retirement_turn(grant, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, source.next_close_demand(body)?, |effect| source.close_step(body, effect))?; Ok(()) }).unwrap();
    }
    assert!(source.terminal_is_empty());
    let mut output = semio_framework_value::retirement::controlled::ControlledRetirement::retain(output);
    for _ in 0..100000 {
        if output.terminal_is_empty() { break; }
        caller.retirement_turn(grant, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, output.next_demand(body)?, |effect| output.step(body, effect))?; Ok(()) }).unwrap();
    }
    assert!(output.terminal_is_empty()); caller.retire(stock);
}

#[test]
fn borrowed_copy_packet_cancellation_retires_partial_row_and_buffer() {
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step, receive_original_retained_work};
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, retained_clone::RetainedCloneSource};
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    let stock = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.stories[0].content = "a💠λ".repeat(4096);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(716), Generation(1), stock, default_now_us, u64::MAX, u64::MAX);
    let mut admission = RetainedCloneSource::<LayoutSnapshot>::admission_owned(document, ()); let mut source = None;
    for _ in 0..128 {
        if admission.terminal_is_empty() { break; }
        caller.turn(grant, |cx| {
            let granted = cx.retained_grant();
            if let Some((turn, work)) = cx.with_original_effect(granted, |_, effect| match admission.phase() { "projectionStart" => admission.project_owned(effect), "ready" => admission.take_output(&mut source, effect), _ => admission.advance(effect) })? { receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?; }
            Ok(())
        }).unwrap();
    }
    assert!(admission.terminal_is_empty()); let mut source = source.unwrap();
    let selected = [0usize]; let mut references = ClipboardReferences::new();
    for _ in 0..10000 {
        let borrowed = source.try_borrow().unwrap();
        if caller.turn(grant, |cx| references.step(borrowed.get(), &borrowed.get().pages[0], &selected, cx).map_err(Into::into)).unwrap() { break; }
    }
    assert!(references.complete);
    let mut packet = CopyPacket::default(); let mut interrupted = false;
    for _ in 0..100000 {
        let borrowed = source.try_borrow().unwrap();
        assert!(caller.turn(grant, |cx| packet.step(borrowed, 0, &selected, &references, cx)).unwrap().is_none());
        if !packet.row.is_empty() && packet.state.as_ref().is_some_and(|state| state.scratch_len > 0) { interrupted = true; break; }
    }
    assert!(interrupted); packet.begin_close(); caller.cancel().cancel_now();
    for _ in 0..100000 { if packet.terminal_is_empty() { break; } caller.retirement_turn(grant, |cx| packet.close_step(cx)).unwrap(); }
    assert!(packet.terminal_is_empty());
    for _ in 0..100000 {
        if source.terminal_is_empty() { break; }
        caller.retirement_turn(grant, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, source.next_close_demand(body)?, |effect| source.close_step(body, effect))?; Ok(()) }).unwrap();
    }
    assert!(source.terminal_is_empty()); caller.retire(stock);
}

#[test]
fn copied_cards_keep_their_content_and_relink_their_file() {
    use semio_s_artifact_layout_layout_editor_commands::cards;
    use protocol::{ColdMutation as _, ColdMutationDiff as _};
    for card in cards::entries() {
        let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
        let mut source = cards::frame(card, "frame-card".into(), "layer-1".into(), 12.0, 14.0, Some(document.links[0].id.clone()));
        let Frame::Card { content, .. } = &mut source else { panic!("card frame") };
        *content = authored(card.descriptor);
        let expected = source.clone();
        document.pages[0].frames.push(source);
        let fragment = copy(&document, "page-1", &["frame-card".into()]).expect("copy card");
        let operations = paste(&document, "page-1", &fragment, &Default::default(), &operation("layout-a", "local:clock-17"), None).expect("paste card");
        let mut result = document.clone();
        for row in &operations { result = protocol::apply_diff_cold(row.diff(&result).diff(), &result).expect("paste mutation applies"); }
        let (Some(Frame::Card { card_kind, content, link_id: Some(link_id), .. }), Frame::Card { card_kind: kind, content: authored, .. }) = (result.pages[0].frames.last(), &expected) else { panic!("pasted card") };
        assert_eq!((card_kind, content), (kind, authored));
        assert_ne!(link_id, &document.links[0].id);
        assert!(result.links.iter().any(|link| link.id == *link_id));
    }
}

fn authored(descriptor: &semio_s_artifact_layout_layout_editor_commands::cards::CardDescriptor) -> String {
    use semio_s_artifact_layout_layout_editor_commands::cards::{CardContent, CardFieldKind, CardValue};
    descriptor.fields.iter().find_map(|field| match field.kind {
        CardFieldKind::Number { maximum, .. } => Some(CardContent::default().with(field.key, CardValue::Number(maximum)).canonical()),
        CardFieldKind::Flag => Some(CardContent::default().with(field.key, CardValue::Flag(true)).canonical()),
        CardFieldKind::Text { .. } => Some(CardContent::default().with(field.key, CardValue::Text("Kept".into())).canonical()),
        _ => None,
    }).unwrap_or_else(|| "{}".into())
}

#[test]
fn only_a_foreign_svg_text_reads_as_a_dropped_drawing() {
    let fragment = |schema: &str, text: &str| semio_plugin::kernel::ClipboardFragment { schema: schema.into(), media_type: media_type(), dsl_text: text.into(), pack_bytes: None, source_app: String::new(), label: String::new() };
    assert!(external_svg(&fragment("text.plain", "<?xml version=\"1.0\"?><svg/>")).is_some());
    assert!(external_svg(&fragment("text.plain", "a note about <svg")).is_none());
    assert!(external_svg(&fragment(SCHEMA, "<svg/>")).is_none());
}

#[test]
fn a_pasted_group_is_a_group_again_and_joins_the_entered_one() {
    use protocol::{ColdMutation as _, ColdMutationDiff as _};
    use semio_s_artifact_layout_layout_model::groups::holds_frame;
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let group = |id: &str, parent: Option<&str>, frames: &[&str]| semio_s_artifact_layout_layout_model::FrameGroup { id: id.into(), name: "Kept".into(), parent_id: parent.map(str::to_string), frame_ids: frames.iter().map(|id| id.to_string()).collect() };
    document.pages[0].groups = vec![group("inner", Some("outer"), &["frame-1", "frame-image-1"]), group("outer", None, &["frame-text-1"])];
    let fragment = copy(&document, "page-1", &["frame-1".into(), "frame-image-1".into()]).expect("copy the inner group");
    assert_eq!(decode(&fragment).expect("decode").groups.iter().map(|held| held.id.as_str()).collect::<Vec<_>>(), ["inner"]);
    for entered in [None, Some("outer")] {
        let operations = paste(&document, "page-1", &fragment, &Default::default(), &operation("layout-a", "clipboard:17"), entered).expect("paste");
        let copies: Vec<String> = operations.iter().filter_map(|mutation| match mutation { LayoutMutation::CreateFrame(create) => Some(create.frame.id().to_owned()), _ => None }).collect();
        assert_eq!(copies.len(), 2);
        let mut result = document.clone();
        for operation in &operations { result = protocol::apply_diff_cold(operation.diff(&result).diff(), &result).expect("paste mutation applies"); }
        let groups = &result.pages[0].groups;
        let pasted = groups.iter().find(|held| copies.iter().all(|id| held.frame_ids.contains(id))).expect("the copies are one group");
        assert_eq!((pasted.name.as_str(), pasted.parent_id.as_deref()), ("Kept", entered));
        assert_eq!(copies.iter().all(|id| holds_frame(groups, "outer", id)), entered.is_some());
    }
}
