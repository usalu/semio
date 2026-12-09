//! 🧾️ Independent actor law for underfunded durable journal admission.
extern crate semio_os_kernel as store;
use db_artifact::ArtifactAuthority;
use db_artifact_engine::{ArtifactEngine, ArtifactEngineConfig};
use db_policy::MailboxCapacities;
use semio_framework_value::{NativeEncodeControl, RetainedCloneGrant, RetainedWorkPoll, ValueError};
use semio_framework_value::native_encoding::{OriginalWorkAuthority, OriginalWorkRecipient, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalSourceTurnIdentity};
use std::sync::Arc;

#[test]
fn journal_cancellation_release_follows_the_last_strong_owner() {
    let cancellation = db_artifact_contract::WalJournalCancellation::default();
    let observer = cancellation.clone();
    let control = db_wal_log::WalCursorControl::for_journal(&observer, std::time::Instant::now() + std::time::Duration::from_secs(10), 1).unwrap();
    assert!(!control.is_cancelled());
    cancellation.cancel();
    assert!(control.is_cancelled());
    assert!(!cancellation.return_alias());
    drop(control);
    assert!(observer.return_alias());
}

struct BoundedWork;
impl OriginalWorkRecipient for BoundedWork {
    type Context<'turn,'source> = u64 where 'source:'turn;
    fn validate_context<'turn,'source>(&self, _: &u64) -> Result<(), ValueError> where 'source:'turn { Ok(()) }
    fn source_turn<'turn,'source>(&self, _: &u64) -> Option<OriginalSourceTurnIdentity> where 'source:'turn { None }
    fn admits<'reply,'turn,'source>(&mut self, limit: &mut u64, quote: OriginalWorkQuote<'reply>, observed: u64, additional: u64) -> OriginalWorkQuoteComplete<'reply> where 'source:'turn { quote.complete(Ok(observed.checked_add(additional).is_some_and(|total| total <= *limit))) }
    fn settle_partial<'reply,'turn,'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source:'turn { check.complete(Ok(())) }
    fn recover_partial<'reply,'turn,'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source:'turn { check.complete(Ok(())) }
}

fn decision_fixture() -> store::durable_group::DurableOwnedGroupJournalRecordV1 {
    let record=semio_os_store_durable_group_testing::durable_owned_group_journal_test_record(include_str!("../../../../../🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🧫️fixtures/🔣️.json"));
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧫️fixtures/📓️durable-group-journal/🔣️.json")).unwrap();
    assert_eq!(record.decision_sha256(),fixture["record"]["decisionSha256"].as_str().unwrap());
    assert_eq!(record.anchor_sha256(),fixture["record"]["anchorSha256"].as_str().unwrap());
    record
}

fn grant(copy: usize) -> store::os_store::one_item::ArtifactStoreOneItemGrant {
    store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: store::durable_group::DURABLE_OWNED_GROUP_STRUCTURAL_MAX_BYTES, maximum_release_bytes: store::durable_group::DURABLE_OWNED_GROUP_EVENT_MAX_BYTES, maximum_depth: 64 }
}

async fn authority() -> (ArtifactAuthority, Arc<semio_framework_async::WorkerPool>) {
    let pool=Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::InteractiveNative, 3)));
    let storage=Arc::new(db_storage::DbBackend::Memory(db_storage_memory::MemoryStorage::new(db_io_driver::db_io_test_pool()).await.unwrap()));
    let owner=ArtifactAuthority::spawn(pool.clone(),move || async move { ArtifactEngine::create_retained(protocol::ArtifactId("map-a".into()),storage,ArtifactEngineConfig::default(),0).await.map(Box::new) },MailboxCapacities::uniform(16)).await.unwrap();
    (owner,pool)
}

/// 🏗️ Drives the actual sink birth while retaining the original Pack on every denial.
fn birth_journal(sink:&mut dyn store::durable_group::DurableOwnedGroupJournalSinkV1, bytes:Vec<u8>, digest:&str)->Box<dyn store::durable_group::DurableOwnedGroupJournalCommitV1>{
    let mut original=Some(bytes);
    let pointer=original.as_ref().unwrap().as_ptr();
    let mut output=None;
    let selected=sink.birth_demand(digest).unwrap().physical().unwrap();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:selected.copy_bytes,maximum_capacity_bytes:selected.capacity_bytes,maximum_release_bytes:0,maximum_depth:selected.depth};
    let work=sink.birth_work().unwrap();
    let mut observer=|_|true;
    let mut native=NativeEncodeControl::new_retained(&mut observer);
    let mut issuer=OriginalWorkAuthority::new(BoundedWork);
    let mut denied=0;
    let blocked=issuer.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,work,|_,effect|sink.begin_commit_retained(&mut original,digest,&mut output,effect)))).unwrap().unwrap();
    assert!(blocked.is_none());
    assert_eq!(original.as_ref().unwrap().as_ptr(),pointer);
    assert!(output.is_none());
    let short=RetainedCloneGrant{maximum_capacity_bytes:selected.capacity_bytes-1,..grant};
    let mut funded=work;
    let (progress,actual)=issuer.with_loan(&mut funded,|loan|native.with_work_recipient(loan,|native|native.with_effect(short,work,|_,effect|{let progress=sink.begin_commit_retained(&mut original,digest,&mut output,effect);(progress,*effect.actual())}))).unwrap().unwrap().unwrap();
    assert_eq!(progress.unwrap(),Default::default());
    assert_eq!(actual,None);
    assert_eq!(original.as_ref().unwrap().as_ptr(),pointer);
    let mut funded=work;
    let (progress,actual)=issuer.with_loan(&mut funded,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,work,|_,effect|{let progress=sink.begin_commit_retained(&mut original,digest,&mut output,effect);(progress,*effect.actual())}))).unwrap().unwrap().unwrap();
    let progress=progress.unwrap();
    assert_eq!(actual,Some(progress.retained_capacity_bytes));
    assert_eq!(progress.retained_capacity_bytes,selected.capacity_bytes);
    assert_eq!(progress.copied_bytes,selected.copy_bytes);
    assert!(original.is_none());
    output.expect("funded original journal owner")
}

/// 🧳️ Returns the journal's exact actor alias while the sink pins the mailbox.
fn retire_journal(mut commit: Box<dyn store::durable_group::DurableOwnedGroupJournalCommitV1>, sink: &dyn store::durable_group::DurableOwnedGroupJournalSinkV1) {
    let mut observer=|_|true;
    let mut native=NativeEncodeControl::new_retained(&mut observer);
    let mut issuer=OriginalWorkAuthority::new(BoundedWork);
    let demand=commit.begin_close_demand().unwrap();
    let work=commit.begin_close_work().unwrap();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    let mut denied=0;
    assert!(issuer.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,work,|_,effect|commit.begin_close_retained(effect)))).unwrap().unwrap().is_none());
    let mut funded=work;
    let short=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant};
    let blocked=issuer.with_loan(&mut funded,|loan|native.with_work_recipient(loan,|native|native.with_effect(short,work,|_,effect|commit.begin_close_retained(effect)))).unwrap().unwrap().unwrap().unwrap();
    assert_eq!(blocked,Default::default());
    let mut funded=work;
    let progress=issuer.with_loan(&mut funded,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,work,|_,effect|commit.begin_close_retained(effect)))).unwrap().unwrap().unwrap().unwrap();
    assert_eq!(progress.copied_items,1);
    assert_eq!(progress.copied_bytes,demand.copy_bytes);
    for _ in 0..16 {
        if let Some(demand)=commit.transport_retirement_demand() {
            let pin=sink.transport_pin().expect("live sink pins its exact actor mailbox");
            let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
            let (wrong_address,_receiver)=db_actor::mailbox::<db_artifact_contract::ArtifactMessage>(MailboxCapacities::uniform(1));
            let mut work=1;
            let wrong=issuer.with_loan(&mut work,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,1,|_,effect|commit.retire_transport(&wrong_address,effect)))).unwrap().unwrap().unwrap();
            assert!(wrong.is_err(),"a different real mailbox cannot return this address");
            assert!(commit.transport_retirement_demand().is_some());
            let short=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant};
            let mut work=1;
            let stalled=issuer.with_loan(&mut work,|loan|native.with_work_recipient(loan,|native|native.with_effect(short,1,|_,effect|commit.retire_transport(pin,effect)))).unwrap().unwrap().unwrap().unwrap();
            assert_eq!(stalled,Default::default());
            assert!(commit.transport_retirement_demand().is_some());
            let mut denied=0;
            let blocked=issuer.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,1,|_,effect|commit.retire_transport(pin,effect)))).unwrap().unwrap();
            assert!(blocked.is_none());
            let mut work=1;
            let receipt=issuer.with_loan(&mut work,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,1,|_,effect|commit.retire_transport(pin,effect)))).unwrap().unwrap().unwrap().unwrap();
            assert_eq!(receipt.copied_items,1);
            assert_eq!(receipt.copied_bytes,demand.copy_bytes);
            assert_eq!(receipt.released_bytes,0);
            assert!(commit.terminal_is_empty());
            drop(commit);
            return;
        }
        let demand=commit.next_demand(4096).unwrap();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth.max(1)};
        let work=commit.next_computational_work(grant.maximum_copy_bytes).unwrap();
        let mut denied=0;
        let blocked=issuer.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,work,|_,effect|commit.close_step(grant.maximum_copy_bytes,effect)))).unwrap().unwrap();
        assert!(blocked.is_none());
        assert_eq!(commit.next_demand(4096).unwrap(),demand);
        let mut budget=work;
        let poll=issuer.with_loan(&mut budget,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,work,|_,effect|commit.close_step(grant.maximum_copy_bytes,effect)))).unwrap().unwrap().unwrap();
        let RetainedWorkPoll::Complete(turn)=poll else { panic!("the admitted journal close turn remains pending") };
        assert_eq!(turn.work,1);
        let progress=turn.result.unwrap().progress();
        assert!(progress.fits(grant));
        assert_eq!(progress.copied_items,1);
        assert_eq!(progress.released_bytes,demand.release_bytes);
    }
    panic!("the original journal did not return every owner");
}

async fn shutdown(authority:ArtifactAuthority,pool:&semio_framework_async::WorkerPool) {
    let mut terminal=None;
    for _ in 0..100_000 {
        if authority.shutdown_step(){drop(authority);pool.shutdown().unwrap();return}
        if terminal.is_none(){terminal=authority.take_terminal_job();}
        if let Some(job)=terminal.take(){if let Err(retained)=job.close(){terminal=Some(retained)}}
        semio_framework_async::yield_once().await;
    }
    panic!("journal authority shutdown did not finish");
}

fn retire_sink(sink: Box<dyn store::durable_group::DurableOwnedGroupJournalSinkV1>, authority: &ArtifactAuthority) {
    let bytes = std::mem::size_of_val(sink.as_ref());
    let pin = authority.journal_sink_transport_pin();
    let mut sink = Some(sink);
    assert!(store::durable_group::journal_sink_close_demand(&sink, &()).is_err());
    let mut observer = |_| true;
    let mut native = NativeEncodeControl::new_retained(&mut observer);
    let mut issuer = OriginalWorkAuthority::new(BoundedWork);
    let mut released = 0;
    for step in 0..2 {
        let demand = store::durable_group::journal_sink_close_demand(&sink, pin).unwrap();
        let work = store::durable_group::journal_sink_close_work(&sink, pin).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let mut denied = 0;
        assert!(issuer.with_loan(&mut denied, |loan| native.with_work_recipient(loan, |native| native.with_effect(grant, work, |_, effect| store::durable_group::close_journal_sink_owner(&mut sink, pin, effect)))).unwrap().unwrap().is_none());
        assert!(sink.is_some());
        let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
        let mut budget = work;
        let blocked = issuer.with_loan(&mut budget, |loan| native.with_work_recipient(loan, |native| native.with_effect(short, work, |_, effect| store::durable_group::close_journal_sink_owner(&mut sink, pin, effect)))).unwrap().unwrap().unwrap().unwrap();
        assert_eq!(blocked.progress(), Default::default());
        assert!(sink.is_some());
        let mut budget = work;
        let turn = issuer.with_loan(&mut budget, |loan| native.with_work_recipient(loan, |native| native.with_effect(grant, work, |_, effect| store::durable_group::close_journal_sink_owner(&mut sink, pin, effect)))).unwrap().unwrap().unwrap().unwrap();
        let progress = turn.progress();
        assert_eq!(progress.copied_bytes, demand.copy_bytes);
        assert_eq!(progress.released_bytes, if step == 0 { 0 } else { bytes });
        released += progress.released_bytes;
    }
    assert!(sink.is_none());
    assert_eq!(released, bytes);
}

#[semio_framework_async_macros::async_test]
async fn underfunded_decision_remains_resident_until_the_exact_pack_is_admitted() {
    let (authority,pool)=authority().await;
    let record=decision_fixture();
    let bytes=record.canonical_pack().to_vec();
    let digest=record.decision_sha256().to_owned();
    let mut sink=authority.durable_group_journal_sink(7);
    let mut commit=birth_journal(sink.as_mut(),bytes.clone(),&digest);
    assert!(commit.transport_retirement_demand().is_none());
    for _ in 0..3 { assert_eq!(commit.advance(grant(bytes.len()-1)).unwrap(),store::durable_group::DurableOwnedGroupJournalAdvanceV1::Pending); }
    let before=authority.checkpoint_publication_snapshot().await.unwrap();
    assert_eq!((before.frontier.head_seq,before.frontier.commit_seq),(0,0));
    let mut receipt=None;
    for _ in 0..100_000 {
        if let Some(demand) = commit.committed_receipt_demand() {
            let original = commit.committed_receipt().expect("resolved actor receipt remains resident");
            let pointers = (original.anchor_sha256.as_ptr(), original.decision_sha256.as_ptr());
            let physical = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let mut observer = |_| true;
            let mut native = NativeEncodeControl::new_retained(&mut observer);
            let mut issuer = OriginalWorkAuthority::new(BoundedWork);
            let mut denied = 0;
            assert!(issuer.with_loan(&mut denied, |loan| native.with_work_recipient(loan, |native| native.with_effect(physical, 1, |_, effect| commit.take_committed_receipt_into(&mut receipt, effect)))).unwrap().unwrap().is_none());
            let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..physical };
            let mut budget = 1;
            let blocked = issuer.with_loan(&mut budget, |loan| native.with_work_recipient(loan, |native| native.with_effect(short, 1, |_, effect| commit.take_committed_receipt_into(&mut receipt, effect)))).unwrap().unwrap().unwrap().unwrap();
            assert!(blocked.is_none() && receipt.is_none());
            assert_eq!((commit.committed_receipt().unwrap().anchor_sha256.as_ptr(), commit.committed_receipt().unwrap().decision_sha256.as_ptr()), pointers);
            let mut budget = 1;
            let progress = issuer.with_loan(&mut budget, |loan| native.with_work_recipient(loan, |native| native.with_effect(physical, 1, |_, effect| commit.take_committed_receipt_into(&mut receipt, effect)))).unwrap().unwrap().unwrap().unwrap().expect("funded original reply transfer");
            assert_eq!(progress.copied_bytes, demand.copy_bytes);
            let original = receipt.as_ref().unwrap();
            assert_eq!((original.anchor_sha256.as_ptr(), original.decision_sha256.as_ptr()), pointers);
            assert!(commit.committed_receipt().is_none());
            break;
        }
        match commit.advance(grant(bytes.len())).unwrap() {
            store::durable_group::DurableOwnedGroupJournalAdvanceV1::Pending=>{assert!(commit.transport_retirement_demand().is_none());semio_framework_async::yield_once().await},
            store::durable_group::DurableOwnedGroupJournalAdvanceV1::Committed(_)=>panic!("production actor must retain its original resolved receipt"),
            other=>panic!("underfunded decision did not commit: {other:?}"),
        }
    }
    assert_eq!(receipt.expect("funded decision commits").decision_sha256,digest);
    let after=authority.checkpoint_publication_snapshot().await.unwrap();
    assert_eq!((after.frontier.head_seq,after.frontier.commit_seq),(1,1));
    retire_journal(commit,sink.as_ref());
    retire_sink(sink, &authority);
    shutdown(authority,&pool).await;
}

#[semio_framework_async_macros::async_test]
async fn cancellation_wins_after_an_underfunded_turn() {
    let (authority,pool)=authority().await;
    let record=decision_fixture();
    let mut sink=authority.durable_group_journal_sink(9);
    let bytes=record.canonical_pack().to_vec();
    let extent=bytes.capacity();
    let mut commit=sink.begin_commit(bytes,record.decision_sha256().to_owned());
    assert_eq!(commit.advance(grant(0)).unwrap(),store::durable_group::DurableOwnedGroupJournalAdvanceV1::Pending);
    let demand=commit.cancel_demand().unwrap();
    let work=commit.cancel_work().unwrap();
    let physical=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    let mut observer=|_|true;
    let mut native=NativeEncodeControl::new_retained(&mut observer);
    let mut issuer=OriginalWorkAuthority::new(BoundedWork);
    let mut denied=0;
    let blocked=issuer.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|native.with_effect(physical,work,|_,effect|commit.cancel_retained(effect)))).unwrap().unwrap();
    assert!(blocked.is_none());
    assert_eq!(commit.advance(grant(0)).unwrap(),store::durable_group::DurableOwnedGroupJournalAdvanceV1::Pending);
    let mut funded=work;
    let receipt=issuer.with_loan(&mut funded,|loan|native.with_work_recipient(loan,|native|native.with_effect(physical,work,|_,effect|commit.cancel_retained(effect)))).unwrap().unwrap().unwrap().unwrap();
    assert_eq!(receipt.copied_items,1);
    assert_eq!(commit.advance(grant(0)).unwrap(),store::durable_group::DurableOwnedGroupJournalAdvanceV1::Pending);
    let demand=commit.pre_submission_absence_demand().expect("original unsubmitted cancellation selects its absence proof");
    let physical=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    let mut denied=0;
    assert!(issuer.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|native.with_effect(physical,1,|_,effect|commit.confirm_pre_submission_absence(effect)))).unwrap().unwrap().is_none());
    let short=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..physical};
    let mut funded=1;
    let blocked=issuer.with_loan(&mut funded,|loan|native.with_work_recipient(loan,|native|native.with_effect(short,1,|_,effect|commit.confirm_pre_submission_absence(effect)))).unwrap().unwrap().unwrap().unwrap();
    assert!(blocked.is_none());
    assert_eq!(commit.next_demand(4096).unwrap().release_bytes,extent);
    let mut funded=1;
    let progress=issuer.with_loan(&mut funded,|loan|native.with_work_recipient(loan,|native|native.with_effect(physical,1,|_,effect|commit.confirm_pre_submission_absence(effect)))).unwrap().unwrap().unwrap().unwrap().expect("funded original absence proof");
    assert_eq!(progress.copied_bytes,demand.copy_bytes);
    assert_eq!(progress.released_bytes,0);
    assert_eq!(commit.advance(grant(0)).unwrap(),store::durable_group::DurableOwnedGroupJournalAdvanceV1::Absent);
    assert_eq!(commit.next_demand(4096).unwrap().release_bytes,extent);
    let after=authority.checkpoint_publication_snapshot().await.unwrap();
    assert_eq!((after.frontier.head_seq,after.frontier.commit_seq),(0,0));
    retire_journal(commit,sink.as_ref());
    retire_sink(sink, &authority);
    shutdown(authority,&pool).await;
}

#[semio_framework_async_macros::async_test]
async fn rejected_decision_keeps_the_original_pack_for_funded_retirement() {
    let (authority,pool)=authority().await;
    let record=decision_fixture();
    let mut bytes=record.canonical_pack().to_vec();
    let invalid_claim="0".repeat(64);
    let backing=(bytes.as_ptr(),bytes.len(),bytes.capacity());
    assert!(matches!(store::durable_group::DurableOwnedGroupJournalRecordV1::admit_retained(&mut bytes,&invalid_claim),Err(store::durable_group::DurableOwnedGroupDecisionError::InvalidHash)));
    assert_eq!((bytes.as_ptr(),bytes.len(),bytes.capacity()),backing);
    let mut sink=authority.durable_group_journal_sink(11);
    let mut commit=sink.begin_commit(bytes,invalid_claim);
    assert!(matches!(commit.advance(grant(backing.1)).unwrap(),store::durable_group::DurableOwnedGroupJournalAdvanceV1::Rejected(_)));
    assert_eq!(commit.next_demand(4096).unwrap().release_bytes,backing.2);
    let after=authority.checkpoint_publication_snapshot().await.unwrap();
    assert_eq!((after.frontier.head_seq,after.frontier.commit_seq),(0,0));
    retire_journal(commit,sink.as_ref());
    retire_sink(sink, &authority);
    shutdown(authority,&pool).await;
}
