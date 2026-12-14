//! 🧪️ Clipboard selection and reference laws over the shared neutral fixture.
use semio_s_artifact_layout_layout_clipboard_core::*;
use semio_s_artifact_layout_layout_model::Frame;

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
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<SelectionScan>() + std::mem::size_of::<Option<SelectionStep>>(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let budget = StepBudget::from_duration(fixture["scanFuel"].as_u64().unwrap(), 0, 100, grant).unwrap();
    let mut cx = StepContext::new(allocate_operation_id(), Generation(1), budget, root_cancel_token(), now, &mut sequence, &mut progress);
    assert!(matches!(scan.step_funded(&document.pages[0], &ids, &mut cx).unwrap(), Some(SelectionStep::Progress)));
    assert!(scan.step_funded(&document.pages[0], &ids, &mut cx).unwrap().is_none());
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
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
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
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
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
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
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
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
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
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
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

