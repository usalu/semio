// 📸️ Group envelope read, canonical revision and remote ingest laws: the compound envelope read fixtures and laws, the canonical runtime seed and revision, the rejected remote ingest and the checkpoint transitions.

//#region 📸️CompoundEnvelopeReadLaws
struct GroupReadTriggerSnapshot {
    value: i32,
    commit: Option<Arc<Mutex<semio_os_vcs::ArtifactGroupVisibilityOwner>>>,
    reads: Arc<std::sync::atomic::AtomicUsize>,
}

impl ToValue for GroupReadTriggerSnapshot {
    fn to_value(&self) -> DslValue {
        self.reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Some(owner) = self.commit.as_ref() {
            owner.lock().expect("injected serializer decision").commit();
        }
        self.value.to_value()
    }
}

fn group_read_fixture_edit(id: &str) -> Edit<()> {
    Edit { line: None, id: id.into(), actor: None, forwards: Vec::new(), inverse: Vec::new().into(), mutation_meta: Vec::new(), verb: None, sequence_number: 0, started_at: String::new(), finished_at: None }
}

fn group_read_fixture_envelope(snapshot: GroupReadTriggerSnapshot) -> ArtifactEnvelope<GroupReadTriggerSnapshot, ()> {
    let mut edits = ArtifactHistoryLedger::new();
    edits.try_push(group_read_fixture_edit("initial")).unwrap();
    ArtifactEnvelope::from_owners(ArtifactEnvelopeOwners {
        schema: "group-read/v1".into(),
        id: "group-reader".into(),
        vcs: ArtifactVcs { genesis: AdmittedArtifactGenesis::from_decoded_pack(snapshot, vec![0]), edits, changes: ArtifactHistoryLedger::new(), checkpoints: ArtifactHistoryLedger::new(), alternatives: ArtifactHistoryLedger::new() },
        backbone: None,
        active_alternative_id: None,
        cursor: Some(ArtifactCursor::new(vec!["initial".into()], Vec::new(), None)),
        dialect: None,
        migrated_from: None,
        owner: None,
        lanes: protocol::HistoryFoldIndex::new(),
        viewer_checkpoint_id: None,
        edit_messages: ArtifactEditMessageLedger::new(),
        conflicts: Vec::new(),
        transitions: semio_os_vcs::ArtifactHistoryLedger::new(),
        history_shape: semio_os_spr::HistoryShape::Document,
        open_transaction: None,
    })
}

/// 📏️ Drives an original owner within the caller's separately declared five-axis policy.
fn drive_retirement_within(owner: &mut dyn ErasedSnapshotRetirement, grant: RetainedCloneGrant) {
    for _ in 0..4096 {
        if owner.terminal_is_empty() { return; }
        owner.next_copy_byte_demand().expect("fallible current copy frontier");owner.next_capacity_byte_demand(grant.maximum_copy_bytes).expect("fallible current capacity frontier");owner.next_release_byte_demand().expect("fallible current release frontier");owner.next_depth_demand().expect("fallible current depth frontier");
        let(step,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||invoked_turn(grant,|effect|owner.close_step(effect.grant().maximum_copy_bytes,effect)).result.expect("supplied retirement turn"));
        assert!(step.progress().fits(grant));assert_eq!((allocated,released),(step.progress().retained_capacity_bytes,step.progress().released_bytes));
        if matches!(step,RetainedCloneStep::Complete(_)) { assert!(owner.terminal_is_empty());return; }
    }
    panic!("original owner did not reach terminal empty within bounded supplied turns");
}

fn close_group_read_fixture(envelope: ArtifactEnvelope<GroupReadTriggerSnapshot, ()>) {
    let mut owners = envelope.into_owners();
    let mut cursor = ArtifactStoreCursorRetirement::new(owners.cursor.take().unwrap());
    test_support::drive_retirement(&mut cursor).expect("group read fixture cursor reaches its terminal-empty witness under its quoted demands");
    assert!(cursor.terminal_is_empty());
    while owners.vcs.edits.pop().is_some() {}
}

#[test]
fn retained_group_envelope_read_captures_history_and_cursor_before_decision() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧫️fixtures/📖️group-read.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let owner = Arc::new(Mutex::new(semio_os_vcs::ArtifactGroupVisibilityOwner::new()));
        let view = owner.lock().unwrap().view();
        let inject_commit = case["capture"] == "pending" && case["decision"] == "committed";
        let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut envelope = group_read_fixture_envelope(GroupReadTriggerSnapshot { value: 0, commit: inject_commit.then(|| owner.clone()), reads: reads.clone() });
        let prepared_ids: Vec<String> = serde_json::from_value(fixture["prepared"]["appliedEditIds"].clone()).unwrap();
        envelope.cursor.as_mut().unwrap().stage_group_owned(ArtifactCursorOwners { applied_edit_ids: prepared_ids.clone().into(), redo_edit_ids: Vec::new().into(), checkpoint_id: None }, &view).unwrap();
        for id in &prepared_ids[1..] {
            let reservation = envelope.vcs.edits.reserve_group_one(&view).unwrap();
            envelope.vcs.edits.stage_group_reserved(reservation, group_read_fixture_edit(id), &view).unwrap();
        }
        if case["capture"] == "committed" {
            assert!(owner.lock().unwrap().commit());
        }
        let read = envelope.capture_read().unwrap();
        if case["decision"] == "aborted" {
            assert!(owner.lock().unwrap().abort());
        }
        if inject_commit { assert!(owner.lock().unwrap().commit()); }
        let captured: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&read)).unwrap();
        let fresh: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&envelope.capture_read().unwrap())).unwrap();
        assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 0);
        for (value, selector) in [(&captured, "captured"), (&fresh, "fresh")] {
            let expected = &fixture[case[selector].as_str().unwrap()];
            let actual_ids: Vec<_> = value["vcs"]["edits"].as_array().unwrap().iter().map(|edit| edit["id"].clone()).collect();
            assert_eq!(serde_json::json!(actual_ids), expected["history"], "{} {selector}", case["id"]);
            assert_eq!(value["cursor"]["appliedEditIds"], expected["appliedEditIds"], "{} {selector}", case["id"]);
        }
        drop(read);
        let retired_cursor = if view.committed() {
            envelope.vcs.edits.adopt_group(&view).unwrap();
            envelope.cursor.as_mut().unwrap().adopt_group_owned(&view).unwrap()
        } else {
            owner.lock().unwrap().abort();
            while envelope.vcs.edits.abort_group_one(&view).unwrap().is_some() {}
            envelope.cursor.as_mut().unwrap().abort_group_owned(&view).unwrap()
        };
        let mut retirement = ArtifactStoreCursorRetirement::new(ArtifactCursor::from_owners(retired_cursor));
        test_support::drive_retirement(&mut retirement).expect("retired group cursor reaches its terminal-empty witness under its quoted demands");
        assert!(retirement.terminal_is_empty());
        close_group_read_fixture(envelope);
    }
}

#[test]
fn retained_group_envelope_read_rejects_foreign_cursor_visibility_before_serialization() {
    let mut history_owner = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
    let history = history_owner.view();
    let mut cursor_owner = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
    let cursor = cursor_owner.view();
    let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut envelope = group_read_fixture_envelope(GroupReadTriggerSnapshot { value: 0, commit: None, reads: reads.clone() });
    let reservation = envelope.vcs.edits.reserve_group_one(&history).unwrap();
    envelope.vcs.edits.stage_group_reserved(reservation, group_read_fixture_edit("foreign"), &history).unwrap();
    envelope.cursor.as_mut().unwrap().stage_group_owned(ArtifactCursorOwners::default(), &cursor).unwrap();
    assert!(envelope.capture_read().is_err());
    assert!(envelope.capture_read().map(|read| semio_framework_pack_json::to_json_string(&read)).is_err());
    assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 0);
    history_owner.abort();
    cursor_owner.abort();
    while envelope.vcs.edits.abort_group_one(&history).unwrap().is_some() {}
    drop(envelope.cursor.as_mut().unwrap().abort_group_owned(&cursor).unwrap());
    close_group_read_fixture(envelope);
}

//#endregion 📸️CompoundEnvelopeReadLaws

#[semio_framework_async_macros::async_test]
async fn retained_group_cursor_shares_history_visibility_and_retires_displaced_roots() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧫️fixtures/🎯️group-cursor.json")).expect("group cursor fixture");
    let mut cursor: ArtifactCursor = serde_json::from_value(fixture["before"].clone()).expect("independent old cursor");
    let next: ArtifactCursorOwners = serde_json::from_value(fixture["after"].clone()).expect("independent next cursor");
    let mut owner = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
    let view = owner.view();
    let mut history = ArtifactHistoryLedger::new();
    history.try_push("initial".to_string()).expect("old history");
    cursor.stage_group_owned(next, &view).expect("retained prepared cursor");
    for id in ["member-a", "member-b"] {
        let reservation = history.reserve_group_one(&view).expect("one history reservation");
        history.stage_group_reserved(reservation, id.to_string(), &view).expect("one prepared history record");
        assert_eq!(serde_json::to_value(&cursor).expect("old cursor serialization"), fixture["before"]);
        assert_eq!(cursor.applied_edit_ids.len(), 1);
        assert_eq!(history.len(), 1);
    }
    let held_before_commit: &ArtifactCursorOwners = &cursor;
    let held_history = history.iter();
    assert!(owner.commit());
    assert_eq!(held_before_commit.applied_edit_ids, ["initial".to_string()]);
    assert_eq!(held_history.cloned().collect::<Vec<_>>(), vec!["initial"]);
    assert_eq!(serde_json::to_value(&cursor).expect("committed cursor serialization"), fixture["after"]);
    assert_eq!(cursor.applied_edit_ids, history.iter().cloned().collect::<Vec<_>>());
    assert!(cursor.abort_group_owned(&view).is_err());
    let displaced = cursor.adopt_group_owned(&view).expect("exact displaced cursor owner");
    history.adopt_group(&view).expect("nonpublishing history adoption");
    assert_eq!(serde_json::to_value(&cursor).expect("adopted cursor serialization"), fixture["after"]);
    let mut retirement = ArtifactStoreCursorRetirement::new(ArtifactCursor::from_owners(displaced));
    drive_retirement_within(&mut retirement, RetainedCloneGrant { maximum_items:fixture["maximumItems"].as_u64().expect("item grant") as usize,maximum_copy_bytes:fixture["maximumBytes"].as_u64().expect("logical byte work") as usize,..physical_test_close_grant() });
    assert!(retirement.terminal_is_empty());
    while history.pop().is_some() {}
    assert!(history.terminal_is_empty());
    let mut abort_owner = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
    let abort_view = abort_owner.view();
    let mut wrong_owner = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
    let wrong_view = wrong_owner.view();
    let next: ArtifactCursorOwners = serde_json::from_value(fixture["before"].clone()).expect("cancelled cursor owner");
    cursor.stage_group_owned(next, &abort_view).expect("unpublished next cursor");
    assert!(wrong_owner.abort());
    assert!(cursor.abort_group_owned(&wrong_view).is_err());
    assert!(abort_owner.abort());
    let cancelled = cursor.abort_group_owned(&abort_view).expect("returned exact uncommitted owner");
    assert_eq!(serde_json::to_value(cancelled).expect("cancelled owner oracle"), fixture["before"]);
    assert_eq!(serde_json::to_value(cursor).expect("unchanged committed cursor"), fixture["after"]);
}

#[semio_framework_async_macros::async_test]
async fn retained_group_cursor_empty_base_and_dropped_publisher_return_every_staged_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧫️fixtures/🎯️group-cursor.json")).expect("group cursor fixture");
    let mut cursor = ArtifactCursor::default();
    let mut history = ArtifactHistoryLedger::<String>::new();
    let owner = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
    let view = owner.view();
    let next: ArtifactCursorOwners = serde_json::from_value(fixture["after"].clone()).expect("prepared cursor");
    cursor.stage_group_owned(next, &view).expect("staged empty-base cursor");
    #[cfg(not(target_arch = "wasm32"))]
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cursor.applied_edit_ids.push("forbidden".into()))).is_err(), "DerefMut cannot expose either root while staged");
    let reservation = history.reserve_group_one(&view).expect("reserved but not staged slot");
    assert!(cursor.applied_edit_ids.is_empty() && history.is_empty());
    assert_eq!(serde_json::to_value(&cursor).expect("empty cursor"), serde_json::json!({}));
    drop(owner);
    assert!(!view.pending() && !view.committed(), "dropping the unique publisher aborts the decision without dropping staged payloads");
    history.cancel_reservation(reservation).expect("exact cancelled reservation");
    assert_eq!(history.abort_group_one(&view), Ok(None));
    assert!(history.terminal_is_empty());
    let cancelled = cursor.abort_group_owned(&view).expect("exact staged cursor survives publisher drop");
    assert_eq!(serde_json::to_value(&cancelled).expect("cancelled owner"), fixture["after"]);
    let mut retirement = ArtifactStoreCursorRetirement::new(ArtifactCursor::from_owners(cancelled));
    drive_retirement_within(&mut retirement, physical_test_close_grant());
    assert!(retirement.terminal_is_empty());
    assert!(cursor.applied_edit_ids.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn canonical_runtime_seed_retains_duplicate_owners_and_preflights_before_building() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧫️fixtures/🌱️runtime-seed.json")).expect("runtime seed fixture");
    let ids: Vec<MutationId> = serde_json::from_value::<Vec<String>>(fixture["identities"].clone()).expect("fixture identities").into_iter().map(MutationId).collect();
    let expected: Vec<String> = serde_json::from_value(fixture["applied"].clone()).expect("independent fixture applied identities");
    let retired: Vec<String> = serde_json::from_value(fixture["retired"].clone()).expect("independent fixture duplicate identities");
    semio_os_store_engine::lifted_store::ArtifactStore::<DemoSnapshot, DemoMutation>::preflight_runtime_seed(&ids).expect("duplicate identities are valid existing authority");
    let (mut dag, duplicates) = semio_os_store_engine::lifted_store::ArtifactStore::<DemoSnapshot, DemoMutation>::adopt_runtime_seed(ids);
    assert_eq!(duplicates, retired);
    let mut applied = Vec::new();
    while let Some(semio_os_spr::MutationDagCloseOwner::Identity(id)) = dag.take_one_close_owner() {
        applied.push(id);
    }
    applied.reverse();
    assert_eq!(applied, expected);
    assert!(dag.terminal_is_empty());
    let mut retirement = ArtifactStoreStringVectorRetirement::new(duplicates);
    drive_retirement_within(&mut retirement, RetainedCloneGrant { maximum_items:fixture["maximumItems"].as_u64().expect("item grant") as usize,maximum_copy_bytes:fixture["maximumBytes"].as_u64().expect("logical byte work") as usize,..physical_test_close_grant() });
    assert!(retirement.terminal_is_empty());
    let oversized = vec![MutationId("x".repeat(semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES + 1))];
    assert!(semio_os_store_engine::lifted_store::ArtifactStore::<DemoSnapshot, DemoMutation>::preflight_runtime_seed(&oversized).is_err());
    let saturated: Vec<_> = (0..=semio_os_spr::causal::MUTATION_DAG_CAPACITY).map(|index| MutationId(index.to_string())).collect();
    assert!(semio_os_store_engine::lifted_store::ArtifactStore::<DemoSnapshot, DemoMutation>::preflight_runtime_seed(&saturated).is_ok(), "a history above the bound opens");
    let (mut full, above) = semio_os_store_engine::lifted_store::ArtifactStore::<DemoSnapshot, DemoMutation>::adopt_runtime_seed(saturated);
    assert_eq!(above.len(), 1);
    while full.take_one_close_owner().is_some() {}
    assert!(full.terminal_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn canonical_revision_distinguishes_interior_aba_across_load_and_reset() {
    let mut original = ArtifactStore::bare(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "revision-aba", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    original.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
    for n in [1, 2, 3] {
        test_support::dispatch_test_command(&mut original, ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n })], transaction: None }).await.expect("seed revision edit");
    }
    let original_revision = original.content_revision().await;
    let mut changed = owned_test_envelope(&original).await;
    changed.vcs.edits[1].forwards = vec![DemoMutation::SetN(SetN { n: 99 })];
    changed.vcs.edits[1].inverse = vec![DemoMutation::AssignN(AssignN { n: Some(1) })].into();
    changed.vcs.edits[2].inverse = vec![DemoMutation::AssignN(AssignN { n: Some(99) })].into();

    let mut loaded = ArtifactStore::bare(changed).await;
    loaded.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error,_)|panic!("funded complete test catalog install refused: {error}"));
    assert_eq!(original.snapshot().expect("original snapshot").n, loaded.snapshot().expect("loaded snapshot").n, "interior ABA keeps the same materialized endpoint");
    assert_ne!(original_revision, loaded.content_revision().await, "canonical identity must cover the changed interior edit, not only cursor endpoints");

    original.reset(owned_test_envelope(&loaded).await).await.expect("reset changed history");
    assert_eq!(original.content_revision().await, loaded.content_revision().await, "reset reconstruction must recover the canonical loaded identity");
    close_demo_artifact_store(&mut loaded);
    close_demo_artifact_store(&mut original);
}


#[semio_framework_async_macros::async_test]
async fn rejected_remote_ingest_keeps_state_and_dag_unpoisoned() {
    let mut store = ArtifactStore::new(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), &semio_os_store_testing_doubles::DemoMemberStoreProducer::<_>::new()).await;
    let valid = foreign_mutation_envelope("peer", DemoMutation::SetN(SetN { n: 7 })).await;
    let mut malformed = valid.clone();
    malformed.diff.payload = semio_framework_value::paged::PagedBytes::try_from_slice(&[0xff]).unwrap();
    let before = owned_test_envelope(&store).await;

    assert!(store.ingest_remote(malformed).await.is_err(), "malformed remote data must reject before committing the DAG or history");
    assert_eq!(store.envelope(), &before);
    assert_eq!(store.snapshot().expect("unchanged snapshot"), DemoSnapshot { n: Some(0) });

    store.ingest_remote(valid).await.expect("the rejected envelope must not poison its mutation id in the DAG");
    assert_eq!(store.snapshot().expect("accepted snapshot"), DemoSnapshot { n: Some(7) });
    retire_demo_envelope(before);
}

#[semio_framework_async_macros::async_test]
async fn remote_ingest_requires_duplicate_mutation_payload_equivalence() {
    let mut store = ArtifactStore::new(create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), &semio_os_store_testing_doubles::DemoMemberStoreProducer::<_>::new()).await;
    let accepted = foreign_mutation_envelope("peer", DemoMutation::SetN(SetN { n: 2 })).await;
    store.ingest_remote(accepted.clone()).await.expect("first remote envelope");
    let before = owned_test_envelope(&store).await;

    store.ingest_remote(accepted.clone()).await.expect("an exact duplicate is idempotent");
    let mut conflict = foreign_mutation_envelope("peer", DemoMutation::SetN(SetN { n: 9 })).await;
    conflict.mutation_id = accepted.mutation_id.clone();
    let error = store.ingest_remote(conflict).await.expect_err("the same mutation id may not carry a different payload");
    assert!(matches!(error, VcsError::ValidationFailed(message) if message.contains("conflicts with its established payload")));
    assert_eq!(store.envelope(), &before);
    assert_eq!(store.snapshot().expect("unchanged snapshot"), DemoSnapshot { n: Some(2) });
    retire_demo_envelope(before);
}

#[semio_framework_async_macros::async_test]
async fn a_remote_transition_repeating_a_known_id_with_another_payload_is_refused_without_mutation() {
    let mut author = fresh_demo_store().await;
    test_support::dispatch_test_command(&mut author, ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 1 })], transaction: None }).await.expect("author edit");
    test_support::dispatch_test_command(&mut author, ArtifactCommand::Undo).await.expect("author undo");
    let events = author.event_log().expect("author event log");
    let mut replica = fresh_demo_store().await;
    for event in events.clone() {
        replica.ingest_remote(event).await.expect("replica ingests the author's events");
    }
    assert_eq!(replica.snapshot().expect("replica snapshot"), DemoSnapshot { n: Some(0) }, "the replicated revert withdraws the edit");
    let before = owned_test_envelope(&replica).await;
    let mut forged = events.last().expect("the revert transition").clone();
    let semio_os_spr::HistoryTransition::Revert { mutation_ids } = semio_os_spr::history_transition_from_envelope(&forged).expect("decode").expect("a transition") else { panic!("the last event is the revert") };
    forged.diff.payload = semio_framework_value::paged::PagedBytes::try_from_slice(&semio_os_spr::encode_history_transition(&semio_os_spr::HistoryTransition::Reinstate { mutation_ids })).unwrap();
    let error = replica.ingest_remote(forged).await.expect_err("a known transition id may not carry another payload");
    assert!(matches!(error, VcsError::ValidationFailed(message) if message.contains("conflicts with its established payload")));
    assert_eq!(replica.envelope(), &before);
    retire_demo_envelope(before);
}

#[semio_framework_async_macros::async_test]
async fn store_causal_observation_distinguishes_applied_pending_and_absent(){
    use semio_os_spr::causal::CausalIdentityObservation as State;
    let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🔨️modules/📡️replication/🔗️causal/dag-observation.json")).unwrap();let mut store=fresh_demo_store().await;
    let accepted=foreign_mutation_envelope("peer",DemoMutation::SetN(SetN{n:2})).await;let mut pending=accepted.clone();pending.mutation_id.0="member-pending".into();pending.dependencies.push(MutationId("missing-dependency".into()));let mut absent=accepted.clone();absent.mutation_id.0="member-absent".into();
    store.ingest_remote(accepted.clone()).await.unwrap();store.ingest_remote(pending.clone()).await.unwrap();
    let demand=semio_os_store_testing_prelude::ArtifactStore::<DemoSnapshot,DemoMutation>::causal_identity_observation_demands();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:128};let denied=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant};let blocked=store.causal_identity_observation(&accepted,denied,1<<20);assert!(blocked.result.unwrap().0.is_none());assert_eq!(blocked.work,0);
    for case in law["cases"].as_array().unwrap(){let incoming=match case["id"].as_str().unwrap(){"accepted"=>&accepted,"pending"=>&pending,_=>&absent};let expected=match case["state"].as_str().unwrap(){"causallyApplied"=>State::CausallyApplied,"pending"=>State::Pending,_=>State::Absent};let admitted=store.causal_identity_observation(incoming,grant,1<<20);let(mut cursor,receipt)=admitted.result.unwrap();assert!(receipt.fits(grant));let mut cursor=cursor.take().unwrap();let blocked=cursor.advance(grant,0);assert_eq!(blocked.work,0);for turn in 0..10000{if cursor.result().is_some(){break}let step=cursor.advance(grant,257);assert!(step.work>0&&step.work<=257);assert!(step.result.unwrap().1.fits(grant));assert!(turn<9999);}assert_eq!(cursor.result(),Some(expected));}
    let mut wrong=accepted.clone();wrong.document_id.0.push_str("-other");assert!(store.causal_identity_observation(&wrong,grant,1<<20).result.is_err());
    for value in [accepted,pending,absent,wrong]{let mut retired=semio_framework_value::retirement::controlled::ControlledRetirement::retain(value);test_support::drive_retirement(&mut retired).expect("observation input retires");}close_demo_artifact_store(&mut store);
}

fn member_verification_funded<R>(grant:RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->(R,u128){
    semio_framework_value::AuthoringWallet::new(grant,1<<20).run_invoked(grant,1<<20,|outer|{let mut effect=outer.reborrow(grant,1<<20).unwrap();let result=run(&mut effect);(result,effect.performed_work())}).unwrap().unwrap().output
}

#[semio_framework_async_macros::async_test]
async fn retained_member_row_is_verified_without_acknowledging_the_queue(){
    use backbone::member_inbound::MemberInboundStep;
    use semio_os_spr::causal::CausalIdentityObservation;
    let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🔨️modules/📡️replication/🔗️causal/transition-key-search.json")).unwrap();
    let mut child=fresh_demo_store().await;test_support::dispatch_test_command(&mut child,ArtifactCommand::Apply{mutations:vec![DemoMutation::SetN(SetN{n:1})],transaction:None}).await.unwrap();test_support::dispatch_test_command(&mut child,ArtifactCommand::Undo).await.unwrap();let events=child.event_log().unwrap();let original=events.last().unwrap();
    let bytes=semio_os_spr::encode_envelopes(std::slice::from_ref(original));let message=|id:&str|BackboneMessage::Member{owner:String::new(),slot:"model".into(),child_id:id.into(),envelopes:semio_framework_value::paged::PagedBytes::try_from_slice(&bytes).unwrap()};let mut parent=fresh_demo_store().await;parent.wire.member_inbox.push_back(message("first"));parent.wire.member_inbox.push_back(message("second"));let front=backbone::backbone_retirement::MemberFrontIdentity::bind(parent.wire.member_inbox.front().unwrap()).unwrap();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};let mut denied=grant;denied.maximum_items=0;let(blocked,work)=member_verification_funded(denied,|effect|parent.wire.admit_member_inbound(effect).unwrap());assert!(blocked.is_none());assert_eq!(work,0);let(admitted,work)=member_verification_funded(grant,|effect|parent.wire.admit_member_inbound(effect).unwrap());assert!(admitted.unwrap().fits(grant));assert_eq!(work,1);
    for turn in 0..10000{let((state,receipt),work)=member_verification_funded(grant,|effect|parent.wire.advance_member_inbound(effect).unwrap().unwrap());assert!(receipt.fits(grant));assert!(work<=2);if state==MemberInboundStep::Ready{break}assert_eq!(state,MemberInboundStep::Runnable);assert!(turn<9999);}
    let(blocked,work)=member_verification_funded(denied,|effect|parent.wire.lend_ready_member_inbound(effect).unwrap().is_none());assert!(blocked);assert_eq!(work,0);
    let(blocked,work)=member_verification_funded(grant,|effect|{let mut empty=effect.reborrow(grant,0).unwrap();let blocked=parent.wire.lend_ready_member_inbound(&mut empty).unwrap().is_none();(blocked,empty.performed_work())});assert!(blocked.0);assert_eq!(blocked.1,0);assert_eq!(work,0);
    parent.wire.member_inbox.swap(0,1);let(rejected,work)=member_verification_funded(grant,|effect|parent.wire.lend_ready_member_inbound(effect).is_err());assert!(rejected);assert_eq!(work,0);parent.wire.member_inbox.swap(0,1);
    let((lent_pointer,receipt),work)=member_verification_funded(grant,|effect|{let(mut loan,receipt)=parent.wire.lend_ready_member_inbound(effect).unwrap().unwrap();assert_eq!(loan.lane(),("","model","first"));assert_eq!(loan.identity(),front);let(row,remaining)=loan.parts();assert_eq!(row,original);assert!(remaining.remaining_work_units().unwrap()<(1<<20));(row as *const _ as usize,receipt)});assert!(receipt.fits(grant));assert_eq!(work,1);
    let row=parent.wire.ready_member_inbound().unwrap().unwrap();assert_eq!(row,original);let row_pointer=row as *const _;assert_eq!(lent_pointer,row_pointer as usize);
    let(mut search,receipt)=child.begin_transition_key_search(row,grant,1<<20).result.unwrap();assert!(receipt.fits(grant));let mut search=search.take().unwrap();for turn in 0..10000{if search.finished(){break}let step=child.advance_transition_key_search(&mut search,grant,1<<20);assert!(step.work>0);assert!(step.result.unwrap().1.fits(grant));assert!(turn<9999);}assert_eq!(search.candidate().is_some(),law["cases"][0]["candidate"].as_bool().unwrap());let candidate=search.candidate().unwrap();drop(search);
    let(mut comparison,receipt)=child.committed_transition_comparison(row,candidate,grant,1<<20).result.unwrap();assert!(receipt.fits(grant));let mut comparison=comparison.take().unwrap();for turn in 0..10000{if comparison.result().is_some(){break}let step=comparison.advance(grant,1<<20);assert!(step.work>0);assert!(step.result.unwrap().1.fits(grant));assert!(turn<9999);}assert_eq!(comparison.result(),law["cases"][0]["equivalent"].as_bool());drop(comparison);
    let(mut observation,receipt)=child.causal_identity_observation(row,grant,1<<20).result.unwrap();assert!(receipt.fits(grant));let mut observation=observation.take().unwrap();for turn in 0..10000{if observation.result().is_some(){break}let step=observation.advance(grant,257);assert!(step.work>0);assert!(step.result.unwrap().1.fits(grant));assert!(turn<9999);}assert_eq!(observation.result(),Some(CausalIdentityObservation::CausallyApplied));drop(observation);
    assert_eq!(parent.wire.ready_member_inbound().unwrap().unwrap() as *const _,row_pointer);assert_eq!(parent.wire.member_inbox.len(),2);assert_eq!(backbone::backbone_retirement::MemberFrontIdentity::bind(parent.wire.member_inbox.front().unwrap()),Some(front));assert!(parent.wire.take_member_inbound().is_empty());let(cancelled,work)=member_verification_funded(grant,|effect|parent.wire.cancel_member_inbound(effect).unwrap());assert!(cancelled.unwrap().fits(grant));assert_eq!(work,1);assert_eq!(parent.wire.ready_member_inbound().unwrap().unwrap() as *const _,row_pointer);assert_eq!(parent.wire.member_inbox.len(),2);let(blocked,work)=member_verification_funded(grant,|effect|parent.wire.lend_ready_member_inbound(effect).unwrap().is_none());assert!(blocked);assert_eq!(work,0);
    drop(events);close_demo_artifact_store(&mut parent);close_demo_artifact_store(&mut child);
}

#[semio_framework_async_macros::async_test]
async fn store_finds_transition_candidate_without_caller_key_or_history_clone(){
    let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🔨️modules/📡️replication/🔗️causal/transition-key-search.json")).unwrap();let mut store=fresh_demo_store().await;let mut other=fresh_demo_store().await;
    test_support::dispatch_test_command(&mut store,ArtifactCommand::Apply{mutations:vec![DemoMutation::SetN(SetN{n:1})],transaction:None}).await.unwrap();test_support::dispatch_test_command(&mut store,ArtifactCommand::Undo).await.unwrap();let events=store.event_log().unwrap();let original=events.last().unwrap();let expected_key=store.envelope().transitions.last_key().unwrap();
    let demand=semio_os_store_testing_prelude::ArtifactStore::<DemoSnapshot,DemoMutation>::transition_key_search_demands();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:128};let denied=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant};let blocked=store.begin_transition_key_search(original,denied,1<<20);assert!(blocked.result.unwrap().0.is_none());assert_eq!(blocked.work,0);
    for case in law["cases"].as_array().unwrap(){let mut incoming=original.clone();match case["change"].as_str().unwrap(){"schema"=>incoming.diff.schema.0.push_str("-other"),"mutation"=>incoming.mutation_id.0.push_str("-other"),_=>{}}
        let admitted=store.begin_transition_key_search(&incoming,grant,1<<20);assert!(admitted.work>0);let(mut search,receipt)=admitted.result.unwrap();assert!(receipt.fits(grant));let mut search=search.take().unwrap();assert!(other.advance_transition_key_search(&mut search,grant,1<<20).result.is_err());
        let blocked=store.advance_transition_key_search(&mut search,grant,0);assert_eq!(blocked.work,0);for turn in 0..10000{if search.finished(){break}let step=store.advance_transition_key_search(&mut search,grant,1<<20);assert!(step.work>0);assert!(step.result.unwrap().1.fits(grant));assert!(turn<9999);}
        assert_eq!(search.candidate().is_some(),case["candidate"].as_bool().unwrap());if let Some(key)=search.candidate(){assert_eq!(key,expected_key);let (mut comparison,_)=store.committed_transition_comparison(&incoming,key,grant,1<<20).result.unwrap();let mut comparison=comparison.take().unwrap();for turn in 0..10000{if comparison.result().is_some(){break}comparison.advance(grant,1<<20).result.unwrap();assert!(turn<9999);}assert_eq!(comparison.result(),case["equivalent"].as_bool());}
        drop(search);let mut retired=semio_framework_value::retirement::controlled::ControlledRetirement::retain(incoming);test_support::drive_retirement(&mut retired).expect("candidate search input retires");
    }
    let admitted=store.begin_transition_key_search(original,grant,1<<20);let(mut search,_)=admitted.result.unwrap();let mut search=search.take().unwrap();test_support::dispatch_test_command(&mut store,ArtifactCommand::Apply{mutations:vec![DemoMutation::SetN(SetN{n:3})],transaction:None}).await.unwrap();assert!(store.advance_transition_key_search(&mut search,grant,1<<20).result.is_err());drop(search);
    drop(events);close_demo_artifact_store(&mut other);close_demo_artifact_store(&mut store);
}

#[semio_framework_async_macros::async_test]
async fn committed_transition_comparison_borrows_the_exact_visible_store_entry() {
    let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🔨️modules/📡️replication/🔗️causal/payload-equivalence.json")).unwrap();
    let mut store=fresh_demo_store().await;
    test_support::dispatch_test_command(&mut store,ArtifactCommand::Apply{mutations:vec![DemoMutation::SetN(SetN{n:1})],transaction:None}).await.unwrap();
    test_support::dispatch_test_command(&mut store,ArtifactCommand::Undo).await.unwrap();
    let events=store.event_log().unwrap();let original=events.last().unwrap();let key=store.envelope().transitions.last_key().unwrap();
    let demand=semio_os_store_testing_prelude::ArtifactStore::<DemoSnapshot,DemoMutation>::committed_transition_comparison_demands();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:128};let denied=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant};
    let blocked=store.committed_transition_comparison(original,key,denied,1<<20);assert!(blocked.result.unwrap().0.is_none());assert_eq!(blocked.work,0);
    let stale=semio_os_vcs::ArtifactHistoryKey{index:key.index,generation:key.generation.wrapping_add(1)};assert!(store.committed_transition_comparison(original,stale,grant,1<<20).result.is_err());
    for case in law["cases"].as_array().unwrap().iter().filter(|case|matches!(case["change"].as_str(),Some("none"|"document"|"schema"))){
        let mut incoming=original.clone();match case["change"].as_str().unwrap(){"document"=>incoming.document_id.0.push_str("-other"),"schema"=>incoming.diff.schema.0.push_str("-other"),_=>{}}
        let admitted=store.committed_transition_comparison(&incoming,key,grant,1<<20);assert!(admitted.work>0);let(mut comparison,receipt)=admitted.result.unwrap();assert!(receipt.fits(grant));let mut comparison=comparison.take().unwrap();
        for turn in 0..10000{if comparison.result().is_some(){break}let step=comparison.advance(grant,1<<20);assert!(step.work>0);step.result.unwrap();assert!(turn<9999);}assert_eq!(comparison.result(),case["equal"].as_bool());drop(comparison);
        let mut retired=semio_framework_value::retirement::controlled::ControlledRetirement::retain(incoming);test_support::drive_retirement(&mut retired).expect("incoming comparison owner retires");
    }
    drop(events);close_demo_artifact_store(&mut store);
}

/// 🔁️ The whole-row comparator detects changed metadata on an actual committed undo transition.
#[semio_framework_async_macros::async_test]
async fn committed_undo_transition_requires_the_whole_original_row(){
    let mut store=fresh_demo_store().await;test_support::dispatch_test_command(&mut store,ArtifactCommand::Apply{mutations:vec![DemoMutation::SetN(SetN{n:1})],transaction:None}).await.unwrap();test_support::dispatch_test_command(&mut store,ArtifactCommand::Undo).await.unwrap();
    let key=store.envelope().transitions.last_key().unwrap();let established=store.envelope().transitions.get_key(key).unwrap();assert!(semio_os_spr::is_history_transition(established));let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:128};
    for changed in [false,true]{let mut incoming=established.clone();if changed{incoming.actor.0.push_str("-changed")}let alternate=incoming.clone();let mut cursor=semio_os_spr::causal::RetainedTransitionRowComparison::new(&incoming,established);assert!(cursor.advance(&alternate,established,grant,1<<20).result.is_err());for turn in 0..10000{if cursor.result().is_some(){break}let step=cursor.advance(&incoming,established,grant,1<<20);assert!(step.work>0);step.result.unwrap();assert!(turn<9999)}assert_eq!(cursor.result(),Some(!changed));drop(cursor);for row in [incoming,alternate]{let mut retired=semio_framework_value::retirement::controlled::ControlledRetirement::retain(row);test_support::drive_retirement(&mut retired).unwrap();}}
    close_demo_artifact_store(&mut store);
}

/// 🔁️ The retained source and unique committed ledger row must agree for Undo and Redo candidates.
#[semio_framework_async_macros::async_test]
async fn transition_replay_candidate_proves_only_a_unique_exact_undo_or_redo_row(){
    use semio_os_store_engine_derived::{StoreDerived,TransitionCandidateResult};
    let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/transition-candidate.json")).unwrap();assert_eq!(law["cases"].as_array().unwrap().len(),9);
    let mut store=fresh_demo_store().await;test_support::dispatch_test_command(&mut store,ArtifactCommand::Apply{mutations:vec![DemoMutation::SetN(SetN{n:1})],transaction:None}).await.unwrap();
    let grant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128};let mut wallet=semio_framework_value::AuthoringWallet::new(grant,1<<30);
    for (number,command) in [ArtifactCommand::Undo,ArtifactCommand::Redo].into_iter().enumerate(){test_support::dispatch_test_command(&mut store,command).await.unwrap();let original=store.envelope().transitions.get_key(store.envelope().transitions.last_key().unwrap()).unwrap().clone();assert!(semio_os_spr::is_history_transition(&original));
      for mode in 0..7{let altered=mode==1;let mut incoming=original.clone();if altered{incoming.actor.0.push_str("-changed")}if mode==3{incoming.mutation_id.0.push_str("-missing")}if mode==4{let old=std::mem::replace(&mut incoming.diff.payload,semio_os_spr::causal::CausalPayload::try_from_slice(&[42]).unwrap());let mut retired=semio_framework_value::retirement::controlled::ControlledRetirement::retain(old);test_support::drive_retirement(&mut retired).unwrap();}let wire=semio_os_spr::OpBinary::encode_op(&backbone::BackboneMessage::from_envelopes(std::slice::from_ref(&incoming))).unwrap();let mut source=Box::new(backbone::replay_large_source::ReplayLargeFrameSource::new(wire.len(),300+number as u64*7+mode).unwrap());let mut offset=0;for _ in 0..10000{if offset==wire.len(){break}wallet.run_invoked(grant,1<<20,|effect|source.append(&wire,&mut offset,effect)).unwrap().unwrap().output.unwrap();}assert_eq!(offset,wire.len());wallet.run_invoked(grant,1<<20,|effect|source.seal(effect)).unwrap().unwrap().output.unwrap().unwrap();let view=source.view().unwrap();let mut admission=wallet.run_invoked(grant,1<<20,|effect|backbone::replay_ordinary::ReplayOrdinaryAdmission::admit(&view,&incoming.document_id.0,Default::default(),effect)).unwrap().unwrap().output.unwrap().unwrap().0;
        for _ in 0..10000{if admission.is_ready(){break}wallet.run_invoked(grant,1<<20,|effect|admission.advance(&view,&incoming.document_id.0,effect)).unwrap().unwrap().output.unwrap();}assert!(admission.is_ready());
        if mode==5{store.log.envelope.transitions.try_push(original.clone()).unwrap();}
        let mut candidate=wallet.run_invoked(grant,1<<20,|effect|StoreDerived{log:&store.log,owners:&store.owners,wire:&store.wire,cursor:&store.cursor,live:&store.live}.begin_transition_replay_candidate(&admission,&view,&incoming.document_id.0,effect)).unwrap().unwrap().output.unwrap().unwrap().0;
        let mut denied=grant;denied.maximum_copy_bytes=0;let blocked=wallet.run_invoked(denied,1<<20,|effect|StoreDerived{log:&store.log,owners:&store.owners,wire:&store.wire,cursor:&store.cursor,live:&store.live}.advance_transition_replay_candidate(&mut candidate,&admission,&view,&incoming.document_id.0,effect)).unwrap().unwrap().output.unwrap();assert_eq!(blocked,semio_framework_value::RetainedCloneProgress::default());assert!(!candidate.ready_to_close());if mode==6{store.log.envelope.transitions.try_push(original.clone()).unwrap();let stale=wallet.run_invoked(grant,1<<20,|effect|StoreDerived{log:&store.log,owners:&store.owners,wire:&store.wire,cursor:&store.cursor,live:&store.live}.advance_transition_replay_candidate(&mut candidate,&admission,&view,&incoming.document_id.0,effect)).unwrap().unwrap().output;assert!(stale.is_err());}if mode==2||mode==6{wallet.run_invoked(grant,1<<20,|effect|candidate.cancel(effect)).unwrap().unwrap().output.unwrap().unwrap();assert!(candidate.result().is_none());wallet.run_invoked(grant,1<<20,|effect|candidate.close_cancelled(effect)).unwrap().unwrap().output.unwrap().unwrap();assert_eq!(candidate.result(),Some(TransitionCandidateResult::Cancelled));}else{for _ in 0..10000{if candidate.ready_to_close(){break}wallet.run_invoked(grant,1<<20,|effect|StoreDerived{log:&store.log,owners:&store.owners,wire:&store.wire,cursor:&store.cursor,live:&store.live}.advance_transition_replay_candidate(&mut candidate,&admission,&view,&incoming.document_id.0,effect)).unwrap().unwrap().output.unwrap();}assert!(candidate.ready_to_close());assert!(candidate.result().is_none());wallet.run_invoked(grant,1<<20,|effect|StoreDerived{log:&store.log,owners:&store.owners,wire:&store.wire,cursor:&store.cursor,live:&store.live}.close_transition_replay_candidate(&mut candidate,&admission,&view,&incoming.document_id.0,effect)).unwrap().unwrap().output.unwrap().unwrap();assert_eq!(candidate.result(),Some(match mode{1|4=>TransitionCandidateResult::Different,3=>TransitionCandidateResult::Absent,5=>TransitionCandidateResult::Ambiguous,_=>TransitionCandidateResult::Exact}));}
        if mode==5||mode==6{let duplicate=store.log.envelope.transitions.pop().unwrap();let mut retired=semio_framework_value::retirement::controlled::ControlledRetirement::retain(duplicate);test_support::drive_retirement(&mut retired).unwrap();}
        let mut retired=admission.retire();for _ in 0..100000{if retired.terminal_is_empty(){break}wallet.run_invoked(grant,1<<20,|effect|retired.step(4096,effect)).unwrap().unwrap().output.result.unwrap();}assert!(retired.terminal_is_empty());let(mut retired,_)=wallet.run_invoked(grant,1<<20,|effect|source.take_retirement(effect)).unwrap().unwrap().output.unwrap().unwrap();for _ in 0..100000{if retired.terminal_is_empty(){break}wallet.run_invoked(grant,1<<20,|effect|retired.step(4096,effect)).unwrap().unwrap().output.result.unwrap();}assert!(retired.terminal_is_empty());let mut retired=semio_framework_value::retirement::controlled::ControlledRetirement::retain(incoming);test_support::drive_retirement(&mut retired).unwrap();
      }let mut retired=semio_framework_value::retirement::controlled::ControlledRetirement::retain(original);test_support::drive_retirement(&mut retired).unwrap();
    }close_demo_artifact_store(&mut store);
}

/// 🐛️ Two replicas each commit a checkpoint over the same edit: every change on either replica must
/// name edits that replica actually holds, because a `Commit` transition names wire operations and
/// each replica resolves them against its own edit ledger.
#[semio_framework_async_macros::async_test]
async fn checkpoint_transitions_resolve_against_each_replicas_own_edits() {
    let mut a = fresh_demo_store().await;
    test_support::dispatch_test_command(&mut a, ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 1 }), DemoMutation::SetN(SetN { n: 2 })], transaction: None }).await.expect("a's two-operation edit");
    let mut b = fresh_demo_store().await;
    for event in a.event_log().expect("a's log") {
        b.ingest_remote(event).await.expect("b ingests a's operations");
    }
    test_support::dispatch_test_command(&mut b, ArtifactCommand::CommitCheckpoint { message: Some("b checkpoint".into()), authors: Vec::new() }).await.expect("b's own checkpoint");
    test_support::dispatch_test_command(&mut a, ArtifactCommand::CommitCheckpoint { message: Some("a checkpoint".into()), authors: Vec::new() }).await.expect("a's own checkpoint");
    for event in a.event_log().expect("a's log") {
        b.ingest_remote(event).await.expect("b ingests a's checkpoint transition");
    }
    for event in b.event_log().expect("b's log") {
        a.ingest_remote(event).await.expect("a ingests b's checkpoint transition");
    }
    for store in [&a, &b] {
        assert_eq!(store.envelope().vcs.checkpoints.len(), 2, "both checkpoints are facts on every replica");
        for change in &store.envelope().vcs.changes {
            for edit_id in &change.edit_ids {
                assert!(store.envelope().vcs.edits.iter().any(|edit| edit.id == *edit_id), "change {} references edit {edit_id} the replica does not hold", change.id);
            }
        }
    }
    assert_eq!(a.snapshot().expect("a"), b.snapshot().expect("b"));
    assert_eq!(a.current_checkpoint_id().await, b.current_checkpoint_id().await, "the later commit in HLC order is current on both replicas");
}

#[semio_framework_async_macros::async_test]
async fn remote_ingest_outcomes_do_not_equate_acceptance_with_commit() {
    use semio_os_spr::causal::CausalIdentityObservation as State;
    let law: serde_json::Value = serde_json::from_str(include_str!("ingest-outcomes.json")).unwrap();
    let row = |id: &str| law["cases"].as_array().unwrap().iter().find(|row| row["id"] == id).unwrap();
    let mut store = fresh_demo_store().await;
    let accepted = foreign_mutation_envelope("peer", DemoMutation::SetN(SetN { n: 2 })).await;
    let report = store.ingest_remote(accepted.clone()).await.unwrap();
    assert_eq!(report.accepted, row("committed")["result"] == "accepted");
    assert_eq!(store.snapshot().unwrap().n, row("committed")["snapshot"].as_i64().map(|n| n as i32));
    let report = store.ingest_remote(accepted.clone()).await.unwrap();
    assert_eq!(report.accepted, row("duplicate")["result"] == "accepted");
    assert_eq!(store.snapshot().unwrap().n, row("duplicate")["snapshot"].as_i64().map(|n| n as i32));
    let mut conflicting = foreign_mutation_envelope("peer", DemoMutation::SetN(SetN { n: 9 })).await;
    conflicting.mutation_id = accepted.mutation_id.clone();
    assert_eq!(store.ingest_remote(conflicting.clone()).await.is_err(), row("conflicting")["result"] == "error");
    assert_eq!(store.snapshot().unwrap().n, row("conflicting")["snapshot"].as_i64().map(|n| n as i32));
    let mut pending = accepted.clone();
    pending.mutation_id.0 = "pending-outcome".into();
    pending.dependencies.push(MutationId("missing-outcome-dependency".into()));
    let report = store.ingest_remote(pending.clone()).await.unwrap();
    assert_eq!(report.accepted, row("pending")["result"] == "accepted");
    assert_eq!(store.snapshot().unwrap().n, row("pending")["snapshot"].as_i64().map(|n| n as i32));
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 128 };
    for (id, envelope) in [("committed", &accepted), ("duplicate", &accepted), ("conflicting", &accepted), ("pending", &pending)] {
        let admitted = store.causal_identity_observation(envelope, grant, 1 << 20);
        let mut cursor = admitted.result.unwrap().0.unwrap();
        for _ in 0..10_000 {
            if cursor.result().is_some() { break; }
            cursor.advance(grant, 257).result.unwrap();
        }
        let observed = match cursor.result().unwrap() { State::CausallyApplied => "applied", State::Pending => "pending", _ => "not-applied" };
        assert_eq!(observed, row(id)["causal"].as_str().unwrap(), "{id}");
    }
    let mut rejected = fresh_demo_store().await;
    rejected.set_merge_policy(semio_os_spr::MergePolicy::Normal);
    let delete = mutation_envelope_at("deleter", "outcome-delete", DemoMutation::DeleteN(DeleteN {}), HybridLogicalTimestamp::new(1, 100), Vec::new());
    let modify = mutation_envelope_at("modifier", "outcome-rejected", DemoMutation::SetN(SetN { n: 42 }), HybridLogicalTimestamp::new(2, 200), Vec::new());
    rejected.ingest_remote(delete).await.unwrap();
    let before = rejected.applied_edit_ids().to_vec();
    let report = rejected.ingest_remote(modify).await.unwrap();
    assert_eq!(report.accepted, row("rejected")["result"] == "accepted");
    assert_eq!(rejected.snapshot().unwrap().n, row("rejected")["snapshot"].as_i64().map(|n| n as i32));
    assert_eq!(rejected.applied_edit_ids(), before.as_slice());
    for value in [accepted, conflicting, pending] {
        let mut retired = semio_framework_value::retirement::controlled::ControlledRetirement::retain(value);
        test_support::drive_retirement(&mut retired).expect("test input retires");
    }
    close_demo_artifact_store(&mut rejected);
    close_demo_artifact_store(&mut store);
}

#[semio_framework_async_macros::async_test]
async fn committed_edit_candidate_is_bound_to_document_schema_and_revision() {
    let law: serde_json::Value = serde_json::from_str(include_str!("committed-edit-search.json")).unwrap();
    let mut store = fresh_demo_store().await;
    let original = foreign_mutation_envelope("peer", DemoMutation::SetN(SetN { n: 2 })).await;
    store.ingest_remote(original.clone()).await.unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 128 };
    for row in law["cases"].as_array().unwrap() {
        let mut incoming = original.clone();
        match row["change"].as_str().unwrap() {
            "mutation" => incoming.mutation_id.0.push_str("-other"),
            "document" => incoming.document_id.0.push_str("-other"),
            "schema" => incoming.diff.schema.0.push_str("-other"),
            _ => {}
        }
        let admitted = store.begin_committed_edit_search(&incoming, grant, 1 << 20);
        if row["refused"].as_bool() == Some(true) {
            assert!(admitted.result.is_err());
        } else {
            let mut cursor = admitted.result.unwrap().0.unwrap();
            assert!(store.advance_committed_edit_search(&mut cursor, &original, grant, 1 << 20).result.is_err());
            assert_eq!(store.advance_committed_edit_search(&mut cursor, &incoming, grant, 0).work, 0);
            for _ in 0..10_000 {
                if cursor.finished() { break; }
                store.advance_committed_edit_search(&mut cursor, &incoming, grant, 1 << 20).result.unwrap();
            }
            assert!(cursor.finished());
            assert_eq!(cursor.candidate().is_some(), row["candidate"].as_bool().unwrap());
            if let Some((key, operation)) = cursor.candidate() {
                let blocked = store.committed_edit_read_key(&cursor, &incoming, RetainedCloneGrant { maximum_items: 0, ..grant }, 1 << 20);
                assert!(blocked.result.unwrap().0.is_none());
                assert_eq!(blocked.work, 0);
                let (read, index) = store.committed_edit_read_key(&cursor, &incoming, grant, 1 << 20).result.unwrap().0.unwrap();
                assert_eq!((read.key, index), (key, operation));
            }
        }
        let mut retired = semio_framework_value::retirement::controlled::ControlledRetirement::retain(incoming);
        test_support::drive_retirement(&mut retired).unwrap();
    }
    let mut cursor = store.begin_committed_edit_search(&original, grant, 1 << 20).result.unwrap().0.unwrap();
    test_support::dispatch_test_command(&mut store, ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n: 3 })], transaction: None }).await.unwrap();
    assert!(store.advance_committed_edit_search(&mut cursor, &original, grant, 1 << 20).result.is_err());
    drop(cursor);
    let transaction = semio_os_spr::TransactionRef { id: "tx-00000000000000d1".into(), tool: "s.demo@1/*#editor#drag".into() };
    test_support::dispatch_test_command(&mut store, ArtifactCommand::AppendTransaction { mutations: vec![DemoMutation::SetN(SetN { n: 4 })], transaction: transaction.clone() }).await.unwrap();
    assert!(store.begin_committed_edit_search(&original, grant, 1 << 20).result.is_err());
    test_support::dispatch_test_command(&mut store, ArtifactCommand::CommitTransaction { transaction_id: transaction.id }).await.unwrap();
    let mut retired = semio_framework_value::retirement::controlled::ControlledRetirement::retain(original);
    test_support::drive_retirement(&mut retired).unwrap();
    close_demo_artifact_store(&mut store);
}

#[semio_framework_async_macros::async_test]
async fn parent_replay_probe_returns_original_loan_and_never_issues_unqualified_coverage() {
    let law: serde_json::Value = serde_json::from_str(include_str!("parent-replay-probe.json")).unwrap();
    for cut in std::iter::once(None).chain(law["cancelAt"].as_array().unwrap().iter().map(|value| Some(value.as_u64().unwrap() as usize))) {
        let envelope = create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "demo", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        let mut store = ArtifactStore::bare(envelope).await;
        store.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error, _)| panic!("owner install refused: {error}"));
        let original = foreign_mutation_envelope("peer", DemoMutation::SetN(SetN { n: 2 })).await;
        store.ingest_remote(original.clone()).await.unwrap();
        let wrong = original.clone();
        assert_eq!(store.duplicate_readiness_scoped(&original.document_id.0, &original.mutation_id.0, 1 << 20).result.unwrap(), Some(true));
        assert!(store.duplicate_readiness_scoped("different-document", &original.mutation_id.0, 1 << 20).result.is_err());
        let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 128 };
        let mut wallet = semio_framework_value::AuthoringWallet::new(grant, 1 << 30);
        let wire = semio_os_spr::OpBinary::encode_op(&backbone::BackboneMessage::from_envelopes(std::slice::from_ref(&original))).unwrap();
        let mut source = Box::new(backbone::replay_large_source::ReplayLargeFrameSource::new(wire.len(), 17).unwrap());
        let mut offset = 0;
        for _ in 0..10000 { if offset == wire.len() { break; } wallet.run_invoked(grant, 1 << 20, |effect| source.append(&wire, &mut offset, effect)).unwrap().unwrap().output.unwrap(); }
        assert_eq!(offset, wire.len());
        wallet.run_invoked(grant, 1 << 20, |effect| source.seal(effect)).unwrap().unwrap().output.unwrap().unwrap();
        let view = source.view().unwrap();
        let mut admission = wallet.run_invoked(grant, 1 << 20, |effect| backbone::replay_ordinary::ReplayOrdinaryAdmission::admit(&view, &original.document_id.0, Default::default(), effect)).unwrap().unwrap().output.unwrap().unwrap().0;
        for _ in 0..10000 {
            if wallet.run_invoked(grant, 1 << 20, |effect| admission.ready(&view, &original.document_id.0, effect)).unwrap().unwrap().output.unwrap().is_some() { break; }
            wallet.run_invoked(grant, 1 << 20, |effect| admission.advance(&view, &original.document_id.0, effect)).unwrap().unwrap().output.unwrap();
        }
        let row = wallet.run_invoked(grant, 1 << 20, |effect| admission.ready(&view, &original.document_id.0, effect)).unwrap().unwrap().output.unwrap().unwrap().0;
        assert_eq!(row, &original);
        let mut search = store.begin_committed_edit_search(row, grant, 1 << 20).result.unwrap().0.unwrap();
        while !search.finished() { store.advance_committed_edit_search(&mut search, row, grant, 1 << 20).result.unwrap(); }
        assert!(search.candidate().is_some());
        let factory = semio_os_store_engine::lifted_store::ParentReplayProbeFactory::native();
        let mut search = Some(search);
        let mut denied = grant; denied.maximum_capacity_bytes = 0;
        assert!(store.admit_parent_replay_probe(&factory, &mut search, row, denied, 1 << 20).result.unwrap().0.is_none());
        assert!(search.is_some(), "an unfunded handoff must retain its search");
        assert!(store.admit_parent_replay_probe(&factory, &mut search, row, grant, 0).result.unwrap().0.is_none());
        assert!(search.is_some(), "an out-of-fuel handoff must retain its search");
        let (probe, birth) = store.admit_parent_replay_probe(&factory, &mut search, row, grant, 1 << 20).result.unwrap();
        let mut probe = probe.unwrap();
        assert_eq!(birth.retained_capacity_bytes, probe.release_bytes());
        assert_eq!(birth.retained_capacity_bytes, factory.birth_demands().capacity_bytes);
        assert!(search.is_none());
        for turn in 0..law["maxTurns"].as_u64().unwrap() as usize {
            if probe.terminal_is_empty() || cut.is_some_and(|cut| turn >= cut) { break; }
            let row = wallet.run_invoked(grant, 1 << 20, |effect| admission.ready(&view, &original.document_id.0, effect)).unwrap().unwrap().output.unwrap().unwrap().0;
            let step = wallet.run_invoked(grant, 1 << 20, |effect| store.step_parent_replay_probe(probe.as_mut(), row, effect)).unwrap().unwrap().output;
            if matches!(step.unwrap(), RetainedCloneStep::Complete(_)) { assert!(probe.terminal_is_empty()); }
        }
        let cancelled = cut.is_some() && !probe.terminal_is_empty();
        if cancelled { probe.cancel(); }
        if cancelled && cut == Some(20) { wallet.run_invoked(grant, 1 << 20, |effect| store.step_parent_replay_probe(probe.as_mut(), &wrong, effect)).unwrap().unwrap().output.unwrap(); }
        for _ in 0..law["maxTurns"].as_u64().unwrap() as usize {
            if probe.terminal_is_empty() { break; }
            let row = wallet.run_invoked(grant, 1 << 20, |effect| admission.ready(&view, &original.document_id.0, effect)).unwrap().unwrap().output.unwrap().unwrap().0;
            let step = wallet.run_invoked(grant, 1 << 20, |effect| store.step_parent_replay_probe(probe.as_mut(), row, effect)).unwrap().unwrap().output.unwrap();
            if matches!(step, RetainedCloneStep::Complete(_)) { assert!(probe.terminal_is_empty()); }
        }
        assert!(probe.terminal_is_empty());
        let row = wallet.run_invoked(grant, 1 << 20, |effect| admission.ready(&view, &original.document_id.0, effect)).unwrap().unwrap().output.unwrap().unwrap().0;
        assert_eq!(format!("{:?}", probe.refusal(row).unwrap()), if cancelled { law["expected"]["cancelled"].as_str().unwrap() } else { law["expected"]["matched"].as_str().unwrap() });
        assert!(probe.refusal(&wrong).is_none());
        drop(probe);
        let mut admission_close = admission.retire();
        for _ in 0..100000 { if admission_close.terminal_is_empty() { break; } wallet.run_invoked(grant, 1 << 20, |effect| admission_close.step(4096, effect)).unwrap().unwrap().output.result.unwrap(); }
        assert!(admission_close.terminal_is_empty());
        let (mut source_close, _) = wallet.run_invoked(grant, 1 << 20, |effect| source.take_retirement(effect)).unwrap().unwrap().output.unwrap().unwrap();
        for _ in 0..100000 { if source_close.terminal_is_empty() { break; } wallet.run_invoked(grant, 1 << 20, |effect| source_close.step(4096, effect)).unwrap().unwrap().output.result.unwrap(); }
        assert!(source_close.terminal_is_empty()); assert!(source.terminal_is_empty());
        for value in [original, wrong] {
            let mut retired = semio_framework_value::retirement::controlled::ControlledRetirement::retain(value);
            test_support::drive_retirement(&mut retired).unwrap();
        }
        close_demo_artifact_store(&mut store);
    }
}

#[semio_framework_async_macros::async_test]
async fn duplicate_readiness_refuses_a_real_open_transaction() {
    let envelope=create_document_envelope::<DemoSnapshot,DemoMutation>("demo/v1","demo",DemoSnapshot{n:Some(0)},None,&semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store=ArtifactStore::bare(envelope).await;
    store.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error,_)|panic!("owner install refused: {error}"));
    let original=foreign_mutation_envelope("peer",DemoMutation::SetN(SetN{n:2})).await;store.ingest_remote(original.clone()).await.unwrap();
    let transaction=protocol::TransactionRef{id:"replay-test-transaction".into(),tool:"replay-test".into()};
    test_support::dispatch_test_command(&mut store,ArtifactCommand::AppendTransaction{mutations:vec![DemoMutation::SetN(SetN{n:3})],transaction}).await.unwrap();
    assert!(store.open_transaction().is_some());assert!(store.duplicate_readiness_scoped(&original.document_id.0,&original.mutation_id.0,1<<20).result.is_err());
    test_support::dispatch_test_command(&mut store,ArtifactCommand::AbortTransaction{transaction_id:"replay-test-transaction".into()}).await.unwrap();
    assert_eq!(store.duplicate_readiness_scoped(&original.document_id.0,&original.mutation_id.0,1<<20).result.unwrap(),Some(true));
    let mut retired=semio_framework_value::retirement::controlled::ControlledRetirement::retain(original);test_support::drive_retirement(&mut retired).unwrap();close_demo_artifact_store(&mut store);
}
