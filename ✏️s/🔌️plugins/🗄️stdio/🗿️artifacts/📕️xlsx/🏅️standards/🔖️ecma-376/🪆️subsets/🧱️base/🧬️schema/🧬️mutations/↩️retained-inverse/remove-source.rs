//! 🪢 Store-issued source, revision and structural proof for numeric removal.

use super::{NumericRemoveMutationSource, NumericRemoveProof, NumericRemoveStatus, NumericRemovalDecisionSources, StoreCellSource};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Location, Locate, Proof, Inspect, Ready, Refused, Closed }

/// 🚦 Bounded source selection and conservative semantic refusal.
pub enum StoreNumericRemovalStep { Progress(RetainedCloneProgress), NeedWork(RetainedCloneProgress, usize), Ready(RetainedCloneProgress), Refused(RetainedCloneProgress) }

/// 🪢 Owns the authenticated Store snapshot, cell location and numeric removal proof.
pub struct StoreNumericRemovalSource {
    mutation: (u64, usize, usize, usize), snapshot: (u64, usize, usize, usize), issuer: OriginalSourceTurnIssuerIdentity,
    phase: Phase, location: Option<StoreCellSource>, proof: Option<NumericRemoveProof>, closing: bool, proof_closing: bool,
}

impl StoreNumericRemovalSource {
    /// 📏 Quotes fixed owner birth and later return.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Captures the exact original Store mutation, snapshot and issuing turn.
    pub fn receive<M: NumericRemoveMutationSource>(mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(fault()); }
        let demand = Self::receive_demand();
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        let mark = progress(demand);
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| fault().with_retained_progress(mark))?;
        *output = Some(Self { mutation: mutation.reference_identity(), snapshot: snapshot.reference_identity(), issuer, phase: Phase::Location, location: None, proof: None, closing: false, proof_closing: false });
        Ok(RetainedCloneStep::Complete(mark))
    }

    /// 📏 Quotes issuing the original address, and root and cell when their location is known.
    pub fn projection_demand<M>(with_nodes: bool) -> Result<(RetirementDemand, u64), ValueError> {
        let mut demand = RetainedCloneRef::<M>::projection_demand::<XlsxCellAddress>();
        let mut work = RetainedCloneRef::<M>::projection_work_demand(1)?;
        if with_nodes {
            demand = add(demand, StoreCellSource::root_demand())?; demand = add(demand, StoreCellSource::node_demand())?;
            work = work.checked_add(StoreCellSource::root_work()?).and_then(|n| n.checked_add(StoreCellSource::node_work().ok()?)).ok_or_else(fault)?;
        }
        Ok((demand, work))
    }

    /// 📏 Quotes one bounded source-selection or structural-proof action.
    pub fn demand<M>(&self, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Err(fault()); }
        let with_nodes = matches!(self.phase, Phase::Proof | Phase::Inspect);
        let (projection, work) = Self::projection_demand::<M>(with_nodes)?;
        let (child, child_work) = match self.phase {
            Phase::Location => (StoreCellSource::receive_demand(), 1),
            Phase::Locate => (StoreCellSource::advance_demand(maximum.saturating_sub(2).min(128))?, u64::try_from(maximum.min(130)).map_err(|_| fault())?),
            Phase::Proof => (NumericRemoveProof::receive_demand(), 32),
            Phase::Inspect => self.proof.as_ref().ok_or_else(fault)?.next_demand(maximum)?,
            Phase::Ready | Phase::Refused | Phase::Closed => return Err(fault()),
        };
        let demand = add(add(projection, child)?, fixed(size_of::<Phase>()))?;
        Ok((demand, work.checked_add(child_work).and_then(|n| n.checked_add(1)).ok_or_else(fault)?))
    }

    /// ⏭ Performs one paid selection, exact revision or numeric structural-proof turn.
    pub fn advance<M: NumericRemoveMutationSource>(&mut self, mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<StoreNumericRemovalStep> {
        run(effect, |effect| {
            self.check(mutation, snapshot, effect)?;
            let (demand, work) = self.demand::<M>(maximum)?;
            if !admits(effect, demand, work)? || !effect.performed(1)? { return Ok(StoreNumericRemovalStep::Progress(Default::default())); }
            let base = progress(fixed(size_of::<Phase>()));
            let (address, mut mark) = project_address(mutation, effect).map_err(|error| combine(error, base))?;
            mark = base.checked_add(mark)?;
            let result = (|| -> Result<StoreNumericRemovalStep, ValueError> {
                match self.phase {
                    Phase::Location => {
                        let step = StoreCellSource::receive(snapshot, address, &mut self.location, effect)?;
                        if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::Locate; }
                        Ok(StoreNumericRemovalStep::Progress(step.progress()))
                    }
                    Phase::Locate => {
                        use semio_s_artifact_stdio_xlsx_base_retained_inverse::StoreCellSourceStatus as S;
                        let turn = self.location.as_mut().ok_or_else(fault)?.advance(snapshot, address, maximum, effect).result?;
                        Ok(match turn.status {
                            S::Progress => StoreNumericRemovalStep::Progress(turn.progress), S::NeedWork(n) => StoreNumericRemovalStep::NeedWork(turn.progress, n),
                            S::Accepted => { self.phase = Phase::Proof; StoreNumericRemovalStep::Progress(turn.progress) },
                            S::Stale | S::UnsupportedSharedString | S::UnsupportedDepth => { self.phase = Phase::Refused; StoreNumericRemovalStep::Refused(turn.progress) }
                        })
                    }
                    Phase::Proof | Phase::Inspect => {
                        let (root, node, projections) = project_nodes(self.location.as_ref().ok_or_else(fault)?, snapshot, address, effect)?;
                        let child = (|| -> Result<StoreNumericRemovalStep, ValueError> { Ok(if self.phase == Phase::Proof {
                            let step = NumericRemoveProof::receive(mutation, self.location.as_ref().ok_or_else(fault)?, snapshot, address, root, node, &mut self.proof, effect)?;
                            if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::Inspect; }
                            StoreNumericRemovalStep::Progress(step.progress())
                        } else {
                            let turn = self.proof.as_mut().ok_or_else(fault)?.advance(mutation, address, root, node, maximum, effect).result?;
                            match turn.status {
                                NumericRemoveStatus::Progress => StoreNumericRemovalStep::Progress(turn.progress), NumericRemoveStatus::NeedWork(n) => StoreNumericRemovalStep::NeedWork(turn.progress, n),
                                NumericRemoveStatus::Ready => { self.phase = Phase::Ready; StoreNumericRemovalStep::Ready(turn.progress) },
                                NumericRemoveStatus::UnsupportedShape | NumericRemoveStatus::UnsupportedArray => { self.phase = Phase::Refused; StoreNumericRemovalStep::Refused(turn.progress) }
                            }
                        }) })().map_err(|error| combine(error, projections))?;
                        Ok(add_step(child, projections)?)
                    }
                    Phase::Ready | Phase::Refused | Phase::Closed => Err(fault()),
                }
            })().map_err(|error| combine(error, mark))?;
            add_step(result, mark)
        })
    }

    /// 🔒 Borrows the accepted proof only while this original Store source remains live.
    pub fn proof(&self) -> Option<&NumericRemoveProof> { (!self.closing && self.phase == Phase::Ready).then_some(self.proof.as_ref()).flatten() }

    /// 🌳 Reissues the exact original cell address, worksheet and node for the decision owner.
    pub fn project<'a, 'b, M: NumericRemoveMutationSource>(&self, mutation: RetainedCloneRef<'a, M>, snapshot: RetainedCloneRef<'b, XlsxSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(NumericRemovalDecisionSources<'a, 'a, 'b, M>, RetainedCloneProgress)>> {
        run(effect, |effect| {
            self.check(mutation, snapshot, effect)?;
            if self.phase != Phase::Ready { return Err(fault()); }
            let (demand, work) = Self::projection_demand::<M>(true)?;
            if !admits(effect, demand, work)? { return Ok(None); }
            let (address, a) = project_address(mutation, effect)?;
            let (root, node, b) = project_nodes(self.location.as_ref().ok_or_else(fault)?, snapshot, address, effect).map_err(|error| combine(error, a))?;
            Ok(Some((NumericRemovalDecisionSources { mutation, address, root, node }, a.checked_add(b)?)))
        })
    }

    /// 🛑 Seals the source before its children are returned under the original issuer.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing { return Err(fault()); }
        let demand = fixed(size_of::<bool>());
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        let mark = progress(demand);
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault().with_retained_progress(mark)); }
        self.closing = true; Ok(RetainedCloneStep::Complete(mark))
    }

    /// 📏 Quotes the current proof close, source return or final metadata retirement.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(proof) = self.proof.as_ref() {
            return if !self.proof_closing { add(NumericRemoveProof::receive_demand(), fixed(size_of::<bool>())) } else if proof.terminal_is_empty() { Ok(NumericRemoveProof::receive_demand()) } else { proof.close_demand() };
        }
        if self.location.is_some() { return Ok(StoreCellSource::receive_demand()); }
        Ok(fixed(size_of::<Self>()))
    }

    /// ♻ Returns one proof scratch allocation or child owner under the original issuer.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        run(effect, |effect| {
            if !self.closing { return Err(fault()); }
            if self.phase == Phase::Closed { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let demand = self.close_demand()?;
            if !admits(effect, demand, 1)? { return Ok(pending()); }
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
            if let Some(proof) = self.proof.as_mut() {
                if !self.proof_closing {
                    let step = proof.begin_close(effect)?;
                    let mut mark = step.progress();
                    if matches!(step, RetainedCloneStep::Complete(_)) { self.proof_closing = true; mark.copied_bytes += size_of::<bool>(); }
                    return Ok(RetainedCloneStep::Progress(mark));
                }
                if !proof.terminal_is_empty() { return proof.close(effect).result.map(|step| RetainedCloneStep::Progress(step.progress())); }
                return NumericRemoveProof::retire(&mut self.proof, effect).map(|step| RetainedCloneStep::Progress(step.progress()));
            }
            if self.location.is_some() { return StoreCellSource::retire(&mut self.location, effect).map(|step| RetainedCloneStep::Progress(step.progress())); }
            if !effect.performed(1)? { return Err(fault()); }
            self.phase = Phase::Closed; Ok(RetainedCloneStep::Complete(progress(demand)))
        })
    }

    /// ✅ Reports all child custody has been paid back.
    pub fn terminal_is_empty(&self) -> bool { self.phase == Phase::Closed }

    /// ♻ Returns the empty owner under its exact Store issuer.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(owner) = output.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let demand = Self::receive_demand();
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        if !owner.terminal_is_empty() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(owner.issuer) { return Err(fault().with_retained_progress(progress(demand))); }
        *output = None; Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    fn check<M>(&self, mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.closing || self.mutation != mutation.reference_identity() || self.snapshot != snapshot.reference_identity() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); } Ok(())
    }
}
impl Drop for StoreNumericRemovalSource { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "numeric removal source requires paid retirement"); } }
fn project_address<'a, M: NumericRemoveMutationSource>(mutation: RetainedCloneRef<'a, M>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(RetainedCloneRef<'a, XlsxCellAddress>, RetainedCloneProgress), ValueError> {
    let work = RetainedCloneRef::<M>::projection_work_demand(1)?;
    if !effect.performed(work)? { return Err(fault()); }
    let turn = mutation.project_paid(0, 1, work, effect.grant(), |source| RetainedWorkOutcome { result: Ok(source.remove_cell_fields().0), work: 1 });
    if turn.work != u128::from(work) { return Err(turn.result.err().unwrap_or_else(fault)); } turn.result?.ok_or_else(fault)
}
fn project_nodes<'a>(location: &StoreCellSource, snapshot: RetainedCloneRef<'a, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(RetainedCloneRef<'a, semio_s_artifact_stdio_xml::schema::snapshot::XmlNode>, RetainedCloneRef<'a, semio_s_artifact_stdio_xml::schema::snapshot::XmlNode>, RetainedCloneProgress), ValueError> {
    let work = StoreCellSource::root_work()?; if !effect.performed(work)? { return Err(fault()); }
    let root = location.project_root(snapshot, address, effect.grant(), work); if root.work != u128::from(work) { return Err(root.result.err().unwrap_or_else(fault)); }
    let (root, a) = root.result?.ok_or_else(fault)?;
    let work = StoreCellSource::node_work()?; if !effect.performed(work)? { return Err(fault().with_retained_progress(a)); }
    let node = location.project_node(snapshot, address, effect.grant(), work); if node.work != u128::from(work) { return Err(combine(node.result.err().unwrap_or_else(fault), a)); }
    let (node, b) = node.result.map_err(|error| combine(error, a))?.ok_or_else(|| fault().with_retained_progress(a))?;
    Ok((root, node, a.checked_add(b)?))
}
fn add_step(step: StoreNumericRemovalStep, mark: RetainedCloneProgress) -> Result<StoreNumericRemovalStep, ValueError> { Ok(match step { StoreNumericRemovalStep::Progress(p) => StoreNumericRemovalStep::Progress(mark.checked_add(p)?), StoreNumericRemovalStep::NeedWork(p,n) => StoreNumericRemovalStep::NeedWork(mark.checked_add(p)?,n), StoreNumericRemovalStep::Ready(p) => StoreNumericRemovalStep::Ready(mark.checked_add(p)?), StoreNumericRemovalStep::Refused(p) => StoreNumericRemovalStep::Refused(mark.checked_add(p)?) }) }
fn add(a: RetirementDemand, b: RetirementDemand) -> Result<RetirementDemand, ValueError> { Ok(RetirementDemand { copy_bytes: a.copy_bytes.checked_add(b.copy_bytes).ok_or_else(fault)?, capacity_bytes: a.capacity_bytes.checked_add(b.capacity_bytes).ok_or_else(fault)?, release_bytes: a.release_bytes.checked_add(b.release_bytes).ok_or_else(fault)?, depth: a.depth.max(b.depth), ..Default::default() }) }
fn combine(error: ValueError, mark: RetainedCloneProgress) -> ValueError { let total = mark.saturating_add(error.retained_progress()); error.with_retained_progress(total) }
fn run<T>(effect: &mut RetainedAllocationEffect<'_>, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<T, ValueError>) -> RetainedWorkOutcome<T> { let before = effect.performed_work(); let result = f(effect); RetainedWorkOutcome { result, work: effect.performed_work() - before } }
fn admits(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn fault() -> ValueError { ValueError::invariant("numeric removal changed its Store mutation, snapshot or issuer") }
