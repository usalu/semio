//! 🧰️ Store replacement initializer and retirement: the rejected member driver, the initializer driver, the retirement demands, the retained store driver, the drop guard, the admission target and the app projection cache. See [`super`].

use super::*;
use semio_plugin_ownership::bounded_ownership::EmptyBacking as _;
use super::store_replacement_vocabulary::StoreInitializerOutcome;

/// ⏱️ Real time the initializer's worker may answer `Idle` without producing one outcome before the replacement faults instead of waiting.
#[doc(hidden)]
pub const STORE_INITIALIZER_WORKER_IDLE_CEILING_US: u64 = 30_000_000;

/// 🪦️ Whether an unbroken run of `Idle` worker polls has outlasted [`STORE_INITIALIZER_WORKER_IDLE_CEILING_US`]. A running worker is an external wait the live pump must not count as a stall, so this is the bound that still faults a dead one; a lost clock never faults.
#[doc(hidden)]
pub fn store_initializer_worker_idle_is_dead(idle_since_us: &mut Option<u64>, now_us: Option<u64>) -> bool {
    let Some(now_us) = now_us else { return false };
    let since_us = *idle_since_us.get_or_insert(now_us);
    now_us.saturating_sub(since_us) >= STORE_INITIALIZER_WORKER_IDLE_CEILING_US
}

/// 🔭️ Whether the pending admission entered a retained phase it was not in at the previous poll. Only a phase change counts as admission progress: the retirement-slot scan posts one metadata item per turn while it finds no free slot, which must not restart the idle clock.
#[doc(hidden)]
pub fn store_initializer_admission_phase_moved(seen: &mut Option<(&'static str, &'static str)>, phases: (&'static str, &'static str)) -> bool {
    seen.replace(phases) != Some(phases)
}

fn candidate_retirement_progress(receipt: RetainedCloneProgress, reserved: usize) -> RetainedCloneProgress {
    if receipt == RetainedCloneProgress::default() { receipt } else { RetainedCloneProgress { copied_bytes: receipt.copied_bytes + reserved, ..receipt } }
}

#[cfg(test)]
mod worker_idle_laws {
    use super::{candidate_retirement_progress, store_initializer_admission_phase_moved, store_initializer_worker_idle_is_dead, RetainedCloneProgress, STORE_INITIALIZER_WORKER_IDLE_CEILING_US};

    #[test]
    fn candidate_retirement_charges_borrowed_owners_only_when_child_advances() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️candidate-progress.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let number = |name: &str| row[name].as_u64().unwrap() as usize;
            let child = RetainedCloneProgress { copied_items: number("items"), copied_bytes: number("copy"), released_bytes: number("release"), ..Default::default() };
            assert_eq!(candidate_retirement_progress(child, number("reserved")), RetainedCloneProgress { copied_bytes: number("expectedCopy"), ..child });
        }
    }

    /// 🔭️ LAW: a pending admission that keeps posting metadata inside one phase is a stall the idle ceiling still faults, while every phase change restarts the clock.
    #[test]
    fn a_spinning_admission_is_declared_dead_but_a_moving_one_restarts_the_clock() {
        let mut seen = None;
        let mut since = None;
        let mut dead = false;
        for tick in 0..=(STORE_INITIALIZER_WORKER_IDLE_CEILING_US / 1_000 + 1) {
            if store_initializer_admission_phase_moved(&mut seen, ("slot", "empty")) { since = None; }
            dead = store_initializer_worker_idle_is_dead(&mut since, Some(1 + tick * 1_000));
        }
        assert!(dead, "one phase for the whole ceiling is a stall");
        assert!(store_initializer_admission_phase_moved(&mut seen, ("frame", "empty")), "a new phase is progress");
        assert!(!store_initializer_admission_phase_moved(&mut seen, ("frame", "empty")), "the same phase is not");
    }

    /// 🪦️ LAW: a worker that stays `Idle` is waited for, never faulted, until its ceiling of real time; one outcome (the run resets to `None`) restarts the clock, and a lost clock never faults.
    #[test]
    fn an_idle_worker_is_waited_for_until_its_ceiling_and_then_declared_dead() {
        let mut since = None;
        for tick in 0..1_024u64 {
            assert!(!store_initializer_worker_idle_is_dead(&mut since, Some(1 + tick * 1_000)));
        }
        assert!(!store_initializer_worker_idle_is_dead(&mut since, Some(STORE_INITIALIZER_WORKER_IDLE_CEILING_US)));
        assert!(store_initializer_worker_idle_is_dead(&mut since, Some(1 + STORE_INITIALIZER_WORKER_IDLE_CEILING_US)));
        since = None;
        assert!(!store_initializer_worker_idle_is_dead(&mut since, Some(10 * STORE_INITIALIZER_WORKER_IDLE_CEILING_US)));
        let mut lost = None;
        assert!(!store_initializer_worker_idle_is_dead(&mut lost, None));
        assert_eq!(lost, None);
    }
}

impl<P, Mutation, M> ActiveArtifactStoreReplacement<P, Mutation, M>
where
    P: store::ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + ::semio_os_kernel::StoreState,
    Mutation: ::semio_os_kernel::StoreMutationFor<P>,
    M: SpaceMember + MemberFactory,
{
    /// 🔎️ Identifies the selected replacement retirement owner without advancing it.
    pub fn retirement_owner_diagnostic(&self) -> &'static str {
        if self.closure.is_some() { "closure" } else if self.member_open_admission.is_some() { "member-open-admission" } else if let Some(open) = self.active_member_open.as_ref() { store::MemberOpenOperation::close_diagnostic(open) } else if self.local_member_genesis.is_some() { "local-member-genesis" } else if self.opened_member.is_some() { "opened-member" } else if self.active_member_ingress.is_some() { "active-member-ingress" } else if self.member_ingress.is_some() { "member-ingress" } else if self.displaced_content_retirements.is_some() { "displaced-content" } else if self.candidate_content_retirement.is_some() { "candidate-content-retirement" } else if self.candidate_content.is_some() { "candidate-content" } else if self.candidate_composition.is_some() { "candidate-composition" } else if self.displaced_pins.is_some() { "displaced-pins" } else if self.retiring_child.is_some() { "retiring-child" } else if self.candidate_children.is_some() { "candidate-children" } else if self.cancel.is_some() { "cancel" } else if self.cancel_retirement.is_some() { "cancel-retirement" } else if self.cancel_signal.is_some() { "cancel-signal" } else { "state" }
    }

    /// 🛑️ One retirement turn of the refused members: a turn that moves nothing names its wait gate (an unfunded quote, or a quote
    /// beyond the turn's fuel) instead of idling silently, so the stall policy and the live diagnostic report what the retirement waits on.
    pub fn drive_rejected_members(&mut self, current_content: &ChildContentView,cx:&mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        let step = self.drive_rejected_members_turn(current_content, cx, grant)?;
        if matches!(&step, PluginLifecycleStep::Progress(progress) if *progress == RetainedCloneProgress::default()) { self.wait_on("replacement.rejected-member-retirement-made-no-progress"); }
        Ok(step)
    }

    /// 🧹️ Keeps original custody until every child and separate parent transfer is admitted.
    fn drive_rejected_members_turn(&mut self, current_content: &ChildContentView,cx:&mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        let demand = self.replacement_member_retirement_demands(grant.maximum_copy_bytes).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth { return Ok(PluginLifecycleStep::Progress(Default::default())); }
        let child = RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant };
        let paid = || PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() });
        let parent = |step: RetainedCloneStep, terminal: bool| -> Result<PluginLifecycleStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
            let admitted = semio_framework_value::retained_clone::admit_retained_clone_close(child,step,terminal,"replacement original member child").map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            Ok(PluginLifecycleStep::Progress(admitted.progress()))
        };
        if self.closure.is_some() { drop(self.closure.take()); return Ok(paid()); }
        if let Some(admission)=self.member_open_admission.as_mut(){
            if admission.terminal_is_empty(){drop(self.member_open_admission.take());return Ok(paid())}
            let original=cx.original_source_parent()?;let step=cx.with_retained_loan(child,|same|admission.close_step(original,same))?;return parent(step,admission.terminal_is_empty());
        }
        if let Some(open) = self.active_member_open.as_mut() {
            if store::MemberOpenOperation::terminal_is_empty(open) { drop(self.active_member_open.take()); return Ok(paid()); }
            let original=cx.original_source_parent()?;let step=cx.with_retained_loan(child,|same|store::MemberOpenOperation::close_step(open,original,same))?;
            return parent(step,store::MemberOpenOperation::terminal_is_empty(open));
        }
        if self.local_member_genesis.is_some() { return self.close_local_member_genesis(cx); }
        if self.opened_member.is_some(){
            let (_,reference,owner)=self.active_member_ingress.as_mut().and_then(OwnedDocumentMemberIngress::take_identity).ok_or_else(||plugin_sdk_fault("ready rejected member lost its exact ingress identity"))?;
            let member=self.opened_member.take().expect("original ready member remains retained until its identity is admitted");
            *self.retiring_child=Some(ChildMemberRetirement::new(ChildMemberEntry{reference,owner,member}));return Ok(paid());
        }
        if let Some(ingress) = self.active_member_ingress.as_mut() {
            if ingress.terminal_is_empty() { drop(self.active_member_ingress.take()); return Ok(paid()); }
            let step = ingress.close_step(child).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?; return parent(step,ingress.terminal_is_empty());
        }
        if let Some(registry) = self.member_ingress.as_mut() {
            if registry.terminal_is_empty() { drop(self.member_ingress.take()); return Ok(paid()); }
            let step = registry.close_step(child)?; return parent(step,registry.terminal_is_empty());
        }
        if let Some(registry) = self.displaced_content_retirements.as_mut() {
            let children = self.candidate_children.as_mut().ok_or_else(|| plugin_sdk_fault("replacement original displaced roots lost their member registry"))?;
            let current = self.candidate_content.as_ref().ok_or_else(|| plugin_sdk_fault("replacement original displaced roots lost their current root"))?;
            if original_child_root_retirement_demands::<M>(registry,children,None,self.displaced_content_retirement_cursor,child.maximum_copy_bytes,true).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?.is_none() { drop(self.displaced_content_retirements.take()); return Ok(paid()); }
            let cursor = &mut self.displaced_content_retirement_cursor;
            let step = semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,child,|effect|advance_original_child_root_retirement(registry,children,None,current,None,None,cursor,effect,true).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from))?;
            return parent(step,registry.empty_backing_byte_demand()==Some(0));
        }
        if let Some(retirement) = self.candidate_content_retirement.as_mut() {
            if retirement.terminal_is_empty() { drop(self.candidate_content_retirement.take()); return Ok(paid()); }
            let children = self.candidate_children.as_mut().ok_or_else(|| plugin_sdk_fault("replacement original candidate root lost its member registry"))?;
            let reserved = ChildContentBorrowedOwners::copy_reservation();
            let inner = RetainedCloneGrant { maximum_copy_bytes: child.maximum_copy_bytes - reserved, ..child };
            let owners = ChildContentBorrowedOwners::none();
            let step = semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,inner,|effect|retirement.close_step(children,None,current_content,&owners,effect).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from))?;
            let step = semio_framework_value::retained_clone::admit_retained_clone_close(inner,step,retirement.terminal_is_empty(),"replacement original candidate root").map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            let receipt = step.progress();
            return Ok(PluginLifecycleStep::Progress(candidate_retirement_progress(receipt, reserved)));
        }
        if self.candidate_content.is_some() { let content = self.candidate_content.take().expect("original candidate root remains retained"); *self.candidate_content_retirement = Some(ChildContentRetirement::new(content,true)); return Ok(paid()); }
        if let Some(composition) = self.candidate_composition.as_mut() {
            if composition.terminal_is_empty() { drop(self.candidate_composition.take()); return Ok(paid()); }
            let step = composition.close_step(child).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?; return parent(step,composition.terminal_is_empty());
        }
        if let Some(pins) = self.displaced_pins.as_mut() {
            if pins.terminal_is_empty() { drop(self.displaced_pins.take()); return Ok(paid()); }
            let step = pins.close_step(child)?; return parent(step,pins.terminal_is_empty());
        }
        if let Some(retirement) = self.retiring_child.as_mut() {
            if retirement.terminal_is_empty() { drop(self.retiring_child.take()); return Ok(paid()); }
            let step = semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,child,|effect|retirement.close_step(effect).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from))?; return parent(step,retirement.terminal_is_empty());
        }
        if let Some(children) = self.candidate_children.as_mut() {
            if children.has_admission_in_flight() { return Ok(PluginLifecycleStep::AwaitingInput { reason: "replacement original member reservation awaits its admitted owner" }); }
            if children.len() != 0 {
                let index = children.dense_slots[children.len()-1];
                let entry = children.take_at(index).expect("original dense replacement member remains occupied");
                *self.retiring_child = Some(ChildMemberRetirement::new(entry));
                self.retiring_child_cursor = index;
                return Ok(paid());
            }
            if children.release_bytes().is_some_and(|bytes| bytes != 0) { children.release(grant).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?; return Ok(paid()); }
            drop(self.candidate_children.take()); return Ok(paid());
        }
        if self.cancel.is_some() { let original = self.cancel.take().expect("original replacement cancellation remains retained"); *self.cancel_retirement = Some(semio_framework_async::CancelTokenRetirement::from_token(original)); return Ok(paid()); }
        if let Some(cancel) = self.cancel_retirement.as_mut() {
            if cancel.terminal_is_empty() { drop(self.cancel_retirement.take()); return Ok(paid()); }
            let closed = match cx.with_original_effect(child, |_, effect| cancel.close_step(effect).result)? { Some((result, performed)) => { cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX)); result }, None => Ok(RetainedCloneStep::Progress(Default::default())) };
            return match closed {
                Ok(step) => parent(step,cancel.terminal_is_empty()),
                Err(semio_framework_async::CancelTokenRetirementError::Blocked(_)) => Ok(PluginLifecycleStep::AwaitingInput { reason: "replacement original cancellation retains its waiter or alias" }),
                Err(semio_framework_async::CancelTokenRetirementError::Refused(error)) => Err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from(error)),
            };
        }
        if let Some(original) = self.cancel_signal.as_ref() {
            if std::sync::Arc::strong_count(original) != 1 || std::sync::Arc::weak_count(original) != 0 { return Ok(PluginLifecycleStep::AwaitingInput { reason: "replacement original cancellation signal retains an external owner" }); }
            return match std::sync::Arc::try_unwrap(self.cancel_signal.take().unwrap()) {
                Ok(original) => { drop(original); Ok(paid()) },
                Err(original) => { *self.cancel_signal = Some(original); Ok(PluginLifecycleStep::AwaitingInput { reason: "replacement original cancellation signal acquired an alias" }) },
            };
        }
        self.state = if self.retained_store.is_some() { if self.committed { ActiveArtifactStoreReplacementState::RetiringCommittedStore } else { ActiveArtifactStoreReplacementState::RetiringRejectedCandidate } } else { ActiveArtifactStoreReplacementState::Complete };
        Ok(paid())
    }

    pub fn drive_initializer(&mut self,cx:&mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        if self.state!=ActiveArtifactStoreReplacementState::Initializing{return Ok(PluginLifecycleStep::AwaitingInput{reason:"store initializer awaits its actual replacement stage"});}
        if grant.maximum_items==0||grant.maximum_depth==0{return Ok(PluginLifecycleStep::Progress(Default::default()));}
        if !self.outcome_pending && !self.resume_pending && self.terminal_target.is_none() && self.session.as_ref().is_some_and(|session| session.poll() == semio_framework_job_worker::WorkerJobPoll::CheckedOut) {
            let demand = self.initializer_close_handoff_demand();
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                return Ok(PluginLifecycleStep::Progress(Default::default()));
            }
            let session = self.session.as_mut().expect("checked-out initializer retains its session");
            if let Some((issued, progress)) = session.checked_out_retained_step_receipt() {
                if !progress.fits(*issued) {
                    return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("artifact-store.initializer-receipt"), "store initializer original receipt exceeded its received turn").into());
                }
                session.take_checked_out_retained_step_receipt().expect("validated original initializer receipt remains owned");
            }
            let session = self.session.as_ref().expect("checked-out initializer retains its session");
            let message = session.checked_out_failure().map_or(b"initializer-outcome-interrupted".as_slice(), |failure| failure.primary.message().as_bytes());
            self.refusal.get_or_insert(ArtifactStoreReplacementRefusal::InitializerFailed(ArtifactStoreRefusalCode::from_page(message)));
            self.terminal_target = Some(ActiveArtifactStoreReplacementState::RetiringRejectedMembers);
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        let business_cancelled=self.cancelled();
        if let Some(rejected)=self.session_rejected.as_mut(){
            if rejected.terminal_is_empty(){
                let before=cx.retained_progress();
                if semio_plugin_ownership::reserved_job_session::RefusedWorkerSource::retire_empty(&mut self.session_rejected,cx)? && self.session.is_none(){
                    self.refuse(if cx.is_cancelled()||business_cancelled{ArtifactStoreReplacementRefusal::Cancelled}else{ArtifactStoreReplacementRefusal::InitializerAdmissionRejected});
                }
                return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?));
            }
            if rejected.admission_pending()&&!cx.is_cancelled()&&!business_cancelled{
                let config=semio_framework_job_worker_authority::BatchDriveConfig{retained:grant,site:"artifact_store_replacement",stage:semio_framework_job::InteractiveStage::InteractiveStep,fuel_per_step:cx.fuel_remaining(),step_budget_us:0};
                let before=cx.retained_progress();
                rejected.admit_pending(config,&mut self.session,cx)?;
                let admitted_delta=semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?;
                let phases=rejected.admission_phases();
                let moved=store_initializer_admission_phase_moved(&mut self.worker_admission_phase,phases);
                if moved{self.worker_idle_since_us=None;}
                if rejected.admission_pending()&&(!moved||admitted_delta==RetainedCloneProgress::default()){
                    if store_initializer_worker_idle_is_dead(&mut self.worker_idle_since_us, cx.now_us()) {
                        return Err(plugin_sdk_fault(format!("store initializer worker admission made no progress within its idle ceiling; mounted phase {}, batch phase {}",phases.0,phases.1)).into());
                    }
                    if admitted_delta==RetainedCloneProgress::default(){
                        return Ok(PluginLifecycleStep::AwaitingInput { reason: "store initializer awaits its worker session admission" });
                    }
                    return Ok(PluginLifecycleStep::Progress(admitted_delta));
                }
                self.worker_idle_since_us=None;
                self.worker_admission_phase=None;
                return Ok(PluginLifecycleStep::Progress(admitted_delta));
            }

            let demand=rejected.retirement_demands(grant.maximum_copy_bytes)?;
            return original_rejection_lifecycle(cx,demand,grant,"store initializer rejection awaits its original worker",|cx|{let step=rejected.close_step(cx)?;Ok((step,rejected.terminal_is_empty()))});
        }
        if self.outcome_pending{
            let before=cx.retained_progress();
            let session=self.session.as_mut().ok_or_else(||plugin_sdk_fault("store initializer original outcome acknowledgement lost its session"))?;
            let acknowledged=session.acknowledge_checked_out_outcome(cx)?;
            if acknowledged{
                self.outcome_pending=false;
                if let Some(progress) = session.checked_out_job_mut().map(|job| job.progress()).filter(|(_, total)| *total > 0) {
                    self.fold_progress = progress;
                }
                match self.outcome_terminal.take() {
                    Some(StoreInitializerOutcome::Candidate) => {
                        let candidate = session
                            .checked_out_job_mut()
                            .and_then(ArtifactStoreInitializationJob::take_candidate)
                            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("artifact-store.initializer-candidate-missing"), "completed store initializer lost its exact candidate"))?;
                        *self.retained_store = Some(candidate);
                        self.terminal_target = Some(ActiveArtifactStoreReplacementState::AwaitingMembers);
                    }
                    Some(StoreInitializerOutcome::Failed(initializer_code)) => {
                        let accepted = session.checked_out_job_mut().is_some_and(ArtifactStoreInitializationJob::accept_terminal_failure);
                        if !accepted {
                            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("artifact-store.initializer-failure-retirement"), "failed store initializer did not reach terminal-empty authority").into());
                        }
                        self.refusal.get_or_insert(ArtifactStoreReplacementRefusal::InitializerFailed(initializer_code));
                        self.terminal_target = Some(ActiveArtifactStoreReplacementState::RetiringRejectedMembers);
                    }
                    Some(StoreInitializerOutcome::Continuation(initializer_code)) => {
                        self.refusal.get_or_insert(ArtifactStoreReplacementRefusal::InitializerFailed(initializer_code));
                        self.terminal_target = Some(ActiveArtifactStoreReplacementState::RetiringRejectedMembers);
                    }
                    None => {}
                }
                self.resume_pending=true;
            }
            return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?));
        }
        let cancelled = business_cancelled || cx.is_cancelled();
        let worker_closing = self.session.as_ref().is_some_and(|session| session.poll() == semio_framework_job_worker::WorkerJobPoll::Closing);
        if self.terminal_target.is_none() && (cancelled || worker_closing) {
            let demand = self.initializer_close_handoff_demand();
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                return Ok(PluginLifecycleStep::Progress(Default::default()));
            }
            let session = self.session.as_mut().ok_or_else(|| plugin_sdk_fault("store initializer closing handoff lost its session"))?;
            if !self.resume_pending {
                session.begin_close();
            }
            self.refusal.get_or_insert(if worker_closing {
                ArtifactStoreReplacementRefusal::InitializerFailed(ArtifactStoreRefusalCode::from_page(b"initializer-callback-fault"))
            } else {
                ArtifactStoreReplacementRefusal::Cancelled
            });
            self.terminal_target = Some(ActiveArtifactStoreReplacementState::RetiringRejectedMembers);
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        if self.resume_pending{
            let session=self.session.as_ref().ok_or_else(||plugin_sdk_fault("store initializer original outcome handback lost its session"))?;
            let (next, copy_bytes) = self.initializer_resume_quote(session)?;
            if grant.maximum_copy_bytes < copy_bytes { return Ok(PluginLifecycleStep::Progress(Default::default())); }
            let session = self.session.as_mut().expect("initializer outcome retains its checked-out session");
            if self.terminal_target.is_some(){session.begin_close();}else if session.resume().is_err(){return Ok(PluginLifecycleStep::AwaitingInput{reason:"store initializer original outcome resume remains contended"});}
            self.resume_pending=false;
            if self.initializer_step_demand != next { self.initializer_step_demand = next; }
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:copy_bytes,..Default::default()}));
        }
        if let Some(target)=self.terminal_target{
            let session=self.session.as_mut().ok_or_else(||plugin_sdk_fault("store initializer terminal target lost its original session"))?;
            if let Some((issued, progress)) = session.checked_out_retained_step_receipt() {
                if !progress.fits(*issued) {
                    return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("artifact-store.initializer-receipt"), "store initializer original receipt exceeded its received turn").into());
                }
                session.take_checked_out_retained_step_receipt().expect("validated original initializer receipt remains owned");
            }
            if session.terminal_is_empty(){
                let bytes=size_of_val(session);if grant.maximum_copy_bytes<bytes{return Ok(PluginLifecycleStep::Progress(Default::default()));}
                drop(self.session.take());self.terminal_target=None;self.state=target;
                return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}));
            }
            use semio_framework_job_worker_authority::WorkerJobCloseStep;
            let before = cx.retained_progress();
            let step = session.close_step(cx)?;
            let progress = step.progress();
            if !progress.fits(grant) || matches!(step, WorkerJobCloseStep::Complete { .. }) && !session.terminal_is_empty() {
                return Err(ValueError::invariant("store initializer retirement violated its phase grant or terminal witness").with_retained_progress(progress).into());
            }
            return Ok(match step {
                WorkerJobCloseStep::Pending { .. } | WorkerJobCloseStep::Complete { .. } => PluginLifecycleStep::Progress(
                    semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?,
                ),
                WorkerJobCloseStep::Blocked => PluginLifecycleStep::AwaitingInput { reason: "store initializer original terminal worker remains contended" },
            });
        }
        if !business_cancelled && !cx.is_cancelled() && self.initializer_step_demand != RetirementDemand::default()
            && !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, self.initializer_step_demand) {
            return Ok(PluginLifecycleStep::Progress(Default::default()));
        }
        let before = cx.retained_progress();
        let current = self.replacement_identity();
        let session = self.session.as_mut().ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("artifact-store.initializer-session-missing"), "store initializer lost its retained session before terminal recovery"))?;
        let polled = cx.with_replacement_current(current, |cx| session.pump_one_for_interactive_turn(cx));
        if !matches!(polled, Ok(semio_framework_job_worker::WorkerJobPoll::Idle)) { self.worker_idle_since_us = None; }
        match polled {
            Ok(semio_framework_job_worker::WorkerJobPoll::Outcome | semio_framework_job_worker::WorkerJobPoll::Terminal) => {
                let Some((issued, progress)) = session.checked_out_retained_step_receipt() else { return Ok(PluginLifecycleStep::Blocked { reason: "store initializer original receipt awaits its sole recipient" }) };
                if !progress.fits(*issued) || !progress.fits(grant) {
                    return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("artifact-store.initializer-receipt"), "store initializer original receipt exceeded its received turn").with_retained_progress(*progress).into());
                }
                session.take_checked_out_retained_step_receipt().expect("validated original initializer receipt remains owned");
                self.outcome_terminal = match session.checked_out_outcome() {
                    Ok(Some(semio_framework_job::JobOutcomeView::Complete { .. })) => Some(StoreInitializerOutcome::Candidate),
                    Ok(Some(semio_framework_job::JobOutcomeView::Cancelled { .. })) => Some(StoreInitializerOutcome::Failed(ArtifactStoreRefusalCode::from_page(b"initializer-cancelled"))),
                    Ok(Some(semio_framework_job::JobOutcomeView::Fault { detail, .. })) => Some(StoreInitializerOutcome::Failed(ArtifactStoreRefusalCode::from_page(detail.page(0).unwrap_or(b"initializer-faulted-without-detail")))),
                    Ok(None) => session.checked_out_continuation().map(|continuation| {
                        let cause = continuation.callback.or(continuation.qualification).or(continuation.receipt_qualification);
                        let detail = cause.map_or(b"initializer-continuation-without-detail".as_slice(), |failure| failure.primary.message().as_bytes());
                        StoreInitializerOutcome::Continuation(ArtifactStoreRefusalCode::from_page(detail))
                    }),
                    Ok(Some(_)) => None,
                    Err(_) => return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("artifact-store.initializer-outcome-missing"), "store initializer checkout lost its exact outcome").into()),
                };
                self.outcome_pending = true;
                Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))
            }
            Ok(semio_framework_job_worker::WorkerJobPoll::Submitted) => Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?)),
            Ok(semio_framework_job_worker::WorkerJobPoll::Idle) => {
                if store_initializer_worker_idle_is_dead(&mut self.worker_idle_since_us, cx.now_us()) {
                    return Err(plugin_sdk_fault("store initializer worker produced no outcome within its idle ceiling").into());
                }
                Ok(PluginLifecycleStep::AwaitingInput { reason: "store initializer step runs on its worker" })
            }
            Ok(_) => Ok(PluginLifecycleStep::AwaitingInput { reason: "store initializer awaits its mounted wake" }),
            Err(failure) => Err(failure.into()),
        }
    }

    /// 📏️ Quotes the exact next retirement turn of the current retiring state: one member owner, or the retained Store and its disposer.
    pub fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let item = RetirementDemand { depth: 1, ..Default::default() };
        if matches!(self.state, ActiveArtifactStoreReplacementState::RetiringRejectedMembers | ActiveArtifactStoreReplacementState::RetiringCommittedMembers) {
            return self.replacement_member_retirement_demands(body);
        }
        let Some(store) = self.retained_store.as_ref() else { return Ok(item) };
        let Some(disposer) = self.retained_disposer.as_ref() else {
            return Ok(RetirementDemand { copy_bytes: size_of_val(store) + size_of::<ActiveArtifactStoreReplacementState>(), release_bytes: size_of_val(&**store), ..item });
        };
        if disposer.terminal_is_empty(store) { return Ok(RetirementDemand { copy_bytes: size_of_val(disposer), release_bytes: size_of_val(&**disposer), ..item }); }
        disposer.retirement_demands(store, body)
    }

    pub fn drive_retained_store(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, Fault> {
        let grant = effect.grant();
        if grant.maximum_items==0||grant.maximum_depth==0{return Ok(PluginLifecycleStep::Progress(Default::default()));}
        let Some(store)=self.retained_store.as_mut()else{return Ok(PluginLifecycleStep::AwaitingInput{reason:"replacement original cancellation and closure owners retain their physical authority"});};
        let Some(disposer)=self.retained_disposer.as_mut()else{
            if !store.close_owned_store_terminal_is_empty(){return Err(plugin_sdk_fault("retained replacement Store lost its exact granted disposer"));}
            let demand=RetirementDemand{copy_bytes:size_of_val(store)+size_of::<ActiveArtifactStoreReplacementState>(),release_bytes:size_of_val(&**store),depth:1,..Default::default()};
            if grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_release_bytes<demand.release_bytes{return Ok(PluginLifecycleStep::Progress(Default::default()));}
            return semio_plugin_ownership::bounded_ownership::runtime_lifecycle_step(demand,grant,|_|{
                drop(self.retained_store.take());self.state=if self.member_owners_terminal_is_empty(){ActiveArtifactStoreReplacementState::Complete}else{ActiveArtifactStoreReplacementState::RetiringRejectedMembers};
                Ok((PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}),false))
            });
        };
        if disposer.terminal_is_empty(store){
            let demand=RetirementDemand{copy_bytes:size_of_val(disposer),release_bytes:size_of_val(&**disposer),depth:1,..Default::default()};
            if grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_release_bytes<demand.release_bytes{return Ok(PluginLifecycleStep::Progress(Default::default()));}
            return semio_plugin_ownership::bounded_ownership::runtime_lifecycle_step(demand,grant,|_|{
                drop(self.retained_disposer.take());
                Ok((PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}),false))
            });
        }
        if store.snapshot_read_leases_await_return()&&store.close_owned_phase_witness().starts_with("ReturnedReads"){return Ok(PluginLifecycleStep::AwaitingInput{reason:"displaced document store awaits its outstanding read leases"});}
        let demand=disposer.retirement_demands(store,grant.maximum_copy_bytes).map_err(|error|plugin_sdk_fault(error.to_string()))?;
        semio_plugin_ownership::bounded_ownership::runtime_lifecycle_step(demand,grant,|_|{
            let step=disposer.close_step(store,effect)?;
            if matches!(step,PluginLifecycleStep::Complete(_))&&!disposer.terminal_is_empty(store){return Err(plugin_sdk_fault("replacement original disposer completed with retained Store owners"));}
            Ok((match step{PluginLifecycleStep::Complete(progress)=>PluginLifecycleStep::Progress(progress),step=>step},false))
        })
    }

    fn member_owners_terminal_is_empty(&self) -> bool {
        self.closure.is_none()
            && self.cancel.is_none()
            && self.cancel_signal.is_none()
            && self.cancel_retirement.is_none()
            && self.member_ingress.is_none()
            && self.active_member_ingress.is_none()
            && self.active_member_open.is_none()
            && self.member_open_admission.is_none()
            && self.local_member_genesis.is_none()
            && self.opened_member.is_none()
            && self.candidate_children.is_none()
            && self.candidate_content.is_none()
            && self.candidate_content_retirement.is_none()
            && self.displaced_content_retirements.is_none()
            && self.candidate_composition.is_none()
            && self.displaced_pins.is_none()
            && self.retiring_child.is_none()
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.state == ActiveArtifactStoreReplacementState::Complete && self.member_owners_terminal_is_empty() && self.session.is_none() && self.session_rejected.is_none() && !self.outcome_pending && self.retained_store.is_none() && self.retained_disposer.is_none()
    }
}

impl<P, Mutation, M> Drop for ActiveArtifactStoreReplacement<P, Mutation, M>
where
    P: store::ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + ::semio_os_kernel::StoreState,
    Mutation: ::semio_os_kernel::StoreMutationFor<P>,
    M: SpaceMember + MemberFactory,
{
    fn drop(&mut self) {
        assert!(
            std::thread::panicking() || self.terminal_is_empty(),
            "artifact store replacement reached Drop before initializer/candidate/displaced-store ownership was terminal empty"
        );
    }
}

#[doc(hidden)]
pub struct ArtifactStoreReplacementAdmissionTarget<'a, A: ArtifactApp, M: SpaceMember + MemberFactory> {
    pub jobs: &'a mut ArtifactFixedRegistry<ActiveArtifactStoreReplacement<A::Snapshot, A::Mutation, M>>,
    pub operation: semio_framework_job::OperationId,
    pub generation: semio_framework_job::Generation,
    pub child_content_generation: u64,
    pub source_identity:(semio_framework_job::OperationId,semio_framework_job::Generation),
    pub actor: ActorId,
    pub marker: std::marker::PhantomData<fn() -> A>,
}

impl<A: ArtifactApp, M: SpaceMember + MemberFactory> store::os_store::owned_schema_decode::ArtifactEnvelopeCompletedRecordTarget<A::Snapshot, A::Mutation> for ArtifactStoreReplacementAdmissionTarget<'_, A, M> {
    fn try_adopt_completed(&mut self, mut envelope: ArtifactEnvelope<A::Snapshot, A::Mutation>) -> Result<(), ArtifactEnvelope<A::Snapshot, A::Mutation>> {
        if envelope.dialect.is_none() {
            envelope.dialect = Some(A::DIALECT.into());
        }
        if envelope.schema != A::DOCUMENT_SCHEMA || envelope.dialect != Some(A::DIALECT.into()) || !self.jobs.can_insert(self.operation.0) {
            return Err(envelope);
        }
        let job = A::build_document_store_initialization_job(envelope, self.operation, self.generation, self.actor.clone())?;
        self.jobs.insert_admitted(self.operation.0, ActiveArtifactStoreReplacement::new(self.operation,self.generation,self.child_content_generation,job,self.source_identity));
        Ok(())
    }
}

/// 🗂️ Generation-keyed immutable document, configuration, and history projections.
#[doc(hidden)]
pub type AppProjectionCache<A> = ((u64, u64, u64, HistoryCommandFilter), std::sync::Arc<<A as ArtifactApp>::Snapshot>, std::sync::Arc<<A as ArtifactApp>::Config>, std::sync::Arc<HistoryView>);
