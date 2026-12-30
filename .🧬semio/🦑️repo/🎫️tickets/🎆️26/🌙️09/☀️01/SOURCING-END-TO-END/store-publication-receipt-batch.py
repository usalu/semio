from pathlib import Path
import os
owner=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📥️lifted/📬️publication/🦀️.rs")
test=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️published-reload/🦀️.rs")
s=owner.read_text();t=test.read_text()
needle="impl<P, Mutation> ArtifactStoreBatchPublication<P, Mutation> {"
assert s.count(needle)==1 and "struct StorePublishedRevision" not in s
types=r'''/// 🧾️ A single non-transactional Store publication's original operation and exact resulting cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorePublishedRevision {
    operation: semio_framework_job::OperationId,
    generation_before: u64,
    generation_after: u64,
    base_revision: [u8; 32],
    revision: [u8; 32],
}
impl StorePublishedRevision {
    pub fn operation(&self) -> semio_framework_job::OperationId { self.operation }
    pub fn generation_before(&self) -> u64 { self.generation_before }
    pub fn generation_after(&self) -> u64 { self.generation_after }
    pub fn base_revision(&self) -> [u8; 32] { self.base_revision }
    pub fn revision(&self) -> [u8; 32] { self.revision }
}

'''
method=r'''
    /// 🎟️ Copies the original single-item publication only before its acknowledgement retires the owner.
    /// The caller retains the Store-issued authority from admission and pays the returned progress.
    pub fn published_revision_granted(&self, original: &Arc<ArtifactStoreOneItemLiveAuthority>, operation: semio_framework_job::OperationId, generation: u64, base_revision: [u8; 32], grant: RetainedCloneGrant) -> Option<(StorePublishedRevision, RetainedCloneProgress)> {
        let copy = std::mem::size_of::<StorePublishedRevision>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || self.close_started || !self.published || self.phase != ArtifactStoreOneItemPublicationPhase::AwaitingAck || self.admitted_items != 1 || self.group_preparation.is_some() || self.transaction.is_some() { return None; }
        let authority = self.authority.as_ref()?;
        let receipt = self.receipt?;
        if !Arc::ptr_eq(authority, original) || authority.group_id.is_some() || self.operation != operation || authority.operation() != operation || authority.generation().0 != generation || authority.base_revision() != base_revision || receipt.generation_before != generation || receipt.generation_after != self.expected_generation { return None; }
        Some((StorePublishedRevision { operation, generation_before: generation, generation_after: receipt.generation_after, base_revision, revision: self.expected_revision }, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }
'''
s=s.replace(needle,types+needle+method)
a="""    let grant = batch_turn_grant();
    let mut outcome = None;
    for _ in 0..4_194_304 {
        match receiving_fixture.receive_with_work(|receiving| store.advance_apply_batch(&mut publication, physical_test_close_grant().maximum_copy_bytes, grant, receiving)) {
            Ok(ArtifactStoreOneItemAdvance::Published(_, _)) => {
                assert!(publication.acknowledge(), "a published batch acknowledges");"""
b="""    let grant = batch_turn_grant();
    let original = publication.authority.as_ref().expect("Store issued authority").clone();
    let operation_id = semio_framework_job::OperationId(operation);
    let base_generation = store.generation_now();
    let base_revision = store.content_revision_now();
    assert!(publication.published_revision_granted(&original, operation_id, base_generation, base_revision, physical_test_close_grant()).is_none());
    let mut outcome = None;
    for _ in 0..4_194_304 {
        match receiving_fixture.receive_with_work(|receiving| store.advance_apply_batch(&mut publication, physical_test_close_grant().maximum_copy_bytes, grant, receiving)) {
            Ok(ArtifactStoreOneItemAdvance::Published(_, _)) => {
                let fixture: serde_json::Value = serde_json::from_str(include_str!("capture-store-receipt.json")).expect("receipt cases");
                let other_authority = Arc::new(original.rebind_group("foreign".into()));
                for case in fixture["cases"].as_array().expect("cases") {
                    let name = case["case"].as_str().expect("case");
                    let mut case_revision = base_revision; if name == "stale-base" { case_revision[0] ^= 1; }
                    let case_operation = if name == "wrong-operation" { semio_framework_job::OperationId(operation.wrapping_add(1)) } else { operation_id };
                    let case_generation = if name == "stale-generation" { base_generation.wrapping_add(1) } else { base_generation };
                    let case_authority = if name == "foreign-authority" { &other_authority } else { &original };
                    let mut case_grant = physical_test_close_grant(); if name == "unfunded" { case_grant.maximum_copy_bytes = 0; }
                    let accepted = publication.published_revision_granted(case_authority, case_operation, case_generation, case_revision, case_grant).is_some();
                    assert_eq!(accepted, case["accepted"].as_bool().expect("expected"), "{name}");
                }
                drop(other_authority);
                let foreign = Arc::new(original.rebind_group("foreign".into()));
                assert!(publication.published_revision_granted(&foreign, operation_id, base_generation, base_revision, physical_test_close_grant()).is_none());
                drop(foreign);
                assert!(publication.published_revision_granted(&original, semio_framework_job::OperationId(operation.wrapping_add(1)), base_generation, base_revision, physical_test_close_grant()).is_none());
                let mut stale_revision = base_revision; stale_revision[0] ^= 1;
                assert!(publication.published_revision_granted(&original, operation_id, base_generation, stale_revision, physical_test_close_grant()).is_none());
                assert!(publication.published_revision_granted(&original, operation_id, base_generation.wrapping_add(1), base_revision, physical_test_close_grant()).is_none());
                let mut unfunded = physical_test_close_grant(); unfunded.maximum_copy_bytes = 0;
                assert!(publication.published_revision_granted(&original, operation_id, base_generation, base_revision, unfunded).is_none());
                let (exact, progress) = publication.published_revision_granted(&original, operation_id, base_generation, base_revision, physical_test_close_grant()).expect("original operation published");
                assert_eq!(exact.operation(), operation_id);
                assert_eq!((exact.generation_before(), exact.generation_after()), (base_generation, store.generation_now()));
                assert_eq!((exact.base_revision(), exact.revision()), (base_revision, store.content_revision_now()));
                assert_eq!(progress.copied_bytes, std::mem::size_of_val(&exact));
                assert!(publication.acknowledge(), "a published batch acknowledges");
                assert!(publication.published_revision_granted(&original, operation_id, base_generation, base_revision, physical_test_close_grant()).is_none());
"""
assert t.count(a)==1
t=t.replace(a,b)
needle_close = '    let outcome = outcome.expect("the batch neither published nor was refused");'
assert t.count(needle_close)==1
t=t.replace(needle_close, '    drop(original);\n' + needle_close)
if os.getenv("STORE_PUBLISHED_REVISION_APPLY")=="1":
 owner.write_text(s);test.write_text(t);(test.parent/"capture-store-receipt.json").write_text(Path(__file__).with_name("store-publication-receipt.json").read_text())
print("Store publication evidence staged (unapplied)")
