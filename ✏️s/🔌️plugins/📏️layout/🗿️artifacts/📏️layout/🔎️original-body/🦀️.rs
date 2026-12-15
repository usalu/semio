//! 🔎️ The typed Layout candidate retains its original pair and structured refusal through envelope admission.
extern crate semio_os_kernel as store;
use semio_framework_dsl_record::receiving::OwnedSlot;
use semio_framework_job::OriginalSourceBinding;
use semio_framework_value::{NativeDecodeControl, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use store::os_store::codec_registry::native_snapshot::{OriginalOwnedPairJob, OriginalPairIdentity, OriginalArtifactPairFailure};
use store::os_store::{PersistedDocumentHydrationIdentity, RetainedPersistedDocumentHydration};
use store::os_store::document_store_owners::DocumentStoreOwners;
use store::os_vcs::io::binary::genesis::AdmittedArtifactGenesis;
use store::os_spr::history::HistoryLog;
use store::os_spr::ActorId;

type Pair = (AdmittedArtifactGenesis<LayoutSnapshot>, HistoryLog);
type Hydration = RetainedPersistedDocumentHydration<LayoutSnapshot, LayoutMutation>;

/// 🧭️ A retained typed candidate cannot skip its pair, identity or hydration admission stages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutOriginalBodyPhase { Pair, Identity, Take, ClosePair, Genesis, Envelope, Hydrating, Failed }

/// 🔐️ The body keeps exact source ownership and every original pair refusal until paid retirement.
pub struct LayoutOriginalBody {
    source: OriginalSourceBinding,
    phase: LayoutOriginalBodyPhase,
    pair: OriginalOwnedPairJob<LayoutSnapshot>,
    document: OwnedSlot<String>,
    link: OwnedSlot<String>,
    genesis: OwnedSlot<Pair>,
    failure: OwnedSlot<OriginalArtifactPairFailure>,
    hydration: Option<Hydration>,
}
fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn fits(grant: RetainedCloneGrant, demand: RetirementDemand) -> bool { semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) }
impl LayoutOriginalBody {
    /// 🎟️ Moves pre-admitted original owners into one paid typed job header.
    pub fn admit(source: OriginalSourceBinding, pair: &mut Option<OriginalOwnedPairJob<LayoutSnapshot>>, document: &mut Option<String>, link: &mut Option<String>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        let result = (|| {
            if output.is_some() || pair.is_none() || document.as_ref().is_none_or(|value| value.is_empty() || value.len() > 256) || link.as_ref().is_none_or(|value| value.is_empty() || value.len() > 256) { return Err(invalid("original Layout body admission differs from its owned inputs")); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() };
            if !fits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(Default::default()); }
            if !effect.performed(1)? { return Err(invalid("original Layout body admission exceeded work")); }
            let mut document_slot = OwnedSlot::default(); *document_slot.value = document.take();
            let mut link_slot = OwnedSlot::default(); *link_slot.value = link.take();
            *output = Some(Self { source, phase: LayoutOriginalBodyPhase::Pair, pair: pair.take().unwrap(), document: document_slot, link: link_slot, genesis: Default::default(), failure: Default::default(), hydration: None });
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    }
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
            if matches!(self.phase, LayoutOriginalBodyPhase::Envelope | LayoutOriginalBodyPhase::Hydrating) { return Ok(Default::default()); }
            let reserve = std::mem::size_of::<Option<OriginalArtifactPairFailure>>();
            let grant = effect.grant();
            if grant.maximum_copy_bytes < reserve || effect.maximum_work_units() < 2 { return Ok(Default::default()); }
            let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - reserve, ..grant };
            let maximum = effect.maximum_work_units() - 1;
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
                    if !effect.performed(1)? { return Err(invalid("original Layout refusal capture exceeded work")); }
                    progress.copied_items = progress.copied_items.checked_add(1).ok_or_else(|| invalid("original Layout refusal item overflow"))?;
                    progress.copied_bytes = progress.copied_bytes.checked_add(reserve).ok_or_else(|| invalid("original Layout refusal extent overflow"))?;
                    *self.failure.value = Some(error);
                    self.phase = LayoutOriginalBodyPhase::Failed;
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
    /// 🌱️ Admits the actual history and genesis into the existing paid original envelope fold.
    pub fn admit_envelope(&mut self, source: OriginalSourceBinding, native: &NativeDecodeControl<'_>, expected: &mut Option<PersistedDocumentHydrationIdentity>, owner: &mut Option<store::os_store::OwnerRef>, schema: &mut Option<String>, owners: &mut Option<DocumentStoreOwners<LayoutSnapshot, LayoutMutation>>, actor: &mut Option<ActorId>, operation: semio_framework_job::OperationId, generation: semio_framework_job::Generation, expires_at_us: u64, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        if let Err(error) = self.validate(source, native, effect) { return RetainedWorkOutcome { result: Err(error), work: effect.performed_work() }; }
        if self.phase != LayoutOriginalBodyPhase::Envelope || expected.as_ref().is_none_or(|identity| Some(identity.id.as_str()) != self.document.value.as_deref()) || schema.as_deref() != Some("layout.layout") || owner.is_some() { return RetainedWorkOutcome { result: Err(invalid("original Layout envelope identity differs")), work: effect.performed_work() }; }
        let turn = Hydration::admit_original_envelope(&mut self.genesis.value, expected, owner, schema, owners, actor, operation, generation, expires_at_us, &mut self.hydration, effect);
        if turn.result.is_ok() && self.hydration.is_some() { self.phase = LayoutOriginalBodyPhase::Hydrating; }
        turn
    }
    /// 📥️ The admitted hydration is driven by the same original actor Source and owns its full replay refusal.
    pub fn hydration_mut(&mut self, source: OriginalSourceBinding) -> Result<&mut Hydration, ValueError> {
        if source != self.source || self.phase != LayoutOriginalBodyPhase::Hydrating { return Err(invalid("original Layout hydration changed its source")); }
        self.hydration.as_mut().ok_or_else(|| invalid("original Layout hydration is absent"))
    }
}

#[path = "edge-expected.rs"] mod edge_expected;
#[path = "edge-factory.rs"] mod edge_factory;
#[path = "edge-job.rs"] mod edge_job;
#[path = "pair-admission.rs"] mod pair_admission;
#[path = "query-factory.rs"] mod query_factory;
#[path = "replay-admission.rs"] mod replay_admission;
