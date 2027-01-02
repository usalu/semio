//! 🧵️ One original native Source owns Pack encoding and the staged wire handoff.
use super::{begin_staged_request_pack, NativeStagedHandoff, NativeStagedWire, StagedRequestPack};
use semio_framework::action_staging::{StagedFormLimits, StagedFormRequest};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, OriginalSourceTurnIssuerIdentity, RetainedCloneClose};
use semio_os_kernel::os_pack::record::{OwnedProjectedPackWireCursor, OwnedProjectedPackWireReady};
use std::mem::size_of;

type Cursor = OwnedProjectedPackWireCursor<StagedRequestPack>;
type Donor = OwnedProjectedPackWireReady<StagedRequestPack>;
fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn source(effect: &RetainedAllocationEffect<'_>) -> Result<OriginalSourceTurnIssuerIdentity, ValueError> {
    effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| invalid("staging.owner-source"))
}
fn retirement_error(error: semio_framework_value::OriginalRetirementFailure) -> ValueError {
    error.primary().cloned().unwrap_or_else(|| invalid("staging.owner-retirement"))
}
fn header<T>() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<T>>(), depth: 1, ..Default::default() } }

/// 🧳️ The cursor, returned donor and handoff remain in one original Source until transfer or retirement.
pub struct NativeStagedRequestOwner {
    issuer: OriginalSourceTurnIssuerIdentity,
    cursor: Option<Cursor>,
    donor: Option<Donor>,
    handoff: Option<NativeStagedHandoff>,
    retirement: RetainedCloneClose,
    maximum_payload: usize,
    maximum_capacity: usize,
    closing: bool,
}
impl NativeStagedRequestOwner {
    /// 📍️ Identifies the current bounded producer or cleanup phase.
    pub fn phase(&self) -> &'static str {
        if self.closing { "closing" } else if let Some(cursor) = &self.cursor { cursor.phase() } else if self.donor.is_some() { "handoff-admission" } else if self.handoff.is_some() { "handoff" } else { "complete" }
    }

    /// 📏️ Quotes the original request and cursor headers before the caller donates either.
    pub fn admission_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<StagedFormRequest>() + size_of::<Self>(), depth: 1, ..Default::default() } }

    /// 🌱️ Admits one request only from the actual original work source.
    pub fn admit(request: &mut Option<StagedFormRequest>, output: &mut Option<Self>, maximum_payload: usize, maximum_capacity: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if request.is_none() || output.is_some() { return Err(invalid("staging.owner-admission")); }
        if maximum_payload == 0 || maximum_payload > StagedFormLimits::FRAMEWORK.wire_bytes()? || maximum_capacity > isize::MAX as usize { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "staging.owner-capacity")); }
        let issuer = source(effect)?;
        let demand = Self::admission_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        let cursor = begin_staged_request_pack(request.take().expect("request checked above"));
        *output = Some(Self { issuer, cursor: Some(cursor), donor: None, handoff: None, retirement: RetainedCloneClose::default(), maximum_payload, maximum_capacity, closing: false });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    fn check(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if source(effect)? == self.issuer { Ok(()) } else { Err(invalid("staging.owner-foreign-source")) }
    }

    /// 📐️ Quotes one child step or one fixed owner transfer.
    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(cursor) = &self.cursor {
            if self.closing && cursor.terminal_is_empty() { return Ok(header::<Cursor>()); }
            let extra = if self.closing { 0 } else { size_of::<Option<Donor>>() + size_of::<Option<Cursor>>() };
            let mut demand = cursor.next_demand(body.saturating_sub(extra).max(1))?;
            demand.copy_bytes = demand.copy_bytes.checked_add(extra).ok_or_else(|| invalid("staging.owner-demand"))?;
            return Ok(demand);
        }
        if self.closing && (self.donor.is_some() || !self.retirement.is_empty()) { return self.retirement.next_owner_demands::<Donor>(self.donor.is_some(), &None, body); }
        if self.donor.is_some() { return Ok(NativeStagedHandoff::admission_demand()); }
        if let Some(handoff) = &self.handoff {
            if self.closing {
                if handoff.source_pending() { return Ok(NativeStagedHandoff::source_return_demand()); }
                if handoff.terminal_is_empty() { return Ok(header::<NativeStagedHandoff>()); }
                return handoff.close_demand();
            }
            if handoff.ready_to_take() { return Ok(NativeStagedHandoff::take_demand()); }
            return handoff.demand(body);
        }
        Ok(Default::default())
    }

    /// 👣️ Advances one original Pack or handoff step and donates only a complete opaque wire.
    pub fn advance(&mut self, output: &mut Option<NativeStagedWire>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(effect)?;
        if self.closing || output.is_some() { return Err(invalid("staging.owner-advance")); }
        if let Some(cursor) = self.cursor.as_mut() {
            if cursor.phase() == "allocate" && (cursor.measured_byte_length() > self.maximum_payload || cursor.measured_byte_length() > self.maximum_capacity) {
                self.begin_close();
                return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "staging.owner-wire-capacity"));
            }
            let extra = size_of::<Option<Donor>>() + size_of::<Option<Cursor>>();
            let mut demand = cursor.next_demand(effect.grant().maximum_copy_bytes.saturating_sub(extra).max(1))?;
            demand.copy_bytes = demand.copy_bytes.checked_add(extra).ok_or_else(|| invalid("staging.owner-demand"))?;
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mut grant = effect.grant(); grant.maximum_copy_bytes -= extra;
            let step = match cursor.advance(&mut effect.nested(grant)) { Ok(step) => step, Err(error) => { self.begin_close(); return Err(error.reason); } };
            let mut progress = step.progress;
            if let Some(donor) = step.ready {
                if !cursor.terminal_is_empty() { self.begin_close(); return Err(invalid("staging.owner-cursor")); }
                self.cursor.take(); self.donor = Some(donor);
                progress.copied_bytes = progress.copied_bytes.checked_add(extra).ok_or_else(|| invalid("staging.owner-progress"))?;
            }
            return Ok(RetainedCloneStep::Progress(progress));
        }
        if self.donor.is_some() {
            return match NativeStagedHandoff::admit(&mut self.donor, &mut self.handoff, self.maximum_payload, self.maximum_capacity, effect) {
                Ok(progress) => Ok(RetainedCloneStep::Progress(progress.unwrap_or_default())),
                Err(error) => { self.begin_close(); Err(error) },
            };
        }
        let handoff = self.handoff.as_mut().ok_or_else(|| invalid("staging.owner-finished"))?;
        if handoff.ready_to_take() {
            let taken = match handoff.take(effect) { Ok(taken) => taken, Err(error) => { self.begin_close(); return Err(error); } };
            let Some((wire, progress)) = taken else { return Ok(RetainedCloneStep::Progress(Default::default())); };
            *output = Some(wire); self.handoff.take();
            return Ok(RetainedCloneStep::Complete(progress));
        }
        match handoff.advance(effect) {
            Ok(step) => Ok(RetainedCloneStep::Progress(step.progress())),
            Err(error) => { self.begin_close(); Err(error) },
        }
    }

    /// 🛑️ Cancels construction while retaining each original owner for paid cleanup.
    pub fn begin_close(&mut self) {
        self.closing = true;
        if let Some(cursor) = &mut self.cursor { cursor.begin_close(); }
        if let Some(handoff) = &mut self.handoff { handoff.begin_close(); }
    }

    /// ♻️ Returns a post-Pack request to its caller and retires all remaining original owners.
    pub fn close_step(&mut self, returned: &mut Option<StagedFormRequest>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(effect)?;
        if !self.closing { return Err(invalid("staging.owner-not-closing")); }
        if let Some(cursor) = self.cursor.as_mut() {
            if cursor.terminal_is_empty() {
                let demand = header::<Cursor>();
                if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.cursor.take();
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
            }
            return cursor.close_step(effect).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(|error| error.reason);
        }
        if self.donor.is_some() && self.retirement.is_empty() {
            let turn = self.retirement.begin_granted(&mut self.donor, effect);
            return turn.result.map_err(retirement_error).map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default())));
        }
        if !self.retirement.is_empty() {
            return match self.retirement.step_granted(effect.grant().maximum_copy_bytes, effect) {
                RetainedWorkPoll::Complete(turn) => turn.result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(retirement_error),
                RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneStep::Progress(Default::default())),
            };
        }
        if let Some(handoff) = self.handoff.as_mut() {
            if handoff.source_pending() { return handoff.return_source(returned, effect).map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())); }
            if handoff.terminal_is_empty() {
                let demand = header::<NativeStagedHandoff>();
                if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.handoff.take();
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
            }
            return match handoff.close_step(effect.grant().maximum_copy_bytes, effect) {
                RetainedWorkPoll::Complete(turn) => turn.result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(retirement_error),
                RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneStep::Progress(Default::default())),
            };
        }
        Ok(RetainedCloneStep::Complete(Default::default()))
    }

    /// ✅️ All original cursor, donor and handoff owners have transferred or retired.
    pub fn terminal_is_empty(&self) -> bool { self.cursor.is_none() && self.donor.is_none() && self.handoff.is_none() && self.retirement.is_empty() }
}
impl Drop for NativeStagedRequestOwner {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "staged request owner requires original paid closure"); }
}

#[cfg(test)]
#[path = "staged-request-owner-tests.rs"]
mod tests;
