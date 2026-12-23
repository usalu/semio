use semio_os_store_engine_stage::lifted_durable_group::planning;
use semio_framework_dsl_record::DslField;
use semio_os_store_testing_fixtures::demo::DemoMutation; use semio_os_store_testing_fixtures::demo::SetN;
use semio_os_store_testing_doubles::DemoOneItemPreparationFactory; use semio_os_store_testing_fixtures::DemoSnapshot; use semio_os_store_testing_doubles::demo_closable_store_owners;
use std::sync::Arc;
use semio_framework_value::ErasedSnapshotRetirement as _;
use pack::snapshot::{ArtifactDsl, ArtifactPack};
use semio_os_store_engine::lifted_store::ArtifactStore;
use semio_os_store_testing_prelude::{print_document_pack, store_from_pair};
use semio_os_store_one_item_publication::{ArtifactStoreOneItemLiveAuthority, ArtifactStoreOneItemPrepared};
use semio_os_store_durable_group_wire::lifted_durable_group::{DRAWING_ROLE, DURABLE_OWNED_GROUP_BOUND_OUTCOME_SCHEMA_V1, DURABLE_OWNED_GROUP_EVENT_MAX_BYTES, DURABLE_OWNED_GROUP_JSON_MAX_DEPTH, DURABLE_OWNED_GROUP_JSON_MAX_ITEMS, DURABLE_OWNED_GROUP_RECOVERY_PACK_MAX_BYTES, DURABLE_OWNED_GROUP_STRUCTURAL_MAX_BYTES, DURABLE_OWNED_GROUP_UNBOUND_OUTCOME_SCHEMA_V1, DurableBoundOneItemOutcomeV1, DurableOwnedGroupDecisionError, DurableOwnedGroupJournalAdvanceV1, DurableOwnedGroupJournalCommitV1, DurableOwnedGroupJournalReceiptV1, DurableOwnedGroupJournalSinkV1, DurableOwnedGroupMapFrontiersV1, DurableOwnedGroupMapHandlesV1, DurableOwnedGroupMemberV1, DurableOwnedMapMemberAdmissionV1, DurableOwnedMapRecoveryAdvanceV1, DurableOwnedThreeStoreCommitAdvanceV1, DurableOwnedThreeStoreCommitPhaseV1, DurableOwnedThreeStoreMapAssemblyAdvanceV1, DurableOwnedThreeStoreMapAssemblyFailureV1, DurableOwnedThreeStoreMapAssemblyPhaseV1, DurableStorePreparedOutcomeV1, DurableStorePreparedOutcomesV1, DurableUnboundOneItemOutcomeV1, PARENT_RECOVERY_SCHEMA, PARENT_ROLE, VALUE_ROLE, close_journal_owner, parse_canonical_json_value, valid_identity, validate_json_budget};
use semio_framework_value::{DslValue, ToValue as ValueToValue};
use semio_framework_value::{ValueError, retained_clone::{RetainedCloneGrant, RetainedCloneStep}};
use semio_os_store_durable_group_commit::{capture_store_owned_three_snapshot, DurableOwnedMapCommitOwnersV1};
use semio_os_store_durable_group::{recover_decision_store_owned, DurableOwnedGroupJournalRecordV1, DurableOwnedMapRecoveryAdmissionV1, DurableOwnedMapRecoveryOwnersV1, DurableOwnedMapRecoveryRejectedV1, DurableOwnedMapRecoveryStartV1, DurableOwnedThreeMemberDecisionV1, DurableOwnedThreeStoreBoundV1, DurableOwnedThreeStoreMapAssemblyOwnersV1, DurableOwnedThreeStoreMapAssemblyV1, DurableOwnedThreeStorePreparedV1, DurableOwnedThreeStoreRecoveryV1};
use semio_os_spr::{Edit, HybridLogicalTimestamp};
#[cfg(feature = "durable-group-testing")]
use semio_os_store_durable_group_wire::lifted_durable_group::{durable_group_test_outcome, DurableOwnedGroupTestMember};
#[cfg(feature = "durable-group-testing")]
use semio_os_store_durable_group_testing::durable_owned_group_journal_test_record_from_edits;
use semio_framework_dsl_record::{FieldValue, Shape};
use semio_os_store_envelope::owner::OwnerRef;
use semio_os_pack::{PackDecodeOptions, PackEncodeOptions, PackVerificationLevel, pack_rt};

fn encode_turn<R>(operation: impl FnOnce(&mut semio_framework_value::NativeEncodeControl<'_>) -> R) -> R {
    let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
    let mut identity: semio_os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_> = semio_os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(usize::MAX / 2, &mut observer).expect("declared identity authority").with_work_lender(Box::new(semio_os_vcs::io::binary::entity_identity::testing::FixtureIdentityWork::new()));
    let result = identity.encode(|native| -> Result<R, semio_framework_value::ValueError> { Ok(operation(native)) }).expect("identity turn");
    drop(identity.pause().expect("identity receipt"));
    result
}
macro_rules! advance_binding_observed{($prepared:expr,$parent:expr,$drawing:expr,$value:expr,$grant:expr)=>{encode_turn(|native|semio_framework_trace::observe_heap_allocations_on_this_thread(||$prepared.advance_binding($parent,$drawing,$value,$grant,native)))}}
macro_rules! advance_binding{($prepared:expr,$parent:expr,$drawing:expr,$value:expr,$grant:expr)=>{encode_turn(|native|$prepared.advance_binding($parent,$drawing,$value,$grant,native))}}
include!("🧰️group-outcome-and-store-fixtures/🦀️.rs");
include!("📔️fake-journal-and-map-assembly-fixtures/🦀️.rs");
include!("🗺️map-assembly-and-decision-laws/🦀️.rs");
include!("🧾️journal-commit-cancellation-and-stage-error-laws/🦀️.rs");
include!("🎰️map-host-slot-foreign-anchor-and-carrier-laws/🦀️.rs");
include!("🔁️recovery-over-history-laws/🦀️.rs");

#[cfg(feature = "durable-group-testing")]
fn fixture_test_member(case: &serde_json::Value, ordinal: u64) -> (DurableOwnedGroupTestMember<DemoSnapshot, DemoMutation>, std::sync::Weak<DemoSnapshot>) {
    let actor = semio_framework_value::SharedUtf8::admit(fixture()["openedActor"].as_str().unwrap().to_string(), semio_framework_value::testing::physical_test_close_grant(), &mut None).result.unwrap_or_else(|(error, _)| panic!("original fixture actor: {error}" )).0;
    let edit = Edit { id: format!("durable-fixture-edit-{ordinal}"), actor: Some(actor.clone()), line: None, forwards: serde_json::from_value(case["forwards"].clone()).unwrap(), inverse: serde_json::from_value::<Vec<DemoMutation>>(case["inverse"].clone()).unwrap().into(), mutation_meta: vec![semio_os_spr::MutationMeta { mutation_id: Some(semio_os_spr::MutationId(format!("durable-fixture-edit-{ordinal}#0"))), dependencies: Vec::new(), base_version: ordinal, author_id: Some(semio_os_spr::ActorId(actor)), timestamp: HybridLogicalTimestamp { actor: ordinal, physical_ms: 1_000 + ordinal, logical: 1 }, undo_policy: semio_os_spr::UndoPolicy::ExactBaseOnly, payload_hash: None, semantic_kind: None, label: None, group_id: None, origin: Default::default(), transaction: None }], verb: None, sequence_number: ordinal as i32, started_at: String::new(), finished_at: None };
    let post_snapshot = Arc::new(serde_json::from_value::<DemoSnapshot>(case["postSnapshot"].clone()).unwrap());
    let weak = Arc::downgrade(&post_snapshot);
    (DurableOwnedGroupTestMember { edit, post_snapshot, mutation_retirement: Arc::new(semio_framework_value::OwnedValueRetirementFactory::<DemoMutation>::default()), snapshot_retirement: Arc::new(semio_framework_value::SharedValueRetirementFactory::<DemoSnapshot>::default()) }, weak)
}

#[cfg(feature = "durable-group-testing")]
#[test]
fn durable_test_fixture_closes_every_original_on_success_and_typed_refusal() {
    let laws = fixture();
    for case in laws["helperCases"].as_array().unwrap() {
        let (parent, parent_weak) = fixture_test_member(case, 1);
        let (drawing, drawing_weak) = fixture_test_member(case, 2);
        let (value, value_weak) = fixture_test_member(case, 3);
        let result = durable_owned_group_journal_test_record_from_edits(reference(&laws["anchor"]["parent"]), parent, drawing, value);
        assert_eq!([parent_weak.strong_count(), drawing_weak.strong_count(), value_weak.strong_count()], [0; 3], "{} closes all original snapshot strong owners", case["name"]);
        if let Some(expected) = case["expectedRefusal"].as_str() {
            let Err(DurableOwnedGroupDecisionError::Preparation(error)) = result else { panic!("fixture retains its typed preparation refusal"); };
            assert_eq!(error.kind.as_str(), expected);
        } else {
            let record = result.unwrap();
            let decision = DurableOwnedThreeMemberDecisionV1::decode_canonical_pack(record.canonical_pack()).unwrap();
            for member in [&decision.parent, &decision.drawing, &decision.value] {
                let bound = DurableBoundOneItemOutcomeV1::decode_canonical_pack(&member.recovery_pack).unwrap();
                let independent: serde_json::Value = serde_json::from_slice(&bound.edit_canonical_json).unwrap();
                assert_eq!(independent["forwards"], case["forwards"]);
                assert_eq!(independent["inverse"], case["inverse"]);
                assert_eq!(independent["mutationMeta"][0]["group_id"], decision.decision_sha256);
            }
        }
    }
}

#[cfg(feature = "durable-group-testing")]
#[test]
fn durable_test_fixture_denied_frame_restores_exact_candidates_and_issuers() {
    let laws = fixture();
    let denied: semio_framework_value::retained_clone::RetainedCloneGrant = serde_json::from_value(laws["helperRetirementAdmission"].clone()).unwrap();
    let (member, weak) = fixture_test_member(&laws["helperCases"][0], 1);
    let edit_pointer = member.edit.forwards.as_ptr();
    let post_pointer = Arc::as_ptr(&member.post_snapshot);
    let mutation_pointer = Arc::as_ptr(&member.mutation_retirement);
    let snapshot_pointer = Arc::as_ptr(&member.snapshot_retirement);
    let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| semio_os_store_one_item_publication::prepared_retirement::ArtifactStorePreparedRetirement::admit_returned(member.edit, member.post_snapshot, member.mutation_retirement, member.snapshot_retirement, denied));
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
    let Err((error, edit, post_snapshot, mutation_retirement, snapshot_retirement)) = result else { panic!("unfunded returned fixture frame admitted"); };
    assert_eq!(error.kind, semio_framework_value::ValueRefusalKind::OwnershipLimit);
    assert_eq!(edit.forwards.as_ptr(), edit_pointer);
    assert_eq!(Arc::as_ptr(&post_snapshot), post_pointer);
    assert!(std::ptr::addr_eq(Arc::as_ptr(&mutation_retirement), mutation_pointer));
    assert!(std::ptr::addr_eq(Arc::as_ptr(&snapshot_retirement), snapshot_pointer));
    assert_eq!(weak.strong_count(), 1);
    let member = DurableOwnedGroupTestMember { edit, post_snapshot, mutation_retirement, snapshot_retirement };
    assert!(durable_group_test_outcome(PARENT_RECOVERY_SCHEMA, 1, member).is_ok());
    assert_eq!(weak.strong_count(), 0);
}
