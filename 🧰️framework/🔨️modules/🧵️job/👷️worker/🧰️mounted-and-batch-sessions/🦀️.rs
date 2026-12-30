//! 🧰️ Mounted and batch sessions: the mounted worker job session and the batch job session operations over the interactive job. See [`super`].

use super::*;

//#region 🏭️RetainedSessions
impl<J: InteractiveJob + 'static> MountedWorkerJobSession<J> {


    pub fn generation(&self) -> Generation {
        self.session.generation()
    }

    pub fn poll(&self) -> WorkerJobPoll {
        if self.checked_out.is_some() { WorkerJobPoll::CheckedOut } else { self.session.poll() }
    }

    /// 🕰️ See [`WorkerJobSession::last_step_end_us`].
    pub fn last_step_end_us(&self) -> Option<u64> {
        self.session.last_step_end_us()
    }

    /// 🏃️ Executes the admitted business producer on the same original caller without renewing any budget.
    /// A refused turn keeps nothing from its caller: the next call offers its outcome again, charged nothing.
    pub fn pump_one_for_interactive_turn(&mut self,cx:&mut StepContext<'_>)->Result<WorkerJobPoll,OriginalTurnFailure>{
        if self.ticket.take().is_some(){if let Some(owner)=self.checked_out.as_mut(){return Ok(owner.reissue_refused_turn(cx.retained_grant()))}}
        if self.checked_out.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original worker outcome must be returned before another callback").into())}
        cx.relieve_original_stock()?;
        let lent=cx.loan_deadline_us.map(|_|u128::from(cx.original_turn_fuel_remaining()));
        let (work,reserved)=(cx.original_work_units_spent(),cx.reserved_return_work());
        let before=cx.retained_progress();let held=cx.reserved_return_progress();
        let granted=cx.retained_grant();
        let Some((ticket,poll))=self.session.try_step_on_original_caller(cx)?else{return Ok(WorkerJobPoll::Idle)};
        if poll==WorkerJobPoll::Idle{cx.note_silent_gate("pump:job-idle",Some(ticket.step_sequence));return Ok(poll)}
        let owner=if poll==WorkerJobPoll::Terminal{self.session.take_terminal()}else{self.session.take_outcome(ticket)};
        self.checked_out=Some(owner.map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"original callback lost its exact checked-out producer"))?);
        let spent=(cx.original_work_units_spent()-work).saturating_sub(u128::from(cx.reserved_return_work()-reserved));
        if let Err(refusal)=self.accept_original_turn(cx,granted,before,held,lent.is_some_and(|lent|spent>lent)){
            if let Some(owner)=self.checked_out.as_mut(){owner.refuse_original_turn()}
            self.ticket=Some(ticket);
            return Err(refusal.into())
        }
        Ok(poll)
    }

    /// 🔁️ Whether a refused turn still holds its outcome for the next [`Self::pump_one_for_interactive_turn`] to offer again.
    pub fn refused_turn_pending(&self)->bool{self.ticket.is_some()&&self.checked_out.is_some()}

    /// ⚖️ Refuses a turn whose receipt differs from its issued authority or whose callback outspent its lent work.
    fn accept_original_turn(&self,cx:&StepContext<'_>,granted:RetainedCloneGrant,before:RetainedCloneProgress,held:RetainedCloneProgress,overspent:bool)->Result<(),ValueError>{
        let refusal=|message|ValueError::literal(ValueRefusalKind::InvariantViolated,message);
        let (issued,progress)=self.checked_out_retained_step_receipt().ok_or_else(||refusal("original callback omitted its physical receipt"))?;
        if *issued!=granted||!progress.fits(granted)||semio_framework_job_worker_authority::original_worker_current_progress(before,cx.retained_progress(),held,cx.reserved_return_progress())?!=*progress{return Err(refusal("original callback receipt differs from its issued authority or posted effects"))}
        if overspent{return Err(refusal("original callback outspent its lent work units"))}
        Ok(())
    }

    /// 📥️ Returns the original effective grant and actual physical receipt once before semantic custody advances.
    /// 🔎️ Borrows the original issued authority and pending physical receipt without handing it back.
    pub fn checked_out_retained_step_receipt(&self)->Option<(&RetainedCloneGrant,&RetainedCloneProgress)>{self.checked_out.as_ref().and_then(WorkerJobOutcome::retained_step_receipt)}

    pub fn take_checked_out_retained_step_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.checked_out.as_mut().and_then(WorkerJobOutcome::take_retained_step_receipt)}

    /// 🧾️ Borrows the actual same-owner worker receipt before transferring its outcome.
    pub fn checked_out_retained_step_progress(&self)->Option<RetainedCloneProgress>{self.checked_out.as_ref().map(WorkerJobOutcome::retained_step_progress)}

    /// 🪪️ Exposes the complete borrowed continuation after the same physical receipt fence.
    pub fn checked_out_continuation(&self)->Option<OriginalJobContinuationView<'_>>{self.checked_out.as_ref().and_then(WorkerJobOutcome::continuation)}
    pub fn checked_out_outcome(&self)->Result<Option<JobOutcomeView<'_>>,ValueError>{match self.checked_out.as_ref(){Some(original)=>original.outcome(),None=>Ok(None)}}

    /// 📦️ Receives the checked-out completed payload without acknowledging its descriptor.
    pub fn take_checked_out_completed_payload(&mut self, output: &mut Option<RetainedJobPayload>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.checked_out.as_mut().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "original completed worker is not checked out"))?.take_completed_payload(output, cx)
    }

    /// 🎫️ Observes the same paid descriptor through its separate acknowledgement and removal phases.
    pub fn checked_out_outcome_descriptor(&self)->Option<&JobOutcomeDescriptor>{self.checked_out.as_ref().and_then(WorkerJobOutcome::outcome_descriptor)}

    /// 🛑️ Keeps the worker's original refusal inside its checked-out authority.
    pub fn checked_out_failure(&self)->Option<&OriginalTurnFailure>{self.checked_out.as_ref().and_then(WorkerJobOutcome::retained_failure)}

    pub fn callback_verdict(&self) -> Option<&semio_framework_trace::CallbackVerdict> {
        self.checked_out.as_ref().and_then(WorkerJobOutcome::callback_verdict)
    }

    pub fn overrun_ledger(&self) -> Option<&semio_framework_trace::StepOverrunLedger> {
        self.checked_out.as_ref().and_then(WorkerJobOutcome::overrun_ledger)
    }

    pub fn acknowledge_checked_out_outcome(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{match self.checked_out.as_mut(){Some(original)=>original.acknowledge_outcome(cx),None=>Ok(true)}}

    pub fn checked_out_job_mut(&mut self) -> Option<&mut J> {
        self.checked_out.as_mut().and_then(|original|original.job_mut().ok())
    }
    pub fn checked_out_job(&self)->Option<&J>{self.checked_out.as_ref().map(WorkerJobOutcome::job)}

    /// 🧮️ Inspect the exact retained owner without advancing or enlarging its close grant.
    pub fn retirement_demands(&self,maximum_copy_bytes:usize) -> Result<RetirementDemand,WorkerJobDemandError> {
        match self.checked_out.as_ref().and_then(|owner| owner.authority.as_ref()) {
            Some(authority)=>authority.retirement_demands(maximum_copy_bytes).map_err(WorkerJobDemandError::Refused),
            None=>self.session.retirement_demands(maximum_copy_bytes),
        }
    }

    pub fn resume(&mut self) -> Result<(), WorkerJobContention> {
        let owner = self.checked_out.take().ok_or_else(|| self.session.contention())?;
        owner.resume().map_err(|owner| {
            self.checked_out = Some(owner);
            self.session.contention()
        })
    }

    pub fn begin_close(&mut self) {
        if let Some(owner) = self.checked_out.take() {
            owner.begin_close();
        } else {
            let _ = self.session.begin_close();
        }
    }

    pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<WorkerJobCloseStep,OriginalTurnFailure>{
        let grant=cx.retained_grant();if cx.retirement_should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(WorkerJobCloseStep::Pending{progress:Default::default()})}
        if let Some(mut owner)=self.checked_out.take(){
            if let Some(demand)=owner.authority.as_ref().and_then(OriginalWorkerJobAuthority::outcome_demands){
                let _=demand;let before=cx.retained_progress();let result=owner.acknowledge_outcome(cx);let after=cx.retained_progress();self.checked_out=Some(owner);return result.map(|_|WorkerJobCloseStep::Pending{progress:RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes}})
            }
            let progress=RetainedCloneProgress{copied_items:1,..Default::default()};if let Err(error)=cx.consume_retained(progress){self.checked_out=Some(owner);return Err(error.into())}cx.consume_fuel(1);owner.begin_close();return Ok(WorkerJobCloseStep::Pending{progress})
        }
        self.session.close_step(cx)
    }

    /// 🪢️ Preserves checkout ownership while forwarding the caller's borrowed original cancellation root.
    pub fn has_original_cancel_alias_witness(&self,witness:&CancelToken)->Result<bool,WorkerJobDemandError>{
        if self.checked_out.is_some(){return Ok(false);}
        self.session.has_original_cancel_alias_witness(witness)
    }

    /// ✖️ Preserves checkout ownership while forwarding the caller's borrowed original cancellation root.
    pub fn return_original_cancel_alias_step(&self,witness:&CancelToken,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneStep>,WorkerJobDemandError>{
        if self.checked_out.is_some(){return semio_framework_value::RetainedWorkOutcome{result:Ok(None),work:0};}
        self.session.return_original_cancel_alias_step(witness,effect)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.checked_out.is_none() && self.session.terminal_is_empty()
    }

    /// 🔭️ The named phase this mounted session's close cursor is parked in — see
    /// [`WorkerJobClosePhase`]. A retained checked-out outcome is the mounted half's own phase and
    /// outranks whatever the inner session reports.
    pub fn close_phase(&self) -> WorkerJobClosePhase {
        if self.checked_out.is_some() { WorkerJobClosePhase::CheckedOut } else { self.session.close_phase() }
    }
}

impl<J: InteractiveJob + 'static> BatchJobSession<J> {
    /// 🪪️ Borrows the original parameters under the same native custody gate used by close quotes.
    pub fn original_identity(&self)->Result<Option<(OperationId,Generation)>,WorkerJobContention>{
        if let Some(owner)=self.checked_out.as_ref(){return Ok(owner.authority.as_ref().and_then(OriginalWorkerJobAuthority::source_identity))}
        if self.session.inner.0.is_none(){return Ok(None)}
        let phase=self.session.inner.phase();
        if matches!(phase,SESSION_SUBMITTED|SESSION_TRANSITION|SESSION_CHECKED_OUT|SESSION_EMPTY)||self.session.inner.phase.compare_exchange(phase,SESSION_TRANSITION,Ordering::AcqRel,Ordering::Acquire).is_err(){return Err(self.session.contention())}
        let authority=unsafe{self.session.inner.take_authority()};
        let identity=authority.source_identity();
        unsafe{self.session.inner.put_authority_quiet(authority,phase)};Ok(identity)
    }



    /// 🤝️ Hands the same prepared native authority to Batch on a separate paid metadata turn.
    pub fn admit_prepared(original:&mut Option<WorkerJobSession<J>>,control:&mut impl WorkerJobAdmissionControl)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
        let invalid=||ValueError::literal(ValueRefusalKind::InvariantViolated,"prepared Batch admission requires the same idle original authority");
        let session=original.as_ref().ok_or_else(invalid)?;
        if session.inner.0.is_none(){return Err(invalid())}
        let grant=control.admission_grant()?;
        if !control.admission_is_open()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
        if session.inner.phase.compare_exchange(SESSION_IDLE,SESSION_TRANSITION,Ordering::AcqRel,Ordering::Acquire).is_err(){return Err(invalid())}
        let authority=unsafe{session.inner.take_authority()};
        let admitted=authority.can_admit_prepared(control,session.generation)&&!session.inner.close_requested.load(Ordering::Acquire);
        let progress=RetainedCloneProgress{copied_items:1,..Default::default()};
        let received=if admitted{control.receive_admission(progress)}else{Err(invalid())};
        unsafe{session.inner.put_authority_quiet(authority,SESSION_IDLE)};
        received?;
        let session=original.take().ok_or_else(invalid)?;
        Ok(Some((Self{session,ticket:None,checked_out:None},progress)))
    }

    /// 🎟️ Keeps the exact original callback ticket while the caller separately receives semantic custody.
    pub fn step_on_original_caller(&mut self,cx:&mut StepContext<'_>)->Result<WorkerJobPoll,OriginalTurnFailure>{
        if self.checked_out.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original batch outcome remains checked out").into())}
        let Some((ticket,poll))=self.session.try_step_on_original_caller(cx)?else{return Ok(WorkerJobPoll::Idle)};
        if poll!=WorkerJobPoll::Idle{self.ticket=Some(ticket)}
        Ok(poll)
    }

    pub fn poll(&self) -> WorkerJobPoll {
        if self.checked_out.is_some() { WorkerJobPoll::CheckedOut } else { self.session.poll() }
    }

    /// 🔎️ Borrows the original issued authority and pending physical receipt without handing it back.
    pub fn checked_out_retained_step_receipt(&self)->Option<(&RetainedCloneGrant,&RetainedCloneProgress)>{self.checked_out.as_ref().and_then(WorkerJobOutcome::retained_step_receipt)}

    pub fn take_checked_out_retained_step_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.checked_out.as_mut().and_then(WorkerJobOutcome::take_retained_step_receipt)}

    pub fn acknowledge_outcome(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{match self.checked_out.as_mut(){Some(original)=>original.acknowledge_outcome(cx),None=>Ok(false)}}

    pub fn checkout_outcome(&mut self) -> bool {
        if self.checked_out.is_some() {
            return true;
        }
        let owner = match self.session.poll() {
            WorkerJobPoll::Outcome => match self.ticket.take().and_then(|ticket| self.session.take_outcome(ticket).ok()) {
                Some(owner) => owner,
                None => return false,
            },
            WorkerJobPoll::Terminal => match self.session.take_terminal().ok() {
                Some(owner) => owner,
                None => return false,
            },
            _ => return false,
        };
        self.checked_out = Some(owner);
        true
    }

    /// 🗂️ Exposes the complete borrowed continuation after the same physical receipt fence.
    pub fn checked_out_continuation(&self)->Option<OriginalJobContinuationView<'_>>{self.checked_out.as_ref().and_then(WorkerJobOutcome::continuation)}
    /// 🛑️ The typed refusal a checked-out job ended with instead of an outcome: a step it refused hands its cause back as a continuation.
    pub fn checked_out_refusal(&self)->Option<&OriginalTurnFailure>{let original=self.checked_out.as_ref()?;original.retained_failure().or_else(||original.continuation().and_then(|view|view.callback))}

    pub fn checked_out_outcome(&self)->Result<Option<JobOutcomeView<'_>>,ValueError>{match self.checked_out.as_ref(){Some(original)=>original.outcome(),None=>Ok(None)}}

    pub fn callback_verdict(&self) -> Option<&semio_framework_trace::CallbackVerdict> {
        self.checked_out.as_ref().and_then(WorkerJobOutcome::callback_verdict)
    }

    pub fn overrun_ledger(&self) -> Option<&semio_framework_trace::StepOverrunLedger> {
        self.checked_out.as_ref().and_then(WorkerJobOutcome::overrun_ledger)
    }

    pub fn checked_out_job(&self) -> Option<&J> {
        self.checked_out.as_ref().map(WorkerJobOutcome::job)
    }

    pub fn checked_out_job_mut(&mut self) -> Option<&mut J> {
        WorkerJobOutcome::job_mut(self.checked_out.as_mut()?).ok()
    }

    /// 🧭️ Forward the exact owner demand while preserving checkout and worker ownership.
    pub fn retirement_demands(&self,maximum_copy_bytes:usize) -> Result<RetirementDemand,WorkerJobDemandError> {
        match self.checked_out.as_ref().and_then(|owner| owner.authority.as_ref()) {
            Some(authority)=>authority.retirement_demands(maximum_copy_bytes).map_err(WorkerJobDemandError::Refused),
            None=>self.session.retirement_demands(maximum_copy_bytes),
        }
    }

    pub fn resume(&mut self) -> Result<(), WorkerJobContention> {
        let owner = self.checked_out.take().ok_or_else(|| self.session.contention())?;
        owner.resume().map_err(|owner| {
            self.checked_out = Some(owner);
            self.session.contention()
        })
    }

    pub fn begin_close(&mut self) {
        if let Some(owner) = self.checked_out.take() {
            owner.begin_close();
        } else {
            let _ = self.session.begin_close();
        }
    }

    pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<WorkerJobCloseStep,OriginalTurnFailure>{
        let grant=cx.retained_grant();if cx.retirement_should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(WorkerJobCloseStep::Pending{progress:Default::default()})}
        if let Some(owner)=self.checked_out.take(){let progress=RetainedCloneProgress{copied_items:1,..Default::default()};if let Err(error)=cx.consume_retained(progress){self.checked_out=Some(owner);return Err(error.into())}cx.consume_fuel(1);owner.begin_close();return Ok(WorkerJobCloseStep::Pending{progress})}
        self.session.close_step(cx)
    }

    /// ❌️ Preserves checkout custody before inspecting the original borrowed cancellation witness.
    pub fn has_original_cancel_alias_witness(&self,witness:&CancelToken)->Result<bool,WorkerJobDemandError>{if self.checked_out.is_some(){return Ok(false)}self.session.has_original_cancel_alias_witness(witness)}
    /// 🪜️ Returns the original alias through its sole session after checkout custody has returned.
    pub fn return_original_cancel_alias_step(&self,witness:&CancelToken,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneStep>,WorkerJobDemandError>{if self.checked_out.is_some(){return semio_framework_value::RetainedWorkOutcome{result:Ok(None),work:0}}self.session.return_original_cancel_alias_step(witness,effect)}

    pub fn terminal_is_empty(&self) -> bool {
        self.checked_out.is_none() && self.session.terminal_is_empty()
    }

    /// 📪️ Observe the actual batch checkout or original worker retirement phase without effects.
    pub fn close_phase(&self)->WorkerJobClosePhase{if self.checked_out.is_some(){WorkerJobClosePhase::CheckedOut}else{self.session.close_phase()}}
}
//#endregion 🏭️RetainedSessions
