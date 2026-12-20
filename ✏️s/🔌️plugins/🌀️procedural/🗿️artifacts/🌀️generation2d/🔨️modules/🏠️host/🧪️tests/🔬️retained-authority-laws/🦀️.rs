use super::*;
use semio_s_artifact_procedural_2d_io_binary::mutations::decode_op;
use semio_s_artifact_procedural_2d_io_binary::mutations::encode_op;
use semio_s_artifact_procedural_2d_io_binary::mutations::generation2d_all_retained_mutation_fixtures_for_test;
use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutation_cold;
use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_apply_initialization_mutation;
use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutations_cold;
use semio_s_artifact_procedural_2d_testkit::retirement_driver::drive_erased_released;
use semio_s_artifact_procedural_2d_testkit::retirement_driver::retire_owned_for_test;
use semio_s_artifact_procedural_2d_testkit::retirement_driver::retire_shared_for_test;

fn fixture_grant() -> store::RetainedCloneGrant {
    store::RetainedCloneGrant { maximum_items: 1 << 16, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 64 }
}

fn with_effect<R>(run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> R) -> R {
    semio_plugin::artifact_app_laws::run_fixture_effect(fixture_grant(), run).expect("fixture wallet admits the retained step")
}

/// 🧹️ Decodes the pack wire and retires the decoded owner before judging that it equals the mutation it was handed.
fn assert_decodes_to(bytes: &[u8], mutation: &Generation2dMutation) {
    let decoded = decode_op(bytes).expect("the pack wire decodes");
    let same = decoded == *mutation;
    decoded.retire_cold();
    assert!(same, "the pack wire must recover the exact mutation it was handed");
}

#[test]
fn every_variant_decodes_through_retained_structural_grants() {
    let mutations = generation2d_all_retained_mutation_fixtures_for_test();
    assert_eq!(mutations.len(), GENERATION2D_MUTATION_VARIANT_COUNT);
    for mutation in mutations {
        let bytes = encode_op(&mutation).expect("P2 retained mutation fixture encode");
        assert_decodes_to(&bytes, &mutation);
        semio_os_store_test_support::assert_op_text_binary_equivalence_cold(&mutation, |decoded| decoded.retire_cold());
        mutation.retire_cold();
    }
}

struct RefusedSnapshotOwner {
    maximum_close_byte_demand: usize,
    maximum_retained_close_bytes: usize,
    terminal: bool,
    closed: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl RefusedSnapshotOwner {
    fn diagnostic() -> store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic {
        store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic { code: "generation2d-retained-pack.refused-snapshot-not-readable", offset: 0, line: 0, column: 0, path: store::os_store::owned_schema_decode::OwnedSchemaPath::ROOT , refusal_kind: semio_framework_value::ValueRefusalKind::InvariantViolated, retained_progress: semio_framework_value::RetainedCloneProgress::default() }
    }
}

impl store::os_store::owned_schema_decode::ArtifactEnvelopeSnapshotFieldAuthority<Generation2dSnapshot> for RefusedSnapshotOwner {
    fn accept_token(
        &mut self,
        _token: store::os_store::owned_schema_decode::OwnedSchemaToken,
        _terminal: bool,
        _source: &store::os_store::owned_schema_decode::OwnedSchemaRecordCursor,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
        Err(Self::diagnostic())
    }

    fn publish_reserved(
        &mut self,
        _target: &mut dyn store::os_store::owned_schema_decode::ArtifactEnvelopeSnapshotFieldTarget<Generation2dSnapshot>,
        _reservation: store::os_store::owned_schema_decode::ArtifactEnvelopeFieldReservation,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
        Err(Self::diagnostic())
    }

    fn maximum_close_byte_demand(&self) -> usize {
        self.maximum_close_byte_demand
    }

    fn maximum_retained_close_bytes(&self) -> usize {
        self.maximum_retained_close_bytes
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
        Ok(0)
    }

    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
        Ok(0)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
        Ok(0)
    }

    fn next_close_depth_demand(&self) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
        Ok(usize::from(!self.terminal))
    }

    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> store::os_store::owned_schema_decode::ArtifactEnvelopeClosePoll {
        let result = (|| -> Result<store::RetainedCloneStep, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
        let grant = effect.grant();
        if self.terminal {
            return Ok(store::RetainedCloneStep::Complete(Default::default()));
        }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok(store::RetainedCloneStep::Progress(Default::default()));
        }
        self.terminal = true;
        self.closed.store(true, std::sync::atomic::Ordering::Release);
        Ok(store::RetainedCloneStep::Complete(store::RetainedCloneProgress { copied_items: 1, ..Default::default() }))
    })();
        store::os_store::owned_schema_decode::artifact_envelope_close_settle(effect, result.map_err(Into::into))
    }

    fn terminal_is_empty(&self) -> bool {
        self.terminal
    }
}

impl Drop for RefusedSnapshotOwner {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal, "refused snapshot owner reached Drop before exact close");
    }
}

#[test]
fn retained_pack_outer_oversized_nested_snapshot_is_returned_for_close_before_vcs_admission() {
    let limits = [
        (store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_CLOSE_ALLOCATION_BYTES + 1, store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_CLOSE_ALLOCATION_BYTES + 1),
        (0, store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_CLOSE_ALLOCATION_BYTES + 1),
    ];
    for (maximum_close_byte_demand, maximum_retained_close_bytes) in limits {
        let closed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let snapshot: Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeSnapshotFieldAuthority<Generation2dSnapshot>> = Box::new(RefusedSnapshotOwner {
            maximum_close_byte_demand,
            maximum_retained_close_bytes,
            terminal: false,
            closed: std::sync::Arc::clone(&closed),
        });
        let mut returned = store::os_store::owned_schema_decode::ArtifactEnvelopeFreshVcsAuthority::try_new(
            snapshot,
            std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Generation2dSnapshot>::default()),
            std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Generation2dMutation>::default()),
            store::os_store::owned_schema_decode::ArtifactEnvelopeOwnedFieldCatalog::edit_history_decoder(&Generation2dEnvelopeOwnedFieldCatalog),
        )
        .err()
        .expect("oversized nested snapshot must be returned before VCS admission");
        let close_poll = with_effect(|effect| returned.close_step(effect));
        assert!(matches!(close_poll, semio_framework_value::RetainedWorkPoll::Complete(turn) if matches!(turn.result.expect("returned oversized snapshot close"), store::RetainedCloneStep::Complete(_))));
        assert!(returned.terminal_is_empty());
        drop(returned);
        assert!(closed.load(std::sync::atomic::Ordering::Acquire));
    }
}

//#region 🧹️FlowFrontierOwnership
/// 🧊️ Both document retirement routes pay their own `FlowRetirement` reserve-then-close demand under
/// exactly their quoted grants. The oracle is the framework's generic `Arc` route
/// (`SharedValueRetirementFactory`), which must release what the owned route releases plus the `Arc` allocation itself.
#[test]
fn every_document_retirement_pays_its_own_flow_frontier_under_its_quoted_grants() {
    let mut owned = retire_owned_for_test(Generation2dSnapshot::default(), "owned document snapshot");
    let owned_bytes = drive_erased_released(owned.as_mut(), "owned document snapshot");
    let mut aliased = retire_shared_for_test(std::sync::Arc::new(Generation2dSnapshot::default()), "aliased document snapshot");
    let aliased_bytes = drive_erased_released(aliased.as_mut(), "aliased document snapshot");
    assert_eq!(owned_bytes + semio_framework_value::shared_retirement_allocation_bytes::<Generation2dSnapshot>() + std::mem::size_of::<semio_framework_value::retirement::arc_custody::ArcLeaseRetirement<Generation2dSnapshot>>(), aliased_bytes, "the Arc route must release exactly the owned document backing plus its own shared allocation");
    assert!(owned_bytes > 0, "a populated document fixture owns real backing");
}

/// 🔁️ The same law for every replay displacement `generation2d_apply_initialization_mutation` hands the
/// store's displaced-retirement ladder.
#[test]
fn every_displaced_replay_owner_pays_its_own_flow_frontier_under_its_quoted_grants() {
    let mut snapshot = Generation2dSnapshot::default();
    let mutations = generation2d_all_retained_mutation_fixtures_for_test();
    let mut displaced = 0usize;
    for mutation in &mutations {
        let Ok(Some(value)) = generation2d_apply_initialization_mutation(&mut snapshot, mutation) else { continue };
        let mut owner = retire_owned_for_test(value, "displaced replay owner");
        drive_erased_released(owner.as_mut(), "displaced replay owner");
        displaced += 1;
    }
    generation2d_retire_mutations_cold(mutations);
    assert!(displaced > 0, "the retained mutation fixtures must displace at least one owner");
    let mut replayed = retire_owned_for_test(snapshot, "replayed document snapshot");
    drive_erased_released(replayed.as_mut(), "replayed document snapshot");
}
//#endregion 🧹️FlowFrontierOwnership
