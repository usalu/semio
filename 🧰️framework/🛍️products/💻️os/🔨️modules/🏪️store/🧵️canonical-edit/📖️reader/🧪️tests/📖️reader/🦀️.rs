//! 🧪️ Typed reader byte parity, exact Arc ownership, cancellation, and worker laws.

use super::canonical_edit_borrowed_tests::{MapLifetime, MapMutation, fixture, quoted_close_grant};
use semio_os_store_one_item::{ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES, ArtifactStoreOneItemGrant, ArtifactStoreOneItemPreparationStep};
use std::sync::Arc;
use semio_os_store_canonical_json::{ArtifactCanonicalJson, ArtifactCanonicalJsonCursor, ArtifactCanonicalJsonEncodeError};
use semio_os_store_canonical_json::borrowed::{ArtifactCanonicalJsonArray, ArtifactCanonicalJsonValue};
use semio_framework_pack_json::{ArtifactCanonicalJsonNode, ArtifactCanonicalJsonTree};
use semio_os_store_canonical_json::reader::ArtifactCanonicalJsonReader;
use semio_framework_value::{ArtifactOwnedValueRetirementFactory, DslValue, ErasedSnapshotRetirement, FromValue, SnapshotRetirementFactory, ValueError};
use semio_os_store_ledger::CursorRevisionAccumulator;
use semio_os_spr::Edit;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value_snapshot_read::artifact_retirement_box_close_step;
use super::canonical_edit_borrowed_tests as borrowed_tests; use semio_os_store_test_support as test_support; use super::reader_tests as tests;
use semio_os_store_ledger as ledger;
use std::sync::atomic::Ordering;

//#region 📦️ReaderFixtures
#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct RootRetirementFactory;
impl SnapshotRetirementFactory<Edit<MapMutation>> for RootRetirementFactory {
 fn retirement_birth_bytes(&self, root: &semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<Edit<MapMutation>>) -> usize { semio_framework_value::SharedValueRetirementFactory::<Edit<MapMutation>>::default().retirement_birth_bytes(root) }
 fn retire_demands(&self, root: &semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<Edit<MapMutation>>) -> Result<semio_framework_value::RetirementDemand, ValueError> { semio_framework_value::SharedValueRetirementFactory::<Edit<MapMutation>>::default().retire_demands(root) }
 fn retire_work_demand(&self, root: &semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<Edit<MapMutation>>) -> Result<u64, ValueError> { semio_framework_value::SharedValueRetirementFactory::<Edit<MapMutation>>::default().retire_work_demand(root) }
 fn retire<'reply>(&self, root: &mut Option<semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<Edit<MapMutation>>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { let done = semio_framework_value::SharedValueRetirementFactory::<Edit<MapMutation>>::default().retire(root, effect, reply); done }
 fn recover_retire<'reply>(&self, _: &mut Option<semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<Edit<MapMutation>>>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
}
/// 🧱️ The smallest copy grant a kind-0 canonical frame starts under (`ArtifactCanonicalJsonCursor::next_encode_demand`).
const FRAME_COPY_FLOOR: usize = 64;
static RETIREMENT_POLICY: std::sync::LazyLock<RetainedCloneGrant> = std::sync::LazyLock::new(super::canonical_edit_borrowed_tests::fixture_retirement_grant);
fn encoding_grant(items: usize, copy: usize) -> ArtifactStoreOneItemGrant {
 ArtifactStoreOneItemGrant { maximum_items: items, maximum_copy_bytes: copy, maximum_capacity_bytes: RETIREMENT_POLICY.maximum_capacity_bytes, maximum_release_bytes: RETIREMENT_POLICY.maximum_release_bytes, maximum_depth: RETIREMENT_POLICY.maximum_depth }
}

fn make_reader() -> (ArtifactCanonicalJsonReader<Edit<MapMutation>>, serde_json::Value, Arc<MapLifetime>) {
    let (edit, fixture, lifetime) = fixture();
    (ArtifactCanonicalJsonReader::new(super::canonical_edit_tests::fixture_shared(edit), Arc::new(RootRetirementFactory)), fixture, lifetime)
}

fn finish(reader: &mut ArtifactCanonicalJsonReader<Edit<MapMutation>>, bytes: usize) -> Vec<u8> {
    let mut result = Vec::new();
    for _ in 0..100_000 {
        let prior = reader.completed_bytes();
        let mut output = [0; 512];
        let grant = encoding_grant(1, bytes);
        let step = reader.encode_chunk(grant, &mut output).unwrap();
        assert!(step.ownership.progress().fits(grant.retained_grant()));
        let count = step.written_bytes;
        assert!(count <= bytes.min(256));
        assert_eq!(reader.completed_bytes() - prior, count as u64);
        result.extend_from_slice(&output[..count]);
        if reader.is_complete() {
            return result;
        }
    }
    panic!("canonical reader did not finish");
}

fn reader_close_grant(reader: &ArtifactCanonicalJsonReader<Edit<MapMutation>>) -> RetainedCloneGrant {
    quoted_close_grant(reader.retirement_demands(ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES).unwrap(), ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES)
}

fn close(reader: &mut ArtifactCanonicalJsonReader<Edit<MapMutation>>) {
 let mut bank = super::canonical_edit_tests::fixture_bank();
 reader.begin_close();
 assert_eq!(super::canonical_edit_tests::fixture_turn(&mut bank, RetainedCloneGrant { maximum_items: 0, ..*RETIREMENT_POLICY }, |effect| reader.close_step(effect)).progress(), RetainedCloneProgress::default());
 for _ in 0..100_000 {
  let demand = reader.retirement_demands(RETIREMENT_POLICY.maximum_copy_bytes).unwrap();
  let grant = RetainedCloneGrant { maximum_copy_bytes: RETIREMENT_POLICY.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: RETIREMENT_POLICY.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: RETIREMENT_POLICY.maximum_release_bytes.max(demand.release_bytes), maximum_depth: RETIREMENT_POLICY.maximum_depth.max(demand.depth), ..*RETIREMENT_POLICY };
  let step = super::canonical_edit_tests::fixture_turn(&mut bank, grant, |effect| reader.close_step(effect));
  assert!(step.progress().fits(grant));
  if matches!(step,RetainedCloneStep::Complete(_)) { assert!(reader.terminal_is_empty());return; }
 }
 panic!("canonical reader did not retire");
}
fn retire(root: semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<Edit<MapMutation>>, lifetime: &MapLifetime) {
 let mut bank = super::canonical_edit_tests::fixture_bank();
 let mut root = Some(root);
 let (owner, progress) = super::canonical_edit_tests::fixture_pump(&mut bank, *RETIREMENT_POLICY, |effect| semio_framework_value::factory_retire_snapshot(&RootRetirementFactory, &mut root, effect), |(_, progress)| *progress);
 assert!(root.is_none());assert!(progress.fits(*RETIREMENT_POLICY));let mut owner=Some(owner);
 for _ in 0..100_000 {
  let demand = semio_framework_value_snapshot_read::artifact_retirement_box_demands(owner.as_ref().unwrap(), RETIREMENT_POLICY.maximum_copy_bytes).unwrap();
  let grant = RetainedCloneGrant { maximum_copy_bytes: RETIREMENT_POLICY.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: RETIREMENT_POLICY.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: RETIREMENT_POLICY.maximum_release_bytes.max(demand.release_bytes), maximum_depth: RETIREMENT_POLICY.maximum_depth.max(demand.depth), ..*RETIREMENT_POLICY };
  let step = super::canonical_edit_tests::fixture_turn(&mut bank, grant, |effect| semio_framework_value_snapshot_read::artifact_retirement_box_close_step(&mut owner, RETIREMENT_POLICY.maximum_copy_bytes, effect));
  assert!(step.progress().fits(grant));
  if owner.is_none() { assert_eq!(lifetime.root_drops.load(Ordering::SeqCst),1);return; }
 }
 panic!("transferred reader root did not retire");
}
//#endregion 📦️ReaderFixtures

//#region 🧪️ReaderLifecycle
#[test]
fn canonical_reader_large_borrowed_map_matches_serde_and_transfers_exact_root() {
    let reader_fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📖️canonical-reader.json")).unwrap();
    for bytes in [FRAME_COPY_FLOOR, 100, 4096] {
        let (mut reader, fixture, lifetime) = make_reader();
        let address = reader.owned.root.as_ref().unwrap().identity();
        let expected = serde_json::to_vec(&test_support::SerdeValue(&semio_os_store_ledger::CursorRevisionAccumulator::revision_value(reader.owned.root.as_ref().unwrap().get()))).unwrap();
        assert_eq!(expected, fixture["expectedJson"].as_str().unwrap().as_bytes());
        assert_eq!(expected.len() as u64, reader_fixture["expectedByteLength"].as_u64().unwrap());
        assert!(reader.take_root().is_none());
        assert_eq!(reader.encode_chunk(encoding_grant(0, bytes), &mut [0; 256]).unwrap().written_bytes, 0);
        assert_eq!(reader.encode_chunk(encoding_grant(1, 0), &mut [0; 256]).unwrap().written_bytes, 0);
        assert_eq!(reader.completed_bytes(), 0);
        assert_eq!(lifetime.active_iterators.load(Ordering::SeqCst), 0);
        let actual = finish(&mut reader, bytes);
        assert_eq!(actual, expected);
        let mut hash = semio_framework_hash::Sha256::new();
        hash.update(&actual);
        assert_eq!(hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect::<String>(), reader_fixture["expectedJsonSha256"].as_str().unwrap());
        let root = reader.take_root().unwrap();
        assert_eq!(root.identity(), address);
        assert_eq!(lifetime.active_iterators.load(Ordering::SeqCst), 0);
        assert_eq!(lifetime.root_drops.load(Ordering::SeqCst), 0);
        close(&mut reader);
        retire(root, &lifetime);
    }
}

#[test]
fn canonical_reader_cancel_before_poll_mid_key_and_after_completion_retires_exact_root() {
    for stage in 0..3 {
        let (mut reader, fixture, lifetime) = make_reader();
        if stage == 1 {
            let target = fixture["expectedJson"].as_str().unwrap().find("key-").unwrap() as u64 + 128;
            while reader.completed_bytes() < target {
                reader.encode_chunk(encoding_grant(1, FRAME_COPY_FLOOR), &mut [0; FRAME_COPY_FLOOR]).unwrap().written_bytes;
            }
            assert!(reader.take_root().is_none());
            reader = std::thread::spawn(move || {
                reader.encode_chunk(encoding_grant(1, FRAME_COPY_FLOOR), &mut [0; FRAME_COPY_FLOOR]).unwrap().written_bytes;
                reader
            })
            .join()
            .unwrap();
        } else if stage == 2 {
            finish(&mut reader, FRAME_COPY_FLOOR);
        }
        reader.cancel();
        let prior = reader.completed_bytes();
        assert_eq!(reader.encode_chunk(encoding_grant(1, 4096), &mut [0; 256]).unwrap().written_bytes, 0);
        assert_eq!(reader.completed_bytes(), prior);
        close(&mut reader);
        assert_eq!(lifetime.active_iterators.load(Ordering::SeqCst), 0);
        assert_eq!(lifetime.root_drops.load(Ordering::SeqCst), 1);
    }
}

#[test]
fn canonical_reader_rebound_root_rejected_before_borrowed_reference_use() {
    let (mut reader, _, lifetime) = make_reader();
    for _ in 0..10 {
        reader.encode_chunk(encoding_grant(1, FRAME_COPY_FLOOR), &mut [0; FRAME_COPY_FLOOR]).unwrap().written_bytes;
    }
    let (replacement, _, replacement_lifetime) = fixture();
    let original = reader.owned.root.replace(super::canonical_edit_tests::fixture_shared(replacement)).unwrap();
    let failure = match reader.encode_chunk(encoding_grant(1, FRAME_COPY_FLOOR), &mut [0; FRAME_COPY_FLOOR]) { Err(error) => error, Ok(_) => panic!("rebound root must be refused before borrowed reference use") };
    assert_eq!(failure, ArtifactCanonicalJsonEncodeError { written_bytes: 0, reason: semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"canonical-edit.borrowed-root-rebound") });
    let replacement = reader.owned.root.replace(original).unwrap();
    retire(replacement, &replacement_lifetime);
    close(&mut reader);
    assert_eq!(lifetime.root_drops.load(Ordering::SeqCst), 1);

    let (mut reader, _, lifetime) = make_reader();
    for _ in 0..10 {
        reader.encode_chunk(encoding_grant(1, FRAME_COPY_FLOOR), &mut [0; FRAME_COPY_FLOOR]).unwrap().written_bytes;
    }
    reader.cancel();
    reader.begin_close();
    let mut bank = super::canonical_edit_tests::fixture_bank();
    while !reader.owned.encoder.terminal_is_empty() {
        assert!(!reader.is_complete());
        assert!(reader.take_root().is_none());
        let demand = reader.retirement_demands(RETIREMENT_POLICY.maximum_copy_bytes).unwrap();
        let grant = RetainedCloneGrant { maximum_copy_bytes: RETIREMENT_POLICY.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: RETIREMENT_POLICY.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: RETIREMENT_POLICY.maximum_release_bytes.max(demand.release_bytes), maximum_depth: RETIREMENT_POLICY.maximum_depth.max(demand.depth), ..*RETIREMENT_POLICY };
        super::canonical_edit_tests::fixture_turn(&mut bank, grant, |effect| reader.close_step(effect));
    }
    let root = reader.take_root().unwrap();
    assert_eq!(lifetime.active_iterators.load(Ordering::SeqCst), 0);
    close(&mut reader);
    retire(root, &lifetime);
}

#[test]
fn canonical_reader_unclosed_drop_preserves_owned_root_and_does_not_double_panic() {
    let (mut reader, _, lifetime) = make_reader();
    for _ in 0..10 {
        reader.encode_chunk(encoding_grant(1, FRAME_COPY_FLOOR), &mut [0; FRAME_COPY_FLOOR]).unwrap().written_bytes;
    }
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(reader))).is_err());
    assert_eq!(lifetime.root_drops.load(Ordering::SeqCst), 0);
    let (reader, _, lifetime) = make_reader();
    assert!(
        std::thread::spawn(move || {
            let _reader = reader;
            panic!("primary reader failure");
        })
        .join()
        .is_err()
    );
    assert_eq!(lifetime.root_drops.load(Ordering::SeqCst), 0);
}
//#endregion 🧪️ReaderLifecycle

//#region ⚠️ErrorProgress
#[derive(semio_framework_value::RetireOwned)]
struct ErrorLeaf;
#[derive(semio_framework_value::RetireOwned)]
struct ErrorRoot {
    text: String,
    borrowed: bool,
    error: ErrorLeaf,
}
#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct ErrorRootRetirement(#[factory_child] Arc<std::sync::atomic::AtomicUsize>);

impl ArtifactCanonicalJson for ErrorLeaf {
    fn canonical_json_borrowed_root(&self) -> Result<Option<ArtifactCanonicalJsonValue<'_>>, semio_framework_value::ValueError> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "canonical-reader.fixture-child"))
    }
}

impl ArtifactCanonicalJson for ErrorRoot {
    fn canonical_json_node(&self, path: &[usize]) -> Result<ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        match path {
            [] => Ok(ArtifactCanonicalJsonNode::Array(2)),
            [0] => Ok(ArtifactCanonicalJsonNode::String(&self.text)),
            _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "canonical-reader.fixture-child")),
        }
    }
    fn canonical_json_borrowed_root(&self) -> Result<Option<ArtifactCanonicalJsonValue<'_>>, semio_framework_value::ValueError> {
        Ok(self.borrowed.then(|| ArtifactCanonicalJsonValue::Array(ArtifactCanonicalJsonArray::new([ArtifactCanonicalJsonValue::Scalar(ArtifactCanonicalJsonNode::String(&self.text)), ArtifactCanonicalJsonValue::Source(&self.error)].into_iter()))))
    }
}

impl SnapshotRetirementFactory<ErrorRoot> for ErrorRootRetirement {
 fn retirement_birth_bytes(&self, root: &semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<ErrorRoot>) -> usize { semio_framework_value::SharedValueRetirementFactory::<ErrorRoot>::default().retirement_birth_bytes(root) }
 fn retire_demands(&self, root: &semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<ErrorRoot>) -> Result<semio_framework_value::RetirementDemand, ValueError> { semio_framework_value::SharedValueRetirementFactory::<ErrorRoot>::default().retire_demands(root) }
 fn retire_work_demand(&self, root: &semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<ErrorRoot>) -> Result<u64, ValueError> { semio_framework_value::SharedValueRetirementFactory::<ErrorRoot>::default().retire_work_demand(root) }
 fn retire<'reply>(&self, root: &mut Option<semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<ErrorRoot>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { let unique = root.as_ref().is_some_and(|value| value.physically_unique()); let done = semio_framework_value::SharedValueRetirementFactory::<ErrorRoot>::default().retire(root, effect, reply); if unique && root.is_none() { self.0.fetch_add(1, Ordering::SeqCst); } done }
 fn recover_retire<'reply>(&self, _: &mut Option<semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<ErrorRoot>>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
}
impl ArtifactOwnedValueRetirementFactory<ErrorRoot> for ErrorRootRetirement {
 fn retirement_birth_bytes(&self, root: &ErrorRoot) -> usize { semio_framework_value::OwnedValueRetirementFactory::<ErrorRoot>::default().retirement_birth_bytes(root) }
 fn retire_owned_work_demand(&self, root: &ErrorRoot) -> Result<u64, ValueError> { semio_framework_value::OwnedValueRetirementFactory::<ErrorRoot>::default().retire_owned_work_demand(root) }
 fn retire_owned_demands(&self, root: &ErrorRoot) -> Result<semio_framework_value::RetirementDemand, ValueError> { semio_framework_value::OwnedValueRetirementFactory::<ErrorRoot>::default().retire_owned_demands(root) }
 fn retire_owned<'reply>(&self, root: &mut Option<ErrorRoot>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { let done = semio_framework_value::OwnedValueRetirementFactory::<ErrorRoot>::default().retire_owned(root, effect, reply); if root.is_none() { self.0.fetch_add(1, Ordering::SeqCst); } done }
 fn recover_retire_owned<'reply>(&self, _: &mut Option<ErrorRoot>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
}
impl ArtifactCanonicalJsonTree for ErrorLeaf {
 fn canonical_tree_node(&self)->Result<ArtifactCanonicalJsonNode<'_>,ValueError>{Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"canonical-reader.fixture-child"))}
}
impl ArtifactCanonicalJsonTree for ErrorRoot {
 fn canonical_tree_node(&self)->Result<ArtifactCanonicalJsonNode<'_>,ValueError>{Ok(ArtifactCanonicalJsonNode::Array(2))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{match ordinal{0=>Ok(&self.text),1=>Ok(&self.error),_=>Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"canonical-reader.fixture-child"))}}
}

#[test]
fn canonical_reader_error_after_partial_unicode_output_accounts_every_initialized_byte() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🚧️canonical-error-progress.json")).unwrap();
    let oracle = serde_json::to_string(&serde_json::json!([fixture["text"], null])).unwrap();
    let prefix = oracle.strip_suffix("null]").unwrap().as_bytes();
    assert_eq!(prefix, fixture["expectedPrefix"].as_str().unwrap().as_bytes());
    assert_eq!(prefix.len() as u64, fixture["expectedBytes"].as_u64().unwrap());
    for mode in fixture["modes"].as_array().unwrap() {
        for bytes in fixture["grants"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize).filter(|bytes| *bytes != 0 && (*bytes >= FRAME_COPY_FLOOR || mode == "borrowed")) {
            let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let root = ErrorRoot { text: fixture["text"].as_str().unwrap().into(), borrowed: mode == "borrowed", error: ErrorLeaf };
            let snapshot_bytes = root.text.as_bytes().len();
            let mut reader = ArtifactCanonicalJsonReader::new(super::canonical_edit_tests::fixture_shared(root), Arc::new(ErrorRootRetirement(count.clone())));
            let sentinel = fixture["sentinel"].as_u64().unwrap() as u8;
            let mut actual = Vec::new();
            let mut failure = None;
            let mut empty = [sentinel; 512];
            assert_eq!(reader.encode_chunk(encoding_grant(1, 0), &mut empty).unwrap().written_bytes, 0);
            assert!(empty.iter().all(|byte| *byte == sentinel));
            for _ in 0..128 {
                let mut output = [sentinel; 512];
                let result = reader.encode_chunk(encoding_grant(1, bytes), &mut output);
                let initialized = output.iter().position(|byte| *byte == sentinel).unwrap();
                assert!(initialized <= bytes.min(256));
                assert!(output[initialized..].iter().all(|byte| *byte == sentinel));
                actual.extend_from_slice(&output[..initialized]);
                match result {
                    Ok(step) => { assert!(step.ownership.progress().fits(encoding_grant(1, bytes).retained_grant())); assert_eq!(step.written_bytes, initialized); },
                    Err(error) => {
                        assert_eq!(error.written_bytes, initialized);
                        failure = Some(error.reason);
                        break;
                    }
                }
            }
            let reported = reader.completed_bytes();
            let complete = reader.is_complete();
            assert!(reader.take_root().is_none());
            assert_eq!(reader.encode_chunk(encoding_grant(1, 4096), &mut empty).unwrap().written_bytes, 0);
            assert!(empty.iter().all(|byte| *byte == sentinel));
            reader.begin_close();
            let retired=snapshot_bytes;let mut physical_released=0;
            let mut bank = super::canonical_edit_tests::fixture_bank();
            for _ in 0..256 {
                let demand = reader.retirement_demands(RETIREMENT_POLICY.maximum_copy_bytes).unwrap();
                let grant = RetainedCloneGrant { maximum_copy_bytes: RETIREMENT_POLICY.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: RETIREMENT_POLICY.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: RETIREMENT_POLICY.maximum_release_bytes.max(demand.release_bytes), maximum_depth: RETIREMENT_POLICY.maximum_depth.max(demand.depth), ..*RETIREMENT_POLICY };
                let step = super::canonical_edit_tests::fixture_turn(&mut bank, grant, |effect| reader.close_step(effect));
                match step {
                    RetainedCloneStep::Progress(progress) => { assert!(progress.fits(grant));physical_released+=progress.released_bytes; }
                    RetainedCloneStep::Complete(progress) => { assert!(progress.fits(grant));physical_released+=progress.released_bytes;break; },
                }
            }
            assert!(reader.terminal_is_empty());
            assert_eq!(failure.as_ref().map(|error|error.message.as_ref()), fixture["expectedError"].as_str());
            assert_eq!(actual, prefix);
            assert_eq!(reported, actual.len() as u64, "{mode}: grant{bytes} must include initialized bytes from its failed write");
            assert_eq!(complete, fixture["expectedComplete"].as_bool().unwrap());
            assert_eq!(count.load(Ordering::SeqCst) as u64, fixture["expectedRootRetirements"].as_u64().unwrap());
            assert_eq!(retired as u64, fixture["expectedSnapshotBytes"].as_u64().unwrap());
        }
    }
}

#[test]
fn canonical_reader_indexed_cursor_error_preserves_actual_chunk_prefix() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🚧️canonical-error-progress.json")).unwrap();
    for maximum in [1, 7, 256, 4096] {
        let root = ErrorRoot { text: fixture["text"].as_str().unwrap().into(), borrowed: false, error: ErrorLeaf };
        let mut cursor = ArtifactCanonicalJsonCursor::default();
        let mut actual = Vec::new();
        let mut failure = None;
        for _ in 0..128 {
            let mut output = [165; 512];
            let result = cursor.encode_chunk_admitted(&root, &mut output[..maximum.min(512)],RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64}).map(|step|step.written_bytes);
            let written = match result {
                Ok(written) => written,
                Err(error) => {
                    failure = Some(error.reason);
                    error.written_bytes
                }
            };
            assert!(written <= maximum.min(256));
            assert!(output[written..].iter().all(|byte| *byte == 165));
            actual.extend_from_slice(&output[..written]);
            if failure.is_some() {
                break;
            }
        }
        assert_eq!(failure.as_ref().map(|error| error.message.as_ref()), fixture["expectedError"].as_str());
        assert_eq!(actual, fixture["expectedPrefix"].as_str().unwrap().as_bytes());
        assert!(!cursor.is_complete());
    }
}

#[test]
fn canonical_reader_sealer_failed_prefix_is_accounted_without_minting_authority() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🚧️canonical-error-progress.json")).unwrap();
    for borrowed in [false, true] {
        for maximum_bytes in [1, 7, 4096] {
            let mut value: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔏️canonical-edit-sealer.json")).unwrap();
            value["edit"]["forwards"] = serde_json::json!([]);
            value["edit"]["inverse"] = serde_json::json!([]);
            let mut oracle = Edit::<DslValue>::from_value(value["edit"].take().into()).unwrap();
            oracle.forwards.push(serde_json::json!([fixture["text"], null]).into());
            let edit = Edit {
                line: oracle.line,
                id: oracle.id,
                actor: oracle.actor,
                forwards: vec![ErrorRoot { text: fixture["text"].as_str().unwrap().into(), borrowed, error: ErrorLeaf }],
                inverse: Vec::new().into(),
                mutation_meta: oracle.mutation_meta,
                verb: oracle.verb,
                sequence_number: oracle.sequence_number,
                started_at: oracle.started_at,
                finished_at: oracle.finished_at,
            };
            let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let authority = super::canonical_edit_tests::authority();
            let mut owner = super::canonical_edit_tests::admit_sealer(Arc::clone(&authority), edit, Arc::new(17u64), Arc::new(ErrorRootRetirement(count.clone())), Arc::new(super::canonical_edit_tests::FixtureSnapshotRetirement));
            let grant = ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 262144, maximum_depth: 4096 };
            let mut failure = None;
            for _ in 0..100_000 {
                let demand = owner.preparation_demands().unwrap();
                let current = ArtifactStoreOneItemGrant { maximum_copy_bytes: grant.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.max(demand.release_bytes), maximum_depth: grant.maximum_depth.max(demand.depth), ..grant };
                match with_receiving(|receiving| owner.advance(current, receiving)) {
                    Err(error) => {
                        failure = Some(error);
                        break;
                    }
                    Ok(ArtifactStoreOneItemPreparationStep::Prepared(..)) => break,
                    Ok(_) => {}
                }
            }
            assert_eq!(failure.as_ref().map(|error| error.message.as_ref()), fixture["expectedError"].as_str(), "native sealer borrowed={borrowed} grant={maximum_bytes}");
            assert!(owner.prepared().is_none() && owner.take_prepared().is_none());
            assert_eq!(with_receiving(|receiving| owner.advance(grant, receiving)).unwrap(), ArtifactStoreOneItemPreparationStep::Blocked);
            owner.begin_close();
            let mut bank = super::canonical_edit_tests::fixture_bank();
            for _ in 0..100_000 {
                let demand = owner.retirement_demands(RETIREMENT_POLICY.maximum_copy_bytes).unwrap();
                let grant = RetainedCloneGrant { maximum_copy_bytes: RETIREMENT_POLICY.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: RETIREMENT_POLICY.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: RETIREMENT_POLICY.maximum_release_bytes.max(demand.release_bytes), maximum_depth: RETIREMENT_POLICY.maximum_depth.max(demand.depth), ..*RETIREMENT_POLICY };
                if matches!(super::canonical_edit_tests::fixture_turn(&mut bank, grant, |effect| owner.close_step(effect)), RetainedCloneStep::Complete(_)) {
                    break;
                }
            }
            assert!(owner.terminal_is_empty());
            assert_eq!(count.load(Ordering::SeqCst), 0, "the native source retires its original edit directly, never through the mutation factory");
        }
    }
}
//#endregion ⚠️ErrorProgress

fn with_receiving<R>(operation: impl FnOnce(&mut semio_framework_value::NativeDecodeControl<'_>) -> R) -> R { let grant=semio_framework_value::testing::physical_test_close_grant(); semio_os_store_testing_prelude::FixtureStoreReceiving::new(grant).receive_with_work(|receiving| { receiving.admit_turn_capacity(grant.maximum_capacity_bytes).expect("fixture decoder capacity"); operation(receiving) }) }
