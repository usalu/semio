//! 🧽 Paid sparse decision staging for one proven numeric cell removal.

use super::{SuccessorPatchDraft, SuccessorReferenceEdit, remove_frame::{frame_numeric_removal_paid, numeric_removal_frame_work}, NumericRemoveMutationSource, NumericRemoveProof, NumericRemovalDiffBinding, ReplacementDiffParts, numeric_removal_frame_demand, prepare_removal_index, removal_index_demand};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::{XlsxDiff, XlsxXmlPartModification};
use semio_s_artifact_stdio_xlsx_base_retained_insert::WorksheetDiffBacking;
use semio_s_artifact_stdio_xml::schema::{diff::XmlChildModified, snapshot::XmlNode};
use std::mem::{size_of, take};

type Identity = (u64, usize, usize, usize);
type Backing = WorksheetDiffBacking<XmlChildModified>;

/// 🪢 Original RemoveCell leaf and its authenticated exact worksheet projections.
pub struct NumericRemovalDecisionSources<'a, 'b, 'c, M> {
    pub mutation: RetainedCloneRef<'a, M>, pub address: RetainedCloneRef<'b, XlsxCellAddress>,
    pub root: RetainedCloneRef<'c, XmlNode>, pub node: RetainedCloneRef<'c, XmlNode>,
}
impl<M> Copy for NumericRemovalDecisionSources<'_, '_, '_, M> {}
impl<M> Clone for NumericRemovalDecisionSources<'_, '_, '_, M> { fn clone(&self) -> Self { *self } }
impl<M> NumericRemovalDecisionSources<'_, '_, '_, M> {
    fn identities(&self) -> [Identity; 4] { [self.mutation.reference_identity(), self.address.reference_identity(), self.root.reference_identity(), self.node.reference_identity()] }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Path, Backing, Transfer, Index, Anchor, Frame, Bind, CheckPath, Published, Closed }

/// 🧳 Retains all partially funded sparse fields and binds the caller's original output slot.
pub struct NumericRemovalDecision {
    sources: [Identity; 4], issuer: OriginalSourceTurnIssuerIdentity, slot: usize, phase: Phase, closing: bool,
    parts: ReplacementDiffParts, backing: Backing, removed: Vec<usize>, anchor: Option<SuccessorPatchDraft>, binding: Option<NumericRemovalDiffBinding>,
}

impl NumericRemovalDecision {
    /// 📏 Quotes fixed owner admission and its exact original-source checks.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// ⛽ Quotes admission of the original source and optional successor header.
    pub fn receive_work() -> u64 { 12 }

    /// 📥 Admits only an already proven numeric source and an empty caller-owned diff slot.
    pub fn receive<M: NumericRemoveMutationSource>(proof: &NumericRemoveProof, sources: NumericRemovalDecisionSources<'_, '_, '_, M>, output: &mut Option<XlsxDiff>, owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if owner.is_some() || output.is_some() { return Err(fault()); }
        let demand = Self::receive_demand();
        if !admits(effect, demand, Self::receive_work())? || !effect.performed(Self::receive_work())? { return Ok(pending()); }
        let mark = progress(demand, 0);
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| fault().with_retained_progress(mark))?;
        let site = proof.site(sources.mutation, sources.address, sources.root, sources.node).ok_or_else(|| fault().with_retained_progress(mark))?;
        let anchor = match (site.removal, site.anchor.as_ref()) {
            (semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::WorksheetChildRemoval::Cell { sheet_data, row, cell }, Some(anchor)) if anchor.index > cell =>
                Some(SuccessorPatchDraft::receive(sources.root, [sheet_data, row, anchor.index], SuccessorReferenceEdit::Append(anchor.reference())).map_err(|error| error.with_retained_progress(mark))?),
            (_, Some(_)) => return Err(fault().with_retained_progress(mark)),
            (_, None) => None,
        };
        *owner = Some(Self { sources: sources.identities(), issuer, slot: std::ptr::from_mut(output) as usize, phase: Phase::Path, closing: false, parts: Default::default(), backing: Default::default(), removed: Vec::new(), anchor, binding: None });
        Ok(RetainedCloneStep::Complete(mark))
    }

    /// 📏 Quotes one bounded source check and one selected staging or publication turn.
    pub fn demand<M>(&self, sources: NumericRemovalDecisionSources<'_, '_, '_, M>, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if self.sources != sources.identities() { return Err(fault()); }
        self.quote_address(sources.address.get(), maximum)
    }

    /// 📏 Quotes bounded staging using only the original borrowed address.
    pub fn quote_address(&self, address: &XlsxCellAddress, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Err(fault()); }
        let (mut child, work) = match self.phase {
            Phase::Path => (text_quote(&address.part_path, &self.parts.part_path)?, 1),
            Phase::Backing => (self.backing.next_demand().ok_or_else(fault)?, 1),
            Phase::Transfer => (Backing::transfer_demand(), 1),
            Phase::Index => (removal_index_demand(), 1),
            Phase::Anchor => (self.anchor.as_ref().ok_or_else(fault)?.quote()?, 1),
            Phase::Frame => (numeric_removal_frame_demand(), numeric_removal_frame_work(self.anchor.is_some())),
            Phase::Bind => (NumericRemovalDiffBinding::demand(), 12),
            Phase::CheckPath => (NumericRemovalDiffBinding::path_demand(), maximum.min(128)),
            Phase::Published | Phase::Closed => return Err(fault()),
        };
        child.copy_bytes = child.copy_bytes.checked_add(size_of::<Phase>()).ok_or_else(fault)?;
        Ok((child, work.checked_add(6).ok_or_else(fault)?))
    }

    /// ⏭ Performs one paid stage and leaves any published diff in the caller's original slot.
    /// The caller retains responsibility for retiring that slot if publication is cancelled.
    pub fn advance<M: NumericRemoveMutationSource>(&mut self, proof: &NumericRemoveProof, sources: NumericRemovalDecisionSources<'_, '_, '_, M>, output: &mut Option<XlsxDiff>, maximum: u64, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        run(effect, |effect| {
            let (demand, work) = self.demand(sources, maximum)?;
            if self.phase == Phase::CheckPath && maximum < 2 { return Ok(pending()); }
            if !admits(effect, demand, work)? || !effect.performed(6)? { return Ok(pending()); }
            let base = progress(fixed(size_of::<Phase>()), 0);
            self.check(proof, sources, output, effect).map_err(|error| error.with_retained_progress(base))?;
            let previous = self.phase;
            let child = match self.phase {
                Phase::Path => stage_text(&sources.address.get().part_path, &mut self.parts.part_path, effect),
                Phase::Backing => self.backing.advance(effect),
                Phase::Transfer => self.backing.transfer_buffers(&mut self.parts.cell, &mut self.parts.row, &mut self.parts.sheet_data, &mut self.parts.parts, effect),
                Phase::Index => prepare_removal_index(&mut self.removed, effect),
                Phase::Anchor => self.anchor.as_mut().ok_or_else(fault)?.advance(sources.root, effect),
                Phase::Frame => frame_numeric_removal_paid(proof, sources.mutation, sources.address, sources.root, sources.node, &mut self.parts, &mut self.removed, &mut self.anchor, output, effect),
                Phase::Bind => NumericRemovalDiffBinding::receive(proof, sources.mutation, sources.address, sources.root, sources.node, output, &mut self.binding, effect),
                Phase::CheckPath => self.binding.as_mut().ok_or_else(fault)?.advance_path(sources.address, output, maximum.min(128), effect),
                Phase::Published | Phase::Closed => return Err(fault()),
            }.map_err(|error| { let total = base.saturating_add(error.retained_progress()); error.with_retained_progress(total) })?;
            if matches!(child, RetainedCloneStep::Complete(_)) {
                self.phase = match previous { Phase::Path => Phase::Backing, Phase::Backing => Phase::Transfer, Phase::Transfer => Phase::Index, Phase::Index => if self.anchor.is_some() { Phase::Anchor } else { Phase::Frame }, Phase::Anchor => Phase::Frame, Phase::Frame => Phase::Bind, Phase::Bind => Phase::CheckPath, Phase::CheckPath => Phase::Published, _ => return Err(fault()) };
            }
            let receipt = base.checked_add(child.progress())?;
            Ok(if self.phase == Phase::Published { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })
    }

    /// ✅ Reports a path-verified diff in its exact original caller-owned slot.
    pub fn published(&self, output: &Option<XlsxDiff>) -> bool {
        !self.closing && self.phase == Phase::Published && self.slot == std::ptr::from_ref(output) as usize && self.binding.as_ref().is_some_and(|binding| binding.matches_publication(output))
    }

    /// 📤 Transfers the bound publication identity for the admitted-diff inverse handoff.
    pub fn take_binding(&mut self, output: &Option<XlsxDiff>, target: &mut Option<NumericRemovalDiffBinding>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if target.is_some() || !self.published(output) { return Err(fault()); }
        let demand = fixed(2 * size_of::<Option<NumericRemovalDiffBinding>>());
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault().with_retained_progress(progress(demand, 0))); }
        *target = self.binding.take(); Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 🛑 Seals the decision against further publication before paid cancellation.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing { return Err(fault()); }
        let demand = fixed(size_of::<bool>());
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault().with_retained_progress(progress(demand, 0))); }
        self.closing = true; Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 📏 Quotes one staged empty allocation, binding or final owner retirement.
    pub fn close_demand(&self) -> RetirementDemand {
        if !self.backing.is_empty() { return self.backing.close_demand(); }
        if self.binding.is_some() { return NumericRemovalDiffBinding::demand(); }
        if let Some(demand) = self.anchor.as_ref().and_then(SuccessorPatchDraft::close_quote) { return demand; }
        if let Some(path) = self.parts.part_path.as_ref() { return release(size_of::<Option<String>>(), path.capacity()); }
        if self.removed.capacity() != 0 { return release(size_of::<Vec<usize>>(), self.removed.capacity() * size_of::<usize>()); }
        if self.parts.parts.capacity() != 0 { return release(size_of::<Vec<XlsxXmlPartModification>>(), self.parts.parts.capacity() * size_of::<XlsxXmlPartModification>()); }
        for field in [&self.parts.sheet_data, &self.parts.row, &self.parts.cell] { if field.capacity() != 0 { return release(size_of::<Vec<XmlChildModified>>(), field.capacity() * size_of::<XmlChildModified>()); } }
        fixed(size_of::<Self>())
    }

    /// ♻ Returns one untransferred allocation or closes the empty owner under its Store issuer.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.closing { return Err(fault()); }
        if self.phase == Phase::Closed { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = self.close_demand();
        if !admits(effect, demand, 1)? { return Ok(pending()); }
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        if !self.backing.is_empty() { return self.backing.close(effect).map(|step| RetainedCloneStep::Progress(step.progress())); }
        if self.binding.is_some() { return NumericRemovalDiffBinding::retire(&mut self.binding, effect).map(|step| RetainedCloneStep::Progress(step.progress())); }
        if let Some(anchor) = self.anchor.as_mut().filter(|anchor| anchor.close_quote().is_some()) { return anchor.close(effect); }
        if !effect.performed(1)? { return Err(fault()); }
        if self.parts.part_path.is_some() { drop(self.parts.part_path.take()); return Ok(RetainedCloneStep::Progress(progress(demand, 0))); }
        if self.removed.capacity() != 0 { drop(take(&mut self.removed)); return Ok(RetainedCloneStep::Progress(progress(demand, 0))); }
        if self.parts.parts.capacity() != 0 { drop(take(&mut self.parts.parts)); return Ok(RetainedCloneStep::Progress(progress(demand, 0))); }
        for field in [&mut self.parts.sheet_data, &mut self.parts.row, &mut self.parts.cell] { if field.capacity() != 0 { drop(take(field)); return Ok(RetainedCloneStep::Progress(progress(demand, 0))); } }
        self.anchor = None;
        self.phase = Phase::Closed; Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// ✅ Reports all privately owned scratch and metadata retired.
    pub fn terminal_is_empty(&self) -> bool { self.phase == Phase::Closed }

    /// ♻ Returns the empty owner under its exact Store issuer.
    pub fn retire(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(value) = owner.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let demand = Self::receive_demand();
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        if !value.terminal_is_empty() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(value.issuer) { return Err(fault().with_retained_progress(progress(demand, 0))); }
        *owner = None; Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    fn check<M: NumericRemoveMutationSource>(&self, proof: &NumericRemoveProof, sources: NumericRemovalDecisionSources<'_, '_, '_, M>, output: &mut Option<XlsxDiff>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.sources != sources.identities() || self.slot != std::ptr::from_mut(output) as usize || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || proof.site(sources.mutation, sources.address, sources.root, sources.node).is_none() { return Err(fault()); } Ok(())
    }
}
impl Drop for NumericRemovalDecision { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "numeric removal decision requires paid retirement"); } }
fn text_quote(original: &str, target: &Option<String>) -> Result<RetirementDemand, ValueError> { if original.is_empty() { return Err(fault()); } if let Some(text) = target { let next = original.get(text.len()..).and_then(|x| x.chars().next()).ok_or_else(fault)?; Ok(fixed(size_of::<String>() + next.len_utf8())) } else { Ok(RetirementDemand { capacity_bytes: original.len(), ..fixed(size_of::<Option<String>>()) }) } }
fn stage_text(original: &str, target: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    if target.is_none() {
        if effect.actual().is_some() || !effect.performed(1)? { return Err(fault()); }
        *effect.actual() = Some(0); let mut text = String::new(); let ok = text.try_reserve_exact(original.len()).is_ok(); let bytes = text.capacity(); *effect.actual() = Some(bytes); *target = Some(text);
        let mark = progress(fixed(size_of::<Option<String>>()), bytes);
        if !ok || bytes < original.len() || bytes > effect.grant().maximum_capacity_bytes { return Err(fault().with_retained_progress(mark)); } return Ok(RetainedCloneStep::Progress(mark));
    }
    let text = target.as_mut().ok_or_else(fault)?; let next = original.get(text.len()..).and_then(|x| x.chars().next()).ok_or_else(fault)?;
    if text.capacity() - text.len() < next.len_utf8() || !effect.performed(1)? { return Err(fault()); }
    text.push(next); let mark = progress(fixed(size_of::<String>() + next.len_utf8()), 0);
    Ok(if text.len() == original.len() { RetainedCloneStep::Complete(mark) } else { RetainedCloneStep::Progress(mark) })
}
fn run<T>(effect: &mut RetainedAllocationEffect<'_>, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<T, ValueError>) -> RetainedWorkOutcome<T> { let before = effect.performed_work(); let result = f(effect); RetainedWorkOutcome { result, work: effect.performed_work() - before } }
fn admits(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn release(copy_bytes: usize, release_bytes: usize) -> RetirementDemand { RetirementDemand { release_bytes, ..fixed(copy_bytes) } }
fn progress(demand: RetirementDemand, retained_capacity_bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes, released_bytes: demand.release_bytes } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn fault() -> ValueError { ValueError::invariant("numeric removal decision changed its proof, source, output slot or issuer") }
