//! 🧳 Paid sparse publication for verbatim and reconstructed worksheet cells.

use super::{NumericReplacementCell, NumericReplacementLayout, SetCellReplacementSources, ReplacementCoordinates, ReplacementDiffBinding, ReplacementDiffParts, StoreCellArrayMembership, StoreCellSource, frame_replacement_paid, replacement_frame_demand};
use semio_framework_replication_retained::{retained::{Done, Flight, Reply, RetainedFieldPreparation, conclude, native_child}, retained_routed};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, RetirementPollExit, ValueError, retained_clone::{RetainedCloneClose, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::{XlsxDiff, XlsxXmlPartModification}, snapshot::XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_retained_insert::WorksheetDiffBacking;
use semio_s_artifact_stdio_xml::schema::{diff::XmlChildModified, snapshot::XmlNode};
use std::mem::{ManuallyDrop, size_of};

type Backing = WorksheetDiffBacking<XmlChildModified>;
type Identity = (u64, usize, usize, usize);

/// 🪢 Borrowed original address, its part path projection and the exact authored replacement.
#[derive(Clone, Copy)]
pub struct ReplacementDraftSources<'a> {
    pub address: RetainedCloneRef<'a, XlsxCellAddress>,
    pub part_path: RetainedCloneRef<'a, String>,
    pub node: RetainedCloneRef<'a, XmlNode>,
}

impl ReplacementDraftSources<'_> {
    fn identities(&self) -> [Identity; 3] {
        [self.address.reference_identity(), self.part_path.reference_identity(), self.node.reference_identity()]
    }
}

/// 🪢 Exact original cell and typed SetCell for reconstruction.
#[derive(Clone, Copy)]
pub struct NumericReplacementDraftSources<'a> {
    pub(super) original: RetainedCloneRef<'a, XmlNode>,
    pub(super) mutation: SetCellReplacementSources<'a>,
}

/// 📥 Selects the original XML or the original typed SetCell and its authenticated cell.
#[derive(Clone, Copy)]
pub enum ReplacementDraftInput<'a> {
    Authored(ReplacementDraftSources<'a>),
    Numeric(NumericReplacementDraftSources<'a>),
}

impl<'a> From<ReplacementDraftSources<'a>> for ReplacementDraftInput<'a> {
    fn from(sources: ReplacementDraftSources<'a>) -> Self { Self::Authored(sources) }
}

impl<'a> From<NumericReplacementDraftSources<'a>> for ReplacementDraftInput<'a> {
    fn from(sources: NumericReplacementDraftSources<'a>) -> Self { Self::Numeric(sources) }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SourceBinding { Authored([Identity; 3]), Numeric([Identity; 4], Identity) }

impl<'a> ReplacementDraftInput<'a> {
    fn binding(self) -> SourceBinding {
        match self {
            Self::Authored(input) => SourceBinding::Authored(input.identities()),
            Self::Numeric(input) => SourceBinding::Numeric(input.mutation.identities(), input.original.reference_identity()),
        }
    }

    fn address(self) -> RetainedCloneRef<'a, XlsxCellAddress> {
        match self { Self::Authored(input) => input.address, Self::Numeric(input) => input.mutation.address() }
    }

    fn path(self) -> RetainedCloneRef<'a, String> {
        match self { Self::Authored(input) => input.part_path, Self::Numeric(input) => input.mutation.part_path() }
    }

    fn authored(self) -> Result<RetainedCloneRef<'a, XmlNode>, ValueError> {
        match self { Self::Authored(input) => Ok(input.node), Self::Numeric(_) => Err(fault()) }
    }

    fn numeric(self) -> Result<NumericReplacementDraftSources<'a>, ValueError> {
        match self { Self::Authored(_) => Err(fault()), Self::Numeric(input) => Ok(input) }
    }
}

#[derive(Clone, Copy)]
enum Stage { Path, TakePath, Node, TakeNode, Numeric, Unchanged, Backing, TakeBacking, Frame, Bind, CheckPath }

/// 🛠 Keeps paid XML cloning, backing and publication in their original resident slots.
pub struct StoreReplacementDraft {
    sources: SourceBinding,
    path: RetainedFieldPreparation<String>,
    node: RetainedFieldPreparation<XmlNode>,
    numeric: Option<NumericReplacementCell>,
    unchanged: bool,
    backing: Backing,
    parts: ManuallyDrop<ReplacementDiffParts>,
    diff: ManuallyDrop<Option<XlsxDiff>>,
    binding: Option<ReplacementDiffBinding>,
    retirement: RetainedCloneClose,
    flight: Flight,
    closing: bool,
}

impl StoreReplacementDraft {
    /// 📏 Quotes fixed construction of the two lazy native fields and the draft custody.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// ⛽ Quotes native field birth and the exact source identities.
    pub fn receive_work() -> Result<u64, ValueError> {
        RetainedFieldPreparation::<String>::embedded_birth_work()?.checked_add(RetainedFieldPreparation::<XmlNode>::embedded_birth_work()?)
            .and_then(|work| work.checked_add(9)).ok_or_else(fault)
    }

    /// 📥 Captures the exact original path and authored field before the first clone action.
    pub fn receive(
        proof: &ReplacementCoordinates, array: &StoreCellArrayMembership, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>,
        sources: ReplacementDraftSources<'_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(fault()); }
        let demand = Self::receive_demand();
        if !funded(effect, demand, Self::receive_work()?)? || !effect.performed(Self::receive_work()?)? { return Ok(pending()); }
        let mark = progress(demand);
        if !proof.authorizes(target, snapshot, sources) || !array.authorizes_edit(target, snapshot, sources.address) || !std::ptr::eq(sources.part_path.get(), &sources.address.get().part_path)
            || !matches!(sources.node.get(), XmlNode::Element { .. })
        { return Err(fault().with_retained_progress(mark)); }
        *output = Some(Self::open(ReplacementDraftInput::from(sources).binding(), None));
        Ok(RetainedCloneStep::Complete(mark))
    }

    /// 📏 Quotes the draft and its separate reconstructed cell owner.
    pub fn receive_numeric_quote() -> Result<(RetirementDemand, u64), ValueError> {
        let (cell, work) = NumericReplacementCell::receive_quote();
        let copy_bytes = Self::receive_demand().copy_bytes.checked_add(cell.copy_bytes).ok_or_else(fault)?;
        Ok((fixed(copy_bytes), Self::receive_work()?.checked_add(work).ok_or_else(fault)?))
    }

    /// 📥 Admits the exact previously selected numeric cell into the shared sparse draft.
    pub fn receive_numeric(
        sources: NumericReplacementDraftSources<'_>, layout: &mut Option<NumericReplacementLayout>,
        output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || !sources.mutation.requires_reconstruction() { return Err(fault()); }
        let (demand, work) = Self::receive_numeric_quote()?;
        if !funded(effect, demand, work)? || !effect.performed(Self::receive_work()?)? { return Ok(pending()); }
        let mut numeric = None;
        let built = NumericReplacementCell::receive(layout, sources.original, sources.mutation.value(), &mut numeric, effect)?;
        let Some(numeric) = numeric else { return Ok(built); };
        *output = Some(Self::open(ReplacementDraftInput::from(sources).binding(), Some(numeric)));
        Ok(RetainedCloneStep::Complete(built.progress().checked_add(progress(Self::receive_demand()))?))
    }

    fn open(sources: SourceBinding, numeric: Option<NumericReplacementCell>) -> Self {
        Self {
            sources, numeric, unchanged: false, path: Default::default(), node: Default::default(), backing: Default::default(),
            parts: ManuallyDrop::new(Default::default()), diff: ManuallyDrop::new(None), binding: None,
            retirement: Default::default(), flight: Default::default(), closing: false,
        }
    }

    fn stage(&self, sources: ReplacementDraftInput<'_>) -> Result<Stage, ValueError> {
        if self.closing || self.unchanged || self.sources != sources.binding() { return Err(fault()); }
        if self.binding.is_some() { return if self.diff.is_none() || self.published() { Err(fault()) } else { Ok(Stage::CheckPath) }; }
        if self.diff.is_some() { return if self.published() { Err(fault()) } else { Ok(Stage::Bind) }; }
        if let Some(numeric) = self.numeric.as_ref().filter(|_| self.parts.node.is_none()) {
            return Ok(if numeric.unchanged() { Stage::Unchanged } else { Stage::Numeric });
        }
        if self.parts.part_path.is_none() {
            return Ok(if self.path.value().is_some() { Stage::TakePath } else { Stage::Path });
        }
        if self.parts.node.is_none() {
            return Ok(if self.node.value().is_some() { Stage::TakeNode } else { Stage::Node });
        }
        if self.parts.parts.capacity() != 0 { return Ok(Stage::Frame); }
        Ok(if self.backing.next_demand().is_some() { Stage::Backing } else { Stage::TakeBacking })
    }

    /// 📐 Quotes only the selected native clone, transfer, framing or validation turn.
    pub fn demand<'a>(&self, sources: impl Into<ReplacementDraftInput<'a>>, body: usize, work: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.flight.idle() { return Err(fault()); }
        let sources = sources.into();
        Ok(match self.stage(sources)? {
            Stage::Path => (self.path.demand(sources.path(), body, work)?, self.path.advance_work_demand(sources.path(), body, work)?),
            Stage::Node => (self.node.demand(sources.authored()?, body, work)?, self.node.advance_work_demand(sources.authored()?, body, work)?),
            Stage::TakePath => (self.path.exchange_demand()?, 1),
            Stage::TakeNode => (self.node.exchange_demand()?, 1),
            Stage::Numeric => {
                let input = sources.numeric()?;
                self.numeric.as_ref().ok_or_else(fault)?.next_quote(input.original, input.mutation.value())?
            }
            Stage::Unchanged => (fixed(size_of::<Option<XlsxDiff>>() + size_of::<bool>()), 1),
            Stage::Backing => (self.backing.next_demand().ok_or_else(fault)?, 1),
            Stage::TakeBacking => (Backing::transfer_demand(), 1),
            Stage::Frame => (replacement_frame_demand(), 12),
            Stage::Bind => (ReplacementDiffBinding::binding_demand(), 12),
            Stage::CheckPath => (ReplacementDiffBinding::path_demand(), if work < 2 { 0 } else { work.min(128) }),
        })
    }

    /// ⏭ Advances the same native source on recovery and publishes only after exact path verification.
    pub fn advance_into<'r, 'a>(
        &mut self, target: &StoreCellSource, sources: impl Into<ReplacementDraftInput<'a>>, body: usize, work: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool,
    ) -> Result<Done<'r>, ValueError> {
        let sources = sources.into();
        let stage = self.stage(sources)?;
        if !recover {
            let (demand, needed) = self.demand(sources, body, work)?;
            if needed == 0 || needed > work || !funded(effect, demand, needed)? { return Ok(reply.complete(Ok(pending()))); }
        }
        let before = effect.performed_work();
        let mut recorded = 0;
        let native = (|| -> Result<Option<RetainedCloneStep>, RetirementPollExit> {
            let step = match stage {
                Stage::Path => retained_routed!(self.flight, effect, recover, 1, body, work, None, recorded, |child| self.path.advance_into(sources.path(), body, work, effect, child), self.path.recover_advance_into(sources.path(), body, work, effect, child)),
                Stage::Node => retained_routed!(self.flight, effect, recover, 2, body, work, None, recorded, |child| self.node.advance_into(sources.authored()?, body, work, effect, child), self.node.recover_advance_into(sources.authored()?, body, work, effect, child)),
                _ if recover => return Err(fault().into()),
                _ => return Ok(None),
            }?;
            Ok(Some(RetainedCloneStep::Progress(step.progress())))
        })();
        match native {
            Ok(None) => {},
            Ok(Some(step)) => return conclude(effect, before, Ok(step), recorded, |step| step.progress(), reply),
            Err(exit) => return conclude(effect, before, Err(exit), recorded, |step| step.progress(), reply),
        }
        let mut recorded = 0;
        let result = match stage {
            Stage::TakePath => native_child(effect, &mut recorded, |effect, reply| self.path.take_into(&mut self.parts.part_path, effect, reply))?,
            Stage::TakeNode => native_child(effect, &mut recorded, |effect, reply| self.node.take_into(&mut self.parts.node, effect, reply))?,
            Stage::Numeric => {
                let input = sources.numeric()?;
                self.numeric.as_mut().ok_or_else(fault)?.advance(input.original, input.mutation.value(), &mut self.parts.node, effect)
            }
            Stage::Unchanged => {
                if !effect.performed(1)? { return Err(fault()); }
                *self.diff = Some(XlsxDiff::default());
                self.unchanged = true;
                Ok(RetainedCloneStep::Complete(progress(fixed(size_of::<Option<XlsxDiff>>() + size_of::<bool>()))))
            }
            Stage::Backing => self.backing.advance(effect),
            Stage::TakeBacking => {
                let parts = &mut *self.parts;
                self.backing.transfer_buffers(&mut parts.cell, &mut parts.row, &mut parts.sheet_data, &mut parts.parts, effect)
            }
            Stage::Frame => frame_replacement_paid(target, sources.address(), &mut self.parts, &mut self.diff, effect),
            Stage::Bind => ReplacementDiffBinding::receive(target, sources.address(), &self.diff, &mut self.binding, effect),
            Stage::CheckPath => self.binding.as_mut().ok_or_else(fault)?.advance_path(sources.address(), &self.diff, work.min(128), effect),
            Stage::Path | Stage::Node => return Err(fault()),
        };
        Ok(reply.complete(result.map(|step| {
            if self.published() { RetainedCloneStep::Complete(step.progress()) } else { RetainedCloneStep::Progress(step.progress()) }
        }).map_err(Into::into)))
    }

    /// ✅ Reports a verified sparse diff ready for transfer.
    pub fn published(&self) -> bool {
        (self.unchanged() && self.diff.is_some()) || self.binding.as_ref().is_some_and(|binding| binding.matches_publication(&self.diff))
    }

    /// 🟰 Reports a computed exact no-op, which requires no inverse or publication binding.
    pub fn unchanged(&self) -> bool { self.unchanged }

    /// 📤 Transfers the original typed diff, preserving its allocated publication identity for undo.
    pub fn take_diff(&mut self) -> Option<XlsxDiff> {
        if !self.closing && self.published() { self.diff.take() } else { None }
    }

    /// 🪪 Borrows the retained issued-diff binding for centrally admitted inversion.
    pub fn publication(&self) -> Option<&ReplacementDiffBinding> { self.binding.as_ref().filter(|_| !self.closing) }

    /// 🛑 Begins the paid close of any untransferred authored fields and native child custody.
    pub fn begin_close_paid(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        if !self.flight.idle() { return RetainedWorkOutcome { result: Err(fault()), work: 0 }; }
        semio_framework_value::retained_clone::start_retained_close(&mut self.closing, effect)
    }

    /// 📏 Quotes a single native close, allocation release or custody return.
    pub fn close_quote(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing { return Err(fault()); }
        if !self.retirement.is_empty() { return owner_quote(&self.retirement, &None::<XlsxDiff>, body); }
        if self.diff.is_some() { return owner_quote(&self.retirement, &self.diff, body); }
        if self.parts.node.is_some() { return owner_quote(&self.retirement, &self.parts.node, body); }
        if self.parts.part_path.is_some() { return owner_quote(&self.retirement, &self.parts.part_path, body); }
        if !self.backing.is_empty() { return Ok((self.backing.close_demand(), 1)); }
        let storage = parts_close_demand(&self.parts);
        if storage.release_bytes != 0 { return Ok((storage, 1)); }
        if self.binding.is_some() { return Ok((ReplacementDiffBinding::binding_demand(), 1)); }
        if let Some(numeric) = self.numeric.as_ref().filter(|v| !v.terminal_is_empty()) { return numeric.close_quote(); }
        if !self.node.terminal_is_empty() { return field_close_quote(&self.node, body); }
        if !self.path.terminal_is_empty() { return field_close_quote(&self.path, body); }
        Ok((Default::default(), 0))
    }

    /// 👶 Reports whether this stage needs the original native Birth controller.
    pub fn requires_original_birth(&self) -> bool {
        if !self.retirement.is_empty() { return self.retirement.requires_original_birth(); }
        self.fields_closing() && if !self.node.terminal_is_empty() { self.node.close_started() && self.node.requires_original_birth() }
            else { self.path.close_started() && self.path.requires_original_birth() }
    }

    /// 🪢 Reports whether this stage needs the original native Work controller.
    pub fn requires_original_control(&self) -> bool {
        if !self.retirement.is_empty() { return self.retirement.requires_original_control(); }
        self.fields_closing() && if !self.node.terminal_is_empty() { self.node.close_started() && self.node.requires_original_control() }
            else { self.path.close_started() && self.path.requires_original_control() }
    }

    /// 📥 Continues the current child Birth under its exact original loan.
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if !self.requires_original_birth() {
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 });
        }
        if !self.retirement.is_empty() { self.retirement.step_original_birth(original, grant) }
        else if !self.node.terminal_is_empty() { self.node.close_original_birth_step(original, grant) }
        else { self.path.close_original_birth_step(original, grant) }
    }

    /// ♻ Advances and recovers the resident native close without moving any other owner.
    pub fn close_into<'r>(
        &mut self, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>,
        reply: Reply<'r>, recover: bool,
    ) -> Result<Done<'r>, ValueError> {
        if !self.closing { return Err(fault()); }
        if !self.retirement.is_empty() {
            return match (original, recover) {
                (Some(loan), false) => self.retirement.step_original_into(loan, body, effect, reply.progress()),
                (Some(loan), true) => self.retirement.recover_step_original_into(loan, body, effect, reply.progress()),
                (None, false) => self.retirement.step_into(body, effect, reply.progress()),
                (None, true) => self.retirement.recover_step_into(body, effect, reply.progress()),
            };
        }
        if self.fields_closing() {
            if !self.node.terminal_is_empty() { return close_field(&mut self.node, original, body, effect, reply.progress(), recover); }
            if !self.path.terminal_is_empty() { return close_field(&mut self.path, original, body, effect, reply, recover); }
            return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))));
        }
        if original.is_some() || recover { return Err(fault()); }
        let result = if self.diff.is_some() { start_retirement(&mut self.retirement, &mut self.diff, effect) }
        else if self.parts.node.is_some() { start_retirement(&mut self.retirement, &mut self.parts.node, effect) }
        else if self.parts.part_path.is_some() { start_retirement(&mut self.retirement, &mut self.parts.part_path, effect) }
        else if !self.backing.is_empty() { self.backing.close(effect) }
        else if parts_close_demand(&self.parts).release_bytes != 0 { close_parts(&mut self.parts, effect) }
        else if self.binding.is_some() { ReplacementDiffBinding::retire(&mut self.binding, effect) }
        else if let Some(numeric) = self.numeric.as_mut().filter(|v| !v.terminal_is_empty()) { numeric.close(effect) }
        else { Err(fault()) };
        Ok(reply.progress().complete(result.map_err(Into::into)))
    }

    /// ✅ Reports return of all outstanding native and staged custody.
    pub fn terminal_is_empty(&self) -> bool {
        self.flight.idle() && self.fields_closing() && self.node.terminal_is_empty() && self.path.terminal_is_empty()
    }

    fn fields_closing(&self) -> bool {
        self.closing && self.retirement.is_empty() && self.diff.is_none() && self.parts.node.is_none() && self.parts.part_path.is_none()
            && self.backing.is_empty() && parts_close_demand(&self.parts).release_bytes == 0 && self.binding.is_none()
            && self.numeric.as_ref().is_none_or(NumericReplacementCell::terminal_is_empty)
    }
}

impl Drop for StoreReplacementDraft {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "replacement draft requires paid retirement");
    }
}

fn owner_quote<T: semio_framework_value::retirement::RetireOwned>(
    owner: &RetainedCloneClose, value: &Option<T>, body: usize,
) -> Result<(RetirementDemand, u64), ValueError> {
    Ok((owner.next_owner_demands::<T>(value.is_some(), &None, body)?, owner.next_owner_work::<T>(value.is_some(), &None, body)?))
}
fn start_retirement<T: semio_framework_value::retirement::RetireOwned>(
    owner: &mut RetainedCloneClose, value: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>,
) -> Result<RetainedCloneStep, ValueError> {
    Ok(owner.begin_granted(value, effect).result?.unwrap_or_else(pending))
}
fn field_close_quote<T: semio_framework_value::retained_clone::RetainedClone>(field: &RetainedFieldPreparation<T>, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
    Ok(if field.close_started() { (field.close_demand(body)?, field.close_work_demand(body)?) }
        else { (field.begin_close_demand(), field.begin_close_work_demand()) })
}
fn close_field<'r, T: semio_framework_value::retained_clone::RetainedClone>(
    field: &mut RetainedFieldPreparation<T>, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize,
    effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool,
) -> Result<Done<'r>, ValueError> {
    if !field.close_started() {
        if recover || original.is_some() { return Err(fault()); }
        return Ok(reply.complete(field.begin_close_paid(effect).result.map(RetainedCloneStep::Progress).map_err(Into::into)));
    }
    match (original, recover) {
        (Some(loan), false) => field.close_original_into(loan, body, effect, reply),
        (Some(loan), true) => field.recover_close_original_into(loan, body, effect, reply),
        (None, false) => field.close_into(body, effect, reply),
        (None, true) => field.recover_close_into(body, effect, reply),
    }
}
fn parts_close_demand(parts: &ReplacementDiffParts) -> RetirementDemand {
    let release_bytes = if parts.parts.capacity() != 0 {
        parts.parts.capacity() * size_of::<XlsxXmlPartModification>()
    } else {
        [&parts.sheet_data, &parts.row, &parts.cell].into_iter().find(|field| field.capacity() != 0)
            .map_or(0, |field| field.capacity() * size_of::<XmlChildModified>())
    };
    RetirementDemand { release_bytes, ..fixed(size_of::<Vec<XmlChildModified>>()) }
}
fn close_parts(parts: &mut ReplacementDiffParts, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    let demand = parts_close_demand(parts);
    if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
    if parts.parts.capacity() != 0 { drop(std::mem::take(&mut parts.parts)); }
    else if let Some(field) = [&mut parts.sheet_data, &mut parts.row, &mut parts.cell].into_iter().find(|field| field.capacity() != 0) {
        drop(std::mem::take(field));
    }
    Ok(RetainedCloneStep::Complete(RetainedCloneProgress { released_bytes: demand.release_bytes, ..progress(demand) }))
}
fn funded(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn fault() -> ValueError { ValueError::invariant("whole-cell replacement changed its authored source, grant, or custody") }
