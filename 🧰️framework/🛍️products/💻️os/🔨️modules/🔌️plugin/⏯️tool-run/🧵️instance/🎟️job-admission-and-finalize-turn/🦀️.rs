//! 🎟️ Job admission and finalize turn of the instance tool run turns: the job admission, fault, step and completion, the revalidation completion and the finalize turn. See [`super`].

use super::*;
use semio_framework::Fault;
use semio_plugin_decl_app::tool_run_contract::ToolRunJobAdmission;
use semio_framework_tool_run::{ToolRunTraceApplyCursor,ToolRunTracePage};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use std::collections::VecDeque;

fn job_admission(state: ToolRunState, purpose: ToolRunJobPurpose) -> ToolRunJobAdmission {
    match (state, purpose) {
        (ToolRunState::Starting, ToolRunJobPurpose::Run) => ToolRunJobAdmission::Initial,
        _ => ToolRunJobAdmission::Continuation,
    }
}

fn advance_tool_run_trace(
    store:&mut ToolRunTraceStore,
    keys:&ToolRunTraceKeys,
    recent:&mut VecDeque<u64>,
    pages:&[ToolRunTracePage],
    cursor:&mut ToolRunTraceApplyCursor,
    cx:&mut StepContext<'_>,
)->Result<bool,OriginalTurnFailure>{
    if recent.capacity()<TOOL_RUN_PANEL_TRACE_ROWS{
        return Err(ValueError::invariant("the mounted trace panel requires its reserved recent rows").into())
    }
    for _ in 0..cx.retained_grant().maximum_items {
        let mut demand=store.next_funded_apply_demand(cursor,pages)?;
        let panel_bytes=size_of::<VecDeque<u64>>()+(recent.len()+2)*size_of::<u64>();
        demand.copy_bytes=demand.copy_bytes.checked_add(panel_bytes)
            .ok_or_else(||ValueError::invariant("the mounted trace panel copy quote overflowed"))?;
        if cx.should_yield()||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,performed))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|{
            let mut step=store.step_funded_apply(cursor,pages,effect)?;
            if let Some(op)=step.applied{
                semio_plugin_tool_run::record_tool_run_trace_op(keys,recent,op);
                step.progress.copied_bytes+=panel_bytes;
            }
            Ok::<_,ValueError>(step)
        })?else{return Ok(false)};
        let progress=match &result{Ok(step)=>step.progress,Err(error)=>error.retained_progress()};
        cx.consume_retained(progress)?;
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
        if result?.complete { return Ok(true); }
        if progress == RetainedCloneProgress::default() { break; }
    }
    Ok(false)
}

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> ToolRunCtx<'ctx, A, M, X> {
    pub(super) async fn admit_tool_run_job(&mut self) -> Result<(), Fault> {
        if let Some(entry) = selected_entry_mut!(self.tool_runs).filter(|entry| entry.slot.state == ToolRunState::Starting) {
            let generation = self.stores.store.generation();
            if entry.base_generation != generation {
                entry.replace_base(self.stores.store.snapshot_owner());
                entry.replace_overlay(Arc::clone(&entry.base));
                entry.base_generation = generation;
                entry.identity.base_revision = self.stores.store.content_revision();
                entry.trace.rebind(entry.identity);
            }
            entry.child_inputs = A::tool_run_child_input_key(&entry.tool_id, &entry.base).map(|key| (self.child_composition.child_content_generation, key));
        }
        let Some(entry) = selected_entry!(self.tool_runs) else { return Ok(()) };
        let (run, generation, state) = (entry.slot.run, entry.slot.generation, entry.slot.state);
        entry.port.wake();
        match self.tools.build_tool_run_job_slot(&*self.stores, &*self.child_composition, entry, ToolRunJobPurpose::Run, job_admission(state, ToolRunJobPurpose::Run)) {
            Ok(Some(job)) => {
                let entry = selected_entry_required!(self.tool_runs,"job admission")?;
                entry.job = Some(job);
                entry.held = None;
                entry.holding = false;
                entry.restate = false;
                if state == ToolRunState::Starting {
                    self.apply_tool_run_driver_event(ToolRunEvent::JobAdmitted { run, generation });
                }
            }
            Ok(None) | Err(_) => self.fault_tool_run(run, generation),
        }
        self.mark_tool_run_ui_dirty();
        Ok(())
    }

    pub(super) fn fault_tool_run(&mut self, run: u64, generation: u32) {
        if self.settle_faulted_tool_run(run, generation) {
            if let Some(entry) = selected_entry_mut!(self.tool_runs) {
                entry.framework_step(ToolRunStepKind::Danger, TOOL_RUN_REASON_CONFLICT, &[ToolRunStepArg::Unsigned(0)]);
            }
            self.mark_tool_run_document_dirty();
        }
    }

    /// 🛑️ Ends a faulted run keeping where it stopped and why; `false` when the run was not one a fault could end.
    pub(super) fn settle_faulted_tool_run(&mut self, run: u64, generation: u32) -> bool {
        if self.apply_tool_run_driver_event(ToolRunEvent::JobFault { run, generation }) != Some(ToolRunEffect::DiscardProvisional) {
            return false;
        }
        if let Some(entry) = selected_entry_mut!(self.tool_runs) {
            entry.keep_job_progress();
        }
        self.tool_runs.close_current_job();
        self.tool_runs.discard_provisional();
        true
    }

    /// 🦶️ The mounted caller lends the same original source, decoder and page ledger to native tick receiving.
    pub(super) fn step_tool_run_job(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        if cx.should_yield(){return Ok(())}
        let Some(entry)=selected_entry_mut!(self.tool_runs)else{return Ok(())};
        if !entry.native.initialize(&entry.tool_id,entry.identity,entry.slot.state,cx)?{return Ok(())}
        let(run,generation)=(entry.slot.run,entry.slot.generation);
        let single=entry.slot.state==ToolRunState::Paused&&entry.pending_step;
        let Some(job)=entry.job.as_mut()else{return Ok(())};
        let flushing=entry.slot.state==ToolRunState::Finalizing&&job.purpose==ToolRunJobPurpose::Run;
        if flushing&&(job.original_failure.is_some()||job.origin.continuation().is_some()){return self.reject_tool_run_publication(run,generation, TOOL_RUN_REASON_CONFLICT).map_err(Into::into)}
        if job.original_failure.is_some()||job.origin.continuation().is_some(){return Ok(())}
        if let Some(descriptor)=job.origin.outcome(){
            let kind = descriptor.kind();
            if job.outcome_received {
                if job.origin.acknowledge_outcome(cx)? {
                    job.outcome_received = false;
                    if kind == semio_framework_job::JobOutcomeKind::Complete {
                        if job.purpose == ToolRunJobPurpose::Revalidate {
                            self.complete_tool_run_revalidation();
                        } else {
                            self.complete_tool_run_job(run, generation);
                        }
                    }
                }
                return Ok(());
            }
            let interactive:&dyn semio_framework_job::InteractiveJob=match &job.job{ToolRunJobHandle::Plain(job)=>job.as_ref(),ToolRunJobHandle::Retargetable(job)=>job.as_ref()};
            match interactive.borrow_outcome(descriptor)?{
                semio_framework_job::JobOutcomeView::PreviewReady{payload,..}=>{
                    let source=semio_plugin_tool_run::original_native_tick::OriginalPreviewPages(payload);
                    let ready=entry.native.receive_with_domain(&source,entry.identity,entry.slot.state,|tick,cx|{
                        if entry.operations.ingest(tick,&self.stores.store,&mut entry.overlay,cx)?{
                            Ok(Some(entry.operations.len()as u32))
                        }else{Ok(None)}
                    },|pages,cursor,cx|{
                        advance_tool_run_trace(&mut entry.trace,&entry.trace_keys,&mut entry.recent_trace,pages,cursor,cx)
                    },cx)?;
                    if ready&&entry.native.acknowledge_received(&mut job.outcome_received,cx)?{
                        if single && !interactive.checkpoint_follows_preview() && entry.native.borrowed_view(entry.identity,entry.slot.state).is_some_and(|view| view.progress.completed > entry.step_start) {
                            entry.pending_step=false;
                        }
                        self.mark_tool_run_ui_dirty();
                    }
                    return Ok(())
                }
                semio_framework_job::JobOutcomeView::CheckpointReady{state,applied_progress,..}=>{
                    entry.checkpoint.receive(job.operation.0,state,&mut job.outcome_received,cx)?;
                    if single && job.outcome_received && applied_progress > entry.step_start {
                        entry.pending_step=false;
                    }
                    return Ok(())
                }
                semio_framework_job::JobOutcomeView::Fault{..}=>{},
                semio_framework_job::JobOutcomeView::Complete{state,output,..}if state.is_some()||output.is_some()=>{},
                _=>{},
            }
            let unrestated=matches!(&job.job,ToolRunJobHandle::Retargetable(job) if job.restating());
            if !cx.retained_work_can_enter(RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()}){return Ok(())}
            job.outcome_received=true;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<bool>(),..Default::default()})?;cx.consume_fuel(1);
            if flushing&&matches!(kind,semio_framework_job::JobOutcomeKind::Fault|semio_framework_job::JobOutcomeKind::Cancelled){return self.reject_tool_run_publication(run,generation, TOOL_RUN_REASON_CONFLICT).map_err(Into::into)}
            if flushing&&kind==semio_framework_job::JobOutcomeKind::Complete&&unrestated{return self.refuse_stalled_accept().map_err(Into::into)}
            match kind {
                semio_framework_job::JobOutcomeKind::Fault => { if self.settle_faulted_tool_run(run,generation) { self.mark_tool_run_document_dirty(); } }
                semio_framework_job::JobOutcomeKind::Cancelled => self.fault_tool_run(run,generation),
                _ => {}
            }
            return Ok(())
        }
        let fuel=semio_framework_job::INTERACTIVE_LANE_FUEL;let deadline=cx.deadline_us();
        let stepped = if single {
            cx.with_original_work_loan_for_step(fuel, deadline, entry.step_start, |cx| job.drive(cx))
        } else {
            cx.with_original_work_loan(fuel, deadline, |cx| job.drive(cx))
        };
        let continued=job.origin.continuation().is_some();
        if let Err(failure)=stepped{*job.original_failure=Some(failure);self.fault_tool_run(run,generation);}else if continued{self.fault_tool_run(run,generation);}
        Ok(())
    }

    /// 🏁️ A finished job's completion — and, for a run whose declaration accepts itself, its finalization too.
    ///
    /// 🪪️ `Complete` means "the job is done and the run awaits the finalize that publishes its
    /// provisional edits". A run that declares `mutating: false` authors no provisional edit at all, so
    /// there is nothing for a finalize to publish and nothing for a user to review: leaving it parked in
    /// `Complete` only holds the tool's single run slot open, and a `toolRunStart` against a non-terminal
    /// run is `ToolRunRejection::Busy`. That is how generation3d's read-only `previewEval` ran exactly
    /// ONCE per session — every later start, whether a poll's or a gesture's own, was refused by the
    /// finished run still sitting in the slot, and the 3d preview stopped re-evaluating
    /// (`📓️preview-rearm-after-inspector-edit-2026-09-14.md`, `📋️tool-run-contract.md` §2.2). Asking a
    /// read-only run's owner to dispatch a finalize it has nothing to finalize is a round trip the host
    /// can always lose: it happens on the host's own refresh cadence, and a run action that publishes
    /// nothing moves no UI that would provoke the next pass.
    fn complete_tool_run_job(&mut self, run: u64, generation: u32) {
        let resident = selected_entry_mut!(self.tool_runs).is_some_and(|entry| entry.definition.mutating && entry.job.as_mut().is_some_and(|job| job.retargetable().is_some()));
        if let Some(entry) = selected_entry_mut!(self.tool_runs).filter(|_| resident) {
            entry.settle_refold();
        } else {
            self.tool_runs.close_current_job();
        }
        self.apply_tool_run_driver_event(ToolRunEvent::JobComplete { run, generation });
        if let Some(entry) = selected_entry_mut!(self.tool_runs) {
            entry.pending_step = false;
        }
        if selected_entry!(self.tool_runs).is_some_and(|entry| entry.definition.accepts_automatically() && entry.slot.state == ToolRunState::Complete) {
            let (run, generation) = self.tool_runs.slot().map_or((run, generation), |slot| (slot.run, slot.generation));
            if let Some(ToolRunEffect::BeginFinalize) = self.apply_tool_run_driver_event(ToolRunEvent::Finalize { run, generation }) {
                if let Some(entry) = selected_entry_mut!(self.tool_runs) {
                    entry.finalize = Some(ToolRunFinalize { phase: ToolRunFinalizePhase::Pending, publication: None, ingress:Default::default(),rejected:false,restart_for_child_inputs:false,retracted: 0, published: false, waited: 0 });
                }
            }
        }
        self.mark_tool_run_document_dirty();
    }

    /// ⌛️ Counts one turn an accept spends waiting; `false` once the bound is spent and the accept was refused.
    fn wait_for_accept(&mut self) -> Result<bool, Fault> {
        let Some(finalize) = selected_entry_mut!(self.tool_runs).and_then(|entry| entry.finalize.as_mut()) else { return Ok(false) };
        finalize.waited = finalize.waited.saturating_add(1);
        if finalize.waited <= TOOL_RUN_ACCEPT_WAIT_TURNS_MAX {
            return Ok(true);
        }
        self.refuse_stalled_accept()?;
        Ok(false)
    }

    /// 🚧️ Refuses an accept whose run cannot catch up: the run keeps its provisional ops and says why.
    fn refuse_stalled_accept(&mut self) -> Result<(), Fault> {
        let Some(entry) = selected_entry_mut!(self.tool_runs) else { return Ok(()) };
        let (run, generation) = (entry.slot.run, entry.slot.generation);
        entry.held = None;
        self.reject_tool_run_publication(run, generation, TOOL_RUN_REASON_ACCEPT_STALLED)
    }

    /// 🤝️ Brings the resident job up to what an accept may publish: nothing uncommitted stays held and the restated
    /// ops have arrived. `true` once the job may be closed.
    fn settle_accept(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(entry) = selected_entry_mut!(self.tool_runs) else { return Ok(true) };
        if !entry.job.as_ref().is_some_and(|job| job.purpose == ToolRunJobPurpose::Run && job.is_retargetable()) {
            return Ok(true);
        }
        if entry.holding && entry.job.as_ref().is_some_and(|job| job.at_tick_boundary()) {
            if let Some(job) = entry.job.as_mut().and_then(|slot| slot.retargetable()) {
                job.hold(&[]);
                entry.port.wake();
            }
            entry.holding = false;
            entry.held = None;
            entry.note_restatement();
        }
        if !entry.holding && !entry.owes_restate() {
            return Ok(true);
        }
        if entry.owes_restate() && entry.port.is_waiting() && entry.job.as_ref().is_some_and(|job| job.at_tick_boundary()) {
            self.refuse_stalled_accept()?;
            return Ok(false);
        }
        if self.wait_for_accept()? {
            self.step_tool_run_job(cx)?;
        }
        Ok(false)
    }

    fn complete_tool_run_revalidation(&mut self) {
        self.tool_runs.close_current_job();
        let Some(entry) = selected_entry_mut!(self.tool_runs) else { return };
        let (run, generation) = (entry.slot.run, entry.slot.generation);
        let retracted = entry.finalize.as_ref().map_or(0, |finalize| finalize.retracted);
        if retracted == 0 {
            if let Some(finalize) = entry.finalize.as_mut() {
                finalize.phase = ToolRunFinalizePhase::Publishing;
            }
            return;
        }
        entry.conflicts = entry.conflicts.saturating_add(retracted);
        entry.framework_step(ToolRunStepKind::Danger, TOOL_RUN_REASON_CONFLICT, &[ToolRunStepArg::Unsigned(u64::from(retracted))]);
        let finalize = entry.finalize.take();
        self.tool_runs.retire_owners(None, Vec::new(), finalize);
        self.apply_tool_run_driver_event(ToolRunEvent::RevalidationConflicts { run, generation });
        self.mark_tool_run_document_dirty();
    }

    /// 🏁️ Finalize (§2.7.4): freshness refold on the head, optional revalidate job, one outbound batched `Edit`.
    pub(super)  async fn finalize_tool_run_turn(&mut self,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        let grant=cx.retained_grant();
        let store_generation = self.stores.store.generation();
        let member_generation = self.shared().tool_run_member_generation();
        let child_inputs = selected_entry!(self.tool_runs).and_then(|entry| self.live_tool_run_child_inputs(entry));
        let entry = selected_entry_required!(self.tool_runs,"finalize")?;
        let phase = entry.finalize.as_ref().map_or(ToolRunFinalizePhase::Pending, |finalize| finalize.phase);
        if child_inputs != entry.child_inputs && entry.finalize.as_ref().is_some_and(|finalize| {
            !finalize.restart_for_child_inputs && !finalize.published
                && !finalize.publication.as_ref().is_some_and(|publication| publication.published)
        }) {
            let entry = selected_entry_required!(self.tool_runs, "child inputs invalidated finalization")?;
            if let Some(finalize) = entry.finalize.as_mut() {
                finalize.restart_for_child_inputs = true;
                finalize.phase = ToolRunFinalizePhase::Closing;
            }
            self.tool_runs.close_current_job();
            self.tool_runs.discard_provisional();
            self.mark_tool_run_document_dirty();
            return Ok(());
        }
        if phase == ToolRunFinalizePhase::Pending && self.tools.document_edit_pending() {
            return self.wait_for_accept().map(drop).map_err(Into::into);
        }
        let moved = match (entry.member.as_ref(), member_generation) {
            (Some(member), Some(generation)) => member.base_generation != generation,
            (Some(_), None) => false,
            (None, _) => entry.base_generation != store_generation,
        };
        let republish = matches!(phase, ToolRunFinalizePhase::Pending | ToolRunFinalizePhase::Revalidating) || (phase == ToolRunFinalizePhase::Publishing && entry.member.is_some());
        if moved && republish {
            let resident = phase == ToolRunFinalizePhase::Pending && entry.member.is_none() && entry.job.as_ref().is_some_and(|job| job.purpose == ToolRunJobPurpose::Run && job.is_retargetable());
            if resident && entry.job.as_ref().is_some_and(|job| !job.at_tick_boundary()) {
                if !self.wait_for_accept()? {
                    return Ok(());
                }
                return self.step_tool_run_job(cx);
            }
            entry.replace_base(self.stores.store.snapshot_owner());
            entry.base_generation = store_generation;
            entry.begin_refold(true);
            if let (Some(member), Some(generation)) = (entry.member.as_mut(), member_generation) {
                member.base_generation = generation;
                member.rebase = true;
                member.retired_emits.extend(member.emit.take());
                member.retired_emission_owners.extend(member.emission_owner.take());
            }
            entry.framework_step(ToolRunStepKind::Warning, TOOL_RUN_REASON_REBASING, &[]);
            if let Some(finalize) = entry.finalize.as_mut() {
                finalize.phase = ToolRunFinalizePhase::Pending;
                finalize.retracted = 0;
            }
            if resident {
                entry.identity.base_revision = self.stores.store.content_revision();
                entry.trace.rebind(entry.identity);
                self.tool_runs.rebind_current_job();
            }
            if !selected_entry!(self.tool_runs).is_some_and(ToolRunEntry::owes_restate) {
                self.tool_runs.close_current_job();
            }
            return Ok(());
        }
        if self.refold_tool_run(cx)? {
            return Ok(());
        }
        match phase {
            ToolRunFinalizePhase::Pending => {
                if !self.settle_accept(cx)? {
                    return Ok(());
                }
                if selected_entry!(self.tool_runs).is_some_and(|entry| entry.job.as_ref().is_some_and(|job| job.purpose == ToolRunJobPurpose::Run)) {
                    self.tool_runs.close_current_job();
                    return Ok(());
                }
                let entry = selected_entry!(self.tool_runs).ok_or_else(|| tool_run_slot_lost("finalize pending"))?;
                let (run, generation) = (entry.slot.run, entry.slot.generation);
                let entry=selected_entry_required!(self.tool_runs,"finalize preparation")?;
                if entry.member.is_none()&&!entry.operations.prepare_finalization(&self.stores.store,&mut entry.provisional,cx)?{return Ok(())}
                let next = if entry.definition.revalidate_job.is_some() && !(entry.provisional.is_empty() && entry.member.as_ref().is_none_or(|member| member.ops.is_empty())) {
                    match self.tools.build_tool_run_job_slot(&*self.stores, &*self.child_composition, entry, ToolRunJobPurpose::Revalidate, job_admission(entry.slot.state, ToolRunJobPurpose::Revalidate)) {
                        Ok(Some(job)) => {
                            selected_entry_required!(self.tool_runs,"revalidate admission")?.job = Some(job);
                            ToolRunFinalizePhase::Revalidating
                        }
                        Ok(None) | Err(_) => return self.reject_tool_run_publication(run, generation, TOOL_RUN_REASON_CONFLICT).map_err(Into::into),
                    }
                } else {
                    ToolRunFinalizePhase::Publishing
                };
                if let Some(finalize) = selected_entry_mut!(self.tool_runs).and_then(|entry| entry.finalize.as_mut()) {
                    finalize.phase = next;
                }
                Ok(())
            }
            ToolRunFinalizePhase::Revalidating => self.step_tool_run_job(cx),
            ToolRunFinalizePhase::Publishing => loop {
                let before = (cx.fuel_remaining(), cx.retained_progress());
                let abort_publishing = selected_entry!(self.tool_runs).is_some_and(ToolRunEntry::abort_publishing);
                self.publish_tool_run(cx).await?;
                if abort_publishing != selected_entry!(self.tool_runs).is_some_and(ToolRunEntry::abort_publishing) { self.mark_tool_run_ui_dirty(); }
                let publishing = selected_entry_mut!(self.tool_runs).and_then(|entry| entry.finalize.as_ref()).is_some_and(|finalize| finalize.phase == ToolRunFinalizePhase::Publishing);
                if !publishing || cx.should_yield() || before == (cx.fuel_remaining(), cx.retained_progress()) {
                    break Ok(());
                }
            },
            ToolRunFinalizePhase::Closing => loop {
                let before = (cx.fuel_remaining(), cx.retained_progress());
                let Some(entry) = selected_entry_mut!(self.tool_runs) else { return Ok(()) };
                if entry.operations.terminal_is_empty() {
                    self.close_tool_run_publication(cx)?;
                } else {
                    entry.operations.close_step(&self.stores.store, cx)?;
                }
                let closing = selected_entry_mut!(self.tool_runs).and_then(|entry| entry.finalize.as_ref()).is_some_and(|finalize| finalize.phase == ToolRunFinalizePhase::Closing);
                if !closing || cx.should_yield() || before == (cx.fuel_remaining(), cx.retained_progress()) {
                    break Ok(());
                }
            },
        }
    }

}

#[cfg(test)]
mod admission_tests {
    use super::*;

    #[test]
    fn real_slot_transitions_keep_rebuilds_out_of_initial_admission() {
        let initial = ToolRunMachine::apply(None, ToolRunEvent::Start { run: 1 }).unwrap().slot.unwrap();
        assert_eq!(job_admission(initial.state, ToolRunJobPurpose::Run), ToolRunJobAdmission::Initial);
        let running = ToolRunMachine::apply(Some(initial), ToolRunEvent::JobAdmitted { run: 1, generation: 0 }).unwrap().slot.unwrap();
        let changed = ToolRunMachine::apply(Some(running), ToolRunEvent::SettingsChanged { run: 1 }).unwrap().slot.unwrap();
        let rebuilt = ToolRunMachine::apply(Some(changed), ToolRunEvent::ChildInputsChanged { run: 1, generation: changed.generation }).unwrap().slot.unwrap();
        assert_eq!(job_admission(rebuilt.state, ToolRunJobPurpose::Run), ToolRunJobAdmission::Continuation);
        let finalizing = ToolRunMachine::apply(Some(rebuilt), ToolRunEvent::Finalize { run: 1, generation: rebuilt.generation }).unwrap().slot.unwrap();
        assert_eq!(job_admission(finalizing.state, ToolRunJobPurpose::Revalidate), ToolRunJobAdmission::Continuation);
    }

    #[test]
    fn initial_admission_is_only_the_first_run_job() {
        for state in ToolRunState::ALL {
            let expected = if state == ToolRunState::Starting { ToolRunJobAdmission::Initial } else { ToolRunJobAdmission::Continuation };
            assert_eq!(job_admission(state, ToolRunJobPurpose::Run), expected);
            assert_eq!(job_admission(state, ToolRunJobPurpose::Revalidate), ToolRunJobAdmission::Continuation);
        }
    }
}
