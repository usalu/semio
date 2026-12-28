//! 🚧️ LAW: a change the causal history cannot hold is refused before it shows; every change that shows is announced, the
//! document still prints and undo still works (fixture `🧫️fixtures/🚧️history-room`, run with a small configured limit).

use super::outbound_announcement_tests::drain_announced;
use super::*;

/// 🚧️ Publishes single gestures through a bound store until the history refuses one.
#[semio_framework_async_macros::async_test]
async fn a_change_the_history_cannot_hold_is_refused_before_it_shows() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚧️history-room/🔣️.json")).expect("history room law");
    let number = |name: &str| law[name].as_u64().expect("count") as usize;
    let (limit, least) = (number("limit"), number("leastAccepted"));
    let mut store: ArtifactStore<DemoSnapshot, DemoMutation> = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_document_store_owners_exact(demo_closable_store_owners());
    store.closes_on_drop();
    store.limit_history_identities(limit);
    let (channel, remote) = ChannelBackbone::pair("history-room").await;
    store.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
    drain_announced(&remote);
    let factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot, DemoMutation>> = Arc::new(DemoOneItemPreparationFactory::admissible());
    let (mut announced, mut refusal, mut lost) = (0usize, None, None);
    for turn in 1..=limit + 1 {
        let mut receiving_fixture = FixtureStoreReceiving::new(physical_test_close_grant());
        let mutations = vec![DemoMutation::SetN(SetN { n: turn as i32 })];
        let mut publication = match store.begin_outbound_apply_batch(semio_framework_job::OperationId(turn as u64), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), mutations, Some(&factory), None) {
            Ok(publication) => publication,
            Err(rejected) => {
                refusal = Some(rejected.reason);
                break;
            }
        };
        let grant = batch_turn_grant();
        for _ in 0..1_048_576 {
            if let ArtifactStoreOneItemAdvance::Published(_, _) = receiving_fixture.receive_with_work(|receiving| store.advance_apply_batch(&mut publication, physical_test_close_grant().maximum_copy_bytes, grant, receiving)).expect("bounded batch step") {
                break;
            }
        }
        lost = store.flush_published_apply_batch(&mut publication).await.err().map(|error| format!("edit {turn}: {error}"));
        assert!(publication.acknowledge(), "a flushed publication acknowledges");
        close_durable_publication(&mut publication);
        if lost.is_some() {
            break;
        }
        announced += drain_announced(&remote).0.len();
    }
    assert_eq!(lost, None, "an edit is on screen and was never announced");
    let refusal = refusal.expect("the history refuses before its limit");
    assert!(refusal.contains(law["refusal"].as_str().expect("refusal")), "{refusal}");
    assert!((least..limit).contains(&announced), "{announced} edits of a limit of {limit}");
    assert_eq!(store.envelope().vcs.edits.len(), announced, "a refused change records nothing");
    assert_eq!(store.snapshot().expect("snapshot").n, Some(announced as i32), "a refused change is not shown");
    print_document_pack(store.envelope()).await.expect("a full history still saves");
    test_support::dispatch_test_command(&mut store, ArtifactCommand::Undo).await.expect("undo uses the reserve");
    assert_eq!(drain_announced(&remote).1.len(), 1, "the undo is announced");
    assert_eq!(store.snapshot().expect("snapshot").n, Some(announced as i32 - 1));
}

type RoomStore = ArtifactStore<DemoSnapshot, DemoMutation>;

fn room_law(name: &str) -> serde_json::Value {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚧️history-room/🔣️.json")).expect("history room law");
    law[name].clone()
}

fn count(value: &serde_json::Value) -> usize {
    value.as_u64().expect("count") as usize
}

/// 🚪️ A bound replica with a configured limit and the far end of its channel.
async fn bound_replica(limit: usize, channel_name: &str) -> (RoomStore, ChannelBackboneRemote) {
    let mut store: RoomStore = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_document_store_owners_exact(demo_closable_store_owners());
    store.closes_on_drop();
    store.limit_history_identities(limit);
    let (channel, remote) = ChannelBackbone::pair(channel_name).await;
    store.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
    drain_announced(&remote);
    (store, remote)
}

fn set_n(value: usize) -> ArtifactCommand<DemoMutation> {
    ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: value as i32 })], transaction: None }
}

/// 📨️ Hands everything one replica announced to the other one.
async fn deliver(from: &ChannelBackboneRemote, to: &ChannelBackboneRemote, store: &mut RoomStore) {
    let (mut events, transitions) = drain_announced(from);
    events.extend(transitions);
    if events.is_empty() {
        return;
    }
    to.push(BackboneMessage::from_envelopes(&events)).await.expect("deliver");
    store.tick().await.expect("a change that does not fit is no error");
}

/// 🧵️ A gesture in the transaction lane is refused before a tick records, and what it recorded commits.
#[semio_framework_async_macros::async_test]
async fn a_streamed_gesture_is_refused_before_a_tick_records() {
    let law = room_law("gesture");
    let (before, accepted) = (count(&law["editsBefore"]), count(&law["ticksAccepted"]));
    let (mut store, remote) = bound_replica(count(&law["limit"]), "history-room-gesture").await;
    for value in 1..=before {
        test_support::dispatch_test_command(&mut store, set_n(value)).await.expect("room");
    }
    drain_announced(&remote);
    let transaction = protocol::TransactionRef { id: "tx-0123456789abcdef".into(), tool: "demo#drag".into() };
    let mut ticks = 0usize;
    loop {
        let mutations = vec![DemoMutation::SetN(SetN { n: (1000 + ticks) as i32 })];
        match test_support::dispatch_test_command(&mut store, ArtifactCommand::AppendTransaction { mutations, transaction: transaction.clone() }).await {
            Ok(_) => ticks += 1,
            Err(error) => {
                assert!(error.to_string().contains("is full"), "{error}");
                break;
            }
        }
    }
    assert_eq!(ticks, accepted);
    assert_eq!(store.snapshot().expect("snapshot").n, Some((1000 + ticks - 1) as i32), "a refused tick is not shown");
    test_support::dispatch_test_command(&mut store, ArtifactCommand::CommitTransaction { transaction_id: transaction.id.clone() }).await.expect("what was recorded commits");
    assert_eq!(drain_announced(&remote).0.len(), accepted, "what was recorded is announced");
    assert_eq!(store.envelope().vcs.edits.len(), before + 1);
}

/// 👥️ Two replicas near the bound exchange their unseen edits: the arithmetic of the fixture.
#[semio_framework_async_macros::async_test]
async fn two_replicas_near_the_bound_hold_the_reserve_or_say_what_is_kept_out() {
    let law = room_law("replicas");
    let limit = count(&law["limit"]);
    for case in law["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let (shared, unseen) = (count(&case["shared"]), count(&case["unseenEach"]));
        let (held, kept_out) = (count(&case["heldEach"]), case["keptOut"].as_bool().expect("kept out"));
        let (mut ada, ada_end) = bound_replica(limit, "history-room-ada").await;
        let (mut ben, ben_end) = bound_replica(limit, "history-room-ben").await;
        for value in 1..=shared {
            test_support::dispatch_test_command(&mut ada, set_n(value)).await.expect("shared");
        }
        deliver(&ada_end, &ben_end, &mut ben).await;
        assert!(!ben.peer_changes_refused(), "{name}: the shared history fits");
        for turn in 0..unseen {
            test_support::dispatch_test_command(&mut ada, set_n(1000 + turn)).await.expect("ada, unseen");
            test_support::dispatch_test_command(&mut ben, set_n(2000 + turn)).await.expect("ben, unseen");
        }
        deliver(&ada_end, &ben_end, &mut ben).await;
        deliver(&ben_end, &ada_end, &mut ada).await;
        for store in [&ada, &ben] {
            assert_eq!(store.envelope().vcs.edits.len(), held, "{name}");
            assert_eq!(store.peer_changes_refused(), kept_out, "{name}: kept out means said");
            print_document_pack(store.envelope()).await.expect("still saves");
        }
        if kept_out {
            assert!(test_support::dispatch_test_command(&mut ada, ArtifactCommand::Undo).await.is_err(), "{name}: a full history refuses undo too");
            continue;
        }
        test_support::dispatch_test_command(&mut ada, ArtifactCommand::Undo).await.expect("ada undoes");
        test_support::dispatch_test_command(&mut ben, ArtifactCommand::Undo).await.expect("ben undoes");
        deliver(&ada_end, &ben_end, &mut ben).await;
        deliver(&ben_end, &ada_end, &mut ada).await;
        for store in [&ada, &ben] {
            assert_eq!(store.envelope().vcs.edits.len() + store.envelope().transitions.iter().count(), count(&case["heldAfterBothUndo"]), "{name}");
            assert!(!store.peer_changes_refused(), "{name}: the reserve held for both");
        }
    }
}

/// 🔒️ A document one operation above the bound is read-only: nothing more is recorded, it prints and keeps what it shows.
#[semio_framework_async_macros::async_test]
async fn a_document_above_the_bound_is_read_only_and_still_saves() {
    let law = room_law("readOnly");
    let (limit, edits) = (count(&law["limit"]), count(&law["edits"]));
    let (mut store, _remote) = bound_replica(edits * 2, "history-room-read-only").await;
    for value in 1..=edits {
        test_support::dispatch_test_command(&mut store, set_n(value)).await.expect("room");
    }
    assert!(!store.history_read_only());
    store.limit_history_identities(limit);
    assert!(store.history_read_only());
    for command in [set_n(edits + 1), ArtifactCommand::Undo] {
        assert!(test_support::dispatch_test_command(&mut store, command).await.is_err(), "a read-only document records nothing");
    }
    assert_eq!(store.envelope().vcs.edits.len(), edits);
    assert_eq!(store.snapshot().expect("snapshot").n, Some(edits as i32));
    print_document_pack(store.envelope()).await.expect("a document above the bound still saves");
}
