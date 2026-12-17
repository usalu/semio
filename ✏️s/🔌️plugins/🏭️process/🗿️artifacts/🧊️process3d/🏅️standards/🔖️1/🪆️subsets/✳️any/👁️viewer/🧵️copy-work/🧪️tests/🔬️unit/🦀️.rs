//! 🧪️ Original-source cancellation of the Process Viewer Copy owner.
use super::*;
use semio_plugin::artifact_app_laws::{close_registered_fixture_app, fixture_identity, new_app_with_registry_and_members, OriginalFixtureScope, OriginalWorkFixture};
use semio_plugin::{ArtifactReservedToolInput, ArtifactToolCompletion, ChildContentView, HistoryView, NoConfig};
use std::sync::Arc;

/// 🛑️ Cancelling with encoded text or a staged effect retains no committed clipboard output.
#[semio_framework_async_macros::async_test]
async fn original_copy_cancellation_retires_encoded_and_unpublished_states() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🔬️unit/📋️retained-copy.json")).unwrap();
    let checkpoints = fixture["cancelBeforeCommit"].as_array().unwrap();
    assert!(checkpoints.iter().any(|value| value == "before-effect-stage"));
    assert!(checkpoints.iter().any(|value| value == "before-publication"));
    for checkpoint in [Phase::Assemble, Phase::Publish] {
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let mut app_scope = OriginalFixtureScope::admit();
        let mut identity = fixture_identity();
        let mut app = new_app_with_registry_and_members::<App, semio_s_artifact_stdio_semio::SemioMembers>(
            || semio_plugin::App { definition: crate::create_process3d_viewer(), examples: Vec::new() },
            semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity,
        ).await;
        let snapshot_read = app.stores.store.snapshot_read().expect("document snapshot lease");
        assert!(!snapshot_read.get().step_payloads.is_empty());
        let interaction = app.stores.interaction_store.snapshot_read_original().expect("interaction snapshot lease");
        let snapshot = Arc::new(snapshot_read.get().clone());
        let mut source = OriginalWorkFixture::hosted(u64::MAX);
        let grant = OriginalWorkFixture::stock();
        let mut request = source.turn(grant, |cx| Ok(ArtifactReservedToolJobRequest::<App> {
            original_host: None,
        source_binding: semio_framework::action_bus::OriginalToolSourceBinding::borrow(cx),
            retained: grant, controller_id: "copy-cancellation".into(), tool_id: "copy".into(),
            payload_schema_id: "copy-cancellation".into(),
            contract: semio_framework::ToolExecutionContract::resumable(8_192, 8_192, 64, 1_048_576, 7_500, 1, 1),
            app_instance_id: 1, ui_axes: None, parent_document_id: "copy-cancellation".into(),
            canonical_base_revision: [0; 32], authoring_seed: "copy-cancellation".into(), snapshot, snapshot_read,
            config: Arc::new(NoConfig::default()), window_config: None, history: Arc::new(HistoryView::empty()), children: ChildContentView::EMPTY,
            raw_wire: Vec::new(), input: Some(ArtifactReservedToolInput::Action { args: None, interaction }),
            completion: ArtifactToolCompletion::<App>::test_new(),
        })).expect("original copy request");
        let mut work = ProcessCopyWork::default();
        for _ in 0..100_000 {
            if work.phase == checkpoint { break; }
            source.work_turn(grant, 64, |cx| { assert!(request.source_binding.matches(cx)); let _ = work.step_value(&mut request, cx)?; Ok(()) }).expect("original copy turn");
        }
        assert!(work.phase == checkpoint, "copy reached requested checkpoint");
        let slots = work.slots.as_ref().expect("copy slots remain owned");
        if checkpoint == Phase::Assemble {
            assert!(slots.text.is_some());
            assert!(work.pending.is_none());
        } else {
            let (outcome, _) = work.pending.as_ref().expect("unpublished emission");
            let emit = outcome.as_ref().expect("clipboard emission");
            assert!(matches!(emit.effects.as_slice(), [semio_plugin::kernel::Effect::ClipboardWrite { .. }]));
        }
        assert!(request.completion.test_take_emit().expect("observe completion").is_none());
        source.cancel().cancel_now();
        source.work_turn(grant, 64, |cx| { assert!(work.step_value(&mut request, cx)?.is_some()); Ok(()) }).expect("cancelled copy turn");
        assert!(request.completion.test_take_emit().expect("observe cancelled completion").is_none());
        work.begin_close();
        for _ in 0..100_000 {
            if work.terminal_is_empty() { break; }
            source.turn(grant, |cx| work.close_step(cx)).expect("original paid close");
        }
        assert!(work.terminal_is_empty(), "all unpublished copy owners retire");
        assert!(request.completion.test_take_emit().expect("observe closed completion").is_none());
        source.retire_owned(request, grant);
        source.finish();
        close_registered_fixture_app(&mut app, policy, app_scope.cx()).expect("viewer close");
    }
}

/// 🧵️ The real retained owner is transferable without requiring shared access to its pending effect.
#[test]
fn copy_work_is_send_with_typed_pending_owner() {
    fn requires_send<T: Send>() {}
    fn requires_retirement<T: semio_framework_value::retirement::RetireOwned>() {}
    requires_send::<ProcessCopyWork>();
    requires_retirement::<Pending>();
}
