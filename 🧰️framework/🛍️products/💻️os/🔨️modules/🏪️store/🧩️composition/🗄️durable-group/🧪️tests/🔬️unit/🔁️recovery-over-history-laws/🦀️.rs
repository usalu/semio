/// 🔁️ Recovery over history laws: a parent reopened over a published checkpoint holds its earlier decisions in its log.

type DemoRecoveryOwners = DurableOwnedMapRecoveryOwnersV1<DemoSnapshot, DemoMutation, DemoSnapshot, DemoMutation, DemoSnapshot, DemoMutation>;

/// 🧾️ The committed record and receipt the journal holds for `decision`.
fn committed(decision: &DurableOwnedThreeMemberDecisionV1, transaction_id: u64) -> (DurableOwnedGroupJournalRecordV1, DurableOwnedGroupJournalReceiptV1) {
    let record = DurableOwnedGroupJournalRecordV1::admit_canonical(decision.encode_pack()).expect("committed record stays canonical");
    (record, DurableOwnedGroupJournalReceiptV1 { anchor_sha256: decision.anchor_sha256.clone(), decision_sha256: decision.decision_sha256.clone(), transaction_id, segment_index: 0 })
}

/// ▶️ Replays one journaled decision that the Stores have not taken yet, to its acknowledged end.
fn replayed((parent, drawing, value): (ArtifactStore<DemoSnapshot, DemoMutation>, ArtifactStore<DemoSnapshot, DemoMutation>, ArtifactStore<DemoSnapshot, DemoMutation>), decision: &DurableOwnedThreeMemberDecisionV1, transaction_id: u64) -> DemoRecoveryOwners {
    let (record, receipt) = committed(decision, transaction_id);
    let mut host = match DurableOwnedMapRecoveryAdmissionV1::new(parent, drawing, value).restore_untrusted_committed_record(&record, receipt.clone()).unwrap_or_else(|_| panic!("an unpublished decision meets its base frontiers")) {
        DurableOwnedMapRecoveryStartV1::Apply(host) => host,
        DurableOwnedMapRecoveryStartV1::AlreadyApplied(_) => panic!("an unpublished decision cannot report already applied"),
    };
    let grant = copy_grant(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES);
    for _ in 0..4096 {
        match receive_turn(|receiving| host.advance(grant, receiving)) {
            DurableOwnedMapRecoveryAdvanceV1::AwaitingAcknowledgement => assert!(host.acknowledge_restoration(&receipt)),
            DurableOwnedMapRecoveryAdvanceV1::Complete => break,
            DurableOwnedMapRecoveryAdvanceV1::Fault(error) => panic!("recovery over history faulted: {error}"),
            _ => {}
        }
    }
    host.take_terminal_owners().expect("acknowledged recovery returns all three Stores")
}

/// ⏭️ Skips a decision the reopened parent already lists.
fn skipped((parent, drawing, value): (ArtifactStore<DemoSnapshot, DemoMutation>, ArtifactStore<DemoSnapshot, DemoMutation>, ArtifactStore<DemoSnapshot, DemoMutation>), decision: &DurableOwnedThreeMemberDecisionV1, transaction_id: u64) -> DemoRecoveryOwners {
    let (record, receipt) = committed(decision, transaction_id);
    match DurableOwnedMapRecoveryAdmissionV1::new(parent, drawing, value).restore_untrusted_committed_record(&record, receipt).unwrap_or_else(|_| panic!("a published decision is recognised")) {
        DurableOwnedMapRecoveryStartV1::AlreadyApplied(owners) => owners,
        DurableOwnedMapRecoveryStartV1::Apply(_) => panic!("a published decision must not apply twice"),
    }
}

/// 🔌️ Mounts as a restarted committer does: the parent reopened over the published checkpoint pair, the members built anew.
async fn mounted_over(pack: &[u8], spr: &[u8]) -> (ArtifactStore<DemoSnapshot, DemoMutation>, ArtifactStore<DemoSnapshot, DemoMutation>, ArtifactStore<DemoSnapshot, DemoMutation>) {
    let (mut unused, drawing, value) = owned_three_stores().await;
    close_demo_artifact_store(&mut unused);
    let actor = semio_os_spr::ActorId(fixture()["openedActor"].as_str().expect("declared opened group actor").into());
    let parent = store_from_pair::<DemoSnapshot, DemoMutation>(pack, spr, actor, || Ok(demo_closable_store_owners()), None, &mut |_| std::ops::ControlFlow::Continue(())).await.expect("parent reopens over its history");
    (parent, drawing, value)
}

fn close_three(mut owners: DemoRecoveryOwners) {
    close_demo_artifact_store(&mut owners.value);
    close_demo_artifact_store(&mut owners.drawing);
    close_demo_artifact_store(&mut owners.parent);
}

#[semio_framework_async_macros::async_test]
async fn a_decision_the_reopened_parent_history_lists_is_already_applied() {
    let stores = owned_three_stores().await;
    let decision = bound_three(&stores.0, &stores.1, &stores.2).decision().clone();
    let applied = replayed(stores, &decision, 1);
    let published = print_document_pack(applied.parent.envelope()).await.expect("published checkpoint pair");
    close_three(applied);

    let reopened = skipped(mounted_over(&published.pack, &published.spr).await, &decision, 1);
    assert_eq!(reopened.parent.snapshot_ref().n, Some(7), "the published edit stays applied once");
    close_three(reopened);
}

#[semio_framework_async_macros::async_test]
async fn a_restart_between_two_approvals_skips_the_published_one_and_replays_the_journaled_one() {
    let stores = owned_three_stores().await;
    let first = bound_three(&stores.0, &stores.1, &stores.2).decision().clone();
    let applied = replayed(stores, &first, 1);
    let published = print_document_pack(applied.parent.envelope()).await.expect("published checkpoint pair");
    close_three(applied);

    let mut mounted = mounted_over(&published.pack, &published.spr).await;
    let second = bound_three_from(&mounted.0, &mounted.1, &mounted.2, 4).decision().clone();
    close_demo_artifact_store(&mut mounted.2);
    close_demo_artifact_store(&mut mounted.1);
    close_demo_artifact_store(&mut mounted.0);

    let restarted = skipped(mounted_over(&published.pack, &published.spr).await, &first, 1);
    let recovered = replayed((restarted.parent, restarted.drawing, restarted.value), &second, 2);
    let republished = print_document_pack(recovered.parent.envelope()).await.expect("second checkpoint pair");
    let history = semio_os_spr::decode_history(&republished.spr, &semio_os_spr::DecodeOptions::default()).await.expect("second history");
    assert_eq!(history.edits.len(), 2, "both approvals are listed once");
    close_three(recovered);
}

/// 🔓️ A crash between the decision and its publication after a checkout: recovery registers the new line from the
/// checked-out head it meets, and every member shows the group's edit.
#[semio_framework_async_macros::async_test]
async fn a_group_decided_on_checked_out_members_is_shown_by_all_after_recovery() {
    let (mut parent, mut drawing, mut value) = owned_three_stores().await;
    for store in [&mut parent, &mut drawing, &mut value] {
        let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
        let mut identity = semio_os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(usize::MAX / 2, &mut observer).expect("declared identity authority").with_work_lender(Box::new(semio_os_vcs::io::binary::entity_identity::testing::FixtureIdentityWork::new()));
        for n in [1, 2] {
            store.dispatch(semio_os_store_space_schema::ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n })], transaction: None }, &mut identity).await.expect("an edit");
            store.dispatch(semio_os_store_space_schema::ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() }, &mut identity).await.expect("a checkpoint");
        }
        let first = store.envelope().vcs.checkpoints[0].id.clone();
        store.dispatch(semio_os_store_space_schema::ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }, &mut identity).await.expect("checkout");
    }
    let decision = bound_three(&parent, &drawing, &value).decision().clone();
    let owners = replayed((parent, drawing, value), &decision, 1);
    for (store, n) in [(&owners.parent, 7), (&owners.drawing, 11), (&owners.value, 13)] {
        assert_eq!((store.snapshot_ref().n, store.envelope().viewer_checkpoint_id.clone(), store.envelope().active_alternative_id.is_some(), store.envelope().vcs.alternatives.len()), (Some(n), None, true, 1));
    }
    close_three(owners);
}
