//! 📍️ Private fixture for one held parent comparison and forced WAL commit.
use super::*;

#[semio_framework_async_macros::async_test]
async fn held_parent_snapshot_refuses_stale_and_fsyncs_one_equal_member_record() {
    use db_artifact_contract::{MemberEventHeader, MemberEventIdentityRef, MemberEventWalIngress, MemberEventWalReader};
    use std::time::{Duration, Instant};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let fields = &fixture["identity"];
    let field = |key: &str| fields[key].as_str().unwrap();
    let identity = MemberEventIdentityRef { space: field("space"), parent: field("parent"), owner: field("owner"), slot: field("slot"), child_id: field("child"), artifact_id: field("artifact"), artifact_kind: field("kind"), standard: field("standard"), subset: field("subset"), actor: field("actor"), mutation: field("mutation") };
    let payload: Vec<u8> = fixture["payload"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let storage = storage().await;
    let document = document_id().await;
    let mut engine = ArtifactEngine::create_retained(document.clone(), storage.clone(), ArtifactEngineConfig::default(), 0).await.unwrap();
    let snapshot = engine.checkpoint_publication_snapshot().await;
    let initial_tx = engine.wal.next_tx_id;
    let credit = db_io_core::DbIoCredit { pages: 0, bytes: 0, items: 0, controls: 1 };
    let operation = db_io_core::db_io_operation_reserve(credit).unwrap();
    let cancelled = StdArc::new(std::sync::atomic::AtomicBool::new(false));
    let mut control = db_wal_log::WalCursorControl::new(cancelled.clone(), Instant::now() + Duration::from_secs(30), 1000).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut expected = snapshot.clone();
        expected.frontier.epoch += case["epoch_delta"].as_u64().unwrap();
        let header = MemberEventHeader::new(&expected, identity, payload.len(), payload.len()).unwrap();
        let mut ingress = MemberEventWalIngress::new(operation, &header, &payload, db_io_core::DB_IO_MAX_READ_BYTES as usize, &control).unwrap();
        let event = loop { if let Some(event) = ingress.advance(&mut control).unwrap() { break event } };
        let mut authorized = identity;
        if case["foreign_child"].as_bool().unwrap_or(false) { authorized.child_id = "other-child"; }
        let capability = crate::member_commit::MemberCommitCapability::fixture(&expected, authorized);
        let mut owner = crate::member_commit::MemberCommitOwner::fixture(capability, event);
        cancelled.store(true, std::sync::atomic::Ordering::Release);
        assert!(owner.submit(&mut engine, &mut control, 1).await.is_err());
        assert_eq!(owner.phase(), crate::member_commit::MemberCommitPhase::Ready);
        cancelled.store(false, std::sync::atomic::Ordering::Release);
        let decision = owner.submit(&mut engine, &mut control, 1).await.unwrap();
        let committed = matches!(decision, crate::member_commit::MemberCommitDecision::Committed { .. });
        assert_eq!(committed, case["committed"].as_bool().unwrap(), "{}", case["id"]);
        if committed {
            assert_eq!(owner.phase(), crate::member_commit::MemberCommitPhase::Committed);
            assert!(owner.submit(&mut engine, &mut control, 1).await.is_err());
        } else {
            assert_eq!(decision, crate::member_commit::MemberCommitDecision::Stale);
            assert_eq!(owner.phase(), crate::member_commit::MemberCommitPhase::Ready);
            assert_eq!(engine.wal.next_tx_id, initial_tx);
        }
        while owner.close_step(&mut control).unwrap() {}
    }
    assert_eq!(engine.wal.next_tx_id, initial_tx + 1);
    db_io_core::db_io_operation_return(operation, credit).unwrap();
    let wal = storage.wal().await;
    let replay_control = db_wal_log::WalCursorControl::new(StdArc::new(std::sync::atomic::AtomicBool::new(false)), Instant::now() + Duration::from_secs(30), 100_000).unwrap();
    let mut cursor = db_wal_log::WalCommittedCursor::open(&wal, &snapshot.frontier.document, replay_control).await.unwrap();
    let mut count = 0;
    loop {
        cursor.renew_step().unwrap();
        match cursor.next_transaction_step().await.unwrap() {
            db_wal_log::WalCommittedStep::Yield => { semio_framework_async::yield_once().await; },
            db_wal_log::WalCommittedStep::Done => break,
            db_wal_log::WalCommittedStep::Transaction(mut transaction) => {
                count += 1;
                assert_eq!(transaction.transaction_id(), initial_tx);
                assert_eq!(transaction.record_count(), 1);
                loop {
                    match transaction.next_record_step().unwrap() {
                        db_wal_log::WalCommittedRecordStep::Yield => { transaction.replenish(Instant::now() + Duration::from_secs(2), 65_536).unwrap(); },
                        db_wal_log::WalCommittedRecordStep::Done => break,
                        db_wal_log::WalCommittedRecordStep::Record(_) => {
                            let (record, control) = transaction.record_and_control().unwrap();
                            let db_wal_log::WalRecord::Event(bytes) = record else { panic!("expected one event") };
                            let mut reader = MemberEventWalReader::new(bytes);
                            while !reader.advance(control).unwrap() {}
                            let view = reader.view(payload.len()).unwrap();
                            assert!(view.parent.matches(&snapshot));
                            assert_eq!(view.identity, identity);
                            while transaction.close_record_step().unwrap() {}
                        }
                    }
                }
                transaction.finish().unwrap();
            }
        }
    }
    assert_eq!(count, fixture["committed_records"].as_u64().unwrap());
    while cursor.close_owner_step().unwrap() {}
    assert!(cursor.terminal_is_empty());
    drop(cursor);
    drop(wal);
    std::future::poll_fn(|cx| engine.poll_close(cx)).await.unwrap();
}
