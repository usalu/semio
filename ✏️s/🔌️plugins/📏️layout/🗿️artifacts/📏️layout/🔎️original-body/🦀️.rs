//! 🔎️ The typed Layout candidate retains its original pair and structured refusal through envelope admission.
extern crate semio_os_kernel as store;

#[path = "pair-admission.rs"]
mod pair_admission;
#[path = "replay-admission.rs"]
mod replay_admission;
#[path = "query-factory.rs"]
mod query_factory;
#[path = "edge-expected.rs"]
mod edge_expected;
pub use edge_expected::LayoutEdgeExpected;
#[path = "edge-job.rs"]
mod edge_job;
#[path = "edge-factory.rs"]
mod edge_factory;
#[path = "📥️query-inputs/🦀️.rs"]
mod query_inputs;
use query_inputs::LayoutQueryInputs;

use pair_admission::LayoutQueryPairAdmission;
use replay_admission::LayoutReplayAdmission;
pub use query_factory::{QUERY_FACTORY, QUERY_KIND};
pub use edge_factory::{EDGE_QUERY_FACTORY, EDGE_QUERY_KIND};

use semio_framework_dsl_record::receiving::OwnedSlot;
use semio_framework_job::OriginalSourceBinding;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use store::os_store::codec_registry::native_snapshot::{OriginalOwnedPairJob, OriginalPairIdentity, OriginalArtifactPairFailure};
use store::os_store::{PersistedDocumentHydrationIdentity, RetainedPersistedDocumentHydration};
use store::os_store::document_store_owners::DocumentStoreOwners;
use store::os_vcs::io::binary::genesis::AdmittedArtifactGenesis;
use store::os_spr::history::HistoryLog;
use store::os_spr::ActorId;

/// 🔎️ Resolves an original only from the actual hydrated Layout snapshot.
fn layout_original_query(snapshot: &dyn std::any::Any, link_id: &str) -> Result<Option<store::os_store::serialization::ArtifactOriginalQueryResult>, &'static str> {
    let snapshot = snapshot.downcast_ref::<semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot>().ok_or("wrong snapshot type")?;
    if link_id.is_empty() || link_id.len() > 256 { return Err("invalid link identity"); }
    if snapshot.links.len() > 4096 { return Err("link query exceeds bounded scan"); }
    let mut links = snapshot.links.iter().filter(|link| link.id == link_id);
    let Some(link) = links.next() else { return Ok(None) };
    if links.next().is_some() { return Err("ambiguous link identity"); }
    layout_original_link_query(link).map(Some)
}

/// 🔗️ Resolves one uniquely matched link with the declared original-address rules.
fn layout_original_link_query(link: &semio_s_artifact_layout_layout_model::ImageLink) -> Result<store::os_store::serialization::ArtifactOriginalQueryResult, &'static str> {
    use store::os_store::serialization::ArtifactOriginalQueryResult;
    if link.state.as_deref() == Some("missing") { return Ok(ArtifactOriginalQueryResult::Missing); }
    let address = link.hash.strip_prefix("blake3:").filter(|hash| hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))).ok_or("invalid original address")?;
    let mut hash = [0; 32];
    for (index, pair) in address.as_bytes().chunks_exact(2).enumerate() {
        let digit = |byte: u8| if byte.is_ascii_digit() { byte - b'0' } else { byte - b'a' + 10 };
        hash[index] = digit(pair[0]) << 4 | digit(pair[1]);
    }
    Ok(ArtifactOriginalQueryResult::Available(hash))
}

type Pair = (AdmittedArtifactGenesis<LayoutSnapshot>, HistoryLog);
type Hydration = RetainedPersistedDocumentHydration<LayoutSnapshot, LayoutMutation>;

/// 🧭️ A retained typed candidate cannot skip its pair, identity or hydration admission stages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutOriginalBodyPhase { Pair, Identity, Take, ClosePair, Genesis, Envelope, Hydrating, Transferred, Failed }

/// 📤️ The Source either waits, receives the actual output, or retains the hydration diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutHydrationTransfer { Pending, Transferred, Rejected(store::os_store::MemberOpenDiagnostic) }

fn body_identity_valid(document: Option<&str>, link: Option<&str>, link_required: bool) -> bool {
    document.is_some_and(|value| !value.is_empty() && value.len() <= 256) && (!link_required || link.is_some_and(|value| !value.is_empty() && value.len() <= 256))
}

fn handoff_funded(cancelled: bool, yielding: bool, fuel: u64, grant: RetainedCloneGrant, bytes: usize) -> bool {
    !cancelled && !yielding && fuel > 1 && grant.maximum_items > 1 && grant.maximum_depth > 0 && grant.maximum_copy_bytes >= bytes
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ClosePhase { Hydration, Pair, Failures, Slots, Complete }
fn close_phase(hydration: bool, pair: bool, failures: bool, slots: bool) -> ClosePhase {
    if hydration { ClosePhase::Hydration } else if failures { ClosePhase::Failures } else if pair { ClosePhase::Pair } else if slots { ClosePhase::Slots } else { ClosePhase::Complete }
}

/// 🔐️ The body keeps exact source ownership and every original pair refusal until paid retirement.
pub struct LayoutOriginalBody {
    source: OriginalSourceBinding,
    phase: LayoutOriginalBodyPhase,
    pair: OriginalOwnedPairJob<LayoutSnapshot>,
    document: OwnedSlot<String>,
    link: OwnedSlot<String>,
    genesis: OwnedSlot<Pair>,
    failure: OwnedSlot<OriginalArtifactPairFailure>,
    close_failure: OwnedSlot<OriginalArtifactPairFailure>,
    hydration: Option<Hydration>,
    hydration_failure_retirement: Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,
}
fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn fits(grant: RetainedCloneGrant, demand: RetirementDemand) -> bool { semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) }
fn envelope_identity_matches(expected: Option<&PersistedDocumentHydrationIdentity>, document: &str, schema: Option<&str>) -> bool {
    expected.is_some_and(|identity| identity.matches(document, Some(("s.layout.layout", "1", "*")))) && schema == Some("layout.layout")
}
impl LayoutOriginalBody {
    /// 🎟️ Moves pre-admitted original owners into one paid typed job header.
    pub fn admit(source: OriginalSourceBinding, pair: &mut Option<OriginalOwnedPairJob<LayoutSnapshot>>, document: &mut Option<String>, link: &mut Option<String>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        Self::admit_inner(source, pair, document, link, true, output, effect)
    }
    /// 📸️ Admits a candidate snapshot without inventing an original-media link.
    pub fn admit_snapshot(source: OriginalSourceBinding, pair: &mut Option<OriginalOwnedPairJob<LayoutSnapshot>>, document: &mut Option<String>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        Self::admit_inner(source, pair, document, &mut None, false, output, effect)
    }
    fn admit_inner(source: OriginalSourceBinding, pair: &mut Option<OriginalOwnedPairJob<LayoutSnapshot>>, document: &mut Option<String>, link: &mut Option<String>, link_required: bool, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        let result = (|| {
            if output.is_some() || pair.is_none() || !body_identity_valid(document.as_deref(), link.as_deref(), link_required) { return Err(invalid("original Layout body admission differs from its owned inputs")); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() };
            if !fits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(Default::default()); }
            if !effect.performed(1)? { return Err(invalid("original Layout body admission exceeded work")); }
            let mut document_slot = OwnedSlot::default(); *document_slot.value = document.take();
            let mut link_slot = OwnedSlot::default(); *link_slot.value = link.take();
            *output = Some(Self { source, phase: LayoutOriginalBodyPhase::Pair, pair: pair.take().unwrap(), document: document_slot, link: link_slot, genesis: Default::default(), failure: Default::default(), close_failure: Default::default(), hydration: None, hydration_failure_retirement: None });
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    }
    pub fn matches_context(&self, cx: &semio_framework_job::StepContext<'_>) -> bool { self.source.matches(cx) }
    pub fn phase(&self) -> LayoutOriginalBodyPhase { self.phase }
    pub fn failure(&self) -> Option<&OriginalArtifactPairFailure> { self.failure.value.as_ref() }
    pub fn link(&self) -> Option<&str> { self.link.value.as_deref() }
    fn validate(&self, source: OriginalSourceBinding, native: &NativeDecodeControl<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if source != self.source || effect.work_source_turn() != Some(native.source_witness()?.identity()) { return Err(invalid("original Layout body changed its source turn")); }
        Ok(())
    }
    /// ⏯️ Advances the original pair through identity, closure and the exact owned genesis handoff.
    pub fn advance_pair(&mut self, source: OriginalSourceBinding, native: &mut NativeDecodeControl<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        let result = (|| {
            self.validate(source, native, effect)?;
            if self.phase == LayoutOriginalBodyPhase::Failed || self.failure.value.is_some() { return Err(invalid("original Layout body retains its failure")); }
            if matches!(self.phase, LayoutOriginalBodyPhase::Envelope | LayoutOriginalBodyPhase::Hydrating | LayoutOriginalBodyPhase::Transferred) { return Ok(Default::default()); }
            let reserve = std::mem::size_of::<Option<OriginalArtifactPairFailure>>();
            let grant = effect.grant();
            if grant.maximum_copy_bytes < reserve || grant.maximum_items < 2 || effect.remaining_work_units()? < 2 { return Ok(Default::default()); }
            let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - reserve, maximum_items: grant.maximum_items - 1, ..grant };
            let maximum = effect.remaining_work_units()? - 1;
            let turn = match self.phase {
                LayoutOriginalBodyPhase::Pair => self.pair.step(native, body, &mut effect.nested_within(child, maximum)),
                LayoutOriginalBodyPhase::Identity => {
                    let document = self.document.value.as_deref().ok_or_else(|| invalid("original document identity is absent"))?;
                    self.pair.verify_identity(native, OriginalPairIdentity { document, schema: "layout.layout", kind: "s.layout.layout", standard: "1", subset: "*" }, &mut effect.nested_within(child, maximum))
                },
                LayoutOriginalBodyPhase::Take => self.pair.take_pair(native, &mut effect.nested_within(child, maximum)),
                LayoutOriginalBodyPhase::ClosePair => match self.pair.close_pair_step(native, &mut effect.nested_within(child, maximum)) {
                    RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(Default::default()), work },
                    RetainedWorkPoll::Complete(turn) => RetainedWorkOutcome { result: turn.result.map(|step| step.progress()), work: turn.work },
                },
                LayoutOriginalBodyPhase::Genesis => self.pair.admit_genesis(&mut self.genesis.value, &mut effect.nested_within(child, maximum)),
                _ => return Err(invalid("original Layout pair phase changed")),
            };
            match turn.result {
                Err(error) => {
                    let mut progress = error.retained_progress();
                    *self.failure.value = Some(error);
                    self.phase = LayoutOriginalBodyPhase::Failed;
                    if !effect.performed(1)? { return Err(invalid("original Layout refusal capture exceeded work")); }
                    progress.copied_items = progress.copied_items.checked_add(1).ok_or_else(|| invalid("original Layout refusal item overflow"))?;
                    progress.copied_bytes = progress.copied_bytes.checked_add(reserve).ok_or_else(|| invalid("original Layout refusal extent overflow"))?;
                    Ok(progress)
                },
                Ok(progress) => {
                    match self.phase {
                        LayoutOriginalBodyPhase::Pair if self.pair.is_ready() => self.phase = LayoutOriginalBodyPhase::Identity,
                        LayoutOriginalBodyPhase::Identity if progress.copied_items != 0 => self.phase = LayoutOriginalBodyPhase::Take,
                        LayoutOriginalBodyPhase::Take if self.pair.has_verified_pair() => self.phase = LayoutOriginalBodyPhase::ClosePair,
                        LayoutOriginalBodyPhase::ClosePair if self.pair.pair_closed() => self.phase = LayoutOriginalBodyPhase::Genesis,
                        LayoutOriginalBodyPhase::Genesis if self.genesis.value.is_some() => self.phase = LayoutOriginalBodyPhase::Envelope,
                        _ => {},
                    }
                    Ok(progress)
                },
            }
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    }
    /// 🎬️ Runs one pair turn inside the actor’s live native receiving and construction receipt.
    pub fn drive_pair(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::{OriginalNativeReceivingOutcome, OriginalTurnPrimary, receive_original_receiving_work};
        use semio_framework_value_native_owned::native_decoding::{NativeConstructionStepOutcome, NativeConstructionStepResult, OriginalReceivingPrimary};
        if !self.source.matches(cx) { return Err(invalid("original Layout pair changed its actor context").into()); }
        if cx.should_yield() { return Ok(()); }
        let source = OriginalSourceBinding::borrow(cx);
        let grant = cx.retained_grant();
        if grant.maximum_items < 2 || grant.maximum_depth == 0 { return Ok(()); }
        let demand = RetirementDemand { copy_bytes: grant.maximum_copy_bytes, capacity_bytes: grant.maximum_capacity_bytes, release_bytes: grant.maximum_release_bytes, depth: grant.maximum_depth, ..Default::default() };
        let mut scope: Option<OriginalNativeReceivingOutcome> = None;
        let mut stepped = None;
        if !cx.with_native_receiving_work(&mut scope, Default::default(), |native, _, units| {
            let outcome = native.receive_construction_step_typed::<RetainedCloneProgress, OriginalReceivingPrimary>(demand, |native, _| {
                let before = native.actual_work();
                let maximum = units.saturating_sub(1).saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK);
                let result = if maximum == 0 { Ok(Default::default()) } else {
                    native.with_allocated_effect(demand, maximum, |native, effect| self.advance_pair(source, native, grant.maximum_copy_bytes, effect).result).and_then(|turn| turn.transpose()).map(Option::unwrap_or_default)
                };
                let progress = result.as_ref().map_or_else(|error| error.retained_progress(), |progress| *progress);
                NativeConstructionStepResult { result: result.map_err(OriginalReceivingPrimary::from), progress, work: 1 + native.actual_work().saturating_sub(before) }
            });
            let progress = outcome.progress;
            let work = outcome.work;
            let result = NativeConstructionStepOutcome { result: outcome.result.map(|result| result.map(|_| semio_framework_value::RetainedCloneStep::Progress(progress))), receipt_refusal: outcome.receipt_refusal, progress, work }.into_step_outcome().result;
            stepped = Some(RetainedWorkOutcome { result, work });
            Ok(())
        })? { return Ok(()); }
        scope.ok_or_else(|| invalid("original Layout receiving scope vanished"))?.into_result()?;
        let turn = stepped.ok_or_else(|| invalid("original Layout receiving step vanished"))?;
        let turn = RetainedWorkOutcome { work: turn.work, result: turn.result.map_err(|failure| match failure.primary { Some(primary) => OriginalTurnPrimary::Receiving(primary), None => OriginalTurnPrimary::Value(failure.receipt_refusal.unwrap_or_else(|| invalid("original Layout receiving failed without a cause")).with_retained_progress(failure.progress)) }) };
        receive_original_receiving_work(cx, turn).map(|_| ())
    }
    /// 🌱️ Admits the actual history and genesis into the existing paid original envelope fold.
    pub fn admit_envelope(&mut self, source: OriginalSourceBinding, native: &NativeDecodeControl<'_>, expected: &mut Option<PersistedDocumentHydrationIdentity>, owner: &mut Option<store::os_store::OwnerRef>, schema: &mut Option<String>, owners: &mut Option<DocumentStoreOwners<LayoutSnapshot, LayoutMutation>>, actor: &mut Option<ActorId>, operation: semio_framework_job::OperationId, generation: semio_framework_job::Generation, expires_at_us: u64, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        if let Err(error) = self.validate(source, native, effect) { return RetainedWorkOutcome { result: Err(error), work: effect.performed_work() }; }
        if self.phase != LayoutOriginalBodyPhase::Envelope || !envelope_identity_matches(expected.as_ref(), self.document.value.as_deref().unwrap_or_default(), schema.as_deref()) || operation != source.operation() || generation != source.generation() || owner.is_some() { return RetainedWorkOutcome { result: Err(invalid("original Layout envelope identity differs")), work: effect.performed_work() }; }
        let result = (|| {
            if self.hydration.is_some() || self.genesis.value.is_none() || expected.is_none() || schema.is_none() || owners.is_none() || actor.is_none() { return Err(invalid("original Layout envelope inputs or destination differ")); }
            let demand = Hydration::admitted_genesis_birth_demand();
            if !fits(effect.grant(), demand) || effect.remaining_work_units()? == 0 { return Ok(Default::default()); }
            if !effect.performed(1)? { return Err(invalid("original Layout hydration birth exceeded work")); }
            let (genesis, history) = self.genesis.value.take().unwrap();
            self.hydration = Some(Hydration::from_admitted_genesis(genesis, history, expected.take().unwrap(), owner.take(), schema.take().unwrap(), owners.take().unwrap(), operation, generation, expires_at_us, store::os_store::PersistedDocumentHydrationTarget::Envelope, actor.take().unwrap()));
            self.phase = LayoutOriginalBodyPhase::Hydrating;
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    }
    /// 📥️ Transfers a completed hydration output directly to its original Source recipient.
    pub fn transfer_hydration_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant, receive: impl FnOnce(store::os_store::PersistedDocumentHydrationOutput<LayoutSnapshot, LayoutMutation>)) -> Result<LayoutHydrationTransfer, ValueError> {
        if !self.source.matches(cx) || self.phase != LayoutOriginalBodyPhase::Hydrating { return Err(invalid("original Layout hydration changed its actor context")); }
        if self.hydration.is_none() { return Err(invalid("original Layout hydration is absent")); }
        let wallet = cx.retained_grant();
        let available = RetainedCloneGrant { maximum_items: grant.maximum_items.min(wallet.maximum_items), maximum_copy_bytes: grant.maximum_copy_bytes.min(wallet.maximum_copy_bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.min(wallet.maximum_capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.min(wallet.maximum_release_bytes), maximum_depth: grant.maximum_depth.min(wallet.maximum_depth) };
        let bytes = std::mem::size_of::<store::os_store::PersistedDocumentHydrationOutput<LayoutSnapshot, LayoutMutation>>();
        if !handoff_funded(cx.is_cancelled(), cx.should_yield(), cx.fuel_remaining(), available, bytes) { return Ok(LayoutHydrationTransfer::Pending); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        let remaining = cx.retained_grant();
        let child = RetainedCloneGrant { maximum_items: grant.maximum_items.min(remaining.maximum_items), maximum_copy_bytes: grant.maximum_copy_bytes.min(remaining.maximum_copy_bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.min(remaining.maximum_capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.min(remaining.maximum_release_bytes), maximum_depth: grant.maximum_depth.min(remaining.maximum_depth) };
        match self.hydration.as_mut().unwrap().step(cx, child) {
            store::os_store::PersistedDocumentHydrationStep::Pending(_) => Ok(LayoutHydrationTransfer::Pending),
            store::os_store::PersistedDocumentHydrationStep::Rejected(diagnostic) => Ok(LayoutHydrationTransfer::Rejected(diagnostic)),
            store::os_store::PersistedDocumentHydrationStep::Ready(output) => { self.phase = LayoutOriginalBodyPhase::Transferred; receive(output); Ok(LayoutHydrationTransfer::Transferred) },
        }
    }
    /// ♻️ Exposes the original pair retirement without translating its structured refusal.
    pub fn close_pair_step(&mut self, native: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalArtifactPairFailure> {
        self.pair.close_step(native, effect)
    }
    pub fn pair_terminal_is_empty(&self) -> bool { self.pair.terminal_is_empty() }
    pub fn close_document_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_dsl_record::receiving::owned::OwnedClose { self.document.close_step(effect) }
    pub fn close_link_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_dsl_record::receiving::owned::OwnedClose { self.link.close_step(effect) }
    pub fn close_genesis_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_dsl_record::receiving::owned::OwnedClose { self.genesis.close_step(effect) }
    pub fn close_failure_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_dsl_record::receiving::owned::OwnedClose { self.failure.close_step(effect) }
    pub fn slots_terminal_are_empty(&self) -> bool { self.document.terminal_is_empty() && self.link.terminal_is_empty() && self.genesis.terminal_is_empty() && self.failure.terminal_is_empty() && self.close_failure.terminal_is_empty() }
    /// 🧹️ Retires one owned slot through the actor’s original close effect.
    pub fn close_slots_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(invalid("original Layout close changed its actor context").into()); }
        let copy = cx.retained_grant().maximum_copy_bytes;
        let demand = if !self.genesis.terminal_is_empty() { self.genesis.close_demands(copy)? } else if !self.document.terminal_is_empty() { self.document.close_demands(copy)? } else if !self.link.terminal_is_empty() { self.link.close_demands(copy)? } else if !self.failure.terminal_is_empty() { self.failure.close_demands(copy)? } else if !self.close_failure.terminal_is_empty() { self.close_failure.close_demands(copy)? } else { return Ok(true); };
        semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            let poll = if !self.genesis.terminal_is_empty() { self.genesis.close_step(effect) } else if !self.document.terminal_is_empty() { self.document.close_step(effect) } else if !self.link.terminal_is_empty() { self.link.close_step(effect) } else if !self.failure.terminal_is_empty() { self.failure.close_step(effect) } else { self.close_failure.close_step(effect) };
            match poll {
                RetainedWorkPoll::Pending { work } => RetainedWorkPoll::Pending { work },
                RetainedWorkPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(semio_framework_value::RetainedCloneStep::Progress), work: turn.work }),
            }
        })?;
        Ok(self.slots_terminal_are_empty())
    }
    /// ♻️ Closes the pair with the original native retirement decoder, retaining a distinct close refusal.
    pub fn close_pair_original_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(invalid("original Layout pair close changed its actor context").into()); }
        if self.pair.terminal_is_empty() { return Ok(true); }
        if self.close_failure.value.is_some() { return Err(invalid("original Layout pair close retains its structured refusal").into()); }
        cx.with_original_retirement(|cx| {
            let grant = cx.retained_grant();
            let reserve = std::mem::size_of::<Option<OriginalArtifactPairFailure>>();
            if cx.retirement_should_yield() || cx.fuel_remaining() < 2 || grant.maximum_items < 2 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < reserve { return Ok(false); }
            let quoted = cx.with_native_retirement(|native| Ok::<_, ValueError>(self.pair.close_demands(native, grant.maximum_copy_bytes.saturating_sub(reserve))))?;
            let demand = match quoted {
                Ok(mut demand) => { demand.copy_bytes = demand.copy_bytes.checked_add(reserve).ok_or_else(|| invalid("original Layout close quote overflow"))?; demand },
                Err(error) => { *self.close_failure.value = Some(error); cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: reserve, ..Default::default() })?; cx.consume_fuel(1); return Err(invalid("original Layout pair close quote refused; structured cause retained").into()); },
            };
            if !fits(grant, demand) { return Ok(false); }
            let Some((polled, performed)) = cx.with_original_effect(grant, |cx, effect| cx.with_native_retirement(|native| {
                let remaining = effect.remaining_work_units()?;
                if remaining < 2 { return Ok::<_, ValueError>(RetainedWorkOutcome::<_, ValueError> { result: Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())), work: effect.performed_work() }); }
                let child_grant = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - reserve, ..grant };
                let poll = self.pair.close_step(native, &mut effect.nested_within(child_grant, remaining - 1));
                let result = match poll {
                    RetainedWorkPoll::Pending { .. } => Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())),
                    RetainedWorkPoll::Complete(turn) => match turn.result {
                        Ok(step) => Ok(step),
                        Err(error) => {
                            let mut progress = error.retained_progress();
                            *self.close_failure.value = Some(error);
                            if !effect.performed(1)? { return Err(invalid("original Layout close refusal exceeded work")); }
                            progress.copied_items = progress.copied_items.checked_add(1).ok_or_else(|| invalid("original Layout close refusal item overflow"))?;
                            progress.copied_bytes = progress.copied_bytes.checked_add(reserve).ok_or_else(|| invalid("original Layout close refusal extent overflow"))?;
                            Ok(semio_framework_value::RetainedCloneStep::Progress(progress))
                        },
                    },
                };
                Ok(RetainedWorkOutcome { result, work: effect.performed_work() })
            }))? else { return Ok(false); };
            let turn = polled?;
            if performed > turn.work { return Err(invalid("original Layout close exceeded its settled work").into()); }
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            if self.close_failure.value.is_some() { return Err(invalid("original Layout pair close refused; structured cause retained").into()); }
            Ok(self.pair.terminal_is_empty())
        })
    }
    /// 🧹️ Retires one actual hydration failure or one unit of the hydrated owner.
    pub fn close_hydration_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(invalid("original Layout hydration close changed its actor context").into()); }
        if self.hydration_failure_retirement.is_some() {
            let copy = cx.retained_grant().maximum_copy_bytes;
            let demand = semio_framework_value::factory::shared::root::box_demands(self.hydration_failure_retirement.as_ref().unwrap(), copy)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_framework_value::factory::shared::root::box_close_step(&mut self.hydration_failure_retirement, effect.grant().maximum_copy_bytes, effect))?;
            return Ok(false);
        }
        let Some(hydration) = self.hydration.as_mut() else { return Ok(true); };
        if hydration.has_original_failure_to_retire() {
            let grant = cx.retained_grant();
            hydration.retire_original_failure_step(&mut self.hydration_failure_retirement, cx, grant)?;
            return Ok(false);
        }
        if !hydration.terminal_is_empty_unbounded() { hydration.close_original_step(cx)?; return Ok(false); }
        let bytes = std::mem::size_of::<Option<Hydration>>();
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        self.hydration.take();
        Ok(true)
    }
    /// 🧾️ Lends both untouched pair failures to their actual Source recipient.
    pub fn receive_pair_failures_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>, receive: impl FnOnce(&mut Option<OriginalArtifactPairFailure>, &mut Option<OriginalArtifactPairFailure>, &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(invalid("original Layout pair failure receiver changed its actor context").into()); }
        receive(&mut self.failure.value, &mut self.close_failure.value, cx)?;
        Ok(self.failure.terminal_is_empty() && self.close_failure.terminal_is_empty())
    }
    /// 🛑️ Drives the actual placed owner through cancellation without dropping its refusals.
    pub fn close_original_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(invalid("original Layout close changed its actor context").into()); }
        let failures = !self.failure.terminal_is_empty() || !self.close_failure.terminal_is_empty();
        let slots = !self.genesis.terminal_is_empty() || !self.document.terminal_is_empty() || !self.link.terminal_is_empty();
        match close_phase(self.hydration.is_some() || self.hydration_failure_retirement.is_some(), !self.pair.terminal_is_empty(), failures, slots) {
            ClosePhase::Hydration => { self.close_hydration_step(cx)?; Ok(false) },
            ClosePhase::Pair => { self.close_pair_original_step(cx)?; Ok(false) },
            ClosePhase::Failures => Ok(false),
            ClosePhase::Slots => { self.close_slots_step(cx)?; Ok(false) },
            ClosePhase::Complete => Ok(true),
        }
    }
    /// 📥️ The admitted hydration is driven by the same original actor Source and owns its full replay refusal.
    pub fn hydration_mut(&mut self, source: OriginalSourceBinding) -> Result<&mut Hydration, ValueError> {
        if source != self.source || self.phase != LayoutOriginalBodyPhase::Hydrating { return Err(invalid("original Layout hydration changed its source")); }
        self.hydration.as_mut().ok_or_else(|| invalid("original Layout hydration is absent"))
    }
}

/// 📦️ A Source-bound recipient owns the transferred hydration output until paid close.
pub trait LayoutOriginalReplayRecipient: Send {
    fn source(&self) -> OriginalSourceBinding;
    fn receive(&mut self, output: store::os_store::PersistedDocumentHydrationOutput<LayoutSnapshot, LayoutMutation>);
    fn step(&mut self, cx: &mut semio_framework_job::StepContext<'_>, link: &str) -> Result<(), semio_framework_job::OriginalTurnFailure>;
    fn advance_current(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure>;
    fn step_edge(&mut self, cx: &mut semio_framework_job::StepContext<'_>, expected: &semio_framework_schema_composition::PostApplyEdgeRef<'_>) -> Result<Option<bool>, semio_framework_job::OriginalTurnFailure>;
    fn original_result(&self) -> Option<Option<store::os_store::serialization::ArtifactOriginalQueryResult>>;
    fn retirement_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError>;
    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure>;
    fn terminal_is_empty(&self) -> bool;
}

/// 🏗️ The original Layout replay retains the framework's bounded owner producer.
pub type LayoutReplayInitializer = store::os_store::ArtifactStoreReplayInitializer<LayoutSnapshot, LayoutMutation, store::os_store::document_store_owners::BoundedDocumentStoreOwnerProducer>;

#[derive(Default)]
struct LayoutOriginalQueryCursor {
    position: usize,
    offset: usize,
    matched: Option<usize>,
    result: Option<Option<store::os_store::serialization::ArtifactOriginalQueryResult>>,
}
enum LayoutOriginalQueryAdvance {
    Skip,
    Prefix(usize),
    Match,
    Resolve,
    Refuse(&'static str),
}

impl LayoutOriginalQueryCursor {
    fn plan(&self, snapshot: &LayoutSnapshot, link: &str, fuel: u64) -> Option<(u64, LayoutOriginalQueryAdvance)> {
        use LayoutOriginalQueryAdvance::*;
        if fuel == 0 || self.result.is_some() { return None; }
        if link.is_empty() || link.len() > 256 { return Some((1, Refuse("invalid link identity"))); }
        if snapshot.links.len() > 4096 { return Some((1, Refuse("link query exceeds bounded scan"))); }
        let Some(item) = snapshot.links.get(self.position) else {
            let work = if self.matched.is_some_and(|index| snapshot.links[index].state.as_deref() != Some("missing")) { 160 } else { 1 };
            return (fuel >= work).then_some((work, Resolve));
        };
        if item.id.len() != link.len() { return Some((1, Skip)); }
        let end = (self.offset + fuel.min(64) as usize).min(link.len());
        if end <= self.offset { return Some((1, Refuse("invalid link query cursor"))); }
        let expected = &link.as_bytes()[self.offset..end];
        let candidate = &item.id.as_bytes()[self.offset..end];
        if let Some(mismatch) = candidate.iter().zip(expected).position(|(actual, wanted)| actual != wanted) {
            return Some((mismatch as u64 + 1, Skip));
        }
        let next = if end < link.len() { Prefix(end) }
            else if self.matched.is_some() { Refuse("ambiguous link identity") }
            else { Match };
        Some(((end - self.offset) as u64, next))
    }

    fn advance(&mut self, snapshot: &LayoutSnapshot, next: LayoutOriginalQueryAdvance) -> Result<(), &'static str> {
        use LayoutOriginalQueryAdvance::*;
        match next {
            Skip | Match => {
                if matches!(next, Match) { self.matched = Some(self.position); }
                self.position += 1;
                self.offset = 0;
            }
            Prefix(end) => self.offset = end,
            Resolve => self.result = Some(self.matched.map(|index| crate::layout_original_link_query(&snapshot.links[index])).transpose()?),
            Refuse(message) => return Err(message),
        }
        Ok(())
    }
}

/// 🔁️ Owns the admitted initializer and retains either hydration output through paid close.
pub struct LayoutOriginalReplay {
    source: OriginalSourceBinding,
    initializer: Option<Box<LayoutReplayInitializer>>,
    received: bool,
    refused: bool,
    complete: bool,
    query: LayoutOriginalQueryCursor,
}
impl LayoutOriginalReplay {
    /// 🎟️ Moves the actual actor-bound initializer into its paid replay recipient.
    pub fn admit(source: OriginalSourceBinding, initializer: &mut Option<Box<LayoutReplayInitializer>>, output: &mut Option<Box<dyn LayoutOriginalReplayRecipient>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, ValueError> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let owner = initializer.as_ref().ok_or_else(|| invalid("original Layout replay initializer is absent"))?;
        if !source.matches(cx) || owner.operation != source.operation() || owner.generation != source.generation() || owner.schema != "layout.layout" || !owner.is_awaiting_envelope() || owner.cancel_requested || owner.actor.is_none() || owner.envelope.is_some() || owner.candidate.is_some() || output.is_some() { return Err(invalid("original Layout replay initializer differs from its Source")); }
        let copy = std::mem::size_of::<Option<Box<LayoutReplayInitializer>>>();
        let bytes = std::mem::size_of::<Self>();
        let grant = cx.retained_grant();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || grant.maximum_capacity_bytes < bytes { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        *output = Some(Box::new(Self { source, initializer: initializer.take(), received: false, refused: false, complete: false, query: Default::default() }));
        Ok(true)
    }
    fn advance_replay(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use store::os_store::ArtifactStoreInitializationAuthority;
        if !self.source.matches(cx) || !self.received { return Err(invalid("original Layout replay changed its Source or lacks hydration").into()); }
        if self.refused { return Err(invalid("original Layout replay retained an unexpected hydration output").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if !self.complete {
            let initializer = self.initializer.as_mut().ok_or_else(|| invalid("original Layout initializer is absent"))?;
            match initializer.step(cx)? {
                Some(semio_framework_job::JobOutcomeBorrow::Complete { .. }) => self.complete = true,
                Some(semio_framework_job::JobOutcomeBorrow::Fault { .. }) => return Err(invalid("original Layout replay failed; its detail remains owned").into()),
                Some(semio_framework_job::JobOutcomeBorrow::Cancelled { .. }) => return Err(invalid("original Layout replay was cancelled").into()),
                _ => {},
            }
            return Ok(false);
        }
        Ok(true)
    }
}
impl LayoutOriginalReplayRecipient for LayoutOriginalReplay {
    fn advance_current(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { self.advance_replay(cx) }
    fn source(&self) -> OriginalSourceBinding { self.source }
    fn receive(&mut self, output: store::os_store::PersistedDocumentHydrationOutput<LayoutSnapshot, LayoutMutation>) {
        let initializer = self.initializer.as_mut().expect("original Layout initializer remains owned until close");
        match output {
            store::os_store::PersistedDocumentHydrationOutput::Envelope(envelope) => if let Err(envelope) = initializer.receive_original_envelope(envelope) {
                *initializer.envelope = Some(envelope);
                self.refused = true;
            },
            store::os_store::PersistedDocumentHydrationOutput::Store(store) => {
                *initializer.candidate = Some(store);
                self.refused = true;
            },
        }
        self.received = true;
    }
    fn step(&mut self, cx: &mut semio_framework_job::StepContext<'_>, link: &str) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        if !self.advance_replay(cx)? { return Ok(()); }
        if self.complete {
            if self.query.result.is_some() { return Ok(()); }
            let initializer = self.initializer.as_ref().ok_or_else(|| invalid("original Layout initializer is absent"))?;
            let candidate = initializer.candidate.as_ref().ok_or_else(|| invalid("original Layout replay candidate is absent"))?;
            let snapshot = candidate.live.current.as_ref();
            let bytes = std::mem::size_of::<LayoutOriginalQueryCursor>();
            for _ in 0..64 {
                let grant = cx.retained_grant();
                if cx.is_cancelled() || cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { break; }
                let Some((work, next)) = self.query.plan(snapshot, link, cx.fuel_remaining()) else { break; };
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                cx.consume_fuel(work);
                self.query.advance(snapshot, next).map_err(invalid)?;
                if self.query.result.is_some() { break; }
            }
            return Ok(());
        }
        Ok(())
    }
    fn step_edge(&mut self, cx: &mut semio_framework_job::StepContext<'_>, expected: &semio_framework_schema_composition::PostApplyEdgeRef<'_>) -> Result<Option<bool>, semio_framework_job::OriginalTurnFailure> {
        if !self.advance_replay(cx)? { return Ok(None); }
        let fields = [expected.slot, expected.entry_id, expected.child.child_id, expected.child.artifact_id, expected.child.artifact_kind, expected.child.standard, expected.child.subset];
        if expected.owner.len() > 256 || fields.iter().any(|field| field.is_empty() || field.len() > 256) { return Err(invalid("invalid Layout edge query fields").into()); }
        let comparison = 1u64 + expected.owner.len() as u64 + fields.iter().map(|field| field.len() as u64).sum::<u64>();
        if cx.fuel_remaining() <= comparison { return Ok(None); }
        let candidate = self.initializer.as_ref().and_then(|owner| owner.candidate.as_ref()).ok_or_else(|| invalid("original Layout replay candidate is absent"))?;
        let turn = semio_s_artifact_layout_layout_model::drawing_member::source::page_drawing_edge_at(candidate.live.current.as_ref(), expected.entry_index, expected.entry_id, cx.retained_grant(), cx.fuel_remaining() - comparison);
        let work = u64::try_from(turn.work).map_err(|_| invalid("Layout edge work overflow"))?;
        let advance = turn.result?;
        if !advance.done { return Ok(None); }
        cx.consume_retained(advance.progress)?;
        cx.consume_fuel(work + comparison);
        Ok(Some(advance.edge.is_some_and(|edge| edge == *expected)))
    }
    fn original_result(&self) -> Option<Option<store::os_store::serialization::ArtifactOriginalQueryResult>> { self.query.result }
    fn retirement_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        use store::os_store::ArtifactStoreInitializationAuthority;
        let Some(initializer) = self.initializer.as_ref() else { return Ok(Default::default()); };
        if initializer.terminal_is_empty() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<Box<LayoutReplayInitializer>>>(), release_bytes: std::mem::size_of::<LayoutReplayInitializer>(), depth: 1, ..Default::default() }); }
        initializer.retirement_demands(copy)
    }
    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use store::os_store::ArtifactStoreInitializationAuthority;
        if !self.source.matches(cx) { return Err(invalid("original Layout replay close changed its Source").into()); }
        let Some(initializer) = self.initializer.as_mut() else { return Ok(true); };
        if !initializer.terminal_is_empty() { initializer.close_step(cx)?; return Ok(false); }
        let copy = std::mem::size_of::<Option<Box<LayoutReplayInitializer>>>();
        let bytes = std::mem::size_of::<LayoutReplayInitializer>();
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || grant.maximum_release_bytes < bytes { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, released_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        self.initializer.take();
        Ok(true)
    }
    fn terminal_is_empty(&self) -> bool { self.initializer.is_none() }
}

#[derive(Clone, Copy, Default)]
struct LayoutOriginalResponseCursor { phase: u8, index: u8, offset: u8 }
impl LayoutOriginalResponseCursor {
    fn next(&mut self, result: Option<store::os_store::serialization::ArtifactOriginalQueryResult>) -> Option<u8> {
        use store::os_store::serialization::ArtifactOriginalQueryResult;
        match self.phase {
            0 => {
                let prefix: &[u8] = match result { None => br#"{"state":"absent"}"#, Some(ArtifactOriginalQueryResult::Missing) => br#"{"state":"missing"}"#, Some(ArtifactOriginalQueryResult::Available(_)) => br#"{"state":"available","blake3":["# };
                let byte = prefix[self.offset as usize];
                self.offset += 1;
                if self.offset as usize == prefix.len() { self.offset = 0; self.phase = if matches!(result, Some(ArtifactOriginalQueryResult::Available(_))) { 1 } else { 3 }; }
                Some(byte)
            },
            1 => {
                let Some(ArtifactOriginalQueryResult::Available(hash)) = result else { return None; };
                let value = hash[self.index as usize];
                let mut token = [0; 4]; let mut length = 0;
                if self.index != 0 { token[length] = b','; length += 1; }
                if value >= 100 { token[length] = b'0' + value / 100; length += 1; }
                if value >= 10 { token[length] = b'0' + (value / 10) % 10; length += 1; }
                token[length] = b'0' + value % 10; length += 1;
                let byte = token[self.offset as usize]; self.offset += 1;
                if self.offset as usize == length { self.offset = 0; self.index += 1; if self.index == 32 { self.phase = 2; } }
                Some(byte)
            },
            2 => { let byte = b"]}"[self.offset as usize]; self.offset += 1; if self.offset == 2 { self.phase = 3; } Some(byte) },
            _ => None,
        }
    }
}

fn original_response_batch(mut cursor: LayoutOriginalResponseCursor, result: Option<store::os_store::serialization::ArtifactOriginalQueryResult>, bytes: &mut [u8], mut stop: impl FnMut() -> bool) -> Result<(LayoutOriginalResponseCursor, usize), ValueError> {
    let mut count = 0;
    while count < bytes.len() && cursor.phase != 3 && !stop() {
        bytes[count] = cursor.next(result).ok_or_else(|| invalid("original Layout response cursor changed its result"))?;
        count += 1;
    }
    Ok((cursor, count))
}

#[cfg(test)]
fn encode_original_result(result: Option<store::os_store::serialization::ArtifactOriginalQueryResult>, bytes: &mut [u8; 192]) -> usize {
    let mut cursor = LayoutOriginalResponseCursor::default(); let mut length = 0;
    while let Some(byte) = cursor.next(result) { bytes[length] = byte; length += 1; }
    length
}

struct LayoutOriginalResponse { wire: [u8; 192], length: usize, stage: u8, cursor: LayoutOriginalResponseCursor, bytes: Vec<u8> }
impl Default for LayoutOriginalResponse {
    fn default() -> Self { Self { wire: [0; 192], length: 0, stage: 0, cursor: Default::default(), bytes: Vec::new() } }
}
impl LayoutOriginalResponse {
    fn advance(&mut self, result: Option<store::os_store::serialization::ArtifactOriginalQueryResult>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Vec<u8>>, ValueError> {
        let grant = cx.retained_grant();
        if cx.is_cancelled() || cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(None); }
        match self.stage {
            0 => {
                let overhead = std::mem::size_of::<LayoutOriginalResponseCursor>() + std::mem::size_of::<usize>() + 1;
                if cx.fuel_remaining() == 0 || grant.maximum_copy_bytes <= overhead { return Ok(None); }
                if self.length == self.wire.len() { return Err(invalid("original Layout response exceeds its bounded wire")); }
                let count = grant.maximum_copy_bytes.saturating_sub(overhead).min(self.wire.len() - self.length).min(64).min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX));
                let mut staged = [0; 64];
                let (next, copied) = original_response_batch(self.cursor, result, &mut staged[..count], || cx.should_yield() || cx.is_cancelled())?;
                if copied == 0 || cx.is_cancelled() { return Ok(None); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: overhead + copied, ..Default::default() })?;
                self.wire[self.length..self.length + copied].copy_from_slice(&staged[..copied]);
                self.length += copied;
                self.cursor = next;
                cx.consume_fuel(copied as u64);
                if self.cursor.phase == 3 { self.stage = 1; }
            },
            1 => {
                if cx.fuel_remaining() == 0 || grant.maximum_capacity_bytes < self.length { return Ok(None); }
                self.bytes.try_reserve_exact(self.length).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "original Layout response allocation failed"))?;
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: self.bytes.capacity(), ..Default::default() })?;
                cx.consume_fuel(1);
                self.stage = 2;
            },
            2 => {
                if cx.fuel_remaining() == 0 || grant.maximum_copy_bytes == 0 { return Ok(None); }
                let count = (self.length - self.bytes.len()).min(grant.maximum_copy_bytes).min(64);
                let start = self.bytes.len();
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() })?;
                self.bytes.extend_from_slice(&self.wire[start..start + count]);
                cx.consume_fuel(1);
                if self.bytes.len() == self.length { self.stage = 3; }
            },
            3 => {
                let copy = std::mem::size_of::<Vec<u8>>();
                if cx.fuel_remaining() == 0 || grant.maximum_copy_bytes < copy { return Ok(None); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
                cx.consume_fuel(1);
                self.stage = 4;
                return Ok(Some(std::mem::take(&mut self.bytes)));
            },
            _ => return Err(invalid("original Layout response was already transferred")),
        }
        Ok(None)
    }
    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, ValueError> {
        if self.bytes.capacity() == 0 { return Ok(true); }
        let grant = cx.retained_grant(); let release = self.bytes.capacity();
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_release_bytes < release { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, released_bytes: release, ..Default::default() })?;
        cx.consume_fuel(1);
        drop(std::mem::take(&mut self.bytes));
        Ok(true)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EnvelopeClose { Owners, Identity, Schema, Actor, Complete }
fn envelope_close(owners: bool, identity: bool, schema: bool, actor: bool) -> EnvelopeClose {
    if owners { EnvelopeClose::Owners } else if identity { EnvelopeClose::Identity } else if schema { EnvelopeClose::Schema } else if actor { EnvelopeClose::Actor } else { EnvelopeClose::Complete }
}

/// 🌱️ Retains the exact factory-supplied hydration inputs until admission or paid retirement.
pub struct LayoutOriginalEnvelopeAdmission {
    source: OriginalSourceBinding,
    expected: OwnedSlot<PersistedDocumentHydrationIdentity>,
    schema: OwnedSlot<String>,
    owners: Option<DocumentStoreOwners<LayoutSnapshot, LayoutMutation>>,
    actor: OwnedSlot<ActorId>,
    expires_at_us: u64,
}
impl LayoutOriginalEnvelopeAdmission {
    /// 🎟️ Moves the already-owned inputs only when the original Source funds the recipient.
    pub fn admit(source: OriginalSourceBinding, expected: &mut Option<PersistedDocumentHydrationIdentity>, schema: &mut Option<String>, owners: &mut Option<DocumentStoreOwners<LayoutSnapshot, LayoutMutation>>, actor: &mut Option<ActorId>, expires_at_us: u64, output: &mut Option<Self>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, ValueError> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !source.matches(cx) || expected.is_none() || schema.as_deref() != Some("layout.layout") || owners.is_none() || actor.is_none() || output.is_some() { return Err(invalid("original Layout envelope admission needs its exact Source and owners")); }
        let bytes = std::mem::size_of::<Self>(); let grant = cx.retained_grant();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        let mut identity_slot = OwnedSlot::default(); *identity_slot.value = expected.take();
        let mut schema_slot = OwnedSlot::default(); *schema_slot.value = schema.take();
        let mut actor_slot = OwnedSlot::default(); *actor_slot.value = actor.take();
        *output = Some(Self { source, expected: identity_slot, schema: schema_slot, owners: owners.take(), actor: actor_slot, expires_at_us });
        Ok(true)
    }
    fn terminal_is_empty(&self) -> bool { self.owners.is_none() && self.expected.terminal_is_empty() && self.schema.terminal_is_empty() && self.actor.terminal_is_empty() }
    fn retirement_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        match envelope_close(self.owners.is_some(), !self.expected.terminal_is_empty(), !self.schema.terminal_is_empty(), !self.actor.terminal_is_empty()) {
            EnvelopeClose::Owners => { let owners = self.owners.as_ref().unwrap(); if owners.uninstalled_owners_terminal_is_empty() { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<DocumentStoreOwners<LayoutSnapshot, LayoutMutation>>>(), depth: 1, ..Default::default() }) } else { owners.uninstalled_owners_demands(copy) } },
            EnvelopeClose::Identity => self.expected.close_demands(copy),
            EnvelopeClose::Schema => self.schema.close_demands(copy),
            EnvelopeClose::Actor => self.actor.close_demands(copy),
            EnvelopeClose::Complete => Ok(Default::default()),
        }
    }
    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(invalid("original Layout envelope close changed its Source").into()); }
        let phase = envelope_close(self.owners.is_some(), !self.expected.terminal_is_empty(), !self.schema.terminal_is_empty(), !self.actor.terminal_is_empty());
        if phase == EnvelopeClose::Complete { return Ok(true); }
        let demand = self.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
        if phase == EnvelopeClose::Owners && self.owners.as_ref().unwrap().uninstalled_owners_terminal_is_empty() {
            let grant = cx.retained_grant();
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < demand.copy_bytes { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(1); self.owners.take(); return Ok(false);
        }
        semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            if phase == EnvelopeClose::Owners {
                let result = self.owners.as_mut().unwrap().close_uninstalled_owners_step(effect).map_err(semio_framework_value::OriginalRetirementFailure::from);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            let poll = match phase { EnvelopeClose::Identity => self.expected.close_step(effect), EnvelopeClose::Schema => self.schema.close_step(effect), EnvelopeClose::Actor => self.actor.close_step(effect), _ => unreachable!() };
            match poll { RetainedWorkPoll::Pending { work } => RetainedWorkPoll::Pending { work }, RetainedWorkPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(semio_framework_value::RetainedCloneStep::Progress), work: turn.work }) }
        })?;
        Ok(self.terminal_is_empty())
    }
    fn drive(&mut self, body: &mut LayoutOriginalBody, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::{OriginalNativeReceivingOutcome, OriginalTurnPrimary, receive_original_receiving_work};
        use semio_framework_value_native_owned::native_decoding::{NativeConstructionStepOutcome, NativeConstructionStepResult, OriginalReceivingPrimary};
        if !self.source.matches(cx) || !body.matches_context(cx) { return Err(invalid("original Layout envelope changed its Source").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(()); }
        let source = self.source; let grant = cx.retained_grant();
        let demand = Hydration::admitted_genesis_birth_demand();
        if grant.maximum_items < 2 || !fits(grant, demand) { return Ok(()); }
        let mut scope: Option<OriginalNativeReceivingOutcome> = None; let mut stepped = None;
        if !cx.with_native_receiving_work(&mut scope, demand, |native, _, units| {
            let outcome = native.receive_construction_step_typed::<RetainedCloneProgress, OriginalReceivingPrimary>(demand, |native, _| {
                let before = native.actual_work(); let maximum = units.saturating_sub(1).saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK);
                let mut owner = None;
                let result = if maximum == 0 { Ok(Default::default()) } else {
                    native.with_allocated_effect(demand, maximum, |native, effect| body.admit_envelope(source, native, &mut self.expected.value, &mut owner, &mut self.schema.value, &mut self.owners, &mut self.actor.value, source.operation(), source.generation(), self.expires_at_us, effect).result).and_then(|turn| turn.transpose()).map(Option::unwrap_or_default)
                };
                let progress = result.as_ref().map_or_else(|error| error.retained_progress(), |progress| *progress);
                NativeConstructionStepResult { result: result.map_err(OriginalReceivingPrimary::from), progress, work: 1 + native.actual_work().saturating_sub(before) }
            });
            let progress = outcome.progress; let work = outcome.work;
            let result = NativeConstructionStepOutcome { result: outcome.result.map(|result| result.map(|_| semio_framework_value::RetainedCloneStep::Progress(progress))), receipt_refusal: outcome.receipt_refusal, progress, work }.into_step_outcome().result;
            stepped = Some(RetainedWorkOutcome { result, work }); Ok(())
        })? { return Ok(()); }
        scope.ok_or_else(|| invalid("original Layout envelope receiving scope vanished"))?.into_result()?;
        let turn = stepped.ok_or_else(|| invalid("original Layout envelope receiving step vanished"))?;
        let turn = RetainedWorkOutcome { work: turn.work, result: turn.result.map_err(|failure| match failure.primary { Some(primary) => OriginalTurnPrimary::Receiving(primary), None => OriginalTurnPrimary::Value(failure.receipt_refusal.unwrap_or_else(|| invalid("original Layout envelope receiving failed without a cause")).with_retained_progress(failure.progress)) }) };
        receive_original_receiving_work(cx, turn).map(|_| ())
    }
}

/// 🧵️ A placed actor job owns one exact Layout source through refusal and paid close.
pub struct LayoutOriginalActorJob {
    inputs: LayoutQueryInputs,
    body: LayoutOriginalBody,
    envelope: Option<LayoutOriginalEnvelopeAdmission>,
    replay: Option<Box<dyn LayoutOriginalReplayRecipient>>,
    response: LayoutOriginalResponse,
    failure: semio_framework_job::OriginalDomainReservation<OriginalArtifactPairFailure>,
    cancelled: bool,
}
impl LayoutOriginalActorJob {
    fn publish_failure(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::OriginalTurnFailure>, semio_framework_job::OriginalTurnFailure> {
        if !self.failure.prepare(cx)? { return Ok(None); }
        if !self.failure.pending() {
            let source = if self.body.failure.value.is_some() { &mut self.body.failure.value } else { &mut self.body.close_failure.value };
            if source.is_none() { return Ok(None); }
            if !self.failure.capture_original(cx, || source.take().unwrap())? { return Ok(None); }
        }
        semio_framework_job::admit_original_domain_failure(&mut self.failure, cx)
    }
}
impl semio_plugin::reactor::jobs::BoundedJob for LayoutOriginalActorJob {
    fn step(&mut self, _: &mut semio_plugin::reactor::jobs::IoRunControl<'_, '_>, _: &mut semio_plugin::reactor::jobs::SqliteSnapshotControl<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::reactor::jobs::JobStep, semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.body.matches_context(cx) { return Err(invalid("original Layout actor changed its Source").into()); }
        if self.body.failure.value.is_some() || self.body.close_failure.value.is_some() || self.failure.pending() {
            if let Some(failure) = self.publish_failure(cx)? { return Err(failure); }
            return Ok(semio_plugin::reactor::jobs::JobStep::Running(None));
        }
        if self.cancelled || cx.is_cancelled() { return Ok(semio_plugin::reactor::jobs::JobStep::Running(None)); }
        if !self.failure.prepare(cx)? { return Ok(semio_plugin::reactor::jobs::JobStep::Running(None)); }
        match self.body.phase() {
            LayoutOriginalBodyPhase::Pair | LayoutOriginalBodyPhase::Identity | LayoutOriginalBodyPhase::Take | LayoutOriginalBodyPhase::ClosePair | LayoutOriginalBodyPhase::Genesis => self.body.drive_pair(cx)?,
            LayoutOriginalBodyPhase::Envelope => self.envelope.as_mut().ok_or_else(|| invalid("original Layout envelope owners are absent"))?.drive(&mut self.body, cx)?,
            LayoutOriginalBodyPhase::Hydrating => {
                let replay = self.replay.as_mut().ok_or_else(|| invalid("original Layout replay recipient is absent"))?;
                if replay.source() != self.body.source { return Err(invalid("original Layout replay recipient changed its Source").into()); }
                let grant = cx.retained_grant();
                match self.body.transfer_hydration_step(cx, grant, |output| replay.receive(output))? {
                    LayoutHydrationTransfer::Rejected(_) => return Err(invalid("original Layout hydration rejected; its causes remain owned").into()),
                    LayoutHydrationTransfer::Pending | LayoutHydrationTransfer::Transferred => {},
                }
            },
            LayoutOriginalBodyPhase::Transferred => {
                let replay = self.replay.as_mut().ok_or_else(|| invalid("original Layout replay recipient is absent"))?;
                if replay.source() != self.body.source { return Err(invalid("original Layout replay recipient changed its Source").into()); }
                if !self.cancelled { replay.step(cx, self.body.link().ok_or_else(|| invalid("original Layout link is absent"))?)?; }
                if let Some(result) = replay.original_result() {
                    if let Some(bytes) = self.response.advance(result, cx)? { return Ok(semio_plugin::reactor::jobs::JobStep::Done(bytes)); }
                }
            },
            LayoutOriginalBodyPhase::Failed => {},
        }
        Ok(semio_plugin::reactor::jobs::JobStep::Running(None))
    }
    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.body.matches_context(cx) { return Err(invalid("original Layout actor close changed its Source").into()); }
        if !self.inputs.close_step(cx)? { return Ok(false); }
        if !self.response.close_step(cx)? { return Ok(false); }
        if let Some(envelope) = self.envelope.as_mut() { if !envelope.terminal_is_empty() { envelope.close_step(cx)?; return Ok(false); } }
        if let Some(replay) = self.replay.as_mut() {
            if replay.source() != self.body.source { return Err(invalid("original Layout replay close changed its Source").into()); }
            if !replay.terminal_is_empty() { replay.close_step(cx)?; return Ok(false); }
            let bytes = std::mem::size_of_val(replay.as_ref());
            let copy = std::mem::size_of::<Option<Box<dyn LayoutOriginalReplayRecipient>>>();
            let grant = cx.retained_grant();
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_release_bytes < bytes || grant.maximum_copy_bytes < copy { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, released_bytes: bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.replay.take();
            return Ok(false);
        }
        if !self.failure.terminal_is_empty() {
            let demand = self.failure.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.failure.close_step(effect.grant().maximum_copy_bytes, effect))?;
            return Ok(false);
        }
        if self.body.failure.value.is_some() || self.body.close_failure.value.is_some() {
            if self.cancelled { self.body.close_slots_step(cx)?; return Ok(false); }
            if let Some(failure) = self.publish_failure(cx)? { return Err(failure); }
            return Ok(false);
        }
        self.body.close_original_step(cx)
    }
    fn retirement_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if !self.inputs.terminal_is_empty() { return self.inputs.retirement_demands(copy); }
        if self.response.bytes.capacity() != 0 { return Ok(RetirementDemand { release_bytes: self.response.bytes.capacity(), depth: 1, ..Default::default() }); }
        if let Some(envelope) = self.envelope.as_ref() { if !envelope.terminal_is_empty() { return envelope.retirement_demands(copy); } }
        if let Some(replay) = self.replay.as_ref() { return if replay.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<Box<dyn LayoutOriginalReplayRecipient>>>(), release_bytes: std::mem::size_of_val(replay.as_ref()), depth: 1, ..Default::default() }) } else { replay.retirement_demands(copy) }; }
        if !self.failure.terminal_is_empty() { return self.failure.retirement_demands(copy); }
        Ok(RetirementDemand { depth: 1, ..Default::default() })
    }
    fn cancel(&mut self) { self.cancelled = true; }
    fn checkpoint(&self) -> Option<Vec<u8>> { None }
    fn replay_input(&self) -> Option<&[u8]> { self.inputs.request() }
    fn terminal_drop_is_shallow(&self) -> bool { self.inputs.terminal_is_empty() && self.response.bytes.capacity() == 0 && self.envelope.as_ref().is_none_or(LayoutOriginalEnvelopeAdmission::terminal_is_empty) && self.replay.is_none() && self.failure.terminal_is_empty() && self.body.hydration.is_none() && self.body.hydration_failure_retirement.is_none() && self.body.pair_terminal_is_empty() && self.body.slots_terminal_are_empty() }
}

/// 🪺️ Prepares the complete typed query for the caller's existing bounded job slot.
fn prepare_original_query_job(
    request: &mut Option<Vec<u8>>,
    actor: &mut Option<ActorId>,
    body: &mut Option<LayoutOriginalBody>,
    envelope: &mut Option<LayoutOriginalEnvelopeAdmission>,
    replay: &mut Option<Box<dyn LayoutOriginalReplayRecipient>>,
    prepared: &mut Option<Box<dyn semio_plugin::reactor::jobs::BoundedJob>>,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<bool, ValueError> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if prepared.is_some() || request.is_none() || actor.is_none() {
        return Err(invalid("original Layout job requires its protected inputs and an empty destination"));
    }
    let source = OriginalSourceBinding::borrow(cx);
    if body.as_ref().is_none_or(|value| !value.matches_context(cx))
        || envelope.as_ref().is_none_or(|value| value.source != source)
        || replay.as_ref().is_none_or(|value| value.source() != source)
    {
        return Err(invalid("original Layout query requires all owners on its exact Source"));
    }
    let bytes = std::mem::size_of::<LayoutOriginalActorJob>();
    let grant = cx.retained_grant();
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0
        || grant.maximum_items == 0 || grant.maximum_depth == 0
        || grant.maximum_capacity_bytes < bytes || grant.maximum_copy_bytes < bytes
    {
        return Ok(false);
    }
    cx.consume_retained(RetainedCloneProgress {
        copied_items: 1,
        copied_bytes: bytes,
        retained_capacity_bytes: bytes,
        ..Default::default()
    })?;
    cx.consume_fuel(1);
    *prepared = Some(Box::new(LayoutOriginalActorJob {
        inputs: LayoutQueryInputs::take(request, actor),
        body: body.take().unwrap(),
        envelope: envelope.take(),
        replay: replay.take(),
        response: Default::default(),
        failure: Default::default(),
        cancelled: false,
    }));
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::{close_phase, ClosePhase};
    #[test]
    fn envelope_refusal_preserves_identity_and_cancellation_closes_each_owner() {
        use super::{envelope_close, envelope_identity_matches, EnvelopeClose};
        let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔬️unit/🔣️envelope-admission.json")).unwrap();
        let expected = Some(store::os_store::PersistedDocumentHydrationIdentity { id: "document-a".into(), dialect: Some(semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.layout.layout".into(), standard: "1".into(), subset: "*".into() }) });
        let before = expected.clone();
        for row in corpus["identity"].as_array().unwrap() {
            let schema = Some(row["schema"].as_str().unwrap().to_owned());
            assert_eq!(envelope_identity_matches(expected.as_ref(), row["document"].as_str().unwrap(), schema.as_deref()), row["accept"].as_bool().unwrap());
            assert_eq!(expected, before);
            assert_eq!(schema.as_deref(), row["schema"].as_str());
        }
        for row in corpus["close"].as_array().unwrap() {
            let expected = match row["next"].as_str().unwrap() { "owners" => EnvelopeClose::Owners, "identity" => EnvelopeClose::Identity, "schema" => EnvelopeClose::Schema, "actor" => EnvelopeClose::Actor, "complete" => EnvelopeClose::Complete, _ => unreachable!() };
            assert_eq!(envelope_close(row["owners"].as_bool().unwrap(), row["identity"].as_bool().unwrap(), row["schema"].as_bool().unwrap(), row["actor"].as_bool().unwrap()), expected);
        }
    }
    #[test]
    fn cancellation_closes_hydration_then_pair_before_retiring_slots() {
        assert_eq!(close_phase(true, true, true, true), ClosePhase::Hydration);
        assert_eq!(close_phase(false, true, true, true), ClosePhase::Failures);
        assert_eq!(close_phase(false, true, false, true), ClosePhase::Pair);
        assert_eq!(close_phase(false, false, true, true), ClosePhase::Failures);
        assert_eq!(close_phase(false, false, false, true), ClosePhase::Slots);
        assert_eq!(close_phase(false, false, false, false), ClosePhase::Complete);
    }
    #[test]
    fn hydration_handoff_obeys_portable_funding_and_cancellation_cases() {
        let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔬️unit/🔣️hydration-handoff.json")).unwrap();
        for case in corpus["cases"].as_array().unwrap() {
            let number = |name: &str| case[name].as_u64().unwrap() as usize;
            let grant = semio_framework_value::RetainedCloneGrant { maximum_items: number("items"), maximum_copy_bytes: number("copy"), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: number("depth") };
            assert_eq!(super::handoff_funded(case["cancelled"].as_bool().unwrap(), case["yielding"].as_bool().unwrap(), number("fuel") as u64, grant, number("bytes")), case["accept"].as_bool().unwrap(), "{}", case["id"]);
        }
    }
    #[test]
    fn incremental_query_matches_declared_codec_for_portable_cases() {
        let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔬️unit/🔣️original-query.json")).unwrap();
        for row in corpus["cases"].as_array().unwrap() {
            let id = row["link"].as_str().unwrap();
            let mut snapshot = semio_s_artifact_layout_layout_model::snapshot::empty_layout_snapshot();
            snapshot.links.push(semio_s_artifact_layout_layout_model::ImageLink { id: id.into(), path: String::new(), hash: row["hash"].as_str().unwrap().into(), width: 0, height: 0, dpi: 0, color_profile: None, state: row["state"].as_str().map(str::to_owned), proxy_data_url: None, artifact_kind: String::new(), artifact_ref: String::new() });
            for mode in 0..3 {
                if mode == 2 { snapshot.links.push(snapshot.links[0].clone()); }
                let link = if mode == 1 { "absent" } else { id };
                for width in [1, 64] {
                    let mut cursor = super::LayoutOriginalQueryCursor::default();
                    let actual = 'search: loop {
                        for _ in 0..width {
                            let (_, next) = cursor.plan(&snapshot, link, 160).unwrap();
                            match cursor.advance(&snapshot, next) {
                                Err(error) => break 'search Err(error),
                                Ok(()) => if let Some(result) = cursor.result { break 'search Ok(result); },
                            }
                        }
                    };
                    assert_eq!(actual, crate::layout_original_query(&snapshot, link));
                }
            }
        }
    }
    #[test]
    fn incremental_query_uses_the_complete_link_identity() {
        use store::os_store::serialization::ArtifactOriginalQueryResult;
        let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔬️unit/🔣️query-identity.json")).unwrap();
        for row in corpus["cases"].as_array().unwrap() {
            let mut snapshot = semio_s_artifact_layout_layout_model::snapshot::empty_layout_snapshot();
            for id in row["links"].as_array().unwrap() {
                snapshot.links.push(semio_s_artifact_layout_layout_model::ImageLink {
                    id: id.as_str().unwrap().into(), path: String::new(), hash: String::new(), width: 0, height: 0,
                    dpi: 0, color_profile: None, state: Some("missing".into()), proxy_data_url: None,
                    artifact_kind: String::new(), artifact_ref: String::new(),
                });
            }
            let query = row["query"].as_str().unwrap();
            for fuel in [1, 2, 7, 64, 128] {
                let mut cursor = super::LayoutOriginalQueryCursor::default();
                let mut outcome = None;
                let mut charged = 0;
                for visit in 1..=2048 {
                    let (work, next) = cursor.plan(&snapshot, query, fuel).unwrap();
                    assert!(work > 0 && work <= fuel.min(64));
                    charged += work;
                    match cursor.advance(&snapshot, next) {
                        Err(_) => outcome = Some("ambiguous"),
                        Ok(()) => if let Some(result) = cursor.result {
                            outcome = Some(match result { None => "absent", Some(ArtifactOriginalQueryResult::Missing) => "missing", Some(ArtifactOriginalQueryResult::Available(_)) => "available" });
                        },
                    }
                    if outcome.is_some() {
                        if fuel >= 64 {
                            if let Some(expected) = row["visitsAt64"].as_u64() { assert_eq!(visit, expected); }
                        }
                        break;
                    }
                }
                assert_eq!(outcome, row["expected"].as_str(), "{} at fuel {}", row["id"], fuel);
                assert_eq!(charged, row["chargedWork"].as_u64().unwrap(), "{} at fuel {}", row["id"], fuel);
            }
        }
    }
    #[test]
    fn original_response_matches_the_neutral_owned_codec_fixture() {
        use store::os_store::serialization::ArtifactOriginalQueryResult;
        let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/🔁️persistent-local/🧪️original-query.json"))).unwrap();
        let results = [None, Some(ArtifactOriginalQueryResult::Missing), Some(ArtifactOriginalQueryResult::Available([171; 32]))];
        for (index, result) in results.into_iter().enumerate() {
            let mut wire = [0; 192];
            let length = super::encode_original_result(result, &mut wire);
            let decoded: serde_json::Value = serde_json::from_slice(&wire[..length]).unwrap();
            assert_eq!(decoded, corpus["results"][index]);
            for width in [1, 7, 64] {
                let mut cursor = super::LayoutOriginalResponseCursor::default(); let mut actual = Vec::new();
                while cursor.phase != 3 {
                    let mut chunk = [0; 64];
                    let (next, count) = super::original_response_batch(cursor, result, &mut chunk[..width], || false).unwrap();
                    assert!(count > 0);
                    actual.extend_from_slice(&chunk[..count]); cursor = next;
                }
                assert_eq!(actual, &wire[..length]);
            }
            let mut chunk = [0; 64]; let mut checks = 0;
            let (cursor, count) = super::original_response_batch(super::LayoutOriginalResponseCursor::default(), result, &mut chunk, || { checks += 1; checks > 3 }).unwrap();
            assert_eq!(count, 3);
            assert_eq!(&chunk[..count], &wire[..count]);
            let (next, copied) = super::original_response_batch(cursor, result, &mut chunk, || false).unwrap();
            assert!(copied > 0);
            assert_eq!(&chunk[..copied], &wire[count..count + copied]);
            assert!(next.phase <= 3);
        }
        let mut values = [0; 32];
        values[..6].copy_from_slice(&[0, 9, 10, 99, 100, 255]);
        let mut wire = [0; 192];
        let length = super::encode_original_result(Some(ArtifactOriginalQueryResult::Available(values)), &mut wire);
        let decoded: serde_json::Value = serde_json::from_slice(&wire[..length]).unwrap();
        assert_eq!(decoded["blake3"], serde_json::json!(values));
        for value in 0..=u8::MAX {
            let result = Some(ArtifactOriginalQueryResult::Available([value; 32]));
            let mut cursor = super::LayoutOriginalResponseCursor::default();
            let mut bytes = Vec::new();
            while let Some(byte) = cursor.next(result) { bytes.push(byte); }
            assert!(bytes.len() <= 192);
            let decoded: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(decoded["blake3"], serde_json::to_value([value; 32]).unwrap());
        }
    }

}

#[cfg(test)]
mod candidate_identity_tests {
    use super::body_identity_valid;
    #[test]
    fn candidate_identity_requires_only_its_real_descriptor() {
        assert!(body_identity_valid(Some("doc"), None, false));
        assert!(body_identity_valid(Some("doc"), Some("link"), true));
        assert!(!body_identity_valid(Some("doc"), None, true));
        assert!(!body_identity_valid(Some(""), None, false));
        assert!(!body_identity_valid(Some(&"x".repeat(257)), None, false));
    }
}
