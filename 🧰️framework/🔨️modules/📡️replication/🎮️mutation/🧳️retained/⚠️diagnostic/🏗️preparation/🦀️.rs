//! 🏗️ Paid construction of a retained diagnostic over original field and list custody.
//! A drained list contains only allocation-free empty strings, so its frame can be released without a linear destructor pass.
use super::{list::RetainedDiagnosticList, owned_target::OwnedTarget, parts::{RetainedDiagnosticPart, RetainedDiagnosticSpec},
    render::DiagnosticRender, slot::DiagnosticSlotAuthority, target::RetainedDiagnosticTarget};
use semio_framework_diagnostic::FaultCode;
use semio_framework_replication_mutation::{MUTATION_MESSAGE_ENTRY_BYTES, MutationMessage};
use semio_framework_replication_mutation_messages::MutationMessageLedgerRetirement;
use semio_framework_replication_retained_field::{conclude, field::{Done, Flight, Reply}, retained_mutation_demand_fits, retained_routed};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementFailure, OriginalRetirementPoll,
    RetainedAllocationEffect, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, RetirementPollExit,
    ValueError, ValueRefusalKind, retained_clone::{RetainedCloneClose, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep}};
use std::mem::{ManuallyDrop, size_of};

type Progress = RetainedCloneProgress;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Bind, Message, Address, List, Slots, Code, Rows, Publish, Done }

#[derive(Clone, Copy, PartialEq, Eq)]
enum CloseChild { Slot, Target, Render, Retirement }

#[derive(Clone, Copy)]
enum CloseSlot { Begin, Alias, Identity, Advance }

#[derive(Clone, Copy)]
enum Action<'a> {
    BindReady, Address, UseList, MoveRow, ReleaseList, ListReady, Skip, Capture,
    NewTarget(RetainedDiagnosticTarget<'a>), CopyTarget(RetainedDiagnosticTarget<'a>), MoveTarget, TargetReady,
    NewRender, Render, MoveRender, Rows, Publish, Done,
}

/// 🏗️ One bounded diagnostic preparation with exact source and publication ownership.
pub struct RetainedDiagnosticPreparation<const N: usize> {
    spec: Option<RetainedDiagnosticSpec>,
    slots: [DiagnosticSlotAuthority; N],
    slot: usize,
    target: Option<OwnedTarget>,
    render: Option<DiagnosticRender>,
    list: ManuallyDrop<Option<Vec<String>>>,
    list_len: usize,
    list_total: Option<usize>,
    list_at: usize,
    address: ManuallyDrop<Option<Vec<String>>>,
    code: ManuallyDrop<Option<String>>,
    message: ManuallyDrop<Option<String>>,
    rows: ManuallyDrop<Option<Vec<MutationMessage>>>,
    ledger: ManuallyDrop<Option<MutationMessageLedgerRetirement>>,
    retirement: RetainedCloneClose,
    phase: Phase,
    close_slot: usize,
    close_phase: CloseSlot,
    closing: bool,
    transferred: bool,
    flight: Flight,
}

fn invalid() -> ValueError {
    ValueError::invariant("diagnostic preparation lost its paid state or source")
}

fn capacity_error() -> ValueError {
    ValueError::literal(ValueRefusalKind::OwnershipLimit, "diagnostic preparation exceeds its owned allocation")
}

fn quote(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn copied(demand: RetirementDemand) -> Progress {
    Progress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn add_copy(mut demand: RetirementDemand, header: usize) -> Result<RetirementDemand, ValueError> {
    demand.copy_bytes = demand.copy_bytes.checked_add(header).ok_or_else(capacity_error)?;
    Ok(demand)
}

fn add_receipt(mut progress: Progress, header: usize) -> Result<Progress, ValueError> {
    progress.copied_items = progress.copied_items.max(1);
    progress.copied_bytes = progress.copied_bytes.checked_add(header).ok_or_else(capacity_error)?;
    Ok(progress)
}

impl<const N: usize> Default for RetainedDiagnosticPreparation<N> {
    fn default() -> Self {
        Self {
            spec: None,
            slots: std::array::from_fn(|_| DiagnosticSlotAuthority::new()),
            slot: 0,
            target: None,
            render: None,
            list: ManuallyDrop::new(None),
            list_len: 0,
            list_total: None,
            list_at: 0,
            address: ManuallyDrop::new(None),
            code: ManuallyDrop::new(None),
            message: ManuallyDrop::new(None),
            rows: ManuallyDrop::new(None),
            ledger: ManuallyDrop::new(None),
            retirement: Default::default(),
            phase: Phase::Bind,
            close_slot: 0,
            close_phase: CloseSlot::Begin,
            closing: false,
            transferred: false,
            flight: Default::default(),
        }
    }
}

impl<const N: usize> RetainedDiagnosticPreparation<N> {
    /// 🌱️ Reports whether no declaration or embedded field custody has started.
    pub fn is_unstarted(&self) -> bool {
        N == 0 && self.spec.is_none() && !self.closing
    }

    /// 📐️ Quotes capture of the bounded declaration.
    pub fn start_demand() -> RetirementDemand {
        quote(size_of::<Option<RetainedDiagnosticSpec>>())
    }

    fn validate_start(&self, spec: RetainedDiagnosticSpec, has_list: bool) -> Result<(), ValueError> {
        if self.spec.is_some() || self.closing || !spec.valid_for(N, has_list)
            || (has_list && !spec.all_targets() && (N > super::parts::RETAINED_DIAGNOSTIC_PARTS || (0..N).any(|slot| !spec.uses_slot(slot)))) {
            return Err(invalid());
        }
        let bytes = spec.fixed_bytes().ok_or_else(capacity_error)?;
        if spec.code.len() > MUTATION_MESSAGE_ENTRY_BYTES || (!has_list && bytes > MUTATION_MESSAGE_ENTRY_BYTES) {
            return Err(capacity_error());
        }
        Ok(())
    }

    /// 🎟️ Starts from an inline declaration without retaining external storage.
    pub fn start(&mut self, spec: RetainedDiagnosticSpec, grant: RetainedCloneGrant) -> Result<Progress, ValueError> {
        self.validate_start(spec, false)?;
        let demand = Self::start_demand();
        if !retained_mutation_demand_fits(demand, grant) {
            return Ok(Default::default());
        }
        self.spec = Some(spec);
        Ok(copied(demand))
    }

    /// 📋️ Quotes the declaration and transfer of the finished original list vector.
    pub fn start_list_demand() -> RetirementDemand {
        quote(Self::start_demand().copy_bytes + RetainedDiagnosticList::take_list_demand().copy_bytes
            + size_of::<Option<usize>>() + size_of::<usize>())
    }

    /// 🧳️ Receives the original list allocation after the entire transfer has been admitted.
    pub fn start_list(&mut self, spec: RetainedDiagnosticSpec, total: usize, list: &mut RetainedDiagnosticList,
        grant: RetainedCloneGrant) -> Result<Progress, ValueError> {
        self.validate_start(spec, true)?;
        if !list.is_done() || total < list.len() {
            return Err(invalid());
        }
        let demand = Self::start_list_demand();
        if !retained_mutation_demand_fits(demand, grant) {
            return Ok(Default::default());
        }
        let (rows, receipt) = list.take_list(grant)?.ok_or_else(invalid)?;
        self.list_len = rows.len();
        self.list_total = Some(total);
        *self.list = Some(rows);
        self.spec = Some(spec);
        add_receipt(receipt, demand.copy_bytes - RetainedDiagnosticList::take_list_demand().copy_bytes)
    }

    fn spec(&self) -> Result<RetainedDiagnosticSpec, ValueError> {
        self.spec.ok_or_else(invalid)
    }

    fn target_count(&self) -> Result<usize, ValueError> {
        let spec = self.spec()?;
        if spec.all_targets() {
            return Ok(N);
        }
        let parts = spec.parts().ok_or_else(invalid)?;
        Ok(parts.iter().enumerate().filter(|(index, part)| {
            let RetainedDiagnosticPart::Target(slot) = part else { return false };
            !parts[..*index].iter().any(|entry| matches!(entry, RetainedDiagnosticPart::Target(previous) if previous == slot))
        }).count())
    }

    fn original_rows(&self) -> Result<&[String], ValueError> {
        self.list.as_ref().map(Vec::as_slice).or_else(|| (self.list_len == 0).then_some(&[][..])).ok_or_else(invalid)
    }

    fn action<'a>(&self, sources: [RetainedDiagnosticTarget<'a>; N]) -> Result<Action<'a>, ValueError> {
        if self.closing || self.transferred { return Err(invalid()); }
        let spec = self.spec()?;
        Ok(match self.phase {
            Phase::Bind if self.slot == N => Action::BindReady,
            Phase::Bind if spec.uses_slot(self.slot) => Action::Capture,
            Phase::Bind => Action::Skip,
            Phase::Address if self.list.is_some() && self.target_count()? == 0 => Action::UseList,
            Phase::Address => Action::Address,
            Phase::List if self.list_at < self.list_len => Action::MoveRow,
            Phase::List if self.list.is_some() => Action::ReleaseList,
            Phase::List => Action::ListReady,
            Phase::Slots if self.slot == N => Action::TargetReady,
            Phase::Slots if !spec.lists_slot(self.slot) => Action::Skip,
            Phase::Slots => {
                self.slots[self.slot].verify(sources[self.slot])?;
                self.target_action(sources[self.slot])
            }
            Phase::Code => self.target_action(RetainedDiagnosticTarget::Literal(spec.code)),
            Phase::Message => match self.render.as_ref() {
                None => Action::NewRender,
                Some(render) if render.is_done() => Action::MoveRender,
                Some(render) => {
                    if let Some(slot) = render.source_slot() { self.slots[slot].verify(sources[slot])?; }
                    Action::Render
                }
            },
            Phase::Rows => Action::Rows,
            Phase::Publish => Action::Publish,
            Phase::Done => Action::Done,
        })
    }

    fn target_action<'a>(&self, source: RetainedDiagnosticTarget<'a>) -> Action<'a> {
        match self.target.as_ref() {
            None => Action::NewTarget(source),
            Some(target) if target.is_done() => Action::MoveTarget,
            Some(_) => Action::CopyTarget(source),
        }
    }

    fn checked_slot(&self, action: Action<'_>) -> Option<usize> {
        match action {
            Action::NewTarget(_) | Action::CopyTarget(_) | Action::MoveTarget if self.phase == Phase::Slots => Some(self.slot),
            Action::Render => self.render.as_ref().and_then(DiagnosticRender::source_slot),
            _ => None,
        }
    }

    pub fn demand(&self, source: [RetainedCloneRef<'_, String>; N], body: usize, max: u64) -> Result<RetirementDemand, ValueError> {
        self.target_demand(source.map(RetainedDiagnosticTarget::Original), body, max)
    }

    pub fn target_demand(&self, sources: [RetainedDiagnosticTarget<'_>; N], body: usize, max: u64) -> Result<RetirementDemand, ValueError> {
        let action = self.action(sources)?;
        let child_max = max.saturating_sub(self.check_work(action)?);
        match action {
            Action::Address => {
                let count = self.list_len.checked_add(self.target_count()?).ok_or_else(capacity_error)?;
                Ok(RetirementDemand {
                    capacity_bytes: count.checked_mul(size_of::<String>()).ok_or_else(capacity_error)?,
                    ..quote(size_of::<Vec<String>>() + size_of::<Phase>())
                })
            }
            Action::UseList => Ok(quote(size_of::<Vec<String>>() + size_of::<Phase>())),
            Action::MoveRow => Ok(quote(2 * size_of::<String>() + size_of::<usize>())),
            Action::ReleaseList => Ok(RetirementDemand {
                release_bytes: self.list.as_ref().ok_or_else(invalid)?.capacity() * size_of::<String>(),
                ..quote(size_of::<Option<Vec<String>>>())
            }),
            Action::BindReady => Ok(quote(size_of::<Phase>() + size_of::<usize>())),
            Action::ListReady | Action::TargetReady => Ok(quote(size_of::<Phase>())),
            Action::Skip => Ok(quote(size_of::<usize>())),
            Action::Capture => add_copy(self.slots[self.slot].capture_demand(sources[self.slot])?, size_of::<usize>()),
            Action::NewTarget(_) => Ok(quote(size_of::<Option<OwnedTarget>>())),
            Action::CopyTarget(source) => self.target.as_ref().ok_or_else(invalid)?.demand(source, body, child_max),
            Action::MoveTarget => add_copy(self.target.as_ref().ok_or_else(invalid)?.take_demand(), size_of::<String>() + size_of::<usize>() + size_of::<Phase>()),
            Action::NewRender => Ok(quote(size_of::<Option<DiagnosticRender>>())),
            Action::Render => self.render.as_ref().ok_or_else(invalid)?.demand(sources, self.original_rows()?, body, child_max),
            Action::MoveRender => add_copy(DiagnosticRender::take_demand(), size_of::<String>() + size_of::<Phase>()),
            Action::Rows => Ok(RetirementDemand { capacity_bytes: size_of::<MutationMessage>(), ..quote(size_of::<Vec<MutationMessage>>() + size_of::<Phase>()) }),
            Action::Publish => Ok(quote(size_of::<MutationMessage>() + size_of::<MutationMessageLedgerRetirement>() + size_of::<Phase>())),
            Action::Done => Ok(Default::default()),
        }
    }

    fn check_work(&self, action: Action<'_>) -> Result<u64, ValueError> {
        self.checked_slot(action).map_or_else(|| Ok(0), |index| self.slots[index].check_work_demand())
    }

    pub fn advance_work_demand(&self, source: [RetainedCloneRef<'_, String>; N], body: usize, max: u64) -> Result<u64, ValueError> {
        self.advance_targets_work_demand(source.map(RetainedDiagnosticTarget::Original), body, max)
    }

    pub fn advance_targets_work_demand(&self, sources: [RetainedDiagnosticTarget<'_>; N], body: usize, max: u64) -> Result<u64, ValueError> {
        let action = self.action(sources)?;
        let check = self.check_work(action)?;
        let child_max = max.saturating_sub(check);
        let work = match action {
            Action::Capture => self.slots[self.slot].capture_work_demand(sources[self.slot])?,
            Action::CopyTarget(source) => self.target.as_ref().ok_or_else(invalid)?.work_demand(source, body, child_max)?,
            Action::Render => self.render.as_ref().ok_or_else(invalid)?.work_demand(sources, self.original_rows()?, body, child_max)?,
            Action::Done => 0,
            _ => 1,
        };
        let total = work.checked_add(check).ok_or_else(capacity_error)?;
        Ok(if work != 0 && total <= max { total } else { 0 })
    }

    pub fn advance_into<'r>(&mut self, sources: [RetainedCloneRef<'_, String>; N], body: usize, max: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.advance_reply(sources.map(RetainedDiagnosticTarget::Original), body, max, effect, reply, false)
    }

    pub fn recover_advance_into<'r>(&mut self, sources: [RetainedCloneRef<'_, String>; N], body: usize, max: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.advance_reply(sources.map(RetainedDiagnosticTarget::Original), body, max, effect, reply, true)
    }

    pub fn advance_targets_into<'r>(&mut self, sources: [RetainedDiagnosticTarget<'_>; N], body: usize, max: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.advance_reply(sources, body, max, effect, reply, false)
    }

    pub fn recover_advance_targets_into<'r>(&mut self, sources: [RetainedDiagnosticTarget<'_>; N], body: usize, max: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.advance_reply(sources, body, max, effect, reply, true)
    }

    fn advance_reply<'r>(&mut self, sources: [RetainedDiagnosticTarget<'_>; N], body: usize, max: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        let base = effect.performed_work();
        let grant = effect.grant();
        let mut work = 0;
        let result: Result<RetainedCloneStep, RetirementPollExit> = (|| {
            let action = self.action(sources)?;
            if matches!(action, Action::Done) { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if !recover {
                if !self.flight.idle() { return Err(invalid().into()); }
                let selected = self.advance_targets_work_demand(sources, body, max)?;
                let demand = self.target_demand(sources, body, max)?;
                if selected == 0 || !retained_mutation_demand_fits(demand, grant) {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                if let Some(slot) = self.checked_slot(action) {
                    let checked = self.slots[slot].check(sources[slot], effect);
                    work += checked.work;
                    if checked.result? != Some(true) { return Err(invalid().into()); }
                }
            }

            let child_max = max.saturating_sub(self.check_work(action)?);
            if let Action::CopyTarget(source) = action {
                let target = self.target.as_mut().ok_or_else(invalid)?;
                let step = retained_routed!(self.flight, effect, recover, 1, body, child_max, None,
                    work, |r| target.advance_into(source, body, child_max, effect, r),
                    target.recover_advance_into(source, body, child_max, effect, r))?;
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            if let Action::Render = action {
                let rows = self.list.as_ref().map(Vec::as_slice).or_else(|| (self.list_len == 0).then_some(&[][..])).ok_or_else(invalid)?;
                let render = self.render.as_mut().ok_or_else(invalid)?;
                let step = retained_routed!(self.flight, effect, recover, 2, body, child_max, None,
                    work, |r| render.advance_into(sources, rows, body, child_max, effect, r),
                    render.recover_advance_into(sources, rows, body, child_max, effect, r))?;
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            if recover { return Err(invalid().into()); }
            if let Action::Capture = action {
                let nested = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - size_of::<usize>(), ..grant };
                let turn = self.slots[self.slot].capture(sources[self.slot], &mut effect.nested(nested));
                work += turn.work;
                let Some(progress) = turn.result? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
                if !self.slots[self.slot].is_bound() { return Ok(RetainedCloneStep::Progress(progress)); }
                self.slot += 1;
                return Ok(RetainedCloneStep::Progress(add_receipt(progress, size_of::<usize>())?));
            }

            let demand = self.target_demand(sources, body, max)?;
            work += 1;
            let progress = self.advance_owned(action, demand, grant)?;
            if !progress.fits(grant) {
                return Err(invalid().with_retained_progress(progress).into());
            }
            Ok(if self.phase == Phase::Done { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })();
        if let Ok(step) = &result {
            let bytes = step.progress().retained_capacity_bytes;
            if bytes != 0 && effect.actual().is_none() { *effect.actual() = Some(bytes); }
        }
        conclude(effect, base, result, work, |step| step.progress(), reply)
    }

    fn advance_owned(&mut self, action: Action<'_>, demand: RetirementDemand, grant: RetainedCloneGrant) -> Result<Progress, ValueError> {
        let mut progress = copied(demand);
        match action {
            Action::BindReady => {
                self.slot = 0;
                self.phase = Phase::Message;
            }
            Action::Address => {
                let mut address = Vec::new();
                address.try_reserve_exact(demand.capacity_bytes / size_of::<String>()).map_err(|_| capacity_error())?;
                progress.retained_capacity_bytes = address.capacity() * size_of::<String>();
                *self.address = Some(address);
                self.phase = Phase::List;
            }
            Action::UseList => {
                *self.address = self.list.take();
                self.phase = Phase::Slots;
            }
            Action::MoveRow => {
                let row = self.list.as_mut().and_then(|rows| rows.get_mut(self.list_at)).ok_or_else(invalid)?;
                let address = self.address.as_mut().ok_or_else(invalid)?;
                if address.len() == address.capacity() { return Err(invalid()); }
                address.push(std::mem::take(row));
                self.list_at += 1;
            }
            Action::ReleaseList => {
                let mut rows = self.list.take().ok_or_else(invalid)?;
                assert_eq!(self.list_at, rows.len());
                unsafe { rows.set_len(0); }
                drop(rows);
                progress.released_bytes = demand.release_bytes;
                self.phase = Phase::Slots;
            }
            Action::ListReady => self.phase = Phase::Slots,
            Action::TargetReady => self.phase = Phase::Code,
            Action::Skip => self.slot += 1,
            Action::NewTarget(source) => self.target = Some(OwnedTarget::new(source)),
            Action::MoveTarget => {
                if self.phase == Phase::Slots {
                    let address = self.address.as_ref().ok_or_else(invalid)?;
                    if address.len() == address.capacity() { return Err(invalid()); }
                }
                let target = self.target.as_mut().ok_or_else(invalid)?;
                let (text, _) = target.take(grant)?.ok_or_else(invalid)?;
                self.target = None;
                if self.phase == Phase::Slots {
                    self.address.as_mut().expect("checked diagnostic address").push(text);
                    self.slot += 1;
                } else {
                    *self.code = Some(text);
                    self.phase = Phase::Rows;
                }
            }
            Action::NewRender => {
                self.render = Some(DiagnosticRender::new(self.spec()?, self.list_len,
                    self.list_total.unwrap_or(self.list_len)));
            }
            Action::MoveRender => {
                let render = self.render.as_mut().ok_or_else(invalid)?;
                let (text, _) = render.take(grant)?.ok_or_else(invalid)?;
                *self.message = Some(text);
                self.render = None;
                self.phase = Phase::Address;
            }
            Action::Rows => {
                let mut rows = Vec::new();
                rows.try_reserve_exact(1).map_err(|_| capacity_error())?;
                progress.retained_capacity_bytes = rows.capacity() * size_of::<MutationMessage>();
                *self.rows = Some(rows);
                self.phase = Phase::Publish;
            }
            Action::Publish => {
                let level = self.spec()?.level;
                let mut rows = self.rows.take().expect("allocated diagnostic row");
                rows.push(MutationMessage {
                    level, code: FaultCode(self.code.take().expect("complete diagnostic code")),
                    message: self.message.take().expect("complete diagnostic text"),
                    target: self.address.take().expect("complete diagnostic address"),
                    op_index: None,
                });
                *self.ledger = Some(MutationMessageLedgerRetirement::new(String::new(), rows));
                self.phase = Phase::Done;
            }
            _ => return Err(invalid()),
        }
        Ok(progress)
    }

    /// 📤️ Quotes transfer only after the row is complete and still owned.
    pub fn take_work_demand(&self) -> Result<u64, ValueError> {
        if self.phase != Phase::Done || self.closing || self.transferred || !self.flight.idle() {
            return Err(invalid());
        }
        Ok(1)
    }

    pub fn take(&mut self, grant: RetainedCloneGrant) -> RetainedWorkOutcome<Option<(Vec<MutationMessage>, Progress)>, OriginalRetirementFailure> {
        let mut work = 0;
        let result = (|| {
            self.take_work_demand()?;
            let result = self.ledger.as_mut().ok_or_else(invalid)?.take_messages_controlled(grant)?;
            if result.is_some() { self.transferred = true; work = 1; }
            Ok(result)
        })();
        RetainedWorkOutcome { work, result }
    }

    /// 🔄️ Quotes moving the single row and freeing the one-row diagnostic vector.
    pub fn take_into_demand() -> RetirementDemand {
        RetirementDemand { release_bytes: size_of::<MutationMessage>(), ..quote(size_of::<MutationMessage>()) }
    }

    pub fn take_into(&mut self, destination: &mut Vec<MutationMessage>, grant: RetainedCloneGrant)
        -> RetainedWorkOutcome<Option<Progress>, OriginalRetirementFailure> {
        let mut work = 0;
        let result = (|| {
            self.take_work_demand()?;
            let result = self.ledger.as_mut().ok_or_else(invalid)?.take_one_into_controlled(destination, grant)?;
            if result.is_some() { self.transferred = true; work = 1; }
            Ok(result)
        })();
        RetainedWorkOutcome { work, result }
    }

    /// 🛑️ Begins paid retirement of the current original child and pending output.
    pub fn begin_close(&mut self) {
        self.closing = true;
        if let Some(target) = self.target.as_mut() { target.begin_close(); }
        if let Some(render) = self.render.as_mut() { render.begin_close(); }
    }

    fn close_child(&self) -> Option<CloseChild> {
        if self.target.as_ref().is_some_and(|target| !target.terminal_is_empty()) { return Some(CloseChild::Target); }
        if self.render.as_ref().is_some_and(|render| !render.terminal_is_empty()) { return Some(CloseChild::Render); }
        if self.close_slot < N {
            let slot = &self.slots[self.close_slot];
            let has_authority = match self.close_phase {
                CloseSlot::Alias => !slot.alias_is_released(),
                CloseSlot::Identity => !slot.terminal_is_empty(),
                CloseSlot::Begin | CloseSlot::Advance => false,
            };
            return has_authority.then_some(CloseChild::Slot);
        }
        (!self.retirement.is_empty()).then_some(CloseChild::Retirement)
    }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Err(invalid()); }
        match self.close_child() {
            Some(CloseChild::Target) => return self.target.as_ref().ok_or_else(invalid)?.close_demand(body),
            Some(CloseChild::Render) => return self.render.as_ref().ok_or_else(invalid)?.close_demand(body),
            Some(CloseChild::Slot) => return self.slots[self.close_slot].close_demand(body),
            Some(CloseChild::Retirement) => return self.retirement.next_owner_demands::<String>(false, &None, body),
            None => {}
        }
        if self.close_slot < N {
            let bytes = match self.close_phase {
                CloseSlot::Begin => size_of::<bool>(),
                CloseSlot::Alias | CloseSlot::Identity => 0,
                CloseSlot::Advance => size_of::<usize>(),
            };
            return Ok(quote(size_of::<CloseSlot>() + bytes));
        }
        if self.list.is_some() || self.address.is_some() { return self.retirement.next_owner_demands::<Vec<String>>(true, &None, body); }
        if self.code.is_some() || self.message.is_some() { return self.retirement.next_owner_demands::<String>(true, &None, body); }
        if self.rows.is_some() {
            return Ok(quote(size_of::<MutationMessageLedgerRetirement>() + size_of::<Vec<MutationMessage>>()));
        }
        if let Some(ledger) = self.ledger.as_ref() {
            return Ok(RetirementDemand {
                copy_bytes: ledger.next_copy_byte_demand(),
                capacity_bytes: ledger.next_capacity_byte_demand(body)?,
                release_bytes: ledger.next_release_byte_demand()?,
                depth: ledger.next_depth_demand()?,
            });
        }
        Ok(Default::default())
    }

    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if !self.closing { return Err(invalid()); }
        match self.close_child() {
            Some(CloseChild::Target) => return self.target.as_ref().ok_or_else(invalid)?.close_work_demand(body),
            Some(CloseChild::Render) => return self.render.as_ref().ok_or_else(invalid)?.close_work_demand(body),
            Some(CloseChild::Slot) => return self.slots[self.close_slot].close_work_demand(body),
            Some(CloseChild::Retirement) => return self.retirement.next_owner_work::<String>(false, &None, body),
            None => {}
        }
        if self.close_slot < N { return Ok(1); }
        if self.list.is_some() || self.address.is_some() { return self.retirement.next_owner_work::<Vec<String>>(true, &None, body); }
        if self.code.is_some() || self.message.is_some() { return self.retirement.next_owner_work::<String>(true, &None, body); }
        Ok(u64::from(self.rows.is_some() || self.ledger.is_some()))
    }

    pub fn requires_original_birth(&self) -> bool {
        if !self.closing || !self.flight.idle() { return false; }
        match self.close_child() {
            Some(CloseChild::Target) => self.target.as_ref().is_some_and(OwnedTarget::requires_original_birth),
            Some(CloseChild::Render) => self.render.as_ref().is_some_and(DiagnosticRender::requires_original_birth),
            Some(CloseChild::Slot) => self.slots[self.close_slot].requires_original_birth(),
            Some(CloseChild::Retirement) => self.retirement.requires_original_birth(),
            None => false,
        }
    }

    pub fn requires_original_control(&self) -> bool {
        if let Some(loaned) = self.flight.loaned() { return loaned; }
        if !self.closing { return false; }
        match self.close_child() {
            Some(CloseChild::Target) => self.target.as_ref().is_some_and(OwnedTarget::requires_original_control),
            Some(CloseChild::Render) => self.render.as_ref().is_some_and(DiagnosticRender::requires_original_control),
            Some(CloseChild::Slot) => self.slots[self.close_slot].requires_original_control(),
            Some(CloseChild::Retirement) => self.retirement.requires_original_control(),
            None => false,
        }
    }

    pub fn close_original_birth_step(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if self.requires_original_birth() {
            match self.close_child() {
                Some(CloseChild::Target) => return self.target.as_mut().expect("selected target birth").close_original_birth_step(loan, grant),
                Some(CloseChild::Render) => return self.render.as_mut().expect("selected message birth").close_original_birth_step(loan, grant),
                Some(CloseChild::Slot) => return self.slots[self.close_slot].close_original_birth_step(loan, grant),
                Some(CloseChild::Retirement) => return self.retirement.step_original_birth(loan, grant),
                None => {}
            }
        }
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 })
    }

    pub fn close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.close_reply(None, body, effect, reply, false)
    }

    pub fn recover_close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.close_reply(None, body, effect, reply, true)
    }

    pub fn close_original_into<'r>(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, body: usize,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.close_reply(Some(loan), body, effect, reply, false)
    }

    pub fn recover_close_original_into<'r>(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, body: usize,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.close_reply(Some(loan), body, effect, reply, true)
    }

    fn close_reply<'r>(&mut self, mut original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        let base = effect.performed_work();
        let grant = effect.grant();
        let mut work = 0;
        let result: Result<RetainedCloneStep, RetirementPollExit> = (|| {
            if !self.closing { return Err(invalid().into()); }
            let route = if recover {
                self.flight.route().ok_or_else(invalid)?
            } else {
                if !self.flight.idle() || self.requires_original_birth() { return Err(invalid().into()); }
                let demand = self.close_demand(body)?;
                if !retained_mutation_demand_fits(demand, grant) || effect.remaining_work_units()? < self.close_work_demand(body)? {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                let Some(child) = self.close_child() else {
                    return self.close_owned(demand, effect, &mut work);
                };
                let loaned = self.requires_original_control();
                if loaned && original.is_none() { return Err(invalid().into()); }
                match child {
                    CloseChild::Slot => 3 + u8::from(loaned),
                    CloseChild::Target => 5 + u8::from(loaned),
                    CloseChild::Render => 7 + u8::from(loaned),
                    CloseChild::Retirement => 9 + u8::from(loaned),
                }
            };
            let loaned = matches!(route, 4 | 6 | 8 | 10);
            macro_rules! close_child {
                ($child:expr) => {{
                    let child = $child;
                    let loan = if loaned { original.as_deref_mut() } else { None };
                    retained_routed!(self.flight, effect, recover, route, body, 0, loan, work, |r|
                        if loaned {
                            child.close_original_into(original.as_deref_mut().ok_or_else(invalid)?, body, effect, r)
                        } else { child.close_into(body, effect, r) },
                        if loaned {
                            child.recover_close_original_into(original.as_deref_mut().ok_or_else(invalid)?, body, effect, r)
                        } else { child.recover_close_into(body, effect, r) })?
                }};
            }
            let step = match route {
                3 | 4 => close_child!(&mut self.slots[self.close_slot]),
                5 | 6 => close_child!(self.target.as_mut().ok_or_else(invalid)?),
                7 | 8 => close_child!(self.render.as_mut().ok_or_else(invalid)?),
                9 | 10 => {
                    let loan = if loaned { original.as_deref_mut() } else { None };
                    retained_routed!(self.flight, effect, recover, route, body, 0, loan, work, |r|
                        if loaned {
                            self.retirement.step_original_into(original.as_deref_mut().ok_or_else(invalid)?, body, effect, r)
                        } else { self.retirement.step_into(body, effect, r) },
                        if loaned {
                            self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(invalid)?, body, effect, r)
                        } else { self.retirement.recover_step_into(body, effect, r) })?
                }
                _ => return Err(invalid().into()),
            };
            Ok(self.close_progress(step.progress()))
        })();
        conclude(effect, base, result, work, |step| step.progress(), reply)
    }

    fn close_owned(&mut self, demand: RetirementDemand, effect: &mut RetainedAllocationEffect<'_>,
        work: &mut u128) -> Result<RetainedCloneStep, RetirementPollExit> {
        if self.close_slot < N {
            self.close_phase = match self.close_phase {
                CloseSlot::Begin => {
                    self.slots[self.close_slot].begin_close();
                    CloseSlot::Alias
                }
                CloseSlot::Alias => CloseSlot::Identity,
                CloseSlot::Identity => CloseSlot::Advance,
                CloseSlot::Advance => {
                    self.close_slot += 1;
                    CloseSlot::Begin
                }
            };
            *work += 1;
            return Ok(self.close_progress(copied(demand)));
        }
        macro_rules! retire {
            ($slot:ident) => {
                if self.$slot.is_some() {
                    let turn = self.retirement.begin_granted(&mut self.$slot, effect);
                    *work += turn.work;
                    return Ok(self.close_progress(turn.result?.map(|step| step.progress()).unwrap_or_default()));
                }
            };
        }
        retire!(list);
        retire!(address);
        retire!(code);
        retire!(message);
        if let Some(rows) = self.rows.take() {
            *self.ledger = Some(MutationMessageLedgerRetirement::new(String::new(), rows));
            *work += 1;
            return Ok(self.close_progress(copied(demand)));
        }
        if let Some(ledger) = self.ledger.as_mut() {
            let step = ledger.close_step(effect.grant());
            *work += u128::from(ledger.last_turn_work());
            let progress = step?.progress();
            if ledger.terminal_is_empty() { *self.ledger = None; }
            return Ok(self.close_progress(progress));
        }
        Ok(RetainedCloneStep::Complete(Default::default()))
    }

    fn close_progress(&self, progress: Progress) -> RetainedCloneStep {
        if self.terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }
    }

    /// 🫙️ Reports that no partially built output or original slot authority remains.
    pub fn terminal_is_empty(&self) -> bool {
        (self.closing && self.close_slot == N)
            && self.target.as_ref().is_none_or(OwnedTarget::terminal_is_empty)
            && self.render.as_ref().is_none_or(DiagnosticRender::terminal_is_empty)
            && self.list.is_none() && self.address.is_none() && self.code.is_none()
            && self.message.is_none() && self.rows.is_none() && self.ledger.is_none()
            && self.retirement.is_empty() && self.flight.idle()
    }
}

impl<const N: usize> Drop for RetainedDiagnosticPreparation<N> {
    fn drop(&mut self) {
        let empty = self.terminal_is_empty();
        let unstarted = self.is_unstarted();
        assert!(std::thread::panicking() || empty || unstarted, "diagnostic preparation requires paid retirement");
        if empty || unstarted {
            unsafe {
                ManuallyDrop::drop(&mut self.list);
                ManuallyDrop::drop(&mut self.address);
                ManuallyDrop::drop(&mut self.code);
                ManuallyDrop::drop(&mut self.message);
                ManuallyDrop::drop(&mut self.rows);
                ManuallyDrop::drop(&mut self.ledger);
            }
        }
    }
}
