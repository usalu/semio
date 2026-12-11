//! 🧪️ The original link receiver retains its own Pack source and pays for typed receiving and close.
use super::*;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkPoll};
use store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 64 << 20, maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 64 << 20, maximum_depth: 128 } }

#[test]
fn original_link_pack_retains_identity_and_receives_actual_typed_fields() {
    let expected: ImageLink = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let body = store::pack_rt::encode_document(&ImageLink::__dsl_spec(), &expected.__dsl_to_record(), &Default::default()).unwrap();
    let envelope = store::semio_format::SemioEnvelope::from_envelope_id("layout.original-link", store::semio_format::Component::Pack, 1).unwrap();
    let source = store::semio_format::wrap_binary(&envelope, &body);
    let foreign = source.clone();
    let mut observer = |_| true;
    let mut native = semio_framework_value::NativeDecodeControl::new(64 << 20, &mut observer);
    let (mut owner, _) = OriginalSnapshotRecordReceiving::<ImageLink>::admit(&source, "layout.original-link", protocol::PackLimits::default(), &native, grant()).unwrap().unwrap();
    assert!(owner.demands(&foreign, 4096).is_err());
    let mut wallet = AuthoringWallet::new(grant(), 1 << 30);
    for _ in 0..100_000 {
        if owner.is_ready() { break; }
        let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.step_local_poll(&source, &mut native, 4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    assert!(owner.is_ready());
    let mut output = None;
    owner.take_into(&mut output, grant()).unwrap();
    assert_eq!(output.as_ref(), Some(&expected));
    while !owner.terminal_is_empty() {
        let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.close_poll(4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::new(output.unwrap()).map_err(|(error, _)| error).unwrap();
    while !retirement.terminal_is_empty() {
        let (turn, _) = wallet.run_settled(grant(), 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
        turn.result.unwrap();
    }
}

#[test]
fn original_grid_pack_receives_its_real_scalar_shape() {
    let expected: GridSettings = serde_json::from_str(include_str!("🔣️grid.json")).unwrap();
    let body = store::pack_rt::encode_document(&GridSettings::__dsl_spec(), &expected.__dsl_to_record(), &Default::default()).unwrap();
    let envelope = store::semio_format::SemioEnvelope::from_envelope_id("layout.grid", store::semio_format::Component::Pack, 1).unwrap();
    let source = store::semio_format::wrap_binary(&envelope, &body);
    let mut observer = |_| true;
    let mut native = semio_framework_value::NativeDecodeControl::new(64 << 20, &mut observer);
    let (mut owner, _) = OriginalSnapshotRecordReceiving::<GridSettings>::admit(&source, "layout.grid", protocol::PackLimits::default(), &native, grant()).unwrap().unwrap();
    let mut wallet = AuthoringWallet::new(grant(), 1 << 30);
    for _ in 0..100_000 {
        if owner.is_ready() { break; }
        let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.step_local_poll(&source, &mut native, 4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    assert!(owner.is_ready());
    let mut output = None;
    owner.take_into(&mut output, grant()).unwrap();
    let actual = output.as_ref().unwrap();
    assert_eq!((actual.baseline_grid, actual.baseline_offset, actual.snap_to_baseline), (expected.baseline_grid, expected.baseline_offset, expected.snap_to_baseline));
    while !owner.terminal_is_empty() {
        let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.close_poll(4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::new(output.unwrap()).map_err(|(error, _)| error).unwrap();
    while !retirement.terminal_is_empty() {
        let (turn, _) = wallet.run_settled(grant(), 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
        turn.result.unwrap();
    }
}

#[test]
fn original_story_pack_receives_its_nested_style_table() {
    let expected: TextStory = serde_json::from_str(include_str!("🔣️story.json")).unwrap();
    let body = store::pack_rt::encode_document(&TextStory::__dsl_spec(), &expected.__dsl_to_record(), &Default::default()).unwrap();
    let envelope = store::semio_format::SemioEnvelope::from_envelope_id("layout.story", store::semio_format::Component::Pack, 1).unwrap();
    let source = store::semio_format::wrap_binary(&envelope, &body);
    let mut observer = |_| true;
    let mut native = semio_framework_value::NativeDecodeControl::new(64 << 20, &mut observer);
    let (mut owner, _) = OriginalSnapshotRecordReceiving::<TextStory>::admit(&source, "layout.story", protocol::PackLimits::default(), &native, grant()).unwrap().unwrap();
    let mut wallet = AuthoringWallet::new(grant(), 1 << 30);
    for _ in 0..100_000 {
        if owner.is_ready() { break; }
        let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.step_local_poll(&source, &mut native, 4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    assert!(owner.is_ready());
    let mut output = None;
    owner.take_into(&mut output, grant()).unwrap();
    assert_eq!(output.as_ref(), Some(&expected));
    while !owner.terminal_is_empty() {
        let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.close_poll(4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::new(output.unwrap()).map_err(|(error, _)| error).unwrap();
    while !retirement.terminal_is_empty() {
        let (turn, _) = wallet.run_settled(grant(), 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
        turn.result.unwrap();
    }
}

#[test]
fn cancelled_story_pack_closes_the_original_partial_owner() {
    let expected: TextStory = serde_json::from_str(include_str!("🔣️story.json")).unwrap();
    let body = store::pack_rt::encode_document(&TextStory::__dsl_spec(), &expected.__dsl_to_record(), &Default::default()).unwrap();
    let envelope = store::semio_format::SemioEnvelope::from_envelope_id("layout.story", store::semio_format::Component::Pack, 1).unwrap();
    let source = store::semio_format::wrap_binary(&envelope, &body);
    let mut observer = |_| true;
    let mut native = semio_framework_value::NativeDecodeControl::new(64 << 20, &mut observer);
    let (mut owner, _) = OriginalSnapshotRecordReceiving::<TextStory>::admit(&source, "layout.story", protocol::PackLimits::default(), &native, grant()).unwrap().unwrap();
    let mut wallet = AuthoringWallet::new(grant(), 1 << 30);
    let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.step_local_poll(&source, &mut native, 32, effect)).unwrap().unwrap().output;
    if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.close_poll(4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    assert!(owner.terminal_is_empty());
}

#[test]
fn original_parent_page_receives_layers_and_frame_variants() {
    let expected: ParentPage = serde_json::from_str(include_str!("🔣️parent.json")).unwrap();
    let body = store::pack_rt::encode_document(&ParentPage::__dsl_spec(), &expected.__dsl_to_record(), &Default::default()).unwrap();
    let envelope = store::semio_format::SemioEnvelope::from_envelope_id("layout.parent-page", store::semio_format::Component::Pack, 1).unwrap();
    let source = store::semio_format::wrap_binary(&envelope, &body);
    let mut observer = |_| true;
    let mut native = semio_framework_value::NativeDecodeControl::new(64 << 20, &mut observer);
    let (mut owner, _) = OriginalSnapshotRecordReceiving::<ParentPage>::admit(&source, "layout.parent-page", protocol::PackLimits::default(), &native, grant()).unwrap().unwrap();
    let mut wallet = AuthoringWallet::new(grant(), 1 << 30);
    for _ in 0..100_000 {
        if owner.is_ready() { break; }
        let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.step_local_poll(&source, &mut native, 4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    assert!(owner.is_ready());
    let mut output = None;
    owner.take_into(&mut output, grant()).unwrap();
    assert_eq!(output.as_ref(), Some(&expected));
    while !owner.terminal_is_empty() {
        let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.close_poll(4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::new(output.unwrap()).map_err(|(error, _)| error).unwrap();
    while !retirement.terminal_is_empty() {
        let (turn, _) = wallet.run_settled(grant(), 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
        turn.result.unwrap();
    }
}

#[test]
fn original_page_receives_layers_frames_overrides_and_drawing_reference() {
    let expected: Page = serde_json::from_str(include_str!("🔣️page.json")).unwrap();
    let body = store::pack_rt::encode_document(&Page::__dsl_spec(), &expected.__dsl_to_record(), &Default::default()).unwrap();
    let envelope = store::semio_format::SemioEnvelope::from_envelope_id("layout.page", store::semio_format::Component::Pack, 1).unwrap();
    let source = store::semio_format::wrap_binary(&envelope, &body);
    let mut observer = |_| true;
    let mut native = semio_framework_value::NativeDecodeControl::new(64 << 20, &mut observer);
    let (mut owner, _) = OriginalSnapshotRecordReceiving::<Page>::admit(&source, "layout.page", protocol::PackLimits::default(), &native, grant()).unwrap().unwrap();
    let mut wallet = AuthoringWallet::new(grant(), 1 << 30);
    for _ in 0..100_000 {
        if owner.is_ready() { break; }
        let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.step_local_poll(&source, &mut native, 4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    assert!(owner.is_ready());
    let mut output = None;
    owner.take_into(&mut output, grant()).unwrap();
    assert_eq!(output.as_ref(), Some(&expected));
    assert!(output.as_ref().unwrap().background_drawing.as_ref().unwrap().handle.local_owner::<()>().is_none());
    while !owner.terminal_is_empty() {
        let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.close_poll(4096, effect)).unwrap().unwrap().output;
        if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
    }
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::new(output.unwrap()).map_err(|(error, _)| error).unwrap();
    while !retirement.terminal_is_empty() {
        let (turn, _) = wallet.run_settled(grant(), 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
        turn.result.unwrap();
    }
}

#[test]
fn original_page_partial_receiving_can_retire_at_each_selected_cut() {
    let page: Page = serde_json::from_str(include_str!("🔣️page.json")).unwrap();
    let body = store::pack_rt::encode_document(&Page::__dsl_spec(), &page.__dsl_to_record(), &Default::default()).unwrap();
    let envelope = store::semio_format::SemioEnvelope::from_envelope_id("layout.page", store::semio_format::Component::Pack, 1).unwrap();
    let source = store::semio_format::wrap_binary(&envelope, &body);
    for cut in [0, 1, 8, 64] {
        let mut observer = |_| true;
        let mut native = semio_framework_value::NativeDecodeControl::new(64 << 20, &mut observer);
        let (mut owner, _) = OriginalSnapshotRecordReceiving::<Page>::admit(&source, "layout.page", protocol::PackLimits::default(), &native, grant()).unwrap().unwrap();
        let mut wallet = AuthoringWallet::new(grant(), 1 << 30);
        for _ in 0..cut {
            if owner.is_ready() { break; }
            let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.step_local_poll(&source, &mut native, 128, effect)).unwrap().unwrap().output;
            if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
        }
        for _ in 0..100_000 {
            if owner.terminal_is_empty() { break; }
            let paid = wallet.run_invoked(grant(), 1 << 20, |effect| owner.close_poll(4096, effect)).unwrap().unwrap().output;
            if let RetainedWorkPoll::Complete(turn) = paid { turn.result.unwrap(); }
        }
        assert!(owner.terminal_is_empty(), "cut {cut}");
    }
}
