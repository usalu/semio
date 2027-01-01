//! 👀️ Generation watch and turn driver of the instance tool run turns: the store and settings generation watch, the per-turn driver, the retirement loop, the selected run drive and the refold. See [`super`].

use super::*;
use semio_framework::Fault;

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> ToolRunCtx<'ctx, A, M, X> {
    pub(super) fn live_tool_run_child_inputs(&self, entry: &ToolRunEntry<A>) -> Option<(u64, [u8; 32])> {
        let key = if entry.base_generation == self.stores.store.generation() {
            entry.child_inputs.map(|(_, key)| key)
        } else {
            A::tool_run_child_input_key(&entry.tool_id, self.stores.store.snapshot_ref())
        };
        key.map(|key| (self.child_composition.child_content_generation, key))
    }

    pub(super) fn restart_tool_run_child_inputs(&mut self, inputs: Option<(u64, [u8; 32])>) {
        let Some(entry) = selected_entry!(self.tool_runs) else { return };
        let (run, generation) = (entry.slot.run, entry.slot.generation);
        if self.apply_tool_run_driver_event(ToolRunEvent::ChildInputsChanged { run, generation }) != Some(ToolRunEffect::SpawnJob) {
            return;
        }
        self.tool_runs.close_current_job();
        let Some(entry) = selected_entry_mut!(self.tool_runs) else { return };
        entry.replace_base(self.stores.store.snapshot_owner());
        entry.base_generation = self.stores.store.generation();
        entry.identity.base_revision = self.stores.store.content_revision();
        entry.trace.rebind(entry.identity);
        entry.child_inputs = inputs;
        entry.restarting_child_inputs = true;
        entry.held = None;
        entry.holding = false;
        entry.restate = false;
        entry.framework_step(ToolRunStepKind::Warning, TOOL_RUN_REASON_REBASING, &[]);
        self.tool_runs.discard_provisional();
        self.mark_tool_run_document_dirty();
    }

    fn settle_tool_run_child_restart(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(entry) = selected_entry_mut!(self.tool_runs).filter(|entry| entry.restarting_child_inputs) else { return Ok(true) };
        if !entry.operations.terminal_is_empty() {
            entry.operations.close_step(&self.stores.store, cx)?;
            return Ok(false);
        }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of_val(&entry.operations) + size_of::<bool>(), depth: 1, ..Default::default() };
        if !cx.retained_work_can_enter(demand) {
            return Ok(false);
        }
        entry.operations = Default::default();
        entry.restarting_child_inputs = false;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(true)
    }

    /// 👀️ Store and settings watch (§3.3): emits `baseChanged` / `settingsChanged` with their policies.
    ///
    /// - A base change rebinds a retargetable job to the new identity in place; any other job is closed and
    ///   rebuilt under the new identity (`restart` also discards the provisional ops), so no tick of the old
    ///   identity is ever produced.
    /// - A config or window-config publication is only a settings change when a value behind one of the run's
    ///   declared `settings` pointers changed; `resume` then retargets a retargetable job in place and rebuilds
    ///   any other from its checkpoint.
    fn watch_tool_run_generations(&mut self) {
        let store_generation = self.stores.store.generation();
        let settings_generation = self.shared().tool_run_settings_generation();
        let member_generation = self.shared().tool_run_member_generation();
        let Some(entry) = selected_entry!(self.tool_runs) else { return };
        let (run, state, rebase, reconfigure) = (entry.slot.run, entry.slot.state, entry.definition.rebase, entry.definition.reconfigure);
        let parent_moved = entry.base_generation != store_generation;
        let base_changed = match (entry.member.as_ref(), member_generation) {
            (Some(member), Some(generation)) => member.base_generation != generation,
            (Some(_), None) => false,
            (None, _) => parent_moved,
        };
        let settings_moved = entry.settings_generation != settings_generation;
        if !matches!(state, ToolRunState::Running | ToolRunState::Paused | ToolRunState::Complete) {
            return;
        }
        let child_inputs = self.live_tool_run_child_inputs(entry);
        if child_inputs != entry.child_inputs {
            self.restart_tool_run_child_inputs(child_inputs);
            return;
        }
        if rebase != ToolRunRebasePolicy::Restart && entry.job.as_ref().is_some_and(|job| job.purpose == ToolRunJobPurpose::Run && job.is_retargetable() && !job.at_tick_boundary()) {
            return;
        }
        if parent_moved && entry.member.is_some() {
            let head = self.stores.store.snapshot_owner();
            let Some(entry) = selected_entry_mut!(self.tool_runs) else { return };
            entry.replace_base(head);
            let overlay = Arc::clone(&entry.base);
            entry.replace_overlay(overlay);
            entry.base_generation = store_generation;
        }
        if let (true, Some(generation)) = (base_changed, member_generation.filter(|_| selected_entry!(self.tool_runs).is_some_and(|entry| entry.member.is_some()))) {
            if self.apply_tool_run_driver_event(ToolRunEvent::BaseChanged { run }) == Some(ToolRunEffect::Refold) {
                let restart = rebase == ToolRunRebasePolicy::Restart;
                if restart {
                    self.tool_runs.close_current_job();
                    self.tool_runs.discard_provisional();
                }
                let Some(entry) = selected_entry_mut!(self.tool_runs) else { return };
                if let Some(member) = entry.member.as_mut() {
                    member.base_generation = generation;
                    member.rebase = true;
                }
                entry.framework_step(ToolRunStepKind::Warning, TOOL_RUN_REASON_REBASING, &[]);
                if !restart {
                    self.tool_runs.rebind_current_job();
                }
                self.mark_tool_run_document_dirty();
            }
        } else if base_changed && self.apply_tool_run_driver_event(ToolRunEvent::BaseChanged { run }) == Some(ToolRunEffect::Refold) {
            let head = self.stores.store.snapshot_owner();
            let restart = rebase == ToolRunRebasePolicy::Restart;
            if restart {
                self.tool_runs.close_current_job();
                self.tool_runs.discard_provisional();
            }
            let Some(entry) = selected_entry_mut!(self.tool_runs) else { return };
            entry.replace_base(head);
            entry.base_generation = store_generation;
            entry.identity.base_revision = self.stores.store.content_revision();
            entry.trace.rebind(entry.identity);
            if restart {
                let overlay = Arc::clone(&entry.base);
                entry.replace_overlay(overlay);
            } else {
                entry.begin_refold(true);
            }
            entry.framework_step(ToolRunStepKind::Warning, TOOL_RUN_REASON_REBASING, &[]);
            if !restart {
                self.tool_runs.rebind_current_job();
            }
            self.mark_tool_run_document_dirty();
        }
        if !settings_moved {
            return;
        }
        let Some(entry) = selected_entry!(self.tool_runs) else { return };
        if reconfigure == ToolRunReconfigurePolicy::Resume && entry.job.as_ref().is_some_and(|job| job.purpose == ToolRunJobPurpose::Run && job.is_retargetable() && !job.at_tick_boundary()) {
            return;
        }
        let values = self.stores.tool_run_settings_values(&entry.definition.settings, entry.window.as_ref());
        let Some(entry) = selected_entry_mut!(self.tool_runs) else { return };
        entry.settings_generation = settings_generation;
        if values == entry.settings_values {
            return;
        }
        entry.settings_values = values;
        if self.apply_tool_run_driver_event(ToolRunEvent::SettingsChanged { run }) != Some(ToolRunEffect::Reconfigure) {
            return;
        }
        match reconfigure {
            ToolRunReconfigurePolicy::Restart => {
                self.tool_runs.close_current_job();
                self.tool_runs.discard_provisional();
                self.mark_tool_run_document_dirty();
            }
            ToolRunReconfigurePolicy::Resume => {
                let config = self.stores.config_store.snapshot_owner();
                self.tool_runs.retarget_current_job(|job, identity| job.reconfigure(identity, config));
                self.mark_tool_run_ui_dirty();
            }
        }
    }

    /// ✊️ Tells the resident job the open leaves whenever a press, gesture or typing run changed. It waits while a
    /// document publication is in flight, so a release follows the rebind of the commit that released it.
    fn sync_tool_run_held(&mut self) {
        let revisions = self.tool_machines.provisional_revisions();
        let publishing = self.tools.document_publication_in_flight();
        let Some(entry) = selected_entry_mut!(self.tool_runs).filter(|entry| !publishing && entry.owes_held(revisions)) else { return };
        let held: Vec<&A::Mutation> = self.tool_machines.provisional_mutations().collect();
        if entry.holding || !held.is_empty() {
            let Some(job) = entry.job.as_mut().and_then(|slot| slot.retargetable()) else { return };
            job.hold(&held);
            entry.port.wake();
            entry.note_restatement();
        }
        entry.holding = !held.is_empty();
        entry.held = Some(revisions);
    }

    /// ⏯️ One bounded driver turn (≤ `ToolRunDriver::turn_wall_us`): owed dirty scope, the generation watch of every
    /// run, retirement within the wall budget, then — while nothing retires — refold, job steps, finalize. The watch never
    /// waits behind retirement: a settings or base change reaches its run in the turn it becomes visible.
    pub(crate) async fn drive_tool_run_turn(&mut self,cx:&mut semio_framework_job::StepContext<'_>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        let grant=cx.retained_grant();if cx.should_yield(){return Ok(())}
        if self.tool_runs.has_original_receipt(){return Ok(());}
        if self.ingest.snapshot_read_returns_under_pressure(&*self.stores)&&!self.ingest.reclaim_document_snapshot_read_returns(&mut *self.stores,&mut *self.interaction,cx)?{return Ok(());}
        self.flush_tool_run_ui_dirty();
        self.drain_tool_run_port();
        self.tool_runs.detach_released_traces();
        self.tool_runs.release_trace_portion(cx)?;
        let deadline=cx.deadline_us();
        if self.tool_runs.entries.is_empty(){self.retire_tool_runs_until(cx)?;return Ok(());}
        let index=self.tool_runs.driver_cursor%self.tool_runs.entries.len();
        let run=self.tool_runs.entries[index].slot.run;
        self.tool_runs.driver_cursor=index.saturating_add(1);
        self.tool_runs.selected=Some(index);
        self.watch_tool_run_generations();
        self.sync_tool_run_held();
        let retiring=match self.retire_tool_runs_until(cx){Ok(retiring)=>retiring,Err(failure)=>{self.report_tool_run_retirement_refusal(run,failure)?;true}};
        if retiring{self.tool_runs.select_primary();return Ok(());}
        let injected=self.tool_runs.entries.iter().find(|entry|entry.slot.run==run&&entry.slot.state==ToolRunState::Running).and_then(|entry|semio_framework_job::injected_fault(semio_framework_job::InjectionSite::ToolRun,&entry.tool_id));
        let outcome=if let Some(fault)=injected{Err(fault.into())}else if self.tool_runs.select_run(run){if selected_entry!(self.tool_runs).is_some_and(|entry|entry.restarting_child_inputs)||!self.refold_tool_run(cx)?{self.drive_selected_tool_run(cx).await}else{Ok(())}}else{Ok(())};
        if self.tool_runs.original_receipt_fits(cx.retained_grant()){if let Some((_,progress))=self.tool_runs.take_original_receipt(){cx.consume_retained(progress)?;cx.consume_fuel(progress.copied_items as u64);}}
        let outcome=match outcome{Err(failure)=>self.contain_tool_run_failure(run,failure),settled=>settled};
        self.tool_runs.select_primary();
        outcome
    }

    /// 🫧️ Ends the one run a turn failure belongs to and lets the turn finish: a stepping run faults and discards its provisional changes, a finalizing run closes its publication and returns to complete. A failure no run can carry alone stays terminal.
    fn contain_tool_run_failure(&mut self,run:u64,failure:semio_framework_job::OriginalTurnFailure)->Result<(),semio_framework_job::OriginalTurnFailure>{
        let Some(fault)=semio_framework_job::contained_fault(&failure)else{return Err(failure)};
        if !self.tool_runs.select_run(run){return Err(failure)}
        let Some(entry)=selected_entry_mut!(self.tool_runs)else{return Err(failure)};
        let generation=entry.slot.generation;
        let ended=match entry.slot.state{
            ToolRunState::Starting|ToolRunState::Running|ToolRunState::Paused=>self.settle_faulted_tool_run(run,generation),
            ToolRunState::Finalizing=>match entry.finalize.as_mut(){
                Some(finalize)if finalize.phase!=ToolRunFinalizePhase::Closing=>{finalize.phase=ToolRunFinalizePhase::Closing;finalize.rejected=true;self.tool_runs.close_current_job();true}
                _=>false,
            },
            ToolRunState::Complete|ToolRunState::Finalized|ToolRunState::Aborting|ToolRunState::Aborted|ToolRunState::Faulted=>false,
        };
        if !ended{return Err(failure)}
        eprintln!("tool run {run} stopped: {}: {}",fault.code.0,fault.message);
        if let Some(entry)=selected_entry_mut!(self.tool_runs){entry.framework_step(ToolRunStepKind::Danger,semio_framework_tool_run::TOOL_RUN_REASON_TURN_REFUSED,&[]);}
        self.mark_tool_run_document_dirty();
        Ok(())
    }

    /// 🫧️ Records on the run that a retired owner needs more than any turn grants; the owner stays retained and the actor keeps serving. A refusal no turn can carry stays terminal.
    fn report_tool_run_retirement_refusal(&mut self,run:u64,failure:semio_framework_job::OriginalTurnFailure)->Result<(),semio_framework_job::OriginalTurnFailure>{
        let Some(fault)=semio_framework_job::contained_fault(&failure)else{return Err(failure)};
        eprintln!("tool run {run} retirement refused: {}: {}",fault.code.0,fault.message);
        if self.tool_runs.select_run(run){if let Some(entry)=selected_entry_mut!(self.tool_runs){entry.framework_step(ToolRunStepKind::Danger,semio_framework_tool_run::TOOL_RUN_REASON_TURN_REFUSED,&[]);}}
        self.mark_tool_run_document_dirty();
        Ok(())
    }

    /// 🚰️ Retirement units until nothing retires, a retirement blocks or the turn deadline. `true` while owners still
    /// retire or a unit released nothing: the runs wait for the next turn instead of displacing more.
    fn retire_tool_runs_until(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        loop {
            let before = (cx.fuel_remaining(), cx.retained_progress());
            if self.tool_run_retire_step(cx)?.is_none() {
                return Ok(false);
            }
            if cx.should_yield() || before == (cx.fuel_remaining(), cx.retained_progress()) {
                return Ok(true);
            }
        }
    }

    /// ⏯️ The selected run retains its original caller across native receiving and descriptor acknowledgement.
    async fn drive_selected_tool_run(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        let Some(state)=self.tool_runs.state()else{return Ok(())};
        if !self.settle_tool_run_child_restart(cx)? { return Ok(()); }
        match state{
            ToolRunState::Starting=>self.admit_tool_run_job().await.map_err(Into::into),
            ToolRunState::Running|ToolRunState::Paused=>{
                let entry=selected_entry!(self.tool_runs).ok_or_else(||tool_run_slot_lost("drive"))?;
                if state==ToolRunState::Paused&&!entry.pending_step&&!entry.owes_restate()&&entry.base_generation==self.stores.store.generation()&&!entry.job.as_ref().is_some_and(|job|!job.at_tick_boundary()){return Ok(())}
                if entry.job.is_none(){self.admit_tool_run_job().await.map_err(Into::into)}else{self.step_tool_run_job(cx)}
            }
            ToolRunState::Aborting=>{
                if self.tool_runs.retired_jobs.is_empty()&&self.tool_runs.retired_publications.is_empty(){
                    let entry=selected_entry!(self.tool_runs).ok_or_else(||tool_run_slot_lost("abort"))?;let(run,generation)=(entry.slot.run,entry.slot.generation);
                    if self.apply_tool_run_driver_event(ToolRunEvent::AbortComplete{run,generation})==Some(ToolRunEffect::RetireProvisional){self.tool_runs.discard_provisional();self.mark_tool_run_document_dirty();}
                }Ok(())
            }
            ToolRunState::Finalizing=>self.finalize_tool_run_turn(cx).await,
            ToolRunState::Complete|ToolRunState::Finalized|ToolRunState::Aborted|ToolRunState::Faulted=>Ok(()),
        }
    }

    /// 🔁️ `true` while a refold still owns this turn; a refold waiting only for its job's boundary lets the job step.
    pub(super) fn refold_tool_run(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let Some(entry)=selected_entry_mut!(self.tool_runs).filter(|entry|entry.refold.is_some())else{return Ok(false)};
        if entry.job.is_none(){entry.settle_refold();}
        if !entry.operations.refold(&self.stores.store,&mut entry.overlay,cx)?{return Ok(true)}
        if !entry.refold.as_ref().is_some_and(|refold|refold.boundary){return Ok(false)}
        let d=RetirementDemand{copy_bytes:std::mem::size_of_val(&entry.refold),depth:1,..Default::default()};
        if !cx.retained_work_can_enter(d){return Ok(true)}entry.refold=None;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);self.mark_tool_run_document_dirty();Ok(false)
    }

}
