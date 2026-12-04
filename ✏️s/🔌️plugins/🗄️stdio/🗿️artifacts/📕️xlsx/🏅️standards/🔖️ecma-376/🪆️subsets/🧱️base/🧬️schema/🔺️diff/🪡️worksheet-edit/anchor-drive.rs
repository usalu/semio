//! ⚙ Ordered successor proof, private attribute commit, and child-first native retirement.
use crate::{
    authored_insertion::compound_anchor::BoundCompoundWorksheetAnchor,
    indexed_attributes::WorksheetIndexedAttributes,
    indexed_insertion::WorksheetIndexedEdit,
    retained_attributes::{RetainedXmlAttributeAction, RetainedXmlAttributeEdit},
};
use semio_framework_value::{
    OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress,
    RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
    retained_clone::{OriginalEffectCallbackMode, OriginalEffectInvocationIdentity, RetainedCloneGrant, retained_clone_grant_admits},
};
use semio_framework_value_edit::{IndexedEditStep, indexed_edit::{Done, Reply}};
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    ProofBirth,
    Proof,
    Transfer,
    Plan,
    Commit,
    Seal,
    Retire,
    Handback,
    ProofClose,
    Finished,
}

type AppendReceipt = (OriginalEffectInvocationIdentity, RetainedCloneProgress, u64);

/// 🧳 Holds the actual attribute edit until it is safely back inside the worksheet candidate.
#[derive(Default)]
pub struct WorksheetAnchorDrive {
    proof: Option<RetainedXmlAttributeEdit>,
    indexed: Option<WorksheetIndexedAttributes>,
    applied: bool,
    append_receipt: Option<AppendReceipt>,
}

impl WorksheetAnchorDrive {
    /// ✅ Reports when the structural committer may access the captured worksheet candidate.
    pub fn applied(&self) -> bool {
        self.applied && self.terminal_is_empty()
    }

    /// ♻️ Reports whether all attribute owners and proof metadata have been returned.
    pub fn terminal_is_empty(&self) -> bool {
        self.proof.is_none() && self.indexed.is_none() && self.append_receipt.is_none()
    }

    fn preflight_stage(&self) -> Stage {
        match (&self.proof, &self.indexed) {
            (None, _) => Stage::ProofBirth,
            (Some(proof), _) if !proof.is_complete() => Stage::Proof,
            (Some(_), None) => Stage::Transfer,
            (_, _) => Stage::Plan,
        }
    }

    /// 📏 Quotes the next attribute proof or preparation step.
    pub fn preflight_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        Ok(match self.preflight_stage() {
            Stage::ProofBirth => (RetainedXmlAttributeEdit::birth_demand(), 1),
            Stage::Proof => (RetainedXmlAttributeEdit::demand(), 1),
            Stage::Transfer => (WorksheetIndexedEdit::successor_attribute_birth_demand(), 3),
            Stage::Plan => self.indexed.as_ref().ok_or_else(changed)?.prepare_quote()?,
            _ => return Err(changed()),
        })
    }

    /// ⏭️ Proves and prepares the attribute edit after capturing the worksheet candidate.
    pub fn preflight(
        &mut self, sources: &BoundCompoundWorksheetAnchor<'_, '_>, structural: &mut WorksheetIndexedEdit,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<RetainedCloneStep> {
        let before = effect.performed_work();
        let result = (|| {
            Self::check(sources, effect)?;
            let turn = match self.preflight_stage() {
                Stage::ProofBirth => RetainedXmlAttributeEdit::receive(sources.successor, sources.anchor, "r", &mut self.proof, effect),
                Stage::Proof => self.proof.as_mut().ok_or_else(changed)?.step(sources.successor, sources.anchor, effect),
                Stage::Transfer => structural.receive_successor_attributes(sources, self.proof.as_ref().ok_or_else(changed)?, &mut self.indexed, effect),
                Stage::Plan => {
                    let owner = self.indexed.as_mut().ok_or_else(changed)?;
                    let turn = owner.prepare(sources, effect);
                    return match turn.result? {
                        IndexedEditStep::Admitted(progress) if owner.ready() => Ok(RetainedCloneStep::Complete(progress)),
                        IndexedEditStep::Admitted(progress) | IndexedEditStep::Progress(progress) => Ok(RetainedCloneStep::Progress(progress)),
                        IndexedEditStep::Refused(_, progress) => Err(changed().with_retained_progress(progress)),
                    };
                }
                _ => return Err(changed()),
            };
            Ok(RetainedCloneStep::Progress(turn.result?.unwrap_or_default()))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn close_stage(&self) -> Result<Stage, ValueError> {
        if let Some(owner) = self.indexed.as_ref() {
            if !owner.is_closing() {
                return Ok(Stage::Seal);
            }
            return Ok(if owner.retirement_complete() { Stage::Handback } else { Stage::Retire });
        }
        Ok(if self.proof.is_some() { Stage::ProofClose } else { Stage::Finished })
    }

    fn commit_stage(&self) -> Result<Stage, ValueError> {
        if self.indexed.as_ref().is_some_and(|owner| !owner.committed() && !owner.is_closing()) {
            return Ok(Stage::Commit);
        }
        self.close_stage()
    }

    fn append_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        let proof = self.proof.as_ref().ok_or_else(changed)?;
        Ok(if matches!(proof.action(), Some(RetainedXmlAttributeAction::Append(_))) {
            let mut demand = RetainedXmlAttributeEdit::appended_attribute_demand();
            demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<AppendReceipt>>()).ok_or_else(changed)?;
            (demand, RetainedXmlAttributeEdit::appended_attribute_work()?.checked_add(1).ok_or_else(changed)?)
        } else {
            (Default::default(), 0)
        })
    }

    /// 📏 Quotes the next authorized private attribute commit or retirement step.
    pub fn commit_quote(
        &self, sources: &BoundCompoundWorksheetAnchor<'_, '_>, body: usize, maximum: u64,
    ) -> Result<(RetirementDemand, u64), ValueError> {
        if self.commit_stage()? != Stage::Commit {
            return self.close_quote(body);
        }
        let (projection, work) = self.append_quote()?;
        let proof = self.proof.as_ref().ok_or_else(changed)?;
        let owner = self.indexed.as_ref().ok_or_else(changed)?;
        let (mut demand, child_work) = owner.commit_quote(sources, proof, body.saturating_sub(projection.copy_bytes), maximum.saturating_sub(work))?;
        demand.copy_bytes = demand.copy_bytes.checked_add(projection.copy_bytes).ok_or_else(changed)?;
        demand.depth = demand.depth.max(projection.depth);
        Ok((demand, child_work.checked_add(work).ok_or_else(changed)?))
    }

    /// 📏 Quotes the exact selected native close or the local candidate handback.
    pub fn close_quote(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        Ok(match self.close_stage()? {
            Stage::Seal => (WorksheetIndexedAttributes::close_begin_demand(), 2),
            Stage::Retire => self.indexed.as_ref().ok_or_else(changed)?.retirement_quote(body)?.ok_or_else(changed)?,
            Stage::Handback => {
                let mut demand = WorksheetIndexedEdit::successor_attribute_birth_demand();
                demand.copy_bytes += size_of::<bool>();
                (demand, 4)
            }
            Stage::ProofClose => (RetainedXmlAttributeEdit::birth_demand(), 1),
            Stage::Finished => (Default::default(), 0),
            _ => return Err(changed()),
        })
    }

    /// 🎫 Selects the actual original loan requirements for advancing or closing the attribute owner.
    pub fn control(&self, closing: bool) -> Result<(bool, bool), ValueError> {
        let stage = if closing { self.close_stage()? } else { self.commit_stage()? };
        let Some(owner) = self.indexed.as_ref() else { return Ok((false, false)); };
        Ok(match stage {
            Stage::Commit => owner.commit_control(),
            Stage::Retire => owner.retirement_control()?,
            _ => (false, false),
        })
    }

    /// 👶 Advances Birth for the selected original close child before resuming the same effect.
    pub fn close_original_birth(
        &mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant, closing: bool,
    ) -> OriginalRetirementPoll {
        if let Some(owner) = self.indexed.as_mut() {
            if !closing && !owner.is_closing() && !owner.committed() && owner.commit_control().0 {
                return owner.commit_original_birth_step(original, grant);
            }
            if owner.is_closing() && owner.retirement_control().is_ok_and(|control| control.0) {
                return owner.retirement_original_birth_step(original, grant);
            }
        }
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(changed().into()), work: 0 })
    }

    /// 🛠 Applies or cancels one exact native attribute step without publishing the worksheet.
    pub fn drive_into<'reply>(
        &mut self, sources: &BoundCompoundWorksheetAnchor<'_, '_>, structural: &mut WorksheetIndexedEdit,
        body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'reply>,
        recover: bool, closing: bool, original: Option<&mut OriginalRetirementCloseLoan<'_>>,
    ) -> Result<Done<'reply>, ValueError> {
        Self::check(sources, effect)?;
        let stage = if closing { self.close_stage()? } else { self.commit_stage()? };
        if !recover {
            let (demand, work) = if closing { self.close_quote(body)? } else { self.commit_quote(sources, body, maximum)? };
            let (birth, control) = self.control(closing)?;
            if birth || control && original.is_none() {
                return Err(changed());
            }
            if (stage == Stage::Commit && body < demand.copy_bytes) || maximum < work || effect.remaining_work_units()? < work
                || !retained_clone_grant_admits(effect.grant(), demand)
            {
                return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
            }
        }
        match stage {
            Stage::Commit => {
                let (projection, work) = self.append_quote()?;
                let proof = self.proof.as_ref().ok_or_else(changed)?;
                let owner = self.indexed.as_mut().ok_or_else(changed)?;
                if work == 0 {
                    return owner.commit_parts(sources, proof, None, effect)?
                        .advance_into(body, maximum, effect, reply.progress(), recover, original);
                }
                let invocation = effect.invocation().ok_or_else(changed)?;
                if invocation.mode() != if recover { OriginalEffectCallbackMode::Recover } else { OriginalEffectCallbackMode::Receive } {
                    return Err(changed());
                }
                let id = invocation.identity();
                let (addition, paid, child_maximum) = if recover {
                    let (_, paid, child_maximum) = self.append_receipt.filter(|(action, _, _)| *action == id).ok_or_else(changed)?;
                    (proof.checked_anchor_append(sources.successor, sources.anchor)?, paid, child_maximum)
                } else {
                    if self.append_receipt.is_some() {
                        return Err(changed());
                    }
                    let (addition, mut paid) = proof.appended_attribute(sources.anchor, effect).result?.ok_or_else(changed)?;
                    if !effect.performed(1).map_err(|error| error.with_retained_progress(paid))? {
                        return Err(changed().with_retained_progress(paid));
                    }
                    paid.copied_bytes += size_of::<Option<AppendReceipt>>();
                    let child_maximum = maximum.saturating_sub(work).min(effect.remaining_work_units().map_err(|error| error.with_retained_progress(paid))?);
                    (Some(addition), paid, child_maximum)
                };
                let body = body.saturating_sub(projection.copy_bytes);
                let carry_progress = |error: ValueError| {
                    let progress = paid.saturating_add(error.retained_progress());
                    error.with_retained_progress(progress)
                };
                let mut scope = reply.scope_mapped(&mut self.append_receipt, (id, paid, child_maximum), |answer| {
                    match answer {
                        Ok(step) => Ok(RetainedCloneStep::Progress(paid.saturating_add(step.progress()))),
                        Err(error) => {
                            let progress = paid.saturating_add(error.retained_progress());
                            Err(error.with_retained_progress(progress))
                        }
                    }
                })?;
                let drive = |turn: &mut RetainedAllocationEffect<'_>| -> Result<(), ValueError> {
                    let mut cursor = owner.commit_parts(sources, proof, addition, turn).map_err(carry_progress)?;
                    let done = cursor.advance_into(body, child_maximum, turn, scope.borrow()?, recover, original).map_err(carry_progress)?;
                    drop(done);
                    Ok(())
                };
                if recover {
                    drive(effect)?;
                } else {
                    let mut grant = effect.grant();
                    grant.maximum_copy_bytes = grant.maximum_copy_bytes.saturating_sub(projection.copy_bytes);
                    drive(&mut effect.nested_within(grant, child_maximum))?;
                }
                return Ok(scope.forwarded());
            }
            Stage::Retire => return self.indexed.as_mut().ok_or_else(changed)?
                .retirement(sources, effect)?.ok_or_else(changed)?.close_into(body, effect, reply.progress(), recover, original),
            _ if recover => return Err(changed()),
            _ => {}
        }
        let result = match stage {
            Stage::Seal => self.indexed.as_mut().ok_or_else(changed)?.begin_close(sources, effect).result,
            Stage::Handback => {
                if !effect.performed(1)? {
                    return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
                }
                structural.handback_successor_attributes(sources, &mut self.indexed, effect).result.and_then(|outcome| {
                    let Some((applied, mut progress)) = outcome else { return Ok(None); };
                    self.applied = applied;
                    progress.copied_bytes += size_of::<bool>();
                    if !closing && !applied { return Err(changed().with_retained_progress(progress)); }
                    Ok(Some(progress))
                })
            }
            Stage::ProofClose => RetainedXmlAttributeEdit::retire(&mut self.proof, effect).result,
            Stage::Finished => return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default())))),
            _ => return Err(changed()),
        };
        Ok(reply.complete(result.map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())).map_err(Into::into)))
    }

    fn check(sources: &BoundCompoundWorksheetAnchor<'_, '_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().is_none_or(|turn| turn.issuer() != sources.issuer) {
            return Err(changed());
        }
        Ok(())
    }
}

fn changed() -> ValueError {
    ValueError::invariant("worksheet successor anchor drive lost its original owner")
}
