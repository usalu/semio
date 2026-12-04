//! ♻️ Paid, source-free close of the original numeric preparation.
use super::*;

impl ScalarNumericPreparation {
    /// 📏️ Quotes the paid transition into original cancellation.
    pub fn begin_close_demand() -> RetirementDemand { fixed(size_of::<bool>() + size_of::<Option<OverlapStorage>>()) }

    /// 🛑️ Seals decision advancement without discarding any resident owner.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing || self.custody.is_none() { return Err(fault()); }
        let demand = Self::begin_close_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(fault()); }
        self.closing = true; self.request = None;
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// ✅️ Reports the close transition and final release of all preparation-owned resources.
    pub fn close_started(&self) -> bool { self.closing }
    /// ✅️ Reports that all native and semantic custody has returned.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.custody.is_none() && self.returned.is_none() && self.numeric_close.is_none() && self.diff_close.is_empty() }

    /// 👶️ Borrows the active native child's original birth requirement.
    pub fn requires_original_birth(&self) -> bool {
        if !self.diff_close.is_empty() { self.diff_close.requires_original_birth() }
        else { self.numeric_close.as_ref().is_some_and(ScalarNumericClose::requires_original_birth) }
    }
    /// 🎛️ Borrows the active native child's original controller requirement.
    pub fn requires_original_control(&self) -> bool {
        if !self.diff_close.is_empty() { self.diff_close.requires_original_control() }
        else { self.numeric_close.as_ref().is_some_and(ScalarNumericClose::requires_original_control) }
    }
    /// 🧵️ Forwards the original child birth without opening a different source loan.
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if !self.diff_close.is_empty() { self.diff_close.step_original_birth(original, grant) }
        else if let Some(close) = self.numeric_close.as_mut() { close.close_original_birth_step(original, grant) }
        else { semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 }) }
    }

    /// 📏️ Quotes the next native child, returned staging, scratch or metadata release.
    pub fn close_demand(&self, output: &Option<XlsxDiff>, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing { return Err(fault()); }
        if self.terminal_is_empty() { return Ok((RetirementDemand::default(), 0)); }
        let state = self.custody.as_ref().ok_or_else(fault)?;
        if !self.diff_close.is_empty() || output.is_some() {
            if self.diff_close.is_empty() && (self.phase != Phase::Complete || !state.decision.as_ref().is_some_and(|decision| decision.published_matches(output))) { return Err(ValueError::invariant("numeric close output changed")); }
            return Ok((self.diff_close.next_owner_demands::<XlsxDiff>(output.is_some(), &None, body)?, self.diff_close.next_owner_work::<XlsxDiff>(output.is_some(), &None, body)?));
        }
        if let Some(close) = self.numeric_close.as_ref() {
            if !close.terminal_is_empty() { return close.next_demand(body); }
            return Ok((fixed(size_of::<Option<ScalarNumericClose>>()), 1));
        }
        let (mut demand, work) = if self.returned.is_some() {
            (ScalarNumericClose::receive_demand(), 1)
        } else if state.decision.is_some() {
            let mut demand = ScalarNumericDecision::return_demand();
            demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<ScalarNumericDecision>>()).ok_or_else(fault)?;
            (demand, 1)
        } else if state.stage.is_some() {
            (fixed(size_of::<Option<ScalarNumericStage>>() + size_of::<Option<ScalarNumericDecisionReturn>>() + size_of::<ScalarNumericDecisionReturn>()), 1)
        } else if let Some(path) = state.path.as_ref() {
            (RetirementDemand { release_bytes: path.capacity(), ..fixed(size_of::<Option<String>>()) }, 1)
        } else if let Some(growth) = state.growth.as_ref() {
            if growth.terminal_is_empty() { (fixed(size_of::<Option<OverlapGrowth>>()), 1) } else { (growth.close_demand()?, 1) }
        } else if state.unanchor.is_some() {
            (ScalarUnanchorProof::custody_demand(), 1)
        } else if let Some(proof) = state.proof.as_ref() {
            if !proof.is_retiring() { (fixed(size_of::<ScalarVacancyProof>()), 1) }
            else {
                let (bytes, copied) = proof.next_release();
                if bytes != 0 { (RetirementDemand { release_bytes: bytes, ..fixed(copied) }, 1) }
                else if !proof.retirement_ready() { (fixed(size_of::<Option<&'static str>>()), 1) }
                else { (fixed(size_of::<Option<ScalarVacancyProof>>()), 1) }
            }
        } else if let Some(revision) = state.revision.as_ref() {
            use StoreWorksheetRevisionStage::*;
            match revision.stage() {
                CloseRevision | CloseScratchBegin | CloseScratch | ReturnScratch => revision.demand(usize::MAX)?,
                Closed => (StoreWorksheetRevisionController::birth_demand(), 1),
                _ => (StoreWorksheetRevisionController::begin_close_demand(), 1),
            }
        } else if state.location.is_some() {
            (StoreWorksheetLocation::birth_demand(), 1)
        } else {
            (fixed(size_of::<Option<ScalarPreparationCustody>>()), 1)
        };
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(fault)?;
        demand.depth = demand.depth.max(1);
        Ok((demand, work.checked_add(1).ok_or_else(fault)?))
    }

    /// 📨️ Closes one resident owner and forwards native pending replies to their original loan.
    pub fn close_into<'a>(&mut self, output: &mut Option<XlsxDiff>, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'a, RetainedCloneStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'a, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if !self.closing { return Err(fault()); }
        if !self.diff_close.is_empty() {
            return match (original, recover) {
                (Some(loan), false) => self.diff_close.step_original_into(loan, body, effect, reply.progress()),
                (Some(loan), true) => self.diff_close.recover_step_original_into(loan, body, effect, reply.progress()),
                (None, false) => self.diff_close.step_into(body, effect, reply.progress()),
                (None, true) => self.diff_close.recover_step_into(body, effect, reply.progress()),
            };
        }
        if let Some(close) = self.numeric_close.as_mut().filter(|close| !close.terminal_is_empty()) {
            return close.close_into(original, body, effect, reply.progress(), recover);
        }
        if recover || original.is_some() { return Err(ValueError::invariant("numeric preparation has no active close reply")); }
        let (demand, work) = self.close_demand(output, body)?;
        if self.terminal_is_empty() { return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default())))); }
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        if output.is_some() {
            let turn = self.diff_close.begin_granted(output, effect);
            let result = turn.result.and_then(|step| step.ok_or_else(fault)).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into);
            return Ok(reply.complete(result));
        }
        if self.numeric_close.as_ref().is_some_and(ScalarNumericClose::terminal_is_empty) {
            if !effect.performed(1)? { return Err(fault()); }
            drop(self.numeric_close.take());
            return Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress(demand)))));
        }
        if !effect.performed(1)? { return Err(fault()); }
        let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() };
        let result: Result<RetainedCloneProgress, ValueError> = (|| {
            let state = self.custody.as_mut().ok_or_else(fault)?;
            if self.returned.is_some() {
                let step = ScalarNumericClose::receive(&mut self.returned, &mut self.numeric_close, effect)?;
                return Ok(step.progress());
            }
            if let Some(decision) = state.decision.as_mut() {
                let step = decision.take_state(&mut self.returned, effect)?;
                if matches!(step, RetainedCloneStep::Complete(_)) { drop(state.decision.take()); }
                let mut progress = step.progress(); progress.copied_bytes += size_of::<Option<ScalarNumericDecision>>();
                return Ok(progress);
            }
            if state.stage.is_some() {
                if !effect.performed(1)? { return Err(fault()); }
                let stage = state.stage.take().expect("checked numeric stage");
                self.returned = Some(ScalarNumericDecisionReturn::from_stage(stage));
                return Ok(progress(fixed(size_of::<Option<ScalarNumericStage>>() + size_of::<Option<ScalarNumericDecisionReturn>>() + size_of::<ScalarNumericDecisionReturn>())));
            }
            if let Some(path) = state.path.as_ref() {
                if !effect.performed(1)? { return Err(fault()); }
                let capacity = path.capacity(); drop(state.path.take());
                return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<String>>(), released_bytes: capacity, ..Default::default() });
            }
            if let Some(growth) = state.growth.as_mut() {
                if growth.terminal_is_empty() {
                    if !effect.performed(1)? { return Err(fault()); }
                    drop(state.growth.take()); return Ok(progress(fixed(size_of::<Option<OverlapGrowth>>())));
                }
                return Ok(growth.close_step(effect).result?.progress());
            }
            if state.unanchor.is_some() { return Ok(ScalarUnanchorProof::retire(&mut state.unanchor, effect)?.progress()); }
            if let Some(proof) = state.proof.as_mut() {
                if !proof.is_retiring() {
                    if !effect.performed(1)? { return Err(fault()); }
                    proof.begin_retirement(); return Ok(progress(fixed(size_of::<ScalarVacancyProof>())));
                }
                let (release, copy) = proof.next_release();
                if release != 0 {
                    if !effect.performed(1)? { return Err(fault()); }
                    let actual = proof.release_storage(release);
                    if actual != release { return Err(ValueError::invariant("numeric vacancy release changed")); }
                    return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, released_bytes: actual, ..Default::default() });
                }
                if !proof.retirement_ready() {
                    if !effect.performed(1)? { return Err(fault()); }
                    proof.take_retirement_diagnostic().ok_or_else(fault)?;
                    return Ok(progress(fixed(size_of::<Option<&'static str>>())));
                }
                if !effect.performed(1)? { return Err(fault()); }
                drop(state.proof.take()); return Ok(progress(fixed(size_of::<Option<ScalarVacancyProof>>())));
            }
            if state.revision.is_some() {
                let revision = state.revision.as_mut().ok_or_else(fault)?;
                use StoreWorksheetRevisionStage::*;
                return match revision.stage() {
                    CloseRevision | CloseScratchBegin | CloseScratch | ReturnScratch => Ok(revision.close_owned(effect).result?.progress()),
                    Closed => Ok(StoreWorksheetRevisionController::retire_owned(&mut state.revision, effect).result?.unwrap_or_default()),
                    _ => Ok(revision.begin_close_owned(effect).result?.unwrap_or_default()),
                };
            }
            if state.location.is_some() { return Ok(StoreWorksheetLocation::retire(&mut state.location, effect).result?.unwrap_or_default()); }
            if !effect.performed(1)? { return Err(fault()); }
            drop(self.custody.take());
            Ok(progress(fixed(size_of::<Option<ScalarPreparationCustody>>())))
        })();
        let result = result.map(|child| {
            receipt.copied_bytes += child.copied_bytes;
            receipt.retained_capacity_bytes = child.retained_capacity_bytes;
            receipt.released_bytes = child.released_bytes;
            if self.terminal_is_empty() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) }
        }).map_err(|error| {
            let mut child = error.retained_progress(); child.copied_bytes = child.copied_bytes.saturating_add(receipt.copied_bytes);
            child.copied_items = child.copied_items.max(1); OriginalRetirementFailure::from(error.with_retained_progress(child))
        });
        Ok(reply.complete(result))
    }

}
