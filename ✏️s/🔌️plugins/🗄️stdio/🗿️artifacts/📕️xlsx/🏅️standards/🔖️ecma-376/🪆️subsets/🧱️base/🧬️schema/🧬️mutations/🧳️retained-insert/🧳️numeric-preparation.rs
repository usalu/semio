//! 🧳️ Source-bound paid numeric decision from a Store snapshot and authored insertion.
use super::{ScalarAddressBinding, ScalarDiffBacking, ScalarDiffInputs, ScalarInsertSelection, ScalarNumericClose, ScalarNumericDecision, ScalarNumericDecisionReturn, ScalarNumericMutationSource, ScalarNumericStage, ScalarOriginalInputs, ScalarVacancyProgress, ScalarVacancyProof, ScalarUnanchorProof, ScalarUnanchorProgress, StoreWorksheetLocation, StoreWorksheetRevisionController, StoreWorksheetRevisionStage, xlsx_inferences::cell_address::{XlsxCellVacancyAddress, XlsxWorksheetAddress, array_groups::OverlapStorage}, xlsx_model::{diff::XlsxDiff, snapshot::{XlsxCellValue, XlsxSnapshot}, vocabulary::rectangle_overlap::growth::OverlapGrowth}};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalEffectReply, OriginalEffectReplyComplete, RetainedCloneClose, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Selection, LocationBirth, Location, RevisionBirth, Revision, ProofBirth, Proof, GrowthBirth, Growth, UnanchorBirth, Unanchor, Binding, Path, Stage, DecisionBirth, Decision, Complete }

/// 📦️ Returned owners must be closed through their native retirement paths.
pub struct ScalarPreparationCustody {
    pub location: Option<StoreWorksheetLocation>,
    pub revision: Option<StoreWorksheetRevisionController>,
    pub proof: Option<ScalarVacancyProof>,
    pub unanchor: Option<ScalarUnanchorProof>,
    pub growth: Option<OverlapGrowth>,
    pub path: Option<String>,
    pub stage: Option<ScalarNumericStage>,
    pub decision: Option<ScalarNumericDecision>,
}

/// 🔗 Exact original worksheet, mutation address and insertion from the Store-admitted diff.
pub struct ScalarNumericInverseSources<'snapshot, 'mutation, 'diff> {
    pub root: RetainedCloneRef<'snapshot, XmlNode>,
    pub address: RetainedCloneRef<'mutation, XlsxCellVacancyAddress>,
    pub inserted: RetainedCloneRef<'diff, XmlNode>,
    pub binding: ScalarAddressBinding,
    pub progress: RetainedCloneProgress,
}

/// 🧳️ Drives a complete numeric decision from the same issued mutation and Store snapshot.
pub struct ScalarNumericPreparation {
    mutation: (u64, usize, usize, usize),
    snapshot: (u64, usize, usize, usize),
    phase: Phase,
    selection: Option<ScalarInsertSelection>,
    binding: Option<ScalarAddressBinding>,
    request: Option<OverlapStorage>,
    custody: Option<ScalarPreparationCustody>,
    returned: Option<ScalarNumericDecisionReturn>,
    numeric_close: Option<ScalarNumericClose>,
    diff_close: RetainedCloneClose,
    closing: bool,
}

impl ScalarNumericPreparation {
    /// 📏️ Quotes the fixed, empty preparation and original source identities.
    pub fn receive_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<ScalarPreparationCustody>(), depth: 1, ..Default::default() } }

    /// 📥️ Binds exactly the Store snapshot and authored mutation before reading either payload.
    pub fn receive<M: ScalarNumericMutationSource>(mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("numeric preparation slot occupied")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("numeric preparation receive exceeded Work")); }
        *output = Some(Self { mutation: mutation.reference_identity(), snapshot: snapshot.reference_identity(), phase: Phase::Selection, selection: None, binding: None, request: None, custody: Some(ScalarPreparationCustody { location: None, revision: None, proof: None, unanchor: None, growth: None, path: None, stage: None, decision: None }), returned: None, numeric_close: None, diff_close: RetainedCloneClose::default(), closing: false });
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// ✅️ Reports publication into the caller's still-resident original output slot.
    pub fn published(&self, output: &Option<XlsxDiff>) -> bool {
        self.phase == Phase::Complete && self.custody.as_ref().and_then(|state| state.decision.as_ref()).is_some_and(|decision| decision.published_matches(output))
    }

    fn check<M: ScalarNumericMutationSource>(&self, mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>) -> Result<(), ValueError> {
        if self.custody.is_none() || self.mutation != mutation.reference_identity() || self.snapshot != snapshot.reference_identity() { return Err(ValueError::invariant("numeric preparation original source changed")); }
        Ok(())
    }

    fn fields<'a, M: ScalarNumericMutationSource>(&self, source: RetainedCloneRef<'a, M>) -> Result<(RetainedCloneRef<'a, XlsxCellVacancyAddress>, RetainedCloneRef<'a, XlsxCellValue>, RetainedCloneRef<'a, Option<XmlNode>>, RetainedCloneRef<'a, XlsxWorksheetAddress>), ValueError> {
        let selection = self.selection.as_ref().ok_or_else(|| ValueError::invariant("numeric preparation selection absent"))?;
        if source.get().scalar_numeric_fields().is_none() { return Err(ValueError::invariant("numeric preparation mutation changed")); }
        let address = source.project(0, |v| v.scalar_numeric_fields().expect("checked numeric insertion").0);
        let value = source.project(1, |v| v.scalar_numeric_fields().expect("checked numeric insertion").1);
        let node = source.project(2, |v| v.scalar_numeric_fields().expect("checked numeric insertion").2);
        if !selection.matches(source, address, value, node) { return Err(ValueError::invariant("numeric preparation projection changed")); }
        let worksheet = address.project(3, |v| &v.worksheet);
        Ok((address, value, node, worksheet))
    }

    fn root<'a>(&self, snapshot: RetainedCloneRef<'a, XlsxSnapshot>, worksheet: RetainedCloneRef<'_, XlsxWorksheetAddress>) -> Result<RetainedCloneRef<'a, XmlNode>, ValueError> {
        let location = self.custody.as_ref().and_then(|state| state.location.as_ref()).ok_or_else(|| ValueError::invariant("numeric preparation worksheet location absent"))?;
        location.project_root(snapshot, worksheet, full_grant(), u64::MAX).result?.map(|(root, _)| root).ok_or_else(|| ValueError::invariant("numeric preparation root projection unavailable"))
    }

    /// 📏️ Quotes source reborrows and exactly one resident preparation child action.
    pub fn next_demand<M: ScalarNumericMutationSource>(&self, mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, output: &Option<XlsxDiff>) -> Result<(RetirementDemand, u64), ValueError> {
        self.check(mutation, snapshot)?;
        if self.closing { return Err(ValueError::invariant("numeric preparation is closing")); }
        if self.phase == Phase::Complete { return if self.published(output) { Ok((RetirementDemand::default(), 0)) } else { Err(ValueError::invariant("numeric preparation published output changed")) }; }
        if self.phase == Phase::Selection { let mut demand = ScalarInsertSelection::receive_demand(); demand.copy_bytes += size_of::<Phase>(); return Ok((demand, 33)); }
        let (address, value, _, worksheet) = self.fields(mutation)?;
        let state = self.custody.as_ref().expect("checked preparation");
        let (child, work) = match self.phase {
            Phase::LocationBirth => (StoreWorksheetLocation::birth_demand(), 1),
            Phase::Location => (StoreWorksheetLocation::advance_demand(), StoreWorksheetLocation::ADVANCE_WORK),
            Phase::RevisionBirth => (StoreWorksheetRevisionController::birth_demand(), 1),
            Phase::Revision => state.revision.as_ref().ok_or_else(fault)?.demand(32)?,
            Phase::ProofBirth => (fixed(size_of::<Option<ScalarVacancyProof>>()), 8),
            Phase::Proof => (fixed(size_of::<ScalarVacancyProof>() + 128 * 512), 128),
            Phase::GrowthBirth => (fixed(size_of::<Option<OverlapGrowth>>()), 1),
            Phase::Growth => (state.proof.as_ref().ok_or_else(fault)?.growth_demand(state.growth.as_ref().ok_or_else(fault)?)?, 1),
            Phase::UnanchorBirth => (ScalarUnanchorProof::custody_demand(), 64),
            Phase::Unanchor => state.unanchor.as_ref().ok_or_else(fault)?.next_demand(128)?,
            Phase::Binding => (ScalarAddressBinding::receive_demand(), ScalarAddressBinding::receive_work()),
            Phase::Path => match &state.path {
                None => (RetirementDemand { capacity_bytes: address.get().worksheet.part_path.len(), ..fixed(size_of::<Option<String>>()) }, 1),
                Some(path) => {
                    let source = &address.get().worksheet.part_path;
                    let ch = source.get(path.len()..).and_then(|remaining| remaining.chars().next()).ok_or_else(fault)?;
                    (fixed(size_of::<String>() + ch.len_utf8()), 1)
                }
            },
            Phase::Stage => (ScalarNumericStage::receive_demand(), 8),
            Phase::DecisionBirth => (ScalarInsertSelection::decision_demand(), 16),
            Phase::Decision => {
                let root = self.root(snapshot, worksheet)?;
                state.decision.as_ref().ok_or_else(fault)?.next_demand(state.proof.as_ref().ok_or_else(fault)?, root, address, value, output)?
            }
            Phase::Selection | Phase::Complete => unreachable!(),
        };
        let mut demand = child;
        demand.copy_bytes = demand.copy_bytes.checked_add(reference_copy()).ok_or_else(fault)?;
        demand.depth = demand.depth.max(1);
        Ok((demand, work.checked_add(33).ok_or_else(fault)?))
    }

    /// ⏭️ Advances the original location, revision, vacancy, authored staging, or sparse decision.
    pub fn advance<M: ScalarNumericMutationSource>(&mut self, mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, output: &mut Option<XlsxDiff>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let before = effect.performed_work();
        let mut overhead = 0usize;
        let result = (|| {
            let (demand, work) = self.next_demand(mutation, snapshot, output)?;
            if self.phase == Phase::Complete { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if self.phase == Phase::Selection {
                if !effect.performed(1)? { return Err(ValueError::invariant("numeric preparation selection metadata exceeded Work")); }
                overhead = size_of::<Phase>();
                let step = ScalarInsertSelection::receive(mutation, &mut self.selection, effect)?;
                if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::LocationBirth; }
                let mut receipt = step.progress(); receipt.copied_bytes += size_of::<Phase>();
                return Ok(RetainedCloneStep::Progress(receipt));
            }
            if !effect.performed(33)? { return Err(ValueError::invariant("numeric preparation projection exceeded Work")); }
            overhead = reference_copy();
            let (address, value, node, worksheet) = self.fields(mutation)?;
            let root = if matches!(self.phase, Phase::ProofBirth | Phase::Proof | Phase::GrowthBirth | Phase::Growth | Phase::UnanchorBirth | Phase::Unanchor | Phase::Binding | Phase::Path | Phase::Stage | Phase::DecisionBirth | Phase::Decision) { Some(self.root(snapshot, worksheet)?) } else { None };
            let state = self.custody.as_mut().expect("checked preparation");
            let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: reference_copy(), ..Default::default() };
            let child = match self.phase {
                Phase::LocationBirth => {
                    let turn = StoreWorksheetLocation::receive(snapshot, worksheet, &mut state.location, effect).result?;
                    if turn.is_some() { self.phase = Phase::Location; }
                    turn.unwrap_or_default()
                }
                Phase::Location => {
                    let location = state.location.as_mut().ok_or_else(fault)?;
                    let turn = location.advance(snapshot, worksheet, effect).result?;
                    if location.is_complete() {
                        if location.sheet_data_index().is_none() { return Err(ValueError::invariant("numeric worksheet location refused").with_retained_progress(turn.unwrap_or_default())); }
                        self.phase = Phase::RevisionBirth;
                    }
                    turn.unwrap_or_default()
                }
                Phase::RevisionBirth => {
                    let turn = StoreWorksheetRevisionController::receive(snapshot, worksheet, &mut state.revision, effect).result?;
                    if turn.is_some() { self.phase = Phase::Revision; }
                    turn.unwrap_or_default()
                }
                Phase::Revision => {
                    let revision = state.revision.as_mut().ok_or_else(fault)?;
                    let turn = revision.advance(state.location.as_ref().ok_or_else(fault)?, snapshot, worksheet, 32, effect).result?;
                    if revision.stage() == StoreWorksheetRevisionStage::Complete {
                        if revision.result() != Some(true) { return Err(ValueError::invariant("numeric worksheet revision refused").with_retained_progress(turn.progress)); }
                        self.phase = Phase::ProofBirth;
                    }
                    turn.progress
                }
                Phase::ProofBirth => {
                    if !effect.performed(8)? { return Err(fault()); }
                    let source = root.ok_or_else(fault)?;
                    let address = address.get();
                    state.proof = Some(ScalarVacancyProof::new(source, address.row, address.column).map_err(|error| ValueError::invariant(error).with_retained_progress(progress(fixed(size_of::<Option<ScalarVacancyProof>>()))))?);
                    self.phase = Phase::Proof;
                    progress(fixed(size_of::<Option<ScalarVacancyProof>>()))
                }
                Phase::Proof => {
                    let (used, status) = match state.proof.as_mut().ok_or_else(fault)?.advance(root.ok_or_else(fault)?, 128) {
                        Ok(turn) => turn,
                        Err(error) => { let _ = effect.performed(128)?; return Err(ValueError::invariant(error).with_retained_progress(progress(fixed(size_of::<ScalarVacancyProof>() + 128 * 512)))); }
                    };
                    if used > 128 || !effect.performed(used as u64)? { return Err(ValueError::invariant("numeric vacancy exceeded Work")); }
                    match status {
                        ScalarVacancyProgress::NeedStorage(request) => { self.request = Some(request); self.phase = Phase::GrowthBirth; }
                        ScalarVacancyProgress::Complete(_) => self.phase = if address.get().placement.as_ref().is_some_and(|p| p.unanchor_next) { Phase::UnanchorBirth } else { Phase::Binding },
                        ScalarVacancyProgress::Progress => {}
                    }
                    progress(fixed(size_of::<ScalarVacancyProof>() + used * 512))
                }
                Phase::GrowthBirth => {
                    if !effect.performed(1)? { return Err(fault()); }
                    state.growth = Some(state.proof.as_ref().ok_or_else(fault)?.select_growth(self.request.ok_or_else(fault)?).map_err(|error| error.with_retained_progress(progress(fixed(size_of::<Option<OverlapGrowth>>() ))))?);
                    self.request = None; self.phase = Phase::Growth;
                    progress(fixed(size_of::<Option<OverlapGrowth>>()))
                }
                Phase::Growth => {
                    let growth = state.growth.as_mut().ok_or_else(fault)?;
                    let turn = state.proof.as_mut().ok_or_else(fault)?.advance_growth(growth, effect).result?;
                    if growth.is_complete() { self.phase = Phase::Proof; state.growth = None; }
                    turn.progress()
                }
                Phase::UnanchorBirth => {
                    let step = ScalarUnanchorProof::receive(state.proof.as_ref().ok_or_else(fault)?, root.ok_or_else(fault)?, address, &mut state.unanchor, effect)?;
                    if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::Unanchor; }
                    step.progress()
                }
                Phase::Unanchor => {
                    let turn = state.unanchor.as_mut().ok_or_else(fault)?.advance(state.proof.as_ref().ok_or_else(fault)?, root.ok_or_else(fault)?, address, 128, effect).result?;
                    match turn { ScalarUnanchorProgress::Progress(progress) => progress, ScalarUnanchorProgress::NeedWork(_) => return Err(fault()), ScalarUnanchorProgress::Ready(progress, _) => { self.phase = Phase::Binding; progress } }
                }
                Phase::Binding => {
                    let proof = state.proof.as_ref().ok_or_else(fault)?; let source = root.ok_or_else(fault)?;
                    let step = if let Some(unanchor) = state.unanchor.as_ref() { ScalarAddressBinding::receive_with_unanchor(proof, unanchor, source, address, &mut self.binding, effect)? } else { ScalarAddressBinding::receive(proof, source, address, &mut self.binding, effect)? };
                    if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::Path; }
                    step.progress()
                }
                    Phase::Path => {
                    if !effect.performed(1)? { return Err(fault()); }
                    let source = &address.get().worksheet.part_path;
                    if let Some(path) = state.path.as_mut() {
                        let ch = source.get(path.len()..).and_then(|rest| rest.chars().next()).ok_or_else(fault)?;
                        path.push(ch);
                        if path.len() == source.len() { self.phase = Phase::Stage; }
                        progress(fixed(size_of::<String>() + ch.len_utf8()))
                    } else {
                        if effect.actual().is_some() { return Err(ValueError::invariant("numeric path allocation marker occupied")); }
                        *effect.actual() = Some(0);
                        let mut path = String::new();
                        path.try_reserve_exact(source.len()).map_err(|_| ValueError::invariant("numeric path allocation failed").with_retained_progress(progress(fixed(size_of::<Option<String>>()))))?;
                        let capacity = path.capacity(); *effect.actual() = Some(capacity); state.path = Some(path);
                        if capacity < source.len() || capacity > effect.grant().maximum_capacity_bytes { return Err(ValueError::invariant("numeric path allocation exceeded grant").with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<String>>(), retained_capacity_bytes: capacity, ..Default::default() })); }
                        if source.is_empty() { self.phase = Phase::Stage; }
                        RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<String>>(), retained_capacity_bytes: capacity, ..Default::default() }
                    }
                }
                Phase::Stage => {
                    let step = ScalarNumericStage::receive(self.binding.ok_or_else(fault)?, root.ok_or_else(fault)?, address, value, &mut state.stage, effect)?;
                    if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::DecisionBirth; }
                    step.progress()
                }
                Phase::DecisionBirth => {
                    let inputs = ScalarOriginalInputs { address, value, node, receipt: Default::default() };
                    let step = self.selection.as_ref().ok_or_else(fault)?.start_decision(mutation, &inputs, state.proof.as_ref().ok_or_else(fault)?, self.binding.ok_or_else(fault)?, root.ok_or_else(fault)?, &mut state.stage, &mut state.path, &mut state.decision, effect)?;
                    if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::Decision; }
                    step.progress()
                }
                Phase::Decision => {
                    let step = state.decision.as_mut().ok_or_else(fault)?.advance(state.proof.as_ref().ok_or_else(fault)?, root.ok_or_else(fault)?, address, value, output, effect)?;
                    if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::Complete; }
                    step.progress()
                }
                Phase::Selection | Phase::Complete => unreachable!(),
            };
            receipt.copied_bytes = receipt.copied_bytes.checked_add(child.copied_bytes).ok_or_else(fault)?;
            receipt.retained_capacity_bytes = child.retained_capacity_bytes;
            receipt.released_bytes = child.released_bytes;
            Ok(if self.phase == Phase::Complete { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })();
        let result = result.map_err(|error| { let mut recorded = error.retained_progress(); recorded.copied_bytes = recorded.copied_bytes.saturating_add(overhead); if overhead != 0 { recorded.copied_items = recorded.copied_items.max(1); } error.with_retained_progress(recorded) });
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes reissuing the exact worksheet, typed address and published insertion for inverse work.
    pub fn inverse_projection_quote() -> Result<(RetirementDemand, u64), ValueError> {
        let root = StoreWorksheetLocation::root_demand();
        let added = ScalarNumericDecision::inserted_projection_demand();
        let record = size_of::<Option<ScalarNumericInverseSources<'static, 'static, 'static>>>();
        let copy = reference_copy().checked_add(root.copy_bytes)
            .and_then(|copy| copy.checked_add(added.copy_bytes))
            .and_then(|copy| copy.checked_add(record)).ok_or_else(fault)?;
        let work = RetainedCloneRef::<XlsxSnapshot>::projection_work_demand(1)?
            .checked_add(ScalarNumericDecision::inserted_projection_work()?)
            .and_then(|work| work.checked_add(33)).ok_or_else(fault)?;
        Ok((RetirementDemand { copy_bytes: copy, depth: root.depth.max(added.depth).max(1), ..Default::default() }, work))
    }

    /// ↩️ Reborrows the original vacancy only while the admitted numeric decision still owns it.
    pub fn inverse_vacancy(&self) -> Result<&ScalarVacancyProof, ValueError> {
        if self.closing || self.phase != Phase::Complete {
            return Err(fault());
        }
        self.custody.as_ref().and_then(|state| state.proof.as_ref()).ok_or_else(fault)
    }

    /// 🌳 Issues the exact published cell or row through the Store's typed inverse diff.
    pub fn inverse_sources<'snapshot, 'mutation, 'diff, M: ScalarNumericMutationSource>(
        &self, mutation: RetainedCloneRef<'mutation, M>, snapshot: RetainedCloneRef<'snapshot, XlsxSnapshot>,
        diff: RetainedCloneRef<'diff, XlsxDiff>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<ScalarNumericInverseSources<'snapshot, 'mutation, 'diff>>> {
        let before = effect.performed_work();
        let mut recorded = RetainedCloneProgress::default();
        let result = (|| {
            let (demand, total_work) = Self::inverse_projection_quote()?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < total_work {
                return Ok(None);
            }
            if !effect.performed(33)? {
                return Ok(None);
            }
            self.check(mutation, snapshot)?;
            let vacancy = self.inverse_vacancy()?;
            let (address, _, _, worksheet) = self.fields(mutation)?;
            recorded.copied_bytes = reference_copy();
            let state = self.custody.as_ref().ok_or_else(fault)?;
            let location = state.location.as_ref().ok_or_else(fault)?;
            let root_work = RetainedCloneRef::<XlsxSnapshot>::projection_work_demand(1)?;
            if !effect.performed(root_work)? {
                return Err(fault());
            }
            let root = location.project_root(snapshot, worksheet, effect.grant(), root_work);
            if root.work != u128::from(root_work) {
                return Err(root.result.err().unwrap_or_else(fault));
            }
            let (root, root_progress) = root.result?.ok_or_else(fault)?;
            recorded = recorded.checked_add(root_progress)?;
            let insertion_work = ScalarNumericDecision::inserted_projection_work()?;
            if !effect.performed(insertion_work)? {
                return Err(fault());
            }
            let insertion = state.decision.as_ref().ok_or_else(fault)?
                .project_inserted(vacancy, root, address, diff, effect.grant(), insertion_work);
            if insertion.work != u128::from(insertion_work) {
                return Err(insertion.result.err().unwrap_or_else(fault));
            }
            let (inserted, inserted_progress) = insertion.result?.ok_or_else(fault)?;
            recorded = recorded.checked_add(inserted_progress)?;
            let binding = self.binding.ok_or_else(fault)?;
            if binding.site(root, address) != Some(vacancy.verified_site(root).map_err(ValueError::invariant)?) { return Err(fault()); }
            recorded.copied_bytes = demand.copy_bytes;
            Ok(Some(ScalarNumericInverseSources{root,address,inserted,binding,progress:recorded}))
        })();
        RetainedWorkOutcome {
            result: result.map_err(|error| {
                let progress=recorded.saturating_add(error.retained_progress());
                error.with_retained_progress(progress)
            }),
            work: effect.performed_work() - before,
        }
    }

    /// 📏️ Quotes returning all remaining actual child custody without dropping it.
    pub fn return_demand() -> RetirementDemand { fixed(2 * size_of::<Option<ScalarPreparationCustody>>()) }
    /// 📤️ Transfers all held owners for separately paid cancellation and controlled retirement.
    pub fn take_custody(&mut self, output: &mut Option<ScalarPreparationCustody>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || self.custody.is_none() || self.closing { return Err(fault()); }
        let demand = Self::return_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(fault()); }
        *output = self.custody.take();
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }
}

impl Drop for ScalarNumericPreparation { fn drop(&mut self) { assert!(std::thread::panicking() || self.custody.is_none() && self.returned.is_none() && self.numeric_close.is_none() && self.diff_close.is_empty(), "numeric preparation requires custody return"); } }
fn fault() -> ValueError { ValueError::invariant("numeric preparation state changed") }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn reference_copy() -> usize { 4 * (size_of::<RetainedCloneRef<'_, XlsxCellVacancyAddress>>() + size_of::<RetainedCloneRef<'_, XlsxCellValue>>() + size_of::<RetainedCloneRef<'_, Option<XmlNode>>>() + size_of::<RetainedCloneRef<'_, XlsxWorksheetAddress>>() + size_of::<RetainedCloneRef<'_, XmlNode>>()) + size_of::<Phase>() + size_of::<Option<OverlapStorage>>() + size_of::<Option<OverlapGrowth>>() }
fn full_grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX } }

#[path = "🧳️numeric-preparation-close.rs"]
mod close;
