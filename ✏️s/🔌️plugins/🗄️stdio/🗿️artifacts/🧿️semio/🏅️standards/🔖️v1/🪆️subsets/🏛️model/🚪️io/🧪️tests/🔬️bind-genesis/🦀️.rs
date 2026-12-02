use crate::schema::{mutations::SemioModelMutation, snapshot::SemioModelSnapshot};
use pack::snapshot::ArtifactPack;
use semio_framework_job::{Generation, OperationId, StepContext};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneGrant, RetainedCloneProgress};
use semio_os_store_document::persisted_document_hydration::{Phase, PersistedDocumentHydrationIdentity, PersistedDocumentHydrationTarget, PersistedDocumentStoreHydrationStep, RetainedPersistedDocumentHydration};

#[test]
fn admitted_model_genesis_binding_funds_exact_copy_and_work() {
    let fixture: semio_framework_pack_json::Value = semio_framework_pack_json::parse(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let snapshot = SemioModelSnapshot::default();
    let bytes = snapshot.encode_pack();
    let genesis = protocol::os_vcs::io::binary::genesis::AdmittedArtifactGenesis::from_decoded_pack(snapshot, bytes);
    let snapshot = genesis.facts().snapshot() as *const SemioModelSnapshot;
    let pack = genesis.pack().contiguous().unwrap().as_ptr();
    let owners = store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<SemioModelSnapshot, SemioModelMutation>().unwrap();
    let mut hydration = RetainedPersistedDocumentHydration::from_admitted_genesis(
        genesis, protocol::HistoryLog::default(), PersistedDocumentHydrationIdentity { id: fixture["documentId"].as_str().unwrap().into(), dialect: None },
        None, fixture["schema"].as_str().unwrap().into(), owners, OperationId(813), Generation(1), u64::MAX,
        PersistedDocumentHydrationTarget::Store { generation: 0 }, protocol::ActorId("local-genesis".into()),
    );
    *hydration.fold = Some(Default::default());
    *hydration.normalized_conflicts = Some(Vec::new());
    *hydration.initialization_catalog = Some(semio_os_store_initialization_runtime::lifted_store::ArtifactStoreInitializationOwnerCatalog::try_new().unwrap());
    hydration.phase = Phase::BindGenesis;
    let copy = 2 * std::mem::size_of_val(hydration.envelope.as_ref().unwrap());
    assert!(copy > fixture["copyPage"].as_u64().unwrap() as usize);
    let grant = |copy| RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 64 };
    let mut seq = 0;
    for (copy_grant, fuel) in [(copy - 1, copy as u64 + 1), (copy, copy as u64)] {
        let mut receipt = RetainedCloneProgress::default();
        let mut cx = StepContext::new(OperationId(813), Generation(1), semio_framework_job::StepBudget::new(fuel, u64::MAX, grant(copy_grant)), semio_framework_job::root_cancel_token(), || Some(1), &mut seq, &mut receipt);
        assert!(matches!(hydration.step_store(&mut cx, grant(copy_grant)), PersistedDocumentStoreHydrationStep::Pending(_)));
        drop(cx);
        assert_eq!(hydration.phase, Phase::BindGenesis);
        let envelope = hydration.envelope.as_ref().unwrap();
        assert_eq!(envelope.vcs.genesis.facts().snapshot() as *const SemioModelSnapshot, snapshot);
        assert_eq!(envelope.vcs.genesis.pack().contiguous().unwrap().as_ptr(), pack);
        assert_eq!(receipt, RetainedCloneProgress::default());
    }
    let mut receipt = RetainedCloneProgress::default();
    let mut cx = StepContext::new(OperationId(813), Generation(1), semio_framework_job::StepBudget::new(copy as u64 + 1, u64::MAX, grant(copy)), semio_framework_job::root_cancel_token(), || Some(1), &mut seq, &mut receipt);
    assert!(matches!(hydration.step_store(&mut cx, grant(copy)), PersistedDocumentStoreHydrationStep::Pending(_)));
    drop(cx);
    assert_eq!(hydration.phase, Phase::AdmitEnvelope);
    assert_eq!(receipt.copied_items, 1);
    assert_eq!(receipt.copied_bytes, copy);
    let close_grant = grant(1 << 24);
    for _ in 0..fixture["closeTurns"].as_u64().unwrap() {
        if hydration.terminal_is_empty() { break; }
        let mut wallet = semio_framework_value::AuthoringWallet::new(close_grant, 1 << 24);
        let (turn, _) = wallet.run_settled(close_grant, 1 << 24, |effect| hydration.close_step(close_grant.maximum_copy_bytes, effect)).unwrap().expect("funded hydration close");
        turn.result.unwrap();
    }
    assert!(hydration.terminal_is_empty());
}
