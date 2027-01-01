//! 🔓️ Drawing arena owned-field decode: the retirement factories, the decoded field retirement, the macro-generated owned-field authorities and the envelope owned-field catalog.

use super::*;
use semio_s_artifact_draw_drawing_model::picture_pixels::AssetIntegrityCursor;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect};
use store::os_store::owned_schema_decode::{
    ArtifactEnvelopeCloseExit, ArtifactEnvelopeClosePoll, artifact_envelope_close_resume_with,
    artifact_envelope_close_settle, artifact_envelope_failure_diagnostic,
};

pub const DRAWING_OWNED_FIELD_BYTES: usize = store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES;

/// 🏭️ Framework-owned retirement issuer for decoded Drawing snapshots.
pub type DrawingSnapshotRetirementFactory = semio_framework_value::OwnedValueRetirementFactory<DrawingSnapshot>;

/// 🏭️ Framework-owned retirement issuer for decoded Drawing mutations.
pub type DrawingMutationRetirementFactory = semio_framework_value::OwnedValueRetirementFactory<DrawingMutation>;

fn decode_drawing_snapshot_pack(bytes: &[u8]) -> Result<DrawingSnapshot, ()> {
    <DrawingSnapshot as store::os_store::ArtifactPack>::decode_pack(bytes).map_err(|_| ())
}

fn decode_drawing_mutation_pack(bytes: &[u8]) -> Result<DrawingMutation, ()> {
    DrawingMutation::decode_op(bytes).map_err(|_| ())
}

trait DrawingEnvelopePackAdmission<T>: Default {
    fn advance(&mut self, value: &T, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, &'static str>;
}

#[derive(Default)]
struct SnapshotAssetAdmission {
    index: usize,
    integrity: AssetIntegrityCursor,
}

impl DrawingEnvelopePackAdmission<DrawingSnapshot> for SnapshotAssetAdmission {
    fn advance(&mut self, snapshot: &DrawingSnapshot, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, &'static str> {
        let assets = snapshot.assets.retained_entries();
        let Some((_, asset)) = assets.get(self.index) else { return Ok(true); };
        let copy = 2 * size_of::<Self>() + AssetIntegrityCursor::STEP_BYTES + 64;
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || cx.fuel_remaining() == 0 {
            return Ok(false);
        }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
            .map_err(|_| "drawing-envelope.snapshot-asset-integrity-funding")?;
        cx.consume_fuel(1);
        match self.integrity.step(asset) {
            Some(true) => {
                self.index += 1;
                self.integrity = AssetIntegrityCursor::default();
                Ok(self.index == assets.len())
            }
            Some(false) => Err("drawing-envelope.snapshot-asset-content-hash"),
            None => Ok(false),
        }
    }
}

impl DrawingEnvelopePackAdmission<DrawingMutation> for () {
    fn advance(&mut self, _: &DrawingMutation, _: &mut semio_framework_job::StepContext<'_>) -> Result<bool, &'static str> {
        Ok(true)
    }
}

pub struct DrawingDecodedFieldRetirement<T: semio_framework_value::retirement::RetireOwned> {
    pub owner: semio_framework_value::retirement::controlled::ControlledRetirement<T>,
}

impl<T: semio_framework_value::retirement::RetireOwned> DrawingDecodedFieldRetirement<T> {
    pub fn try_new(value: T) -> Result<Self, (semio_framework_value::ValueError, T)> {
        semio_framework_value::retirement::controlled::ControlledRetirement::new(value).map(|owner| Self { owner })
    }

    pub fn demands(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        let copy_bytes = self.owner.next_copy_byte_demand()?;
        Ok(semio_framework_value::RetirementDemand { copy_bytes, capacity_bytes: self.owner.next_capacity_byte_demand(copy_bytes)?, release_bytes: self.owner.next_release_byte_demand()?, depth: self.owner.next_depth_demand()? })
    }

    pub fn next_grant(&self) -> Result<RetainedCloneGrant, semio_framework_value::ValueError> {
        let demand = self.demands()?;
        Ok(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) })
    }

    pub fn step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.owner.step(body, effect)
    }

    pub fn terminal_is_empty(&self) -> bool { self.owner.terminal_is_empty() }
}

macro_rules! drawing_owned_field_close_capacity {
    (@demands, $value:ty) => {
        fn next_close_copy_byte_demand(&self) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> { self.close_demands(0).map(|demand| demand.copy_bytes) }

        fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> { self.close_demands(maximum_copy_bytes).map(|demand| demand.capacity_bytes) }

        fn next_close_release_byte_demand(&self) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> { self.close_demands(0).map(|demand| demand.release_bytes) }

        fn next_close_depth_demand(&self) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> { self.close_demands(0).map(|demand| demand.depth) }
    };
    (ArtifactEnvelopeSnapshotFieldAuthority, $value:ty) => {
        drawing_owned_field_close_capacity!(@demands, $value);

        fn maximum_close_byte_demand(&self) -> usize {
            store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_CLOSE_ALLOCATION_BYTES
        }

        fn maximum_retained_close_bytes(&self) -> usize {
            store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_CLOSE_ALLOCATION_BYTES
        }
    };
    (ArtifactEnvelopeMutationFieldAuthority, $value:ty) => {
        drawing_owned_field_close_capacity!(@demands, $value);
    };
}

macro_rules! drawing_owned_field_authority {
    ($state:ident, $authority:ident, $value:ty, $authority_trait:ident, $target_trait:ident, $publish:ident, $decode:path, $kind:literal, $admission:ty) => {
        #[expect(clippy::large_enum_variant, reason = "The active decoder keeps its fixed path and admitted hex authority inline without a second allocation at the state transition.")]
        enum $state {
            AwaitToken,
            Decode(store::os_store::owned_schema_decode::OwnedSchemaHexAuthority<DRAWING_OWNED_FIELD_BYTES>),
            Ready,
            Published,
            Closing,
            Complete,
        }

        struct $authority {
            replacement: Option<semio_framework_job::ReplacementIdentity>,
            path: store::os_store::owned_schema_decode::OwnedSchemaPath,
            state: $state,
            value: std::mem::ManuallyDrop<Option<$value>>,
            admission: $admission,
            retirement: std::mem::ManuallyDrop<Option<Box<dyn store::ErasedSnapshotRetirement>>>,
        }

        impl $authority {
            fn new(replacement: Option<semio_framework_job::ReplacementIdentity>, path: store::os_store::owned_schema_decode::OwnedSchemaPath) -> Self {
                Self { replacement, path, state: $state::AwaitToken, value: std::mem::ManuallyDrop::new(None), admission: Default::default(), retirement: std::mem::ManuallyDrop::new(None) }
            }

            fn diagnostic(&self, code: &'static str, offset: u64) -> store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic {
                store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic { offset, ..store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic::before(code, self.path) }
            }

            fn close_demands(&self, maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
                if matches!(self.state, $state::Decode(_)) {
                    return Ok(semio_framework_value::RetirementDemand { release_bytes: DRAWING_OWNED_FIELD_BYTES, depth: 1, ..Default::default() });
                }
                let demand = match self.retirement.as_ref() {
                    Some(owner) => store::os_store::snapshot_read::artifact_retirement_box_demands(owner, maximum_copy_bytes),
                    None => store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.value),
                };
                demand.map_err(|error| self.diagnostic(concat!("drawing-envelope.", $kind, "-retirement-demand-fault"), 0).with_native(error))
            }
        }

        impl store::os_store::owned_schema_decode::$authority_trait<$value> for $authority {
            fn accept_token(
                &mut self,
                token: store::os_store::owned_schema_decode::OwnedSchemaToken,
                terminal: bool,
                source: &store::os_store::owned_schema_decode::OwnedSchemaRecordCursor,
                cx: &mut semio_framework_job::StepContext<'_>,
            ) -> Result<store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
                let path = self.path;
                let diagnostic = |code: &'static str, offset| store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic { offset, ..store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic::before(code, path) };
                if matches!(self.state, $state::AwaitToken) {
                    if !terminal {
                        return Err(diagnostic(concat!("drawing-envelope.", $kind, "-pack-must-be-scalar"), token.start));
                    }
                    self.state = $state::Decode(store::os_store::owned_schema_decode::OwnedSchemaHexAuthority::try_new(self.replacement, token, self.path)?);
                }
                let $state::Decode(authority) = &mut self.state else {
                    return Err(diagnostic(concat!("drawing-envelope.", $kind, "-pack-token-replayed"), token.start));
                };
                match authority.step(source, cx) {
                    store::os_store::owned_schema_decode::OwnedSchemaHexStep::Pending => Ok(store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep::Pending),
                    store::os_store::owned_schema_decode::OwnedSchemaHexStep::Complete => {
                        let bytes = authority.as_bytes().ok_or_else(|| diagnostic(concat!("drawing-envelope.", $kind, "-pack-missing"), token.start))?;
                        let value = $decode(bytes).map_err(|_| diagnostic(concat!("drawing-envelope.", $kind, "-pack-malformed"), token.start))?;
                        if !authority.release() {
                            return Err(diagnostic(concat!("drawing-envelope.", $kind, "-pack-release-duplicate"), token.start));
                        }
                        *self.value = Some(value);
                        self.state = $state::Ready;
                        Ok(store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep::FieldComplete)
                    }
                    store::os_store::owned_schema_decode::OwnedSchemaHexStep::Cancelled => Err(diagnostic(concat!("drawing-envelope.", $kind, "-pack-cancelled"), token.start)),
                    store::os_store::owned_schema_decode::OwnedSchemaHexStep::Fault(diagnostic) => Err(diagnostic),
                }
            }

            fn publish_reserved(
                &mut self,
                target: &mut dyn store::os_store::owned_schema_decode::$target_trait<$value>,
                reservation: store::os_store::owned_schema_decode::ArtifactEnvelopeFieldReservation,
                cx: &mut semio_framework_job::StepContext<'_>,
            ) -> Result<store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
                if !matches!(self.state, $state::Ready) {
                    return Err(self.diagnostic(concat!("drawing-envelope.", $kind, "-pack-not-ready"), 0));
                }
                if cx.is_cancelled() || cx.replacement_is_stale(self.replacement) {
                    return Err(self.diagnostic(concat!("drawing-envelope.", $kind, "-pack-cancelled"), 0));
                }
                let value = self.value.as_ref().ok_or_else(|| self.diagnostic(concat!("drawing-envelope.", $kind, "-owner-missing"), 0))?;
                if !self.admission.advance(value, cx).map_err(|code| self.diagnostic(code, 0))? {
                    return Ok(store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep::Pending);
                }
                let value = self.value.take().ok_or_else(|| self.diagnostic(concat!("drawing-envelope.", $kind, "-owner-missing"), 0))?;
                target.$publish(reservation, value);
                self.state = $state::Published;
                Ok(store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep::FieldComplete)
            }

            drawing_owned_field_close_capacity!($authority_trait, $value);

            fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> ArtifactEnvelopeClosePoll {
                let result = (|| -> Result<RetainedCloneStep, ArtifactEnvelopeCloseExit> {
                    let empty = RetainedCloneProgress::default();
                    if self.terminal_is_empty() {
                        return Ok(RetainedCloneStep::Complete(empty));
                    }
                    let grant = effect.grant();
                    if grant.maximum_items == 0 || effect.remaining_work_units().map_err(|error| self.diagnostic(concat!("drawing-envelope.", $kind, "-retirement-work"), 0).with_native(error))? == 0 {
                        return Ok(RetainedCloneStep::Progress(empty));
                    }
                    let body = grant.maximum_copy_bytes;
                    let demand = self.close_demands(body)?;
                    let diagnostic = self.diagnostic(concat!("drawing-envelope.", $kind, "-retirement-fault"), 0);
                    if grant.maximum_depth < demand.depth {
                        return Err(self.diagnostic(concat!("drawing-envelope.", $kind, "-retirement-depth"), 0).into());
                    }
                    if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                        return Ok(RetainedCloneStep::Progress(empty));
                    }
                    if let $state::Decode(authority) = &mut self.state {
                        authority.cancel();
                        self.state = $state::Closing;
                        return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: DRAWING_OWNED_FIELD_BYTES, ..empty }));
                    }
                    let step = if self.retirement.is_some() {
                        artifact_envelope_close_resume_with(store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.retirement, body, effect), |failure| artifact_envelope_failure_diagnostic(diagnostic, &failure))?
                    } else if self.value.is_some() {
                        store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.value, &mut self.retirement, effect).result.map_err(|error| diagnostic.with_native(error))?
                    } else {
                        RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, ..empty })
                    };
                    self.state = $state::Closing;
                    if self.value.is_none() && self.retirement.is_none() {
                        self.state = $state::Complete;
                        return Ok(RetainedCloneStep::Complete(step.progress()));
                    }
                    Ok(RetainedCloneStep::Progress(step.progress()))
                })();
                artifact_envelope_close_settle(effect, result)
            }

            fn terminal_is_empty(&self) -> bool {
                matches!(self.state, $state::Published | $state::Complete) && self.value.is_none() && self.retirement.is_none()
            }
        }

        impl Drop for $authority {
            fn drop(&mut self) {
                assert!(
                    (matches!(self.state, $state::Published | $state::Complete) && self.value.is_none() && self.retirement.is_none()) || std::thread::panicking(),
                    concat!("Drawing ", $kind, " decode reached Drop before publication or bounded retirement")
                );
            }
        }
    };
}

drawing_owned_field_authority!(
    DrawingSnapshotDecodeState,
    DrawingSnapshotDecodeAuthority,
    DrawingSnapshot,
    ArtifactEnvelopeSnapshotFieldAuthority,
    ArtifactEnvelopeSnapshotFieldTarget,
    publish_snapshot_reserved,
    decode_drawing_snapshot_pack,
    "snapshot",
    SnapshotAssetAdmission
);

drawing_owned_field_authority!(
    DrawingMutationDecodeState,
    DrawingMutationDecodeAuthority,
    DrawingMutation,
    ArtifactEnvelopeMutationFieldAuthority,
    ArtifactEnvelopeMutationFieldTarget,
    publish_mutation_reserved,
    decode_drawing_mutation_pack,
    "mutation",
    ()
);

struct DrawingRejectedConflictAuthority {
    pub terminal: bool,
}

impl store::os_store::owned_schema_decode::ArtifactEnvelopeSprConflictAuthority for DrawingRejectedConflictAuthority {
    fn accept_token(
        &mut self,
        token: store::os_store::owned_schema_decode::OwnedSchemaToken,
        _terminal: bool,
        _source: &store::os_store::owned_schema_decode::OwnedSchemaRecordCursor,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
        Err(store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic { offset: token.start, ..store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic::before("drawing-envelope.fresh-conflict-not-admitted", store::os_store::owned_schema_decode::OwnedSchemaPath::ROOT) })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> { Ok(0) }

    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> { Ok(0) }

    fn next_close_release_byte_demand(&self) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> { Ok(0) }

    fn next_close_depth_demand(&self) -> Result<usize, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> { Ok(usize::from(!self.terminal)) }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> ArtifactEnvelopeClosePoll {
        let result = if self.terminal {
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default()))
        } else {
            let grant = effect.grant();
            match effect.remaining_work_units() {
                Err(error) => Err(store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic::before("drawing-envelope.conflict-retirement-work", store::os_store::owned_schema_decode::OwnedSchemaPath::ROOT).with_native(error).into()),
                Ok(0) => Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())),
                Ok(_) if grant.maximum_items == 0 || grant.maximum_depth == 0 => Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())),
                Ok(_) => {
                    self.terminal = true;
                    Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, ..Default::default() }))
                }
            }
        };
        artifact_envelope_close_settle(effect, result)
    }

    fn terminal_is_empty(&self) -> bool {
        self.terminal
    }
}

#[derive(semio_framework_value::FactoryPayloadRetirement)]
pub struct DrawingEnvelopeOwnedFieldCatalog;

impl store::os_store::owned_schema_decode::ArtifactEnvelopeOwnedFieldCatalog<DrawingSnapshot, DrawingMutation> for DrawingEnvelopeOwnedFieldCatalog {
    fn begin_vcs(&self, replacement: Option<semio_framework_job::ReplacementIdentity>, path: store::os_store::owned_schema_decode::OwnedSchemaPath) -> Result<Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeVcsFieldAuthority<DrawingSnapshot, DrawingMutation>>, Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeSnapshotFieldAuthority<DrawingSnapshot>>> {
        store::os_store::owned_schema_decode::ArtifactEnvelopeFreshVcsAuthority::try_new(
            self.begin_snapshot(replacement, path),
            std::sync::Arc::new(DrawingSnapshotRetirementFactory::default()),
            std::sync::Arc::new(DrawingMutationRetirementFactory::default()),
            self.edit_history_decoder(),
        )
        .map(|authority| Box::new(authority) as Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeVcsFieldAuthority<DrawingSnapshot, DrawingMutation>>)
    }

    fn maximum_vcs_close_byte_demand(&self) -> usize {
        store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_CLOSE_ALLOCATION_BYTES
    }

    fn maximum_retained_vcs_close_bytes(&self) -> usize {
        store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_RETAINED_VCS_BYTES
    }

    fn begin_snapshot(&self, replacement: Option<semio_framework_job::ReplacementIdentity>, path: store::os_store::owned_schema_decode::OwnedSchemaPath) -> Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeSnapshotFieldAuthority<DrawingSnapshot>> {
        Box::new(DrawingSnapshotDecodeAuthority::new(replacement, path))
    }

    fn begin_mutation(&self, replacement: Option<semio_framework_job::ReplacementIdentity>, path: store::os_store::owned_schema_decode::OwnedSchemaPath) -> Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeMutationFieldAuthority<DrawingMutation>> {
        Box::new(DrawingMutationDecodeAuthority::new(replacement, path))
    }

    fn begin_spr_conflict(&self, _replacement: Option<semio_framework_job::ReplacementIdentity>, _path: store::os_store::owned_schema_decode::OwnedSchemaPath) -> Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeSprConflictAuthority> {
        Box::new(DrawingRejectedConflictAuthority { terminal: false })
    }

    fn edit_history_decoder(&self) -> std::sync::Arc<dyn store::os_store::owned_schema_decode::ArtifactOwnedHistoryEntryDecoder<protocol::Edit<DrawingMutation>>> {
        store::os_store::owned_schema_decode::artifact_owned_spr_edit_history_decoder(std::sync::Arc::new(Self), std::sync::Arc::new(DrawingMutationRetirementFactory::default()))
    }
}

pub fn drawing_envelope_decode_owner_bundle() -> store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<DrawingSnapshot, DrawingMutation> {
    store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle::new(std::sync::Arc::new(DrawingEnvelopeOwnedFieldCatalog), std::sync::Arc::new(DrawingSnapshotRetirementFactory::default()), std::sync::Arc::new(DrawingMutationRetirementFactory::default()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use store::os_store::owned_schema_decode::{ArtifactEnvelopeFieldDecodeStep, ArtifactEnvelopeFieldReservation, ArtifactEnvelopeSnapshotFieldAuthority, ArtifactEnvelopeSnapshotFieldTarget, OwnedSchemaDecodeDiagnostic, OwnedSchemaPath};

    #[derive(Default)]
    struct SnapshotTarget(Option<DrawingSnapshot>);

    impl ArtifactEnvelopeSnapshotFieldTarget<DrawingSnapshot> for SnapshotTarget {
        fn reserve_snapshot(&mut self) -> Result<ArtifactEnvelopeFieldReservation, OwnedSchemaDecodeDiagnostic> {
            Ok(ArtifactEnvelopeFieldReservation::new(1, 1).unwrap())
        }

        fn publish_snapshot_reserved(&mut self, _: ArtifactEnvelopeFieldReservation, snapshot: DrawingSnapshot) {
            assert!(self.0.replace(snapshot).is_none());
        }

        fn cancel_snapshot_reservation(&mut self, _: ArtifactEnvelopeFieldReservation) -> Result<(), OwnedSchemaDecodeDiagnostic> {
            assert!(self.0.is_none());
            Ok(())
        }
    }

    #[test]
    fn snapshot_publication_checks_all_image_bytes_before_releasing_ownership() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/🧪️asset-hash.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let mut snapshot = serde_json::to_value(DrawingSnapshot::default()).unwrap();
            snapshot["assets"]["picture"] = serde_json::json!({"width":1,"height":1,"mediaType":"image/png","source":{"kind":"inline","hash":row["hash"],"data":row["data"]}});
            let snapshot: DrawingSnapshot = serde_json::from_value(snapshot).unwrap();
            let chunks = snapshot.assets.get("picture").unwrap().bytes().len().div_ceil(256);
            let mut decoder = DrawingSnapshotDecodeAuthority::new(None, OwnedSchemaPath::ROOT);
            *decoder.value = Some(snapshot);
            decoder.state = DrawingSnapshotDecodeState::Ready;
            let mut target = SnapshotTarget::default();
            let reservation = target.reserve_snapshot().unwrap();
            let mut sequence = 0;
            let mut turn = |fuel, decoder: &mut DrawingSnapshotDecodeAuthority, target: &mut SnapshotTarget| {
                let mut receipt = RetainedCloneProgress::default();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 1 };
                let mut cx = semio_framework_job::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(fuel, u64::MAX, grant), semio_framework_job::root_cancel_token(), semio_framework_job::default_now_us, &mut sequence, &mut receipt);
                decoder.publish_reserved(target, reservation, &mut cx)
            };
            let zero = turn(0, &mut decoder, &mut target);
            if !matches!(zero, Ok(ArtifactEnvelopeFieldDecodeStep::Pending)) {
                drop(decoder.value.take());
                decoder.state = DrawingSnapshotDecodeState::Complete;
                panic!("a snapshot without work authorization settled: {}", row["name"]);
            }
            for _ in 1..chunks {
                assert!(matches!(turn(1, &mut decoder, &mut target), Ok(ArtifactEnvelopeFieldDecodeStep::Pending)));
                assert!(target.0.is_none());
            }
            let final_turn = turn(1, &mut decoder, &mut target);
            if row["valid"] == true {
                assert!(matches!(final_turn, Ok(ArtifactEnvelopeFieldDecodeStep::FieldComplete)));
                assert!(decoder.terminal_is_empty());
                assert!(target.0.take().is_some());
            } else {
                assert!(final_turn.is_err());
                assert!(target.0.is_none());
                assert!(decoder.value.take().is_some());
                decoder.state = DrawingSnapshotDecodeState::Complete;
            }
        }
    }
}
