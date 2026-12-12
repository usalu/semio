//! 👥️ Two authors on one Process document: each peer is a real `ArtifactStore` with its own actor; the only thing that crosses
//! between them is the event log (`event_log` out, `ingest_remote` in) - the Hub's job minus the socket. Concurrent edits,
//! a short partition and a redelivery all end in one event-sourced state, with no merge function of the document's own.
//!
//! @see ✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/🟦️.ts - the browser witness of the same journey.
use super::*;
use std::collections::HashSet;

fn cut(id: &str) -> ProcessStep {
    cut_step(id)
}

fn cut_on(id: &str, input: &str) -> ProcessStep {
    cut_step_on(id, input)
}

async fn peer(actor: &str) -> Process3dStore {
    let mut store = Process3dStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(create_document_envelope(PROCESS_3D_SCHEMA, "process3d", empty_process3d_snapshot(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(actor.into())).await.expect("new peer");
    store.install_document_store_owners_exact(store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<Process3dSnapshot, Process3dMutation>().expect("Process3d peer funds its bounded catalog")).map_err(|(error, _)| error).expect("Process3d peer installs its bounded catalog");
    store
}

async fn edit(store: &mut Process3dStore, mutations: Vec<Process3dMutation>) {
    store.dispatch(ArtifactCommand::Apply { mutations, transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("a local edit applies without any peer");
}

/// 📨️ Delivers every event of `from` that `to` does not hold yet, in the log's order; answers how many were new.
async fn deliver(from: &Process3dStore, to: &mut Process3dStore) -> usize {
    let held: HashSet<_> = to.event_log().expect("log").into_iter().map(|event| event.mutation_id).collect();
    let fresh: Vec<_> = from.event_log().expect("log").into_iter().filter(|event| !held.contains(&event.mutation_id)).collect();
    let count = fresh.len();
    for event in fresh {
        to.ingest_remote(event).await.expect("a remote event folds");
    }
    count
}

async fn exchange(a: &mut Process3dStore, b: &mut Process3dStore) {
    deliver(a, b).await;
    deliver(b, a).await;
}

fn view(store: &Process3dStore) -> (Vec<(String, String, bool)>, String) {
    let snapshot = store.snapshot().expect("snapshot");
    (snapshot.step_payloads.iter().map(|step| (step.id.clone(), step.label.clone(), step.enabled)).collect(), snapshot.stock_label.clone())
}

fn ids(store: &Process3dStore) -> Vec<String> {
    view(store).0.into_iter().map(|row| row.0).collect()
}

/// ✅️ One author adds a step while the other relabels the stock and toggles the first step: both fold to the same document.
#[semio_framework_async_macros::async_test]
async fn concurrent_add_step_and_stock_rename_converge() {
    let (mut a, mut b) = (peer("alice").await, peer("bob").await);
    edit(&mut a, vec![Process3dMutation::CreateStep(CreateStep { index: 0, step: cut("step-seed") })]).await;
    assert_eq!(deliver(&a, &mut b).await, 1, "bob catches up on the seed");
    assert_eq!(view(&a), view(&b));

    edit(&mut a, vec![Process3dMutation::CreateStep(CreateStep { index: 1, step: cut_on("step-alice", "step-seed#0") })]).await;
    edit(&mut b, vec![Process3dMutation::ChangeStockLabel(ChangeStockLabel { new_label: "Beam".into() })]).await;
    edit(&mut b, vec![Process3dMutation::ChangeStepEnabled(ChangeStepEnabled { id: "step-seed".into(), new_enabled: false })]).await;
    assert_ne!(view(&a), view(&b), "before delivery the peers differ");
    exchange(&mut a, &mut b).await;

    assert_eq!(view(&a), view(&b), "both peers fold the same event-sourced state");
    let (steps, label) = view(&a);
    assert_eq!(label, "Beam");
    assert_eq!(steps.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(), ["step-seed", "step-alice"]);
    assert!(!steps[0].2, "bob's toggle landed on the seed step");

    let mut late = peer("carol").await;
    for event in b.event_log().expect("log").into_iter().rev() {
        let _ = late.ingest_remote(event).await;
    }
    deliver(&a, &mut late).await;
    assert_eq!(view(&late), view(&a), "a late joiner receiving the log in reverse order converges too");
    assert_eq!(a.event_log().expect("log").len(), late.event_log().expect("log").len());
    for store in [a, b, late] {
        close_store(store);
    }
}

/// 🥊️ Both authors rename the same step and add a step at the same index: every peer resolves the conflict to the same winner.
#[semio_framework_async_macros::async_test]
async fn conflicting_edits_resolve_identically_on_every_peer() {
    let (mut a, mut b) = (peer("alice").await, peer("bob").await);
    edit(&mut a, vec![Process3dMutation::CreateStep(CreateStep { index: 0, step: cut("step-seed") })]).await;
    deliver(&a, &mut b).await;
    edit(&mut a, vec![Process3dMutation::RenameStep(semio_s_artifact_process_process3d_mut_steps::rename_step::RenameStep { id: "step-seed".into(), new_label: "Alice".into() })]).await;
    edit(&mut b, vec![Process3dMutation::RenameStep(semio_s_artifact_process_process3d_mut_steps::rename_step::RenameStep { id: "step-seed".into(), new_label: "Bob".into() })]).await;
    edit(&mut a, vec![Process3dMutation::CreateStep(CreateStep { index: 1, step: cut_on("step-a", "step-seed#0") })]).await;
    edit(&mut b, vec![Process3dMutation::CreateStep(CreateStep { index: 1, step: cut_on("step-b", "step-seed#1") })]).await;
    exchange(&mut a, &mut b).await;
    assert_eq!(view(&a), view(&b), "the same winner and the same order on both peers");
    assert_eq!(ids(&a).len(), 3);
    assert!(["Alice", "Bob"].contains(&view(&a).0.iter().find(|row| row.0 == "step-seed").expect("seed").1.as_str()));
    for store in [a, b] {
        close_store(store);
    }
}

/// 🔌️ A short partition never blocks authoring: both sides keep editing, reconnect, deliver once, and converge; a redelivery changes nothing.
#[semio_framework_async_macros::async_test]
async fn a_short_partition_neither_blocks_nor_diverges() {
    let (mut a, mut b) = (peer("alice").await, peer("bob").await);
    edit(&mut a, vec![Process3dMutation::CreateStep(CreateStep { index: 0, step: cut("step-1") })]).await;
    deliver(&a, &mut b).await;

    for index in 1..4 {
        let input = if index == 1 { "step-1#0".to_string() } else { format!("step-a{}#0", index - 1) };
        edit(&mut a, vec![Process3dMutation::CreateStep(CreateStep { index, step: cut_on(&format!("step-a{index}"), &input) })]).await;
    }
    edit(&mut b, vec![Process3dMutation::ChangeStockLabel(ChangeStockLabel { new_label: "Offline Beam".into() })]).await;
    edit(&mut b, vec![Process3dMutation::ChangeStepEnabled(ChangeStepEnabled { id: "step-1".into(), new_enabled: false })]).await;
    assert_eq!(ids(&a).len(), 4, "alice kept authoring through the partition");
    assert_eq!(ids(&b).len(), 1, "bob saw none of it");

    exchange(&mut a, &mut b).await;
    assert_eq!(view(&a), view(&b), "reconnect delivers once and converges");
    assert_eq!(ids(&a).len(), 4);
    assert_eq!(deliver(&a, &mut b).await + deliver(&b, &mut a).await, 0, "nothing is left to deliver");
    let settled = view(&a);
    for event in b.event_log().expect("log") {
        let _ = a.ingest_remote(event).await;
    }
    assert_eq!(view(&a), settled, "a redelivery of known events is idempotent");

    edit(&mut b, vec![Process3dMutation::CreateStep(CreateStep { index: 4, step: cut_on("step-after", "step-a3#0") })]).await;
    deliver(&b, &mut a).await;
    assert_eq!(view(&a), view(&b));
    assert!(ids(&a).contains(&"step-after".to_string()), "authoring continues after the reconnect");
    for store in [a, b] {
        close_store(store);
    }
}

/// ↩️ Undo is the author's own: bob's undo after merging alice's step removes only bob's edit, and the undo reaches alice.
#[semio_framework_async_macros::async_test]
async fn undo_is_per_author_and_replicates() {
    let (mut a, mut b) = (peer("alice").await, peer("bob").await);
    edit(&mut a, vec![Process3dMutation::CreateStep(CreateStep { index: 0, step: cut("step-seed") })]).await;
    deliver(&a, &mut b).await;
    edit(&mut a, vec![Process3dMutation::CreateStep(CreateStep { index: 1, step: cut_on("step-alice", "step-seed#0") })]).await;
    edit(&mut b, vec![Process3dMutation::CreateStep(CreateStep { index: 1, step: cut_on("step-bob", "step-seed#1") })]).await;
    exchange(&mut a, &mut b).await;
    assert_eq!(ids(&a).len(), 3);
    b.dispatch(ArtifactCommand::Undo, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("bob undoes");
    assert_eq!(ids(&b), ["step-seed", "step-alice"], "bob's undo removed bob's step and kept alice's");
    exchange(&mut a, &mut b).await;
    assert_eq!(view(&a), view(&b));
    assert_eq!(ids(&a), ["step-seed", "step-alice"]);
    for store in [a, b] {
        close_store(store);
    }
}
