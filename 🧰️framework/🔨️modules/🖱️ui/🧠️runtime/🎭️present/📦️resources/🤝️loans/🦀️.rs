//! 🤝️ Paid local native page loans travel beside document aliases and prepared mesh uploads.

use super::*;

#[path = "../📤️transport/🦀️.rs"]
mod transport;
pub use transport::*;

pub enum UiNativeResourceClaim<'a> {
    Owner(&'a Mesh3dResourceOwner),
    Loan(&'a Mesh3dResourceLoan),
}

pub struct UiNativeResourceSource<'a> {
    pub surface: &'a ui_contract::UiText,
    pub mesh_key: &'a ui_contract::UiText,
    pub claim: UiNativeResourceClaim<'a>,
}

impl UiNativeResourceClaim<'_> {
    fn identity(&self) -> Mesh3dResourceIdentity { match self { Self::Owner(source) => source.identity(), Self::Loan(source) => source.identity() } }
    fn loan(&self, grant: RetainedCloneGrant) -> Result<Option<(Mesh3dResourceLoan, RetainedCloneProgress)>, Mesh3dFault> { match self { Self::Owner(source) => source.loan(grant), Self::Loan(source) => source.loan(grant) } }
}

pub trait UiNativeResourceLoanSource {
    fn native_resource_count(&self) -> usize;
    fn native_resource_source_identity(&self) -> Option<usize>;
    fn native_resource_source_work_demand(&self, index: usize) -> Result<u64, semio_framework_value::ValueError>;
    fn native_resource_source(&self, index: usize) -> Option<UiNativeResourceSource<'_>>;
}

impl UiNativeResourceLoanSource for UiNativeResources {
    fn native_resource_count(&self) -> usize { self.rows.len() }
    fn native_resource_source_work_demand(&self, index: usize) -> Result<u64, semio_framework_value::ValueError> { self.rows.get_source_work_demand(index).map_err(semio_framework_value::ValueError::from) }
    fn native_resource_source_identity(&self) -> Option<usize> { self.rows.get(0).map(|row| row as *const UiNativeMeshResource as usize) }
    fn native_resource_source(&self, index: usize) -> Option<UiNativeResourceSource<'_>> {
        self.rows.get(index).map(|row| UiNativeResourceSource { surface: &row.surface, mesh_key: &row.mesh_key, claim: UiNativeResourceClaim::Owner(&row.owner) })
    }
}

#[derive(Debug)]
pub struct UiNativeMeshLoan {
    pub surface: ui_contract::UiText,
    pub mesh_key: ui_contract::UiText,
    pub loan: Mesh3dResourceLoan,
}

#[derive(Debug, Default)]
pub struct UiNativeResourceLoans {
    rows: ui_contract::UiFixedList<UiNativeMeshLoan, UI_NATIVE_RESOURCE_CAPACITY>,
    source: Option<(Option<usize>, usize)>,
    next_source: usize,
    pending: Option<UiNativeMeshLoan>,
    phase: u8,
    copied: usize,
    complete: bool,
    closing: bool,
    pending_failure: Option<UiNativeResourceTurnFailure>,
    failure_place: UiNativeFailurePlace,
}

impl UiNativeResourceLoanSource for UiNativeResourceLoans {
    fn native_resource_count(&self) -> usize { self.rows.len() }
    fn native_resource_source_work_demand(&self, index: usize) -> Result<u64, semio_framework_value::ValueError> { self.rows.get_source_work_demand(index).map_err(semio_framework_value::ValueError::from) }
    fn native_resource_source_identity(&self) -> Option<usize> { self.rows.get(0).map(|row| row as *const UiNativeMeshLoan as usize) }
    fn native_resource_source(&self, index: usize) -> Option<UiNativeResourceSource<'_>> {
        self.rows.get(index).map(|row| UiNativeResourceSource { surface: &row.surface, mesh_key: &row.mesh_key, claim: UiNativeResourceClaim::Loan(&row.loan) })
    }
}

fn return_native_loan_on_original(loan: &mut Mesh3dResourceLoan, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<bool>, semio_framework_job::OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<ui_scene::math::Mesh3dLease>>() + std::mem::size_of::<usize>(), depth: 1, ..Default::default() };
    let Some((turn, _)) = cx.with_original_source_effect(grant, |_, effect| {
        let before = effect.performed_boundary();
        let result = (|| {
            if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())); }
            match loan.return_step(effect.grant()) {
                Ok(step) if step.complete => Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })),
                Ok(_) | Err(Mesh3dFault::Busy) => Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())),
                Err(error) => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, mesh_fault_name(error))),
            }
        })();
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(before).expect("same native loan return") }
    })? else { return Ok(None) };
    semio_framework_job::receive_original_retained_work(cx, turn)?;
    Ok(Some(false))
}

impl UiNativeResourceLoans {
    pub fn len(&self) -> usize { self.rows.len() }

    pub fn row(&self, index: usize) -> Option<&UiNativeMeshLoan> { self.rows.get(index) }

    pub fn capture_complete(&self) -> bool { self.complete && !self.closing }

    pub fn capture_step<S: UiNativeResourceLoanSource + ?Sized>(&mut self, source: &S, grant: RetainedCloneGrant) -> Result<Mesh3dOwnershipStep, UiNativeResourceFailure> {
        if self.closing { return Err(UiNativeResourceFailure::Mesh(Mesh3dFault::Closing)); }
        if self.complete { return Ok(Mesh3dOwnershipStep { complete: true, ..Default::default() }); }
        let identity = (source.native_resource_source_identity(), source.native_resource_count());
        if self.source.is_some_and(|original| original != identity) { return Err(UiNativeResourceFailure::Mesh(Mesh3dFault::Stale)); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(Mesh3dOwnershipStep::default()); }
        if self.source.is_none() {
            self.source = Some(identity);
            return Ok(Mesh3dOwnershipStep { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() }, ..Default::default() });
        }
        if self.next_source == identity.1 {
            self.source = None;
            self.complete = true;
            return Ok(Mesh3dOwnershipStep { complete: true, progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } });
        }
        let original = source.native_resource_source(self.next_source).ok_or(UiNativeResourceFailure::Mesh(Mesh3dFault::Stale))?;
        if let Some(pending) = self.pending.as_ref() {
            if pending.loan.identity() != original.claim.identity() { return Err(UiNativeResourceFailure::Mesh(Mesh3dFault::Stale)); }
        } else {
            let Some((loan, progress)) = original.claim.loan(grant).map_err(UiNativeResourceFailure::Mesh)? else { return Ok(Mesh3dOwnershipStep::default()); };
            self.pending = Some(UiNativeMeshLoan { surface: Default::default(), mesh_key: Default::default(), loan });
            self.phase = 0;
            self.copied = 0;
            return Ok(Mesh3dOwnershipStep { progress, ..Default::default() });
        }
        if self.phase < 2 {
            let text = if self.phase == 0 { original.surface.as_str() } else { original.mesh_key.as_str() };
            let end = self.copied.checked_add(grant.maximum_copy_bytes.min(text.len().saturating_sub(self.copied))).ok_or(UiNativeResourceFailure::Mesh(Mesh3dFault::ByteCapacity))?;
            let mut end = end;
            while end > self.copied && !text.is_char_boundary(end) { end -= 1; }
            if end == self.copied && self.copied != text.len() { return Ok(Mesh3dOwnershipStep::default()); }
            let pending = self.pending.as_mut().unwrap();
            let target = if self.phase == 0 { &mut pending.surface } else { &mut pending.mesh_key };
            std::fmt::Write::write_str(target, &text[self.copied..end]).map_err(|_| UiNativeResourceFailure::Mesh(Mesh3dFault::ByteCapacity))?;
            let bytes = end - self.copied;
            self.copied = end;
            if self.copied == text.len() { self.phase += 1; self.copied = 0; }
            return Ok(Mesh3dOwnershipStep { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }, ..Default::default() });
        }
        if !self.rows.has_reserved_slot() {
            let bytes = self.rows.next_allocation_bytes().map_err(UiNativeResourceFailure::Storage)?;
            if grant.maximum_capacity_bytes < bytes { return Ok(Mesh3dOwnershipStep::default()); }
            let step = self.rows.try_reserve_one(grant.maximum_capacity_bytes).map_err(UiNativeResourceFailure::Allocation)?;
            return Ok(Mesh3dOwnershipStep { progress: RetainedCloneProgress { copied_items: usize::from(step.progressed), retained_capacity_bytes: step.allocated_bytes, ..Default::default() }, ..Default::default() });
        }
        if let Err(original) = self.rows.try_push_reserved(self.pending.take().unwrap()) {
            self.pending = Some(original);
            return Err(UiNativeResourceFailure::Mesh(Mesh3dFault::ItemCapacity));
        }
        self.next_source += 1;
        Ok(Mesh3dOwnershipStep { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() }, ..Default::default() })
    }

    pub fn capture_step_on_original<S: UiNativeResourceLoanSource + ?Sized>(&mut self, source: &S, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<bool>, semio_framework_job::OriginalTurnFailure> {
        if self.pending_failure.is_some() { return admit_native_resource_failure(&mut self.pending_failure, &mut self.failure_place, cx); }
        if self.capture_complete() { return Ok(Some(true)); }
        if self.closing { return Err(native_projection_refusal().into()); }
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(None); }
        let count = source.native_resource_count();
        let mut work = if count == 0 { 1 } else { source.native_resource_source_work_demand(0)?.checked_add(1).ok_or_else(native_projection_refusal)? };
        if self.pending.is_some() { work = work.checked_add(source.native_resource_source_work_demand(self.next_source)?).ok_or_else(native_projection_refusal)?; }
        if cx.fuel_remaining() < work { return Ok(None); }
        cx.consume_fuel(work);
        let identity = (source.native_resource_source_identity(), count);
        if self.source.is_some_and(|original| original != identity) { return Err(native_projection_refusal().into()); }
        if let Some(pending) = self.pending.as_ref() {
            let original = source.native_resource_source(self.next_source).ok_or_else(native_projection_refusal)?;
            if pending.loan.identity() != original.claim.identity() { return Err(native_projection_refusal().into()); }
        }
        if self.source.is_none() {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<(Option<usize>, usize)>>(), depth: 1, ..Default::default() };
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.source = Some(identity);
            return Ok(Some(false));
        }
        if self.next_source == count {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<(Option<usize>, usize)>>() + std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.source = None;
            self.complete = true;
            return Ok(Some(true));
        }
        if self.pending.is_none() {
            let lookup = source.native_resource_source_work_demand(self.next_source)?;
            if cx.fuel_remaining() < lookup { return Ok(None); }
            cx.consume_fuel(lookup);
            let original = source.native_resource_source(self.next_source).ok_or_else(native_projection_refusal)?;
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<UiNativeMeshLoan>>() + std::mem::size_of::<usize>() * 2 + std::mem::size_of::<u8>(), depth: 1, ..Default::default() };
            let Some((turn, _)) = cx.with_original_source_effect(grant, |_, effect| {
                let before = effect.performed_boundary();
                let result: Result<_, semio_framework_value::ValueError> = (|| {
                    if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())); }
                    match original.claim.loan(effect.grant()) {
                        Ok(Some((loan, _))) => {
                            self.pending = Some(UiNativeMeshLoan { surface: Default::default(), mesh_key: Default::default(), loan });
                            self.phase = 0;
                            self.copied = 0;
                            Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                        }
                        Ok(None) | Err(Mesh3dFault::Busy) => Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())),
                        Err(error) => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, mesh_fault_name(error))),
                    }
                })();
                semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(before).expect("same native loan issue") }
            })? else { return Ok(None) };
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            return Ok(Some(false));
        }
        if self.phase < 2 {
            let lookup = source.native_resource_source_work_demand(self.next_source)?;
            if cx.fuel_remaining() < lookup { return Ok(None); }
            cx.consume_fuel(lookup);
            let original = source.native_resource_source(self.next_source).ok_or_else(native_projection_refusal)?;
            let text_source = if self.phase == 0 { original.surface } else { original.mesh_key };
            let validation_work = text_source.len() as u64;
            if cx.fuel_remaining() < validation_work { return Ok(None); }
            cx.consume_fuel(validation_work);
            let text = text_source.as_str();
            let fixed = std::mem::size_of::<usize>() + std::mem::size_of::<u8>() + std::mem::size_of::<u16>();
            let budget = grant.maximum_copy_bytes.saturating_sub(fixed).min(cx.fuel_remaining().saturating_sub(4) as usize);
            let mut end = self.copied.checked_add(budget.min(text.len().saturating_sub(self.copied))).ok_or_else(native_projection_refusal)?;
            while end > self.copied && !text.is_char_boundary(end) { end -= 1; }
            if end == self.copied && self.copied != text.len() { return Ok(None); }
            let start = self.copied;
            let bytes = end - start;
            let demand = RetirementDemand { copy_bytes: fixed + bytes, depth: 1, ..Default::default() };
            let work = (bytes as u64).checked_add(4).ok_or_else(native_projection_refusal)?;
            let Some((turn, _)) = cx.with_original_source_effect(grant, |_, effect| {
                let before = effect.performed_boundary();
                let result: Result<_, semio_framework_value::ValueError> = (|| {
                    if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())); }
                    let pending = self.pending.as_mut().expect("native loan copy remains resident");
                    let target = if self.phase == 0 { &mut pending.surface } else { &mut pending.mesh_key };
                    std::fmt::Write::write_str(target, &text[start..end]).map_err(|_| native_projection_refusal())?;
                    self.copied = end;
                    if end == text.len() { self.phase += 1; self.copied = 0; }
                    Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                })();
                semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(before).expect("same native loan text copy") }
            })? else { return Ok(None) };
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            return Ok(Some(false));
        }
        if self.pending.is_some() && self.phase >= 2 && !self.rows.has_reserved_slot() {
            let Some((turn, _)) = cx.with_original_source_effect(grant, |_, effect| {
                let turn = self.rows.try_reserve_one_funded(effect);
                semio_framework_value::RetainedWorkOutcome {
                    work: turn.work,
                    result: turn.result.map(|outcome| match outcome {
                        ui_contract::PagedListReservationOutcome::Denied => semio_framework_value::RetainedCloneStep::Progress(Default::default()),
                        ui_contract::PagedListReservationOutcome::Ready(progress) => semio_framework_value::RetainedCloneStep::Progress(progress),
                    }).map_err(|error| match error {
                        ui_contract::PagedListReservationFailure::Work(error) => error,
                        ui_contract::PagedListReservationFailure::Allocation { error, copied_bytes } => semio_framework_value::ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress {
                            copied_items: usize::from(error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default()
                        }),
                    }),
                }
            })? else { return Ok(None) };
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            return Ok(Some(false));
        }
        if self.pending.is_some() && self.phase >= 2 {
            let mut demand = self.rows.push_reserved_source_demand().map_err(semio_framework_value::ValueError::from)?;
            let work = self.rows.push_reserved_source_work_demand().map_err(semio_framework_value::ValueError::from)?.checked_add(1).ok_or_else(native_projection_refusal)?;
            demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<usize>()).ok_or_else(native_projection_refusal)?;
            let Some((turn, _)) = cx.with_original_source_effect(grant, |_, effect| {
                let before = effect.performed_boundary();
                let result: Result<_, semio_framework_value::ValueError> = (|| {
                    if !effect.funds(demand, work)? { return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())); }
                    let mut child = effect.grant();
                    child.maximum_copy_bytes -= std::mem::size_of::<usize>();
                    let step = self.rows.push_reserved_effect(&mut self.pending, &mut effect.nested(child));
                    let mut progress = step.result?.progress();
                    if self.pending.is_none() {
                        assert!(effect.performed(1).expect("sealed native loan index work"));
                        self.next_source += 1;
                        progress.copied_bytes += std::mem::size_of::<usize>();
                    }
                    Ok(semio_framework_value::RetainedCloneStep::Progress(progress))
                })();
                semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(before).expect("same native loan row insertion") }
            })? else { return Ok(None) };
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            return Ok(Some(false));
        }
        let result = self.capture_step(source, grant);
        let progress = match &result { Ok(step) => step.progress, Err(primary) => primary.retained_progress() };
        if progress != RetainedCloneProgress::default() || result.is_err() { cx.consume_fuel(1); }
        let receipt_refusal = cx.consume_retained(progress).err();
        match (result, receipt_refusal) {
            (Ok(_), None) => Ok(Some(self.capture_complete())),
            (Err(primary), receipt_refusal) => { self.pending_failure = Some(UiNativeResourceTurnFailure::Native { primary, receipt_refusal }); Ok(None) },
            (Ok(_), Some(primary)) => { self.pending_failure = Some(UiNativeResourceTurnFailure::Receipt(primary)); Ok(None) },
        }
    }

    pub fn close_demands(&self, _work: usize) -> Result<RetirementDemand, UiNativeResourceFailure> {
        if self.pending.is_some() || self.source.is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        if self.rows.len() != 0 { return Ok(RetirementDemand { depth: self.rows.next_pop_depth_demand().map_err(UiNativeResourceFailure::Storage)?, ..Default::default() }); }
        Ok(RetirementDemand { copy_bytes:self.rows.next_release_copy_byte_demand().map_err(UiNativeResourceFailure::Storage)?,release_bytes:self.rows.next_release_allocation_bytes().map_err(UiNativeResourceFailure::Storage)?, depth: self.rows.next_release_depth_demand().map_err(UiNativeResourceFailure::Storage)?, ..Default::default() })
    }

    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<Mesh3dOwnershipStep, UiNativeResourceFailure> {
        if self.terminal_is_empty() { return Ok(Mesh3dOwnershipStep { complete: true, ..Default::default() }); }
        let demand = self.close_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_release_bytes < demand.release_bytes { return Ok(Mesh3dOwnershipStep::default()); }
        self.closing = true;
        if let Some(pending) = self.pending.as_mut() {
            if !pending.loan.terminal_is_empty() { let mut step = pending.loan.return_step(grant).map_err(UiNativeResourceFailure::Mesh)?; step.complete = false; return Ok(step); }
            self.pending = None;
            return Ok(Mesh3dOwnershipStep { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() }, ..Default::default() });
        }
        if self.source.take().is_some() { return Ok(Mesh3dOwnershipStep { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() }, ..Default::default() }); }
        if let Some(row) = self.rows.last_mut() {
            if !row.loan.terminal_is_empty() { let mut step = row.loan.return_step(grant).map_err(UiNativeResourceFailure::Mesh)?; step.complete = false; return Ok(step); }
            self.rows.pop();
            return Ok(Mesh3dOwnershipStep { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() }, ..Default::default() });
        }
        let step = self.rows.release_empty_page_leased(grant.maximum_release_bytes).map_err(UiNativeResourceFailure::Storage)?;
        Ok(Mesh3dOwnershipStep { complete: self.terminal_is_empty(), progress: RetainedCloneProgress { copied_items: usize::from(step.progressed), released_bytes: step.released_allocation_bytes, ..Default::default() } })
    }

    pub fn close_step_on_original(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<bool>, semio_framework_job::OriginalTurnFailure> {
        cx.with_original_retirement(|cx| self.close_step_on_original_retiring(cx))
    }

    fn close_step_on_original_retiring(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<bool>, semio_framework_job::OriginalTurnFailure> {
        if self.pending_failure.is_some() { return admit_native_resource_failure(&mut self.pending_failure, &mut self.failure_place, cx); }
        if self.rows.terminal_is_empty() && self.pending.is_none() && self.source.is_none() && !self.failure_place.terminal_is_empty() { close_native_failure_place(&mut self.failure_place, cx)?; return Ok(Some(self.terminal_is_empty())); }
        if self.terminal_is_empty() { return Ok(Some(true)); }
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(None); }
        if !self.closing {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.closing = true;
            return Ok(Some(false));
        }
        if self.pending.is_none() && self.source.is_some() {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<(Option<usize>, usize)>>(), depth: 1, ..Default::default() };
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.source = None;
            return Ok(Some(false));
        }
        if self.pending.as_ref().is_some_and(|pending| pending.loan.terminal_is_empty()) {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<UiNativeMeshLoan>>(), depth: 1, ..Default::default() };
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.pending.take();
            return Ok(Some(false));
        }
        if self.pending.is_none() && self.source.is_none() && !self.rows.is_empty() {
            let index = self.rows.len() - 1;
            let work = self.rows.get_source_work_demand(index).map_err(semio_framework_value::ValueError::from)?;
            if cx.fuel_remaining() < work { return Ok(None); }
            cx.consume_fuel(work);
            if self.rows.get(index).is_some_and(|row| row.loan.terminal_is_empty()) {
                let Some((turn, _)) = cx.with_original_source_effect(grant, |_, effect| self.rows.pop_source_step(&mut self.pending, effect))? else { return Ok(None) };
                semio_framework_job::receive_original_retained_work(cx, turn)?;
                return Ok(Some(false));
            }
        }
        if self.pending.is_none() && self.source.is_none() && self.rows.is_empty() {
            let Some((turn, _)) = cx.with_original_source_effect(grant, |_, effect| {
                let turn = self.rows.release_empty_page(effect);
                semio_framework_value::RetainedWorkOutcome {
                    work: turn.work,
                    result: turn.result.map(|outcome| match outcome {
                        ui_contract::PagedListReleaseOutcome::Denied => semio_framework_value::RetainedCloneStep::Progress(Default::default()),
                        ui_contract::PagedListReleaseOutcome::Ready(progress) => semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress {
                            copied_items: usize::from(progress.progressed), copied_bytes: progress.placed_bytes, released_bytes: progress.released_allocation_bytes, ..Default::default()
                        }),
                    }).map_err(|error| match error {
                        ui_contract::PagedListReleaseFailure::Work(error) => error,
                        ui_contract::PagedListReleaseFailure::Release(error) => semio_framework_value::ValueError::from(error),
                    }),
                }
            })? else { return Ok(None) };
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            return Ok(Some(self.terminal_is_empty()));
        }
        if let Some(pending) = self.pending.as_mut() { return return_native_loan_on_original(&mut pending.loan, cx); }
        if let Some(row) = self.rows.last_mut() { return return_native_loan_on_original(&mut row.loan, cx); }
        let demand = match self.close_demands(grant.maximum_copy_bytes) { Ok(demand) => demand, Err(primary) => { self.pending_failure = Some(UiNativeResourceTurnFailure::Native { primary, receipt_refusal: None }); return admit_native_resource_failure(&mut self.pending_failure, &mut self.failure_place, cx); } };
        if demand.copy_bytes > grant.maximum_copy_bytes || demand.capacity_bytes > grant.maximum_capacity_bytes || demand.release_bytes > grant.maximum_release_bytes || demand.depth > grant.maximum_depth { return Ok(None); }
        let result = self.close_step(grant);
        let progress = match &result { Ok(step) => step.progress, Err(primary) => primary.retained_progress() };
        if progress != RetainedCloneProgress::default() || result.is_err() { cx.consume_fuel(1); }
        let receipt_refusal = cx.consume_retained(progress).err();
        match (result, receipt_refusal) {
            (Ok(_), None) => Ok(Some(self.terminal_is_empty())),
            (Err(primary), receipt_refusal) => { self.pending_failure = Some(UiNativeResourceTurnFailure::Native { primary, receipt_refusal }); Ok(None) },
            (Ok(_), Some(primary)) => { self.pending_failure = Some(UiNativeResourceTurnFailure::Receipt(primary)); Ok(None) },
        }
    }

    pub fn terminal_is_empty(&self) -> bool { self.rows.terminal_is_empty() && self.pending.is_none() && self.source.is_none() && self.pending_failure.is_none() && self.failure_place.terminal_is_empty() }
}

impl Drop for UiNativeResourceLoans {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "native resource loans dropped before original paid return"); }
}
