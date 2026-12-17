//! 🤝️ Paid custody of a ToolRun observer on one mounted FEM worker.

use std::mem::size_of;
use semio_framework_job::{InteractiveJobCloseStep, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_tool_run::{ToolRunIdentity, shared_work::{SharedWorkIdentity, SharedWorkStatus, SharedWorkUpdate}};
use semio_framework_value::retirement::controlled::ControlledRetirement;

pub trait FemMountedWorker: Copy + PartialEq {
    fn shared_work_identity(self, revision: [u8; 32]) -> SharedWorkIdentity;
}

pub struct MountedToolSubscription<W: FemMountedWorker> {
    pub run: ToolRunIdentity,
    pub worker: W,
    slot: semio_plugin::SharedWorkActorSlot,
    owned_port: Option<semio_plugin::ToolRunJobPort>,
    retirement: Option<ControlledRetirement<semio_plugin::ToolRunJobPort>>,
    phase: u8,
    sequence: u64,
    terminal: bool,
}

impl<W: FemMountedWorker> MountedToolSubscription<W> {
    pub fn admit(run: ToolRunIdentity, worker: W, port: &semio_plugin::ToolRunJobPort, grant: RetainedCloneGrant) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let bytes = size_of::<Option<Self>>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(None); }
        let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - bytes, ..grant };
        let mut slot = semio_plugin::SharedWorkActorSlot::default();
        let identity = worker.shared_work_identity(run.base_revision);
        let Some(mut progress) = slot.admit(run, identity, port, child)? else { return Ok(None) };
        progress.copied_bytes += bytes;
        Ok(Some((Self { run, worker, slot, owned_port: None, retirement: None, phase: 0, sequence: 0, terminal: false }, progress)))
    }

    pub fn pending_terminal(&self) -> bool { self.phase == 0 && !self.terminal }

    pub fn publish(&mut self, stage: u16, completed: u64, total: Option<u64>, status: SharedWorkStatus, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.phase != 0 || self.terminal { return Ok(Some(Default::default())); }
        let bytes = size_of::<u64>() + size_of::<bool>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes { return Ok(None); }
        let sequence = self.sequence.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "mounted ToolRun progress sequence exhausted"))?;
        let update = SharedWorkUpdate { sequence, stage, completed, total, status, reason: None };
        let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - bytes, ..grant };
        let Some(mut progress) = self.slot.publish(update, child)? else { return Ok(None) };
        self.sequence = sequence;
        self.terminal = status != SharedWorkStatus::Running;
        progress.copied_bytes += bytes;
        Ok(Some(progress))
    }

    pub fn retry(&mut self, run: ToolRunIdentity, worker: W, port: &semio_plugin::ToolRunJobPort, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.run != run || self.worker != worker || self.phase != 0 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "mounted ToolRun subscriber changed its original worker")); }
        let identity = worker.shared_work_identity(run.base_revision);
        self.slot.admit(run, identity, port, grant)
    }

    pub fn close_demand(&self, _body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(match self.phase {
            0 => RetirementDemand { copy_bytes: size_of::<semio_framework_tool_run::shared_work::SharedWorkMailbox>() + 3 * size_of::<bool>(), depth: 1, ..Default::default() },
            1 => RetirementDemand { copy_bytes: size_of::<semio_framework_tool_run::shared_work::SharedWorkMailbox>() + size_of::<u8>(), depth: 1, ..Default::default() },
            2 => RetirementDemand { copy_bytes: size_of::<Option<(ToolRunIdentity, SharedWorkIdentity)>>() + 2 * size_of::<Option<semio_plugin::ToolRunJobPort>>() + 2 * size_of::<bool>(), depth: 1, ..Default::default() },
            3 => RetirementDemand { copy_bytes: size_of::<Option<semio_plugin::ToolRunJobPort>>() + size_of::<Option<ControlledRetirement<semio_plugin::ToolRunJobPort>>>() + size_of::<u8>(), depth: 1, ..Default::default() },
            4 => { let retirement = self.retirement.as_ref().expect("retirement phase retains its original port"); if retirement.terminal_is_empty() { RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<semio_plugin::ToolRunJobPort>>>() + size_of::<u8>(), depth: 1, ..Default::default() } } else { retirement.next_demand(4096)? } },
            _ => RetirementDemand::default(),
        })
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let demand = self.close_demand(grant.maximum_copy_bytes)?;
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
        match self.phase {
            0 => {
                let Some(progress) = self.slot.detach(grant)? else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); };
                if progress != RetainedCloneProgress::default() { cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(InteractiveJobCloseStep::Pending { progress }); }
                if !self.slot.is_detached() || grant.maximum_items == 0 || grant.maximum_copy_bytes < size_of::<u8>() { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
                self.phase = 1;
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u8>(), ..Default::default() };
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
                Ok(InteractiveJobCloseStep::Pending { progress })
            }
            1 => {
                let Some(progress) = self.slot.retire_binding(grant)? else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); };
                if progress != RetainedCloneProgress::default() { cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(InteractiveJobCloseStep::Pending { progress }); }
                if grant.maximum_items == 0 || grant.maximum_copy_bytes < size_of::<u8>() { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
                self.phase = 2;
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u8>(), ..Default::default() };
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
                Ok(InteractiveJobCloseStep::Pending { progress })
            }
            2 => {
                let extra = size_of::<Option<semio_plugin::ToolRunJobPort>>() + size_of::<u8>();
                if grant.maximum_items == 0 || grant.maximum_copy_bytes < extra { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
                let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant };
                let Some((port, mut progress)) = self.slot.take_owned_port(child)? else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); };
                self.owned_port = Some(port);
                self.phase = 3;
                progress.copied_bytes += extra;
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
                Ok(InteractiveJobCloseStep::Pending { progress })
            }
            3 => {
                let bytes = size_of::<Option<semio_plugin::ToolRunJobPort>>() + size_of::<Option<ControlledRetirement<semio_plugin::ToolRunJobPort>>>() + size_of::<u8>();
                if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
                self.retirement = Some(ControlledRetirement::retain(self.owned_port.take().expect("the original detached port remains retained")));
                self.phase = 4;
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
                Ok(InteractiveJobCloseStep::Pending { progress })
            }
            4 => {
                let retirement = self.retirement.as_mut().expect("retirement phase retains its original port");
                if retirement.terminal_is_empty() {
                    let bytes = size_of::<Option<ControlledRetirement<semio_plugin::ToolRunJobPort>>>() + size_of::<u8>();
                    if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
                    self.retirement = None;
                    self.phase = 5;
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
                    cx.consume_retained(progress)?;
                    cx.consume_fuel(1);
                    return Ok(InteractiveJobCloseStep::Complete { progress });
                }
                semio_framework_job::close_original_effect_step(cx, demand, |effect| retirement.step(4096, effect))
            }
            _ => Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }),
        }
    }

    pub fn terminal_is_empty(&self) -> bool { self.phase == 5 && self.slot.terminal_is_empty() && self.owned_port.is_none() && self.retirement.is_none() }
}
