//! 📮️ LAW: what a bound document store publishes is what the folder actor writes and the loader reads back, under either
//! Value wire a vocabulary declares (`🧫️fixtures/🧫️published-reload`, independent twin `🟦️.ts` beside this file).

use super::outbound_announcement_tests::drain_announced;
use super::*;

type Wire = ArtifactOperationWire<DemoMutation>;
type DemoStore = ArtifactStore<DemoSnapshot, DemoMutation>;

/// 🧾️ The declared Value wires by the codec name the corpus gives them.
fn wires() -> [(&'static str, fn(Wire) -> Wire); 2] {
    [("packDocument", Wire::with_original_pack_value_receiving), ("wireValue", Wire::with_original_wire_value_receiving)]
}

/// 📮️ Publishes the corpus gestures through a bound store, appends the announced envelopes to its log as the folder
/// actor does, and loads the pair again.
#[semio_framework_async_macros::async_test]
async fn what_a_bound_store_publishes_is_what_a_reload_reads() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️published-reload/🔣️.json")).expect("published reload corpus");
    for row in corpus["artifacts"].as_array().expect("artifact rows") {
        assert!(wires().iter().any(|(codec, _)| row["codec"] == *codec), "{}: its codec has no law", row["artifact"]);
    }
    for (codec, declare) in wires() {
        let mut store: DemoStore = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
        let mut owners = demo_closable_store_owners();
        owners.operation_wire = semio_os_store_operation_wire::original_edit::with_original_edit_message(declare(owners.operation_wire));
        store.install_document_store_owners_exact(owners);
        store.closes_on_drop();
        let files = print_document_pack(store.envelope()).await.expect("the empty pair prints");
        let (channel, remote) = ChannelBackbone::pair("published-reload").await;
        store.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
        drain_announced(&remote);
        let (mut written, mut next_value) = (Vec::new(), 0i32);
        for (index, items) in corpus["gestures"].as_array().expect("gestures").iter().enumerate() {
            publish_queued_gesture(&mut store, index as u64 + 1, items.as_u64().expect("items") as usize, &mut next_value);
            for envelope in drain_announced(&remote).0 {
                let expected = DemoMutation::SetN(SetN { n: written.len() as i32 + 1 }).encode_op().expect("binary frame");
                assert_eq!(envelope.diff.payload.to_vec_owner(), expected, "{codec}: the published bytes are the binary frame");
                written.push(semio_os_store_sync::history_edit_from_envelope(&envelope).await);
            }
        }
        assert_eq!(serde_json::json!(written.len()), corpus["reloaded"], "{codec}: every operation is announced");
        let spr = append_history_events_to_spr(&files.spr, &written, &[]).await.expect("the actor appends the edits");
        let parsed = parse_document_pack::<DemoSnapshot, DemoMutation>(&files.pack, &spr, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.unwrap_or_else(|error| panic!("{codec}: the written document does not load: {error:?}"));
        let reloaded: DemoStore = ArtifactStore::new(parsed.into_envelope(), &semio_os_store_testing_doubles::DemoMemberStoreProducer::<DemoMutation>::new()).await;
        assert_eq!(reloaded.snapshot_ref().n, store.snapshot_ref().n, "{codec}: the reload folds what was published");
    }
}

/// 🛫️ Publishes one gesture on a store whose vocabulary queues the announcement with the commit, so the publication
/// acknowledges at once, then delivers the queue to the bound backbone.
fn publish_queued_gesture(store: &mut DemoStore, operation: u64, items: usize, next_value: &mut i32) {
    let mut receiving_fixture = FixtureStoreReceiving::new(physical_test_close_grant());
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot, DemoMutation>> = Arc::new(DemoOneItemPreparationFactory::admissible());
    let mutations = (0..items)
        .map(|_| {
            *next_value += 1;
            DemoMutation::SetN(SetN { n: *next_value })
        })
        .collect();
    let mut publication = store
        .begin_outbound_apply_batch(semio_framework_job::OperationId(operation), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), mutations, Some(&factory), None)
        .unwrap_or_else(|rejected| panic!("outbound batch admission: {}", rejected.reason));
    let grant = batch_turn_grant();
    for _ in 0..1_048_576 {
        if let ArtifactStoreOneItemAdvance::Published(_, _) = receiving_fixture.receive_with_work(|receiving| store.advance_apply_batch(&mut publication, physical_test_close_grant().maximum_copy_bytes, grant, receiving)).expect("bounded batch step") {
            break;
        }
    }
    assert!(publication.acknowledge(), "a queued publication acknowledges");
    close_batch(|close| {
        if publication.holds_store_custody() {
            return semio_os_store_testing_doubles::store::closed_with(close, |effect| {
                store.prepare_apply_batch_close(&mut publication, effect).map(|progress| semio_framework_value::retained_clone::RetainedCloneStep::Progress(progress.unwrap_or_default())).map_err(Into::into)
            });
        }
        semio_os_store_testing_doubles::store::closed_with(close, |effect| publication.close_step(effect))
    });
    assert!(publication.terminal_is_empty(), "a closed publication keeps nothing");
    for _ in 0..1_048_576 {
        let delivered = semio_framework_value::testing::fx(physical_test_close_grant(), |effect| store.advance_original_outbound(effect)).expect("the queued announcement delivers");
        if delivered.is_none() {
            return;
        }
    }
    panic!("the queued announcement never drains");
}

/// 🧹️ Drives one publication's close turns until it completes, naming the failure of a turn that refuses.
fn close_batch(mut turn: impl FnMut(semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_framework_value::retained_clone::RetainedCloneStep, semio_framework_value::ValueError>) {
    let close = semio_framework_value::testing::physical_test_close_grant();
    for _ in 0..4_194_304 {
        if matches!(turn(close).unwrap_or_else(|error| panic!("the batch publication does not close: {error}")), semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)) {
            return;
        }
    }
    panic!("the batch publication never closes");
}

type TextStore = ArtifactStore<RetainedTextSnapshot, RetainedTextMutation>;

/// 📚️ The corpus row of the large-inverse history.
fn history() -> serde_json::Value {
    serde_json::from_str::<serde_json::Value>(include_str!("../🧫️fixtures/🧫️published-reload/🔣️.json")).expect("published reload corpus")["history"].clone()
}

/// 🗿️ A store whose document holds `bytes` of text, so that replacing it records an inverse of that size.
async fn text_store(bytes: usize) -> TextStore {
    let initial = RetainedTextSnapshot { text: "x".repeat(bytes) };
    let mut store: TextStore = ArtifactStore::bare(create_document_envelope::<RetainedTextSnapshot, RetainedTextMutation>("retained.text/v1", "large-inverse", initial, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_document_store_owners_exact(semio_os_store_engine_owners::funded_bounded_artifact_store_owners::<RetainedTextSnapshot, RetainedTextMutation>().expect("funded document owners"));
    store.closes_on_drop();
    store
}

fn replace_all(text: &str) -> ArtifactCommand<RetainedTextMutation> {
    ArtifactCommand::Apply { mutations: vec![RetainedTextMutation::SetRetainedText(SetRetainedText { text: text.into() })], transaction: None }
}

/// 🧷️ Whether the document holds exactly the initial text of `bytes`, without printing megabytes on failure.
fn holds_initial(text: &str, bytes: usize) -> bool {
    text.len() == bytes && text.bytes().all(|byte| byte == b'x')
}

/// 🐘️ A small replacement whose inverse carries the whole previous document applies, undoes, redoes and reloads.
#[semio_framework_async_macros::async_test]
async fn what_a_bound_store_publishes_keeps_a_large_inverse_through_undo_redo_and_reload() {
    let row = history();
    let replacement = row["replacement"].as_str().expect("replacement");
    for bytes in row["held"].as_array().expect("held sizes").iter().map(|bytes| bytes.as_u64().expect("size") as usize) {
        let mut store = text_store(bytes).await;
        let files = print_document_pack(store.envelope()).await.expect("the initial pair prints");
        test_support::dispatch_test_command(&mut store, replace_all(replacement)).await.unwrap_or_else(|error| panic!("{bytes}: apply refused: {error}"));
        undo_redo_and_reload(&mut store, &files.pack, bytes, replacement).await;
    }
}

/// 🔁️ Undoes, redoes, reloads from the journal and undoes again the one applied replacement of `bytes` initial text.
async fn undo_redo_and_reload(store: &mut TextStore, pack: &[u8], bytes: usize, replacement: &str) {
    assert_eq!(store.snapshot_ref().text, replacement, "{bytes}: applied");
    test_support::dispatch_test_command(store, ArtifactCommand::Undo).await.unwrap_or_else(|error| panic!("{bytes}: undo refused: {error}"));
    assert!(holds_initial(&store.snapshot_ref().text, bytes), "{bytes}: undone");
    test_support::dispatch_test_command(store, ArtifactCommand::Redo).await.unwrap_or_else(|error| panic!("{bytes}: redo refused: {error}"));
    assert_eq!(store.snapshot_ref().text, replacement, "{bytes}: redone");
    let logged = print_document_pack(store.envelope()).await.unwrap_or_else(|error| panic!("{bytes}: the journal does not print: {error:?}"));
    let parsed = parse_document_pack::<RetainedTextSnapshot, RetainedTextMutation>(pack, &logged.spr, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.unwrap_or_else(|error| panic!("{bytes}: the journal does not load: {error:?}")).into_envelope();
    let mut reopened: TextStore = ArtifactStore::bare(parsed).await;
    reopened.install_document_store_owners_exact(semio_os_store_engine_owners::funded_bounded_artifact_store_owners::<RetainedTextSnapshot, RetainedTextMutation>().expect("funded document owners"));
    reopened.closes_on_drop();
    let reloaded = materialize_document_snapshot(reopened.envelope(), store.applied_edit_ids()).await.unwrap_or_else(|error| panic!("{bytes}: the journal does not replay: {error:?}"));
    assert_eq!(reloaded.text, replacement, "{bytes}: reloaded");
    let edit = reopened.envelope().vcs.edits.last().expect("the reloaded edit");
    assert_eq!(edit.inverse.len(), 1, "{bytes}: the reloaded edit lost its inverse");
    let RetainedTextMutation::SetRetainedText(inverse) = &edit.inverse[0] else { panic!("{bytes}: the reloaded inverse changed its operation") };
    assert!(holds_initial(&inverse.text, bytes), "{bytes}: the reloaded inverse restores the previous document");
    test_support::dispatch_test_command(store, ArtifactCommand::Undo).await.unwrap_or_else(|error| panic!("{bytes}: second undo refused: {error}"));
    assert!(holds_initial(&store.snapshot_ref().text, bytes), "{bytes}: undone again");
}

/// 🚫️ An edit whose inverse passes the edit limit is refused with its named code before anything changes.
#[semio_framework_async_macros::async_test]
async fn what_a_bound_store_publishes_never_holds_an_edit_past_the_limit() {
    let row = history();
    let bytes = row["refused"].as_u64().expect("size") as usize;
    let mut store = text_store(bytes).await;
    let generation = store.generation_now();
    let Err(error) = test_support::dispatch_test_command(&mut store, replace_all(row["replacement"].as_str().expect("replacement"))).await else { panic!("an edit with an inverse of {bytes} bytes was accepted") };
    assert_eq!(semio_framework_diagnostic::FaultFrom::fault_code(&error).0, row["refusalCode"].as_str().expect("code"), "{error}");
    let limit = row["limit"].as_u64().expect("limit") as usize;
    assert!(matches!(error, semio_os_vcs::VcsError::EditTooLarge { bytes, capacity } if capacity == limit && bytes == limit + 1), "the count stops just past the limit: {error}");
    assert!(holds_initial(&store.snapshot_ref().text, bytes), "the refused edit changed the document");
    assert_eq!((store.generation_now(), store.applied_edit_ids().len()), (generation, 0), "the refused edit recorded something");
}

/// 🧺️ Publishes one mutation in one batched publication, the path an editor's document lane takes, and closes the
/// publication whether it published or was refused.
fn batch_publish(store: &mut TextStore, operation: u64, mutation: RetainedTextMutation) -> Result<(), semio_os_vcs::VcsError> {
    let mut receiving_fixture = FixtureStoreReceiving::new(physical_test_close_grant());
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<RetainedTextSnapshot, RetainedTextMutation>> = semio_os_store_paged_one_item::cold_mutation_apply_preparation_factory::<RetainedTextSnapshot, RetainedTextMutation>();
    let mutations = vec![mutation];
    let mut publication = store
        .begin_apply_batch(semio_framework_job::OperationId(operation), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), mutations, HistoryLane::Document, Some(&factory), None)
        .unwrap_or_else(|rejected| panic!("batch admission: {}", rejected.reason));
    let grant = batch_turn_grant();
    let mut outcome = None;
    for _ in 0..4_194_304 {
        match receiving_fixture.receive_with_work(|receiving| store.advance_apply_batch(&mut publication, physical_test_close_grant().maximum_copy_bytes, grant, receiving)) {
            Ok(ArtifactStoreOneItemAdvance::Published(_, _)) => {
                assert!(publication.acknowledge(), "a published batch acknowledges");
                outcome = Some(Ok(()));
                break;
            }
            Ok(ArtifactStoreOneItemAdvance::PreparationRefused) => panic!("batch preparation refused: {:?}", publication.fault().map(ToString::to_string)),
            Ok(_) => {}
            Err(error) => {
                outcome = Some(Err(error));
                break;
            }
        }
    }
    let outcome = outcome.expect("the batch neither published nor was refused");
    eprintln!("batch operation {operation} before close: {outcome:?}");
    publication.begin_close();
    close_batch(|close| semio_os_store_testing_doubles::store::closed_with(close, |effect| publication.close_step(effect)));
    assert!(publication.terminal_is_empty(), "a closed publication keeps nothing");
    outcome
}

/// 🔤️ The whole replacement of the text.
fn set_text(text: &str) -> RetainedTextMutation {
    RetainedTextMutation::SetRetainedText(SetRetainedText { text: text.into() })
}

/// 📚️ The batched publication keeps a large inverse through undo, redo, reload and undo.
#[semio_framework_async_macros::async_test]
async fn what_a_bound_store_publishes_in_a_batch_keeps_a_large_inverse() {
    let row = history();
    let replacement = row["replacement"].as_str().expect("replacement");
    for bytes in row["held"].as_array().expect("held sizes").iter().map(|bytes| bytes.as_u64().expect("size") as usize) {
        let mut store = text_store(bytes).await;
        let files = print_document_pack(store.envelope()).await.expect("the initial pair prints");
        batch_publish(&mut store, 1, set_text(replacement)).unwrap_or_else(|error| panic!("{bytes}: batch refused: {error}"));
        undo_redo_and_reload(&mut store, &files.pack, bytes, replacement).await;
    }
}

/// ⛔️ A batch past the edit limit is refused with its named code, changes nothing, closes, and leaves the store able
/// to take the next small edit, which undoes back to the untouched document.
#[semio_framework_async_macros::async_test]
async fn what_a_bound_store_publishes_in_a_batch_never_passes_the_limit() {
    let row = history();
    let bytes = row["refused"].as_u64().expect("size") as usize;
    let mut store = text_store(bytes).await;
    let generation = store.generation_now();
    for operation in 1..=2 {
        let Err(error) = batch_publish(&mut store, operation, set_text(row["replacement"].as_str().expect("replacement"))) else { panic!("a batch with an inverse of {bytes} bytes was accepted") };
        assert_eq!(semio_framework_diagnostic::FaultFrom::fault_code(&error).0, row["refusalCode"].as_str().expect("code"), "{error}");
        assert!(holds_initial(&store.snapshot_ref().text, bytes), "the refused batch changed the document");
        assert_eq!((store.generation_now(), store.applied_edit_ids().len()), (generation, 0), "the refused batch recorded something");
    }
    let tail = RetainedTextMutation::ReplaceRetainedTail(ReplaceRetainedTail { tail: "y".into(), was: "x".into() });
    batch_publish(&mut store, 3, tail).unwrap_or_else(|error| panic!("the small edit after a refusal: {error}"));
    let text = &store.snapshot_ref().text;
    assert!(text.len() == bytes && text.ends_with('y') && holds_initial(&text[..bytes - 1], bytes - 1), "the small edit changed more than the tail");
    assert_eq!(store.applied_edit_ids().len(), 1, "only the small edit is recorded");
    test_support::dispatch_test_command(&mut store, ArtifactCommand::Undo).await.unwrap_or_else(|error| panic!("undo of the small edit: {error}"));
    assert!(holds_initial(&store.snapshot_ref().text, bytes), "the refused batches left a trace in the document");
}

/// 🔓️ The publication that queues its own message keeps the checkout rule: an edit on an older checkpoint is shown, starts a
/// new line, and that line is announced with the next command.
#[semio_framework_async_macros::async_test]
async fn a_queued_publication_after_a_checkout_starts_a_new_line_and_is_shown() {
    let (_, declare) = wires().into_iter().next().expect("a wire");
    let mut store: DemoStore = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    let mut owners = demo_closable_store_owners();
    owners.operation_wire = semio_os_store_operation_wire::original_edit::with_original_edit_message(declare(owners.operation_wire));
    store.install_document_store_owners_exact(owners);
    store.closes_on_drop();
    let (channel, remote) = ChannelBackbone::pair("checkout-publication").await;
    store.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
    let commit = || ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() };
    let mut next_value = 0;
    for operation in 1..=2 {
        publish_queued_gesture(&mut store, operation, 1, &mut next_value);
        test_support::dispatch_test_command(&mut store, commit()).await.expect("a checkpoint");
    }
    let first = store.envelope().vcs.checkpoints[0].id.clone();
    test_support::dispatch_test_command(&mut store, ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }).await.expect("checkout");
    publish_queued_gesture(&mut store, 3, 1, &mut next_value);
    assert_eq!((store.snapshot_ref().n, store.envelope().viewer_checkpoint_id.clone(), store.applied_edit_ids().len()), (Some(3), None, 2));
    assert!(store.envelope().active_alternative_id.is_some() && store.envelope().vcs.alternatives.len() == 1, "the edit is on a new line");
    drain_announced(&remote);
    test_support::dispatch_test_command(&mut store, commit()).await.expect("a checkpoint of the new line");
    assert_eq!(drain_announced(&remote).1.len(), 2, "the new line and its checkpoint are announced");
}

/// 📦️ Edit sizes around and far above one causal page and both sides of the 262,144 bytes a shared operation may hold, up
/// to a photograph's.
const EDIT_BYTES: [usize; 6] = [100 << 10, 261_000, 262_145, 300 << 10, 1_400_000, 20 << 20];

/// 🛫️ Publishes one replacement as an outbound batch and delivers what it queued.
fn outbound_publish(store: &mut TextStore, operation: u64, text: &str) {
    let mut receiving_fixture = FixtureStoreReceiving::new(physical_test_close_grant());
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<RetainedTextSnapshot, RetainedTextMutation>> = semio_os_store_paged_one_item::cold_mutation_apply_preparation_factory::<RetainedTextSnapshot, RetainedTextMutation>();
    let mut publication = store
        .begin_outbound_apply_batch(semio_framework_job::OperationId(operation), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), vec![set_text(text)], Some(&factory), None)
        .unwrap_or_else(|rejected| panic!("{}: outbound batch admission: {}", text.len(), rejected.reason));
    let grant = batch_turn_grant();
    let mut published = false;
    for _ in 0..4_194_304 {
        if let ArtifactStoreOneItemAdvance::Published(_, _) = receiving_fixture.receive_with_work(|receiving| store.advance_apply_batch(&mut publication, physical_test_close_grant().maximum_copy_bytes, grant, receiving)).unwrap_or_else(|error| panic!("{}: publication refused: {error}", text.len())) {
            published = true;
            break;
        }
    }
    assert!(published && publication.acknowledge(), "{}: the batch publishes", text.len());
    publication.begin_close();
    close_batch(|close| semio_os_store_testing_doubles::store::closed_with(close, |effect| publication.close_step(effect)));
    assert!(publication.terminal_is_empty(), "a closed publication keeps nothing");
    for _ in 0..4_194_304 {
        if semio_framework_value::testing::fx(physical_test_close_grant(), |effect| store.advance_original_outbound(effect)).expect("the queued announcement delivers").is_none() {
            return;
        }
    }
    panic!("the queued announcement never drains");
}

/// 🔁️ A bound store publishes an edit of any admitted size, undoes and redoes it twice, and publishes the next edit.
#[semio_framework_async_macros::async_test]
async fn a_bound_store_publishes_every_edit_size_through_undo_redo_and_the_next_edit() {
    for bytes in EDIT_BYTES {
        let mut store: TextStore = ArtifactStore::bare(create_document_envelope::<RetainedTextSnapshot, RetainedTextMutation>("retained.text/v1", "edit-sizes", RetainedTextSnapshot { text: "x".into() }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
        let mut owners = semio_os_store_engine_owners::funded_bounded_artifact_store_owners::<RetainedTextSnapshot, RetainedTextMutation>().expect("funded document owners");
        owners.operation_wire = semio_os_store_operation_wire::original_edit::with_original_edit_message(owners.operation_wire);
        store.install_document_store_owners_exact(owners);
        store.closes_on_drop();
        let (channel, remote) = ChannelBackbone::pair("edit-sizes").await;
        store.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
        drain_announced(&remote);
        let (first, second) = ("y".repeat(bytes), "z".repeat(bytes));
        outbound_publish(&mut store, 1, &first);
        assert_eq!(store.snapshot_ref().text.len(), bytes, "{bytes}: applied");
        assert_eq!(drain_announced(&remote).0.len(), 1, "{bytes}: announced");
        for round in 1..=2 {
            test_support::dispatch_test_command(&mut store, ArtifactCommand::Undo).await.unwrap_or_else(|error| panic!("{bytes}: undo {round} refused: {error}"));
            assert_eq!(store.snapshot_ref().text, "x", "{bytes}: undo {round}");
            test_support::dispatch_test_command(&mut store, ArtifactCommand::Redo).await.unwrap_or_else(|error| panic!("{bytes}: redo {round} refused: {error}"));
            assert!(store.snapshot_ref().text == first, "{bytes}: redo {round}");
        }
        drain_announced(&remote);
        outbound_publish(&mut store, 2, &second);
        assert!(store.snapshot_ref().text == second, "{bytes}: the edit after redo applies");
        assert_eq!(drain_announced(&remote).0.len(), 1, "{bytes}: the edit after redo is announced");
        assert_eq!(store.applied_edit_ids().len(), 2, "{bytes}: both edits are in history");
    }
}
