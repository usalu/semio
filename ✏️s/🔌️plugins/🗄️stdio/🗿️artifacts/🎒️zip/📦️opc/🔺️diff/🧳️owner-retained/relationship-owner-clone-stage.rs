//! 🧵 Drives a paid authored-owner clone through resumable original replies.

use super::{relationship_owner_authored::{authored_owner_quote, borrow_owner_for_quote, project_authored_owner}, relationship_owner_clone::OpcAuthoredOwnerClone, relationship_owner_preflight::{OpcRelationshipOwnerIndexEdit, OpcRelationshipOwnerPreflight}, relationship_preflight::OpcRelationshipPreflightSource};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneGrant, RetainedCloneRef, retained_clone_grant_admits}};
use semio_os_kernel::{RetainedDone, RetainedFlight, RetainedReply};
use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationship, diff::OpcOwnerRow};
use std::mem::{ManuallyDrop, size_of};

const ADVANCE: u8 = 1;
const TAKE: u8 = 2;
const CLOSE_START: u8 = 3;
const CLOSE: u8 = 4;
const CLOSE_ORIGINAL: u8 = 5;

/// 🧺 Retains the paid cursor, its pending child route and one completed authored owner.
pub struct OwnerCloneStage {
    rank: usize,
    issuer: Option<OriginalSourceTurnIssuerIdentity>,
    taken: bool,
    discarding: bool,
    cursor: Option<OpcAuthoredOwnerClone>,
    output: ManuallyDrop<Option<OpcOwnerRow>>,
    flight: RetainedFlight,
    selected: Option<(RetirementDemand, u64)>,
    projection_receipt: Option<RetainedCloneProgress>,
}

impl OwnerCloneStage {
    /// 🌱 Seeds fixed inline custody; its enclosing owner funds this header.
    pub fn new(rank: usize) -> Self {
        Self { rank, issuer: None, taken: false, discarding: false, cursor: None, output: ManuallyDrop::new(None), flight: Default::default(), selected: None, projection_receipt: None }
    }

    /// ✅ Reports the fully cloned owner held for paid handoff.
    pub fn ready(&self) -> bool { self.taken && self.output.is_some() && self.flight.idle() && !self.discarding }

    /// 👁️ Borrows the completed authored row while the stage retains ownership.
    pub fn staged_row(&self) -> Option<&OpcOwnerRow> {
        if self.ready() { self.output.as_ref() } else { None }
    }

    /// 📏 Quotes the exact original selection, retaining pending demand on recovery.
    pub fn quote<D: OpcRelationshipPreflightSource>(&self, diff: RetainedCloneRef<'_, D>, body: usize, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if let Some(selected) = self.selected { return Ok(selected); }
        if self.taken { return Ok((RetirementDemand::default(), 0)); }
        let Some(cursor) = &self.cursor else {
            let (projection, work) = authored_owner_quote::<D>()?;
            return Ok((combined(projection, OpcAuthoredOwnerClone::birth_demand())?, work.checked_add(1).ok_or_else(changed)?));
        };
        if cursor.output_ready() {
            let (demand, work) = cursor.take_quote()?;
            return Ok((combined(demand, RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() })?, work.checked_add(1).ok_or_else(changed)?));
        }
        let (projection, work) = authored_owner_quote::<D>()?;
        let source = borrow_owner_for_quote(diff, self.rank)?;
        let selection = cursor.advance_selection(&source, body.saturating_sub(projection.copy_bytes), maximum.saturating_sub(work))?;
        Ok((combined(projection, selection.demand())?, work.checked_add(selection.work()).ok_or_else(changed)?))
    }

    /// ⏭ Pays fresh projection and forwards actual cursor Advance or Take replies.
    pub fn advance_into<'r, D: OpcRelationshipPreflightSource>(
        &mut self, scan: &OpcRelationshipOwnerPreflight, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: RetainedReply<'r, RetainedCloneStep>, recover: bool,
    ) -> Result<RetainedDone<'r, RetainedCloneStep>, ValueError> {
        if self.discarding || self.cursor.as_ref().is_some_and(OpcAuthoredOwnerClone::close_started)
            || self.issuer.is_some() && self.issuer != effect.work_source_turn().map(|turn| turn.issuer()) { return Err(changed()); }
        let base_work = effect.performed_work();
        let mut work = 0u128;
        let result: Result<RetainedCloneStep, RetirementPollExit> = (|| {
            if recover {
                if self.flight.idle() || self.selected.is_none() { return Err(changed().into()); }
            } else {
                if !self.flight.idle() { return Err(changed().into()); }
                let (demand, needed) = self.quote(diff, body, maximum)?;
                if needed == 0 || needed > maximum || body < demand.copy_bytes || effect.remaining_work_units()? < needed || !retained_clone_grant_admits(effect.grant(), demand) {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                if scan.authorized(diff, before, effect)? != Some(OpcRelationshipOwnerIndexEdit::Insert(self.rank)) { return Err(changed().into()); }
            }
            if self.cursor.is_none() {
                if recover { return Err(changed().into()); }
                let projected = project_authored_owner(scan, diff, before, effect);
                work += projected.work;
                let (source, projection) = projected.result?.ok_or_else(changed)?;
                let born = OpcAuthoredOwnerClone::begin(&source, effect);
                work += born.work;
                self.cursor = Some(born.result?.ok_or_else(changed)?);
                self.issuer = effect.work_source_turn().map(|turn| turn.issuer());
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: OpcAuthoredOwnerClone::birth_demand().copy_bytes, ..Default::default() };
                return Ok(RetainedCloneStep::Progress(joined(projection, progress)));
            }
            let route = if recover { self.flight.route().ok_or_else(changed)? }
                else if self.cursor.as_ref().ok_or_else(changed)?.output_ready() { TAKE } else { ADVANCE };
            let mut projection = self.projection_receipt.unwrap_or_default();
            let step = match route {
                ADVANCE => {
                    let source = if recover { borrow_owner_for_quote(diff, self.rank)? } else {
                        let projected = project_authored_owner(scan, diff, before, effect);
                        work += projected.work;
                        let (source, receipt) = projected.result?.ok_or_else(changed)?;
                        projection = receipt;
                        self.projection_receipt = Some(receipt);
                        source
                    };
                    let (projection_demand, projection_work) = authored_owner_quote::<D>()?;
                    let child_body = body.saturating_sub(projection_demand.copy_bytes);
                    let child_maximum = maximum.saturating_sub(projection_work);
                    if !recover { self.selected = Some(self.quote(diff, body, maximum)?); }
                    let cursor = self.cursor.as_mut().ok_or_else(changed)?;
                    let result = semio_os_kernel::retained_routed!(
                        self.flight, effect, recover, ADVANCE, child_body, child_maximum, None, work,
                        |r| cursor.advance_into(&source, child_body, child_maximum, effect, r),
                        cursor.recover_advance_into(&source, child_body, child_maximum, effect, r)
                    );
                    self.selected = None;
                    self.projection_receipt = None;
                    match result {
                        Ok(step) => step,
                        Err(error) => {
                            let receipt = joined(projection, error.retained_progress());
                            return Err(RetirementPollExit::Failed(error.with_retained_progress(receipt)));
                        }
                    }
                }
                TAKE => {
                    if !recover { self.selected = Some(self.quote(diff, body, maximum)?); }
                    let cursor = self.cursor.as_mut().ok_or_else(changed)?;
                    let result = semio_os_kernel::retained_routed!(
                        self.flight, effect, recover, TAKE, body, maximum, None, work,
                        |r| cursor.take(&mut self.output, effect, r),
                        cursor.recover_take(&mut self.output, effect, r)
                    );
                    self.selected = None;
                    match result {
                        Ok(step) => step,
                        Err(error) => return Err(RetirementPollExit::Failed(error.into())),
                    }
                }
                _ => return Err(changed().into()),
            };
            if route == TAKE && matches!(step, RetainedCloneStep::Complete(_)) {
                if self.output.is_none() || !effect.performed(1)? { return Err(changed().into()); }
                work += 1;
                self.taken = true;
                projection = joined(projection, RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() });
            }
            Ok(RetainedCloneStep::Progress(joined(projection, step.progress())))
        })();
        semio_os_kernel::retained_conclude(effect, base_work, result, work, |step| step.progress(), reply)
    }

    pub(crate) fn take_slot_for_insert(&mut self, effect: &RetainedAllocationEffect<'_>) -> Result<&mut Option<OpcOwnerRow>, ValueError> {
        if !self.taken || self.discarding || !self.flight.idle() || self.output.is_none()
            || self.issuer != effect.work_source_turn().map(|turn| turn.issuer()) { return Err(changed()); }
        Ok(&mut self.output)
    }

    /// 📏 Quotes moving the complete row into the caller's paid output slot.
    pub fn handoff_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<OpcOwnerRow>>(), depth: 1, ..Default::default() }
    }

    /// 📤 Transfers the staged owner after its native take reply has completed.
    pub fn handoff(&mut self, output: &mut Option<OpcOwnerRow>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.ready() || output.is_some() || self.issuer != effect.work_source_turn().map(|turn| turn.issuer()) { return Err(changed()); }
        let demand = Self::handoff_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        *output = self.output.take();
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// 📏 Quotes one source-free nested row, then the empty owner allocation.
    pub fn output_close_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        let Some(owner) = self.output.as_ref() else { return Ok(None); };
        let (copy_bytes, release_bytes) = if let Some(row) = owner.relationships.last() {
            let bytes = row.id.capacity().checked_add(row.rel_type.capacity()).and_then(|n| n.checked_add(row.target.capacity())).ok_or_else(changed)?;
            (2 * size_of::<OpcRelationship>() + size_of::<usize>(), bytes)
        } else {
            let bytes = owner.relationships.capacity().checked_mul(size_of::<OpcRelationship>()).and_then(|n| n.checked_add(owner.owner.capacity())).ok_or_else(changed)?;
            (2 * size_of::<Option<OpcOwnerRow>>(), bytes)
        };
        Ok(Some(RetirementDemand { copy_bytes: copy_bytes.checked_add(size_of::<bool>()).ok_or_else(changed)?, release_bytes, depth: 1, ..Default::default() }))
    }

    /// ♻ Retires one output allocation without the original source or mutable Post.
    pub fn close_output(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.flight.idle() || self.issuer != effect.work_source_turn().map(|turn| turn.issuer()) { return Err(changed()); }
        let demand = self.output_close_demand()?.ok_or_else(changed)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        self.discarding = true;
        let owner = self.output.as_mut().ok_or_else(changed)?;
        if owner.relationships.is_empty() { drop(self.output.take()); } else { drop(owner.relationships.pop()); }
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { released_bytes: demand.release_bytes, ..progress(demand) }))
    }

    /// 🛰️ Reports the exact pending child route, when recovery is required.
    pub fn pending_route(&self) -> Option<u8> { self.flight.route() }

    /// 🪢 Reports whether the pending close owns an original loan.
    pub fn pending_loaned(&self) -> Option<bool> { self.flight.loaned() }

    /// 🎮 Reports whether native closure needs an original loan.
    pub fn requires_original_control(&self) -> bool {
        if let Some(loaned) = self.flight.loaned() { return loaned; }
        self.output.is_none() && self.cursor.as_ref().is_some_and(|cursor| cursor.close_started() && cursor.requires_original_control())
    }

    /// 🌱 Reports whether the selected native close needs original-controlled birth.
    pub fn requires_original_birth(&self) -> bool {
        self.flight.idle() && self.output.is_none() && self.cursor.as_ref().is_some_and(|cursor| cursor.close_started() && cursor.requires_original_birth())
    }

    /// 🌱 Drives the native close birth through its exact original loan.
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> Result<OriginalRetirementPoll, ValueError> {
        if !self.flight.idle() { return Err(changed()); }
        Ok(self.cursor.as_mut().ok_or_else(changed)?.close_original_birth_step(original, grant))
    }

    /// 📏 Quotes the next selected source-free output or native cursor close.
    pub fn close_quote(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if let Some(selected) = self.selected { return Ok(selected); }
        if let Some(demand) = self.output_close_demand()? { return Ok((demand, 1)); }
        let Some(cursor) = &self.cursor else { return Ok((RetirementDemand::default(), 0)); };
        if cursor.terminal_is_empty() { return Ok((OpcAuthoredOwnerClone::retire_demand(), 1)); }
        if cursor.close_started() { cursor.close_quote(body) } else { cursor.begin_close_quote() }
    }

    /// ♻ Drives or recovers the actual source-free and original-loan close producer.
    pub fn close_into<'r>(
        &mut self, mut original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize,
        effect: &mut RetainedAllocationEffect<'_>, reply: RetainedReply<'r, RetainedCloneStep>, recover: bool,
    ) -> Result<RetainedDone<'r, RetainedCloneStep>, ValueError> {
        if self.issuer.is_some() && self.issuer != effect.work_source_turn().map(|turn| turn.issuer()) { return Err(changed()); }
        let base_work = effect.performed_work();
        let mut work = 0u128;
        let result: Result<RetainedCloneStep, RetirementPollExit> = (|| {
            if !recover {
                if !self.flight.idle() { return Err(changed().into()); }
                let (demand, needed) = self.close_quote(body)?;
                if needed == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
                if body < demand.copy_bytes || effect.remaining_work_units()? < needed || !retained_clone_grant_admits(effect.grant(), demand) {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                if self.output.is_some() {
                    let step = self.close_output(effect)?;
                    work += effect.performed_work().saturating_sub(base_work);
                    return Ok(step);
                }
                if self.cursor.as_ref().is_some_and(OpcAuthoredOwnerClone::terminal_is_empty) {
                    let turn = OpcAuthoredOwnerClone::retire(&mut self.cursor, effect);
                    work += turn.work;
                    return turn.result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into);
                }
                self.selected = Some((demand, needed));
            }
            let cursor = self.cursor.as_mut().ok_or_else(changed)?;
            let route = if recover { self.flight.route().ok_or_else(changed)? }
                else if !cursor.close_started() { CLOSE_START }
                else if cursor.requires_original_control() { CLOSE_ORIGINAL } else { CLOSE };
            if route == CLOSE_ORIGINAL && original.is_none() { return Err(changed().into()); }
            if recover {
                if self.flight.resume(effect, body, 0, original.as_deref_mut())? != route { return Err(changed().into()); }
            } else {
                self.flight.start(effect, route, body, 0, original.as_deref_mut())?;
            }
            let before = effect.performed_work();
            let mut stash = None;
            {
                let child = semio_os_kernel::retained_slot(&mut stash)?;
                let done = match (route, recover) {
                    (CLOSE_START, false) => cursor.begin_close_into(effect, child),
                    (CLOSE_START, true) => cursor.recover_begin_close_into(effect, child),
                    (CLOSE, false) => cursor.close_into(body, effect, child),
                    (CLOSE, true) => cursor.recover_close_into(body, effect, child),
                    (CLOSE_ORIGINAL, false) => cursor.close_original_into(original.as_deref_mut().ok_or_else(changed)?, body, effect, child),
                    (CLOSE_ORIGINAL, true) => cursor.recover_close_original_into(original.as_deref_mut().ok_or_else(changed)?, body, effect, child),
                    _ => return Err(changed().into()),
                }?;
                drop(done);
            }
            work += effect.performed_work().saturating_sub(before);
            let Some(result) = self.flight.settle(&mut stash) else { return Err(RetirementPollExit::Pending(0)); };
            self.selected = None;
            result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into)
        })();
        semio_os_kernel::retained_conclude(effect, base_work, result, work, |step| step.progress(), reply)
    }

    /// 🧭 Exposes the actual close controller after pending Advance/Take has settled.
    pub fn cursor_for_close(&mut self) -> Result<&mut OpcAuthoredOwnerClone, ValueError> {
        if !self.flight.idle() { return Err(changed()); }
        self.cursor.as_mut().ok_or_else(changed)
    }

    /// ♻ Pays final retirement of the terminal cursor header.
    pub fn retire_cursor(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.flight.idle() { return Err(changed()); }
        OpcAuthoredOwnerClone::retire(&mut self.cursor, effect).result
    }

    /// 🏁 Reports that no cursor, pending reply or staged output remains.
    pub fn empty(&self) -> bool { self.cursor.is_none() && self.output.is_none() && self.flight.idle() }
}

impl Drop for OwnerCloneStage {
    fn drop(&mut self) {
        let empty = self.output.is_none();
        assert!(std::thread::panicking() || empty, "authored owner output requires paid handoff or retirement");
        if empty { unsafe { ManuallyDrop::drop(&mut self.output) } }
    }
}

fn combined(a: RetirementDemand, b: RetirementDemand) -> Result<RetirementDemand, ValueError> {
    Ok(RetirementDemand {
        copy_bytes: a.copy_bytes.checked_add(b.copy_bytes).ok_or_else(changed)?,
        capacity_bytes: a.capacity_bytes.checked_add(b.capacity_bytes).ok_or_else(changed)?,
        release_bytes: a.release_bytes.checked_add(b.release_bytes).ok_or_else(changed)?,
        depth: a.depth.max(b.depth), ..Default::default()
    })
}
fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}
fn joined(a: RetainedCloneProgress, b: RetainedCloneProgress) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: a.copied_items.max(b.copied_items).min(1), ..a.saturating_add(b) }
}
fn changed() -> ValueError { ValueError::invariant("authored owner clone stage changed its original action") }
