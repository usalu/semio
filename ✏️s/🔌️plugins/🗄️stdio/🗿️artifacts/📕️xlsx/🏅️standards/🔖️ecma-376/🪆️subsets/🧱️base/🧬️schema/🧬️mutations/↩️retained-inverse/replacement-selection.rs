//! 🧭 Bounded selection of a retained authored replacement in the Store worksheet.

use super::{NumericReplacementDraftSources, NumericReplacementLayout, OriginalDirectCellStep, OriginalDirectCellValue, ReplacementCoordinateStep, ReplacementCoordinates, ReplacementDraftSources, SetCellReplacementSources, StoreCellArrayMembership, StoreCellArrayStep, StoreCellSource, StoreCellSourceStatus, StoreReplacementDraft};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSnapshot};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sources {
    Authored([Identity; 3]),
    Reconstructed([Identity; 4]),
}

/// 🪢 Original SetCell inputs used to select the exact existing worksheet cell.
#[derive(Clone, Copy)]
pub enum ReplacementSelectionSources<'a> {
    Authored(ReplacementDraftSources<'a>),
    Reconstructed(SetCellReplacementSources<'a>),
}

impl<'a> From<ReplacementDraftSources<'a>> for ReplacementSelectionSources<'a> {
    fn from(sources: ReplacementDraftSources<'a>) -> Self { Self::Authored(sources) }
}

impl<'a> ReplacementSelectionSources<'a> {
    pub(super) fn binding(self) -> Result<Sources, ValueError> {
        match self {
            Self::Authored(sources) => Ok(Sources::Authored([
                sources.address.reference_identity(), sources.part_path.reference_identity(), sources.node.reference_identity(),
            ])),
            Self::Reconstructed(sources) if sources.requires_reconstruction() => Ok(Sources::Reconstructed(sources.identities())),
            Self::Reconstructed(_) => Err(fault()),
        }
    }

    pub(super) fn address(self) -> RetainedCloneRef<'a, XlsxCellAddress> {
        match self { Self::Authored(sources) => sources.address, Self::Reconstructed(sources) => sources.address() }
    }

    fn authored(self) -> Result<ReplacementDraftSources<'a>, ValueError> {
        match self { Self::Authored(sources) => Ok(sources), Self::Reconstructed(_) => Err(fault()) }
    }
}


#[derive(Clone, Copy)]
enum Phase { Source, Locate, Shared, Coordinates, Compare, ReadValue, Interpret, Array, Scan, Ready, Refused(&'static str), Closing, Drain }

/// 🚦 Reports the next worksheet budget or the selected replacement decision.
pub enum ReplacementSelectionStep {
    Progress(RetainedCloneProgress),
    NeedWork(RetainedCloneProgress, usize),
    Shared(RetainedCloneProgress),
    Ready(RetainedCloneProgress),
    Refused(RetainedCloneProgress, &'static str),
}

/// 🔒 Holds the original worksheet, coordinate, inverse value and array proofs together.
pub struct StoreReplacementSelection {
    snapshot: Identity,
    sources: Sources,
    phase: Phase,
    location: Option<StoreCellSource>,
    coordinates: Option<ReplacementCoordinates>,
    value: Option<OriginalDirectCellValue>,
    array: Option<StoreCellArrayMembership>,
}

impl StoreReplacementSelection {
    /// 📏 Quotes fixed owner admission or empty owner return.
    pub fn custody_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Binds the exact Store snapshot and original authored mutation projections.
    pub fn receive<'a>(
        snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: impl Into<ReplacementSelectionSources<'a>>,
        output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(fault()); }
        let demand = Self::custody_demand();
        if !granted(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        let sources = sources.into().binding()?;
        *output = Some(Self {
            snapshot: snapshot.reference_identity(), sources, phase: Phase::Source,
            location: None, coordinates: None, value: None, array: None,
        });
        Ok(RetainedCloneStep::Complete(progress(demand.copy_bytes)))
    }

    /// ⛽ Quotes the selected child and one fixed phase transition.
    pub fn next_demand(&self, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let (demand, work) = match self.phase {
            Phase::Source => (StoreCellSource::receive_demand(), 1),
            Phase::Locate if maximum >= 3 => {
                let budget = (maximum - 2).min(128);
                (StoreCellSource::advance_demand(budget)?, (budget + 2) as u64)
            }
            Phase::Coordinates => (ReplacementCoordinates::custody_demand(), 6),
            Phase::Compare if maximum != 0 => ReplacementCoordinates::advance_demand(maximum)?,
            Phase::ReadValue => (OriginalDirectCellValue::custody_demand(), 4),
            Phase::Interpret if maximum != 0 => self.value.as_ref().ok_or_else(fault)?.next_demand(maximum)?,
            Phase::Array => (StoreCellArrayMembership::custody_demand(), 4),
            Phase::Scan if maximum != 0 => self.array.as_ref().ok_or_else(fault)?.next_demand(maximum)?,
            Phase::Locate | Phase::Shared | Phase::Compare | Phase::Interpret | Phase::Scan | Phase::Ready | Phase::Refused(_) => return Ok((Default::default(), 0)),
            Phase::Closing | Phase::Drain => return Err(fault()),
        };
        phase_quote(demand, work)
    }

    /// ⏭ Advances one proof while retaining all prior original source authority.
    pub fn advance<'a>(
        &mut self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: impl Into<ReplacementSelectionSources<'a>>,
        maximum: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<ReplacementSelectionStep> {
        let start = effect.performed_work();
        let result = (|| {
            let sources = sources.into();
            self.check(snapshot, sources)?;
            let address = sources.address();
            let empty = Default::default();
            let (demand, work) = self.next_demand(maximum)?;
            if work == 0 {
                return Ok(match self.phase {
                    Phase::Ready => ReplacementSelectionStep::Ready(empty),
                    Phase::Shared => ReplacementSelectionStep::Shared(empty),
                    Phase::Refused(reason) => ReplacementSelectionStep::Refused(empty, reason),
                    Phase::Locate => ReplacementSelectionStep::NeedWork(empty, 3),
                    _ => ReplacementSelectionStep::NeedWork(empty, 1),
                });
            }
            if !granted(effect, demand, work)? { return Ok(ReplacementSelectionStep::Progress(empty)); }
            let (mut mark, next) = match self.phase {
                Phase::Source => birth(StoreCellSource::receive(snapshot, address, &mut self.location, effect)?, Phase::Locate),
                Phase::Locate => {
                    let turn = self.location.as_mut().ok_or_else(fault)?.advance(snapshot, address, maximum, effect).result?;
                    let next = match turn.status {
                        StoreCellSourceStatus::Progress => None,
                        StoreCellSourceStatus::NeedWork(work) => return Ok(ReplacementSelectionStep::NeedWork(turn.progress, work)),
                        StoreCellSourceStatus::Accepted => Some(match self.sources {
                            Sources::Authored(_) => Phase::Coordinates, Sources::Reconstructed(_) => Phase::ReadValue,
                        }),
                        StoreCellSourceStatus::Stale => Some(Phase::Refused("the original worksheet cell changed")),
                        StoreCellSourceStatus::UnsupportedSharedString => Some(Phase::Shared),
                        StoreCellSourceStatus::UnsupportedDepth => Some(Phase::Refused("the original cell exceeds the supported revision depth")),
                    };
                    (turn.progress, next)
                }
                Phase::Coordinates => birth(ReplacementCoordinates::receive(self.location.as_ref().ok_or_else(fault)?, snapshot, sources.authored()?, &mut self.coordinates, effect)?, Phase::Compare),
                Phase::Compare => match self.coordinates.as_mut().ok_or_else(fault)?.advance(self.location.as_ref().ok_or_else(fault)?, snapshot, sources.authored()?, maximum, effect).result? {
                    ReplacementCoordinateStep::Progress(mark) => (mark, None),
                    ReplacementCoordinateStep::Accepted(mark) => (mark, Some(Phase::ReadValue)),
                    ReplacementCoordinateStep::Refused(mark, reason) => (mark, Some(Phase::Refused(reason))),
                },
                Phase::ReadValue => birth(OriginalDirectCellValue::receive(self.location.as_ref().ok_or_else(fault)?, snapshot, address, &mut self.value, effect)?, Phase::Interpret),
                Phase::Interpret => match self.value.as_mut().ok_or_else(fault)?.advance(self.location.as_ref().ok_or_else(fault)?, snapshot, address, maximum, effect).result? {
                    OriginalDirectCellStep::Progress(mark) => (mark, None),
                    OriginalDirectCellStep::Ready(mark) => (mark, Some(Phase::Array)),
                    OriginalDirectCellStep::Unsupported(mark) => (mark, Some(Phase::Refused("the original cell has no supported direct inverse value"))),
                },
                Phase::Array => birth(StoreCellArrayMembership::receive(self.location.as_ref().ok_or_else(fault)?, snapshot, address, &mut self.array, effect)?, Phase::Scan),
                Phase::Scan => match self.array.as_mut().ok_or_else(fault)?.advance(self.location.as_ref().ok_or_else(fault)?, snapshot, address, maximum, effect).result? {
                    StoreCellArrayStep::Progress(mark) => (mark, None),
                    StoreCellArrayStep::NeedWork(mark, work) => return Ok(ReplacementSelectionStep::NeedWork(mark, work)),
                    StoreCellArrayStep::Member(mark, false) => (mark, Some(Phase::Ready)),
                    StoreCellArrayStep::Member(mark, true) => (mark, Some(Phase::Refused("the original cell belongs to an array formula"))),
                },
                _ => return Err(fault()),
            };
            if let Some(next) = next { self.transition(next, &mut mark, effect)?; }
            Ok(match self.phase {
                Phase::Ready => ReplacementSelectionStep::Ready(mark),
                Phase::Refused(reason) => ReplacementSelectionStep::Refused(mark, reason),
                _ => ReplacementSelectionStep::Progress(mark),
            })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🛠 Starts the paid candidate with the exact selected worksheet, address and authored cell.
    pub fn start_draft(
        &self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementDraftSources<'_>,
        output: &mut Option<StoreReplacementDraft>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        let target = self.accepted(snapshot, sources)?;
        StoreReplacementDraft::receive(self.coordinates.as_ref().ok_or_else(fault)?, self.array.as_ref().ok_or_else(fault)?, target, snapshot, sources, output, effect)
    }

    /// 🔢 Reissues the original cell's authenticated typed inverse value.
    pub fn original_value<'a>(
        &self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: impl Into<ReplacementSelectionSources<'a>>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<(XlsxCellValue, RetainedCloneProgress)>, ValueError> {
        let sources = sources.into();
        self.value.as_ref().ok_or_else(fault)?.value(self.accepted(snapshot, sources)?, snapshot, sources.address(), effect)
    }

    /// 🌿 Quotes the exact original worksheet cell reborrow for equality and inverse.
    pub fn original_node_quote() -> Result<(RetirementDemand, u64), ValueError> {
        Ok((StoreCellSource::node_demand(), StoreCellSource::node_work()?))
    }

    /// 📤 Pays for reissuing the same source cell directly from the Store snapshot.
    pub fn original_node<'a, 'draft>(
        &self, snapshot: RetainedCloneRef<'a, XlsxSnapshot>, sources: impl Into<ReplacementSelectionSources<'draft>>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlNode>, RetainedCloneProgress)>> {
        let start = effect.performed_work();
        let result = (|| {
            let sources = sources.into();
            let target = self.accepted(snapshot, sources)?;
            let (demand, work) = Self::original_node_quote()?;
            if !granted(effect, demand, work)? { return Ok(None); }
            if !effect.performed(work)? { return Err(fault()); }
            let turn = target.project_node(snapshot, sources.address(), effect.grant(), work);
            if turn.work != u128::from(work) { return Err(turn.result.err().unwrap_or_else(fault)); }
            turn.result
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📏 Quotes reissue of the original cell and its authenticated draft input.
    pub fn numeric_draft_sources_quote() -> Result<(RetirementDemand, u64), ValueError> {
        let (demand, work) = Self::original_node_quote()?;
        let copy_bytes = demand.copy_bytes.checked_add(size_of::<NumericReplacementDraftSources<'_>>()).ok_or_else(fault)?;
        Ok((RetirementDemand { copy_bytes, ..demand }, work.checked_add(1).ok_or_else(fault)?))
    }

    /// 🪢 Reissues the original cell and typed mutation for this accepted numeric draft.
    pub fn numeric_draft_sources<'a>(
        &self, snapshot: RetainedCloneRef<'a, XlsxSnapshot>, mutation: SetCellReplacementSources<'a>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(NumericReplacementDraftSources<'a>, RetainedCloneProgress)>> {
        let start = effect.performed_work();
        let result = (|| {
            let sources = ReplacementSelectionSources::Reconstructed(mutation);
            self.accepted(snapshot, sources)?;
            let (demand, work) = Self::numeric_draft_sources_quote()?;
            if !granted(effect, demand, work)? { return Ok(None); }
            let (original, mark) = self.original_node(snapshot, sources, effect).result?.ok_or_else(fault)?;
            if !effect.performed(1)? { return Err(fault().with_retained_progress(mark)); }
            let mark = mark.checked_add(progress(size_of::<NumericReplacementDraftSources<'_>>()))?;
            Ok(Some((NumericReplacementDraftSources { original, mutation }, mark)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📏 Quotes reissuing the exact old cell and recording the rebuilt numeric geometry.
    pub fn numeric_layout_quote() -> Result<(RetirementDemand, u64), ValueError> {
        let (demand, work) = Self::original_node_quote()?;
        let copy_bytes = demand.copy_bytes.checked_add(size_of::<NumericReplacementLayout>()).ok_or_else(fault)?;
        Ok((RetirementDemand { copy_bytes, ..demand }, work.checked_add(6).ok_or_else(fault)?))
    }

    /// 🧱 Selects the canonical rebuilt layout for the exact typed numeric SetCell.
    pub fn numeric_layout(
        &self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: SetCellReplacementSources<'_>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(NumericReplacementLayout, RetainedCloneProgress)>> {
        let start = effect.performed_work();
        let result = (|| {
            let sources_for_selection = ReplacementSelectionSources::Reconstructed(sources);
            self.accepted(snapshot, sources_for_selection)?;
            let (demand, work) = Self::numeric_layout_quote()?;
            if !granted(effect, demand, work)? { return Ok(None); }
            let (old, mut mark) = self.original_node(snapshot, sources_for_selection, effect).result?.ok_or_else(fault)?;
            if !effect.performed(6)? { return Err(fault().with_retained_progress(mark)); }
            let type_attribute = self.value.as_ref().ok_or_else(fault)?.original_type_attribute()?;
            let layout = NumericReplacementLayout::select(old, sources.value(), type_attribute)
                .map_err(|error| error.with_retained_progress(mark))?;
            mark = mark.checked_add(progress(size_of::<NumericReplacementLayout>()))?;
            Ok(Some((layout, mark)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🔎 Borrows the exact provisional shared-cell source for its revision proof.
    pub fn shared_source<'a>(&self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: impl Into<ReplacementSelectionSources<'a>>) -> Result<&StoreCellSource, ValueError> {
        self.check(snapshot, sources.into())?;
        if !matches!(self.phase, Phase::Shared) { return Err(fault()); }
        self.location.as_ref().ok_or_else(fault)
    }

    /// 📏 Quotes paid original projections for the provisional shared revision.
    pub fn shared_revision_sources_quote() -> Result<(RetirementDemand, u64), ValueError> { StoreCellSource::shared_revision_sources_quote() }

    /// 📤 Projects the exact provisional worksheet and cell under the issued snapshot.
    pub fn project_shared_revision_sources<'a, 'draft>(&self, snapshot: RetainedCloneRef<'a, XlsxSnapshot>, sources: impl Into<ReplacementSelectionSources<'draft>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(super::ReplacementCellSources<'a, 'a, 'a>, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            let sources = sources.into();
            let target = self.shared_source(snapshot, sources)?;
            target.project_shared_revision_sources(snapshot, sources.address(), effect).result
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes revision comparison and the selector phase transition.
    pub fn shared_promotion_quote() -> Result<(RetirementDemand, u64), ValueError> {
        let (demand, work) = StoreCellSource::shared_promotion_quote()?;
        phase_quote(demand, work)
    }

    /// 🔐 Promotes the provisional cell only after its complete source-bound table revision.
    pub fn promote_shared<'a>(&mut self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: impl Into<ReplacementSelectionSources<'a>>, proof: &super::ReplacementCellRevision, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let sources = sources.into();
            self.check(snapshot, sources)?;
            if !matches!(self.phase, Phase::Shared) { return Err(fault()); }
            let demand = StoreCellSource::shared_promotion_quote()?;
            let total = phase_quote(demand.0, demand.1)?;
            if !granted(effect, total.0, total.1)? { return Ok(None); }
            let mut mark = self.location.as_mut().ok_or_else(fault)?.promote_shared(snapshot, sources.address(), proof, effect).result?.ok_or_else(fault)?;
            self.transition(Phase::Locate, &mut mark, effect)?;
            Ok(Some(mark))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📍 Reissues the accepted original location for the inverse and equality owners.
    pub fn accepted<'a>(&self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: impl Into<ReplacementSelectionSources<'a>>) -> Result<&StoreCellSource, ValueError> {
        self.check(snapshot, sources.into())?;
        if !matches!(self.phase, Phase::Ready) { return Err(fault()); }
        self.location.as_ref().ok_or_else(fault)
    }

    /// 📐 Quotes only the next source-free retirement action.
    pub fn close_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if !matches!(self.phase, Phase::Closing | Phase::Drain) { return phase_quote(Default::default(), 0); }
        if let Some(array) = self.array.as_ref() {
            if matches!(self.phase, Phase::Closing) { return phase_quote(StoreCellArrayMembership::custody_demand(), 1); }
            return Ok((if array.terminal_is_empty() { StoreCellArrayMembership::custody_demand() } else { array.close_demand()? }, 1));
        }
        Ok(if self.value.is_some() { (OriginalDirectCellValue::custody_demand(), 1) }
        else if self.coordinates.is_some() { (ReplacementCoordinates::custody_demand(), 1) }
        else if self.location.is_some() { (StoreCellSource::receive_demand(), 1) }
        else { (Default::default(), 0) })
    }

    /// ♻ Closes scratch and then the original source proofs without a Store reborrow.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let (demand, work) = self.close_quote()?;
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !granted(effect, demand, work)? { return Ok(pending()); }
        let mark = if !matches!(self.phase, Phase::Closing | Phase::Drain) {
            let mut mark = Default::default();
            self.transition(Phase::Closing, &mut mark, effect)?;
            mark
        } else if let Some(array) = self.array.as_mut() {
            if matches!(self.phase, Phase::Closing) {
                let step = array.begin_close(effect)?;
                let mut mark = step.progress();
                if matches!(step, RetainedCloneStep::Complete(_)) { self.transition(Phase::Drain, &mut mark, effect)?; }
                mark
            } else if array.terminal_is_empty() { StoreCellArrayMembership::retire(&mut self.array, effect)?.progress() }
            else { array.close(effect)?.progress() }
        } else if self.value.is_some() { OriginalDirectCellValue::retire(&mut self.value, effect)?.progress() }
        else if self.coordinates.is_some() { ReplacementCoordinates::retire(&mut self.coordinates, effect)?.progress() }
        else { StoreCellSource::retire(&mut self.location, effect)?.progress() };
        Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(mark) } else { RetainedCloneStep::Progress(mark) })
    }

    /// ✅ Reports when every selected source and scratch owner has been paid back.
    pub fn terminal_is_empty(&self) -> bool {
        matches!(self.phase, Phase::Closing | Phase::Drain) && self.array.is_none()
            && self.value.is_none() && self.coordinates.is_none() && self.location.is_none()
    }

    /// 📤 Returns the empty selection slot using the original retirement action.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.as_ref().is_none_or(Self::terminal_is_empty) {
            if output.is_none() { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let demand = Self::custody_demand();
            if !granted(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
            *output = None;
            return Ok(RetainedCloneStep::Complete(progress(demand.copy_bytes)));
        }
        Err(fault())
    }

    fn check(&self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementSelectionSources<'_>) -> Result<(), ValueError> {
        if self.snapshot != snapshot.reference_identity() || self.sources != sources.binding()? { return Err(fault()); }
        Ok(())
    }

    fn transition(&mut self, next: Phase, mark: &mut RetainedCloneProgress, effect: &mut RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if !effect.performed(1)? { return Err(fault().with_retained_progress(*mark)); }
        self.phase = next;
        mark.copied_items += 1;
        mark.copied_bytes += size_of::<Phase>();
        Ok(())
    }
}

fn birth(step: RetainedCloneStep, next: Phase) -> (RetainedCloneProgress, Option<Phase>) {
    let complete = matches!(step, RetainedCloneStep::Complete(_));
    (step.progress(), complete.then_some(next))
}

fn phase_quote(demand: RetirementDemand, work: u64) -> Result<(RetirementDemand, u64), ValueError> {
    let copy_bytes = demand.copy_bytes.checked_add(size_of::<Phase>()).ok_or_else(fault)?;
    Ok((RetirementDemand { copy_bytes, depth: demand.depth.max(1), ..demand }, work.checked_add(1).ok_or_else(fault)?))
}

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(copied_bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn granted(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn fault() -> ValueError { ValueError::invariant("Store replacement selection changed its original source, phase, or custody") }
