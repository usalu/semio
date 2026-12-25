//! 🏃️ Turn driving and replay steps of the instance time-travel turns: the per-turn driver, the original review children and discard command, the patch preparation and the replay step. See [`super`].

use super::*;
use semio_plugin_child::ChildContentRetirement;
use semio_framework::Fault;

/// 📦️ Most one-item cleanup units one driver turn batches inside its grant, so retiring a long history costs a bounded number of turns per operation.
const TIME_TRAVEL_UNIT_BATCH: usize = 64;

/// 🧮️ The part of `grant` a turn still holds after it already spent `spent`.
fn grant_left(grant: RetainedCloneGrant, spent: RetainedCloneProgress) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: grant.maximum_items.saturating_sub(spent.copied_items), maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(spent.copied_bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(spent.released_bytes), ..grant }
}

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> TimeTravelCtx<'ctx, A, M, X> {
    /// ⏯️ One bounded driver turn (≤ [`TIME_TRAVEL_TURN_WALL_US`], design §20.14): owed scope, retirement, base watch, one
    /// replay slice, one authoring slice and one deferred-reprojection slice, all against ONE wall deadline taken when the
    /// turn begins on the ledger's turn clock (audit W2A-3) — a slow operation ends the turn, never an operation count; a
    /// session change prepares the history patch that rides the next unsolicited UI progress frame.
    pub(crate) async fn drive_time_travel_turn(&mut self, grant: RetainedCloneGrant, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        if grant.maximum_items==0{return Ok(());}
        if self.time_travel.patch_due
            && self.time_travel.discard_cursor.is_some()
            && self.time_travel.session.stage != TimeTravelStage::Editing
            && !self.time_travel.closing
        {
            self.note_time_travel_changed(true, true);
            self.prepare_time_travel_patch().await?;
            self.flush_time_travel_ui_dirty();
            return Ok(());
        }
        let mut closed = RetainedCloneProgress::default();
        for _ in 0..grant.maximum_items.min(TIME_TRAVEL_UNIT_BATCH) {
            let left = grant_left(grant, closed);
            if left.maximum_items == 0 { break }
            let command = TimeTravelStoreCommand::CloseOriginalSources { grant: left };
            let output = if self.time_travel.document.original_sources_close_pending() {
                self.time_travel.document.run(&mut self.stores.store, command, Some(cx))?
            } else if self.time_travel.member.as_ref().and_then(|member| member.owners.as_deref()).is_some_and(TimeTravelOwners::original_sources_close_pending) {
                self.time_travel_run(command, Some(cx)).await?
            } else {
                break;
            };
            let progress=match output {
                TimeTravelStoreOutput::OriginalProgress(progress)=>progress,
                TimeTravelStoreOutput::OriginalReceivingProgress(_) if closed == RetainedCloneProgress::default()=>return Ok(()),
                TimeTravelStoreOutput::OriginalReceivingProgress(_)=>break,
                TimeTravelStoreOutput::OriginalCloseRefused(failure)=>return Err(failure.into()),
                _=>break,
            };
            if progress == RetainedCloneProgress::default() { break }
            closed = closed.saturating_add(progress);
            if cx.should_yield() { break }
        }
        if closed != RetainedCloneProgress::default() {
            assert!(self.time_travel.command_receipt.is_none());
            self.time_travel.command_receipt = Some((grant, closed));
            return Ok(());
        }
        let preview_closing = self.time_travel.owners().any(TimeTravelOwners::original_sources_close_pending);
        if self.time_travel.finalize_outcome.is_some(){self.record_finalized_member().await?;self.drive_time_travel_finalize_outcome(grant, cx)?;return Ok(())}
        if self.time_travel.owners().any(TimeTravelOwners::finalizing)&&!(self.time_travel.authoring.as_ref().is_some_and(|owner|!owner.closing)&&self.time_travel.document.admitting_report()){let before=(cx.retained_progress(),cx.original_work_units_spent());let output=self.time_travel_run(TimeTravelStoreCommand::StepCommit,Some(cx)).await?;let progressed=before!=(cx.retained_progress(),cx.original_work_units_spent());match output{TimeTravelStoreOutput::Committed(outcome)=>if outcome!=TimeTravelCommit::Pending{self.time_travel.finalize_outcome=Some(outcome);self.time_travel.unfunded_turns=0;}else if observe_turn_funding(&mut self.time_travel.unfunded_turns,progressed){return Err(semio_framework_job::OriginalTurnFailure::from(time_travel_underfunded()).into())},TimeTravelStoreOutput::CommitRefused(failure)=>return Err(failure.into()),_=>unreachable!("original finalize command output")};return Ok(())}
        if self.drive_original_discard_command_context(grant,cx)?{return Ok(())}
        if self.drive_original_review_children(grant)?{return Ok(())}
        let deadline_us = self.shared().time_travel_turn_deadline();
        if self.time_travel.reprojection_paused && self.stores.store.reprojection_progress().is_none() {
            self.time_travel.reprojection_paused = false;
        }
        self.prepare_time_travel_patch().await?;
        self.flush_time_travel_ui_dirty();
        let mut retired = RetainedCloneProgress::default();
        let mut retiring = false;
        for _ in 0..grant.maximum_items.min(TIME_TRAVEL_UNIT_BATCH) {
            let left = grant_left(grant, retired);
            if left.maximum_items == 0 { break }
            let before = (cx.retained_progress(), cx.original_work_units_spent());
            let Some(step) = self.time_travel_retire_step_context(left, cx)? else { break };
            retiring = true;
            let progress = step.progress();
            retired = retired.saturating_add(progress);
            if progress == RetainedCloneProgress::default() && before == (cx.retained_progress(), cx.original_work_units_spent()) { break }
            if cx.should_yield() { break }
        }
        if retiring || preview_closing {
            return Ok(());
        }
        let moved = self.watch_time_travel_base(identity).await?;
        self.admit_queued_time_travel_effects(identity).await?;
        if !moved && self.time_travel.session.stage == TimeTravelStage::Editing {
            if self.time_travel.preview_progress().is_some() {
                if let TimeTravelStoreOutput::Previewed(step) = self.time_travel_run(TimeTravelStoreCommand::StepPreview { deadline_us, clock: self.time_travel.turn_clock,grant },Some(cx)).await? {
                    self.adopt_time_travel_preview_step(step,Some(grant)).await?;
                }
            }
        }
        let replaying = self.time_travel.session.stage == TimeTravelStage::Replaying && self.time_travel.replaying();
        if !moved && (replaying || self.time_travel.authoring.as_ref().is_some_and(|owner| owner.replay.is_some())) {
            while self.stores.store.returned_snapshot_read_count() != 0 {
                let reserved = cx.retained_grant();
                if reserved.maximum_items == 0 || cx.fuel_remaining() == 0 { return Ok(()); }
                let TimeTravelCtx { ingest, stores, .. } = &mut *self;
                semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx, reserved, |effect| ingest.advance_document_snapshot_read_return(&mut **stores, effect).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from))?;
                if cx.should_yield() { return Ok(()); }
            }
            if replaying {
                self.step_time_travel_replay(grant,deadline_us, identity,cx).await?;
            }
        }
        if self.time_travel.authoring.is_some() && self.step_supersede_authoring(grant,deadline_us, identity,cx).await? != SupersedeAuthored::Pending {
            self.note_time_travel_changed(true, true);
        }
        if self.time_travel.has_command_receipt(){return Ok(())}
        if self.shared().reprojection_drives() {
            self.step_reprojection_turn(deadline_us, identity, cx).await?;
        }
        self.prepare_time_travel_patch().await?;
        self.flush_time_travel_ui_dirty();
        Ok(())
    }

    /// 🧾️ Prepares the owed history patch (a session change sets `patch_due`) for the next unsolicited UI progress
    pub(super) fn drive_original_review_children(&mut self,grant:RetainedCloneGrant)->Result<bool,Fault>{
        if self.time_travel.has_command_receipt(){return Ok(true)}
        if !self.time_travel.review_children_pending(){return Ok(false)}
        let member=self.time_travel.member.as_mut().expect("original review member remains present");
        let receipt=if member.review_children.is_some(){
            let copied_bytes=size_of::<TimeTravelReviewChildren>()+size_of::<ChildContentRetirement>()+size_of::<u64>();
            let generation=self.child_composition.child_content_generation.checked_add(1).filter(|generation|self.child_composition.child_content_retirements.can_insert(*generation));
            if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copied_bytes||generation.is_none(){Default::default()}else{let review=member.review_children.take().unwrap();let generation=generation.unwrap();self.child_composition.child_content_retirements.insert_admitted(generation,ChildContentRetirement::new(review.view,false));self.child_composition.child_content_generation=generation;RetainedCloneProgress{copied_items:1,copied_bytes,..Default::default()}}
        }else{
            let view=member.children.as_ref().expect("original review view remains present");match TimeTravelReviewChildren::capture(view,self.time_travel.session.base,self.time_travel.session.generation,grant){Some((review,receipt))=>{member.review_children=Some(review);receipt},None=>Default::default()}
        };
        self.time_travel.command_receipt=Some((grant,receipt));Ok(true)
    }

    /// 🗑️ Drives the original discard command inside one performed-work effect of the turn; an unfunded turn ends with an empty receipt while a command is still owed.
    pub fn drive_original_discard_command_context(&mut self,grant:RetainedCloneGrant,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,Fault>{
        let owed = self.time_travel.pending_command.is_some() || self.time_travel.discard_cursor.is_some()
            || !self.time_travel.command_retirements.terminal_is_empty()
            || (self.time_travel.closing && (self.time_travel.editor.is_some() || self.time_travel.patch.is_some()));
        match cx.with_original_effect(grant,|_,effect|self.drive_original_discard_command(grant,effect)).map_err(ValueError::into_fault)?{
            Some((driven,performed))=>{cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));driven}
            None if owed&&self.time_travel.command_receipt.is_none()=>{self.time_travel.command_receipt=Some((grant,Default::default()));Ok(true)}
            None=>Ok(self.time_travel.command_receipt.is_some()),
        }
    }

    /// 🚮️ One effect-shaped step of the original discard command; `Ok(false)` means no command is owed.
    pub fn drive_original_discard_command(&mut self,grant:RetainedCloneGrant,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<bool,Fault>{
        if self.time_travel.command_receipt.is_some(){return Ok(true)}
        if grant.maximum_items==0&&self.time_travel.pending_command.is_some(){self.time_travel.command_receipt=Some((grant,Default::default()));return Ok(true)}
        let TimeTravelCtx{stores,time_travel,child_composition,..}=self;
        let (store,children,child_content_retirements,child_content_generation)=(&mut stores.store,&mut child_composition.children,&mut child_composition.child_content_retirements,&mut child_composition.child_content_generation);
        let receipt=(||->Result<Option<RetainedCloneProgress>,ValueError>{
            if let Some(cursor)=time_travel.discard_cursor.as_mut(){
                if time_travel.closing{cursor.begin_close()}
                if cursor.is_validating(){return cursor.validate(&time_travel.session,grant).map(|step|Some(step.progress()))}
                if cursor.prepared_stage().is_some(){
                    let receipt=match time_travel.member.as_mut(){None=>time_travel.document.publish_discard(store,cursor,&mut time_travel.session,&mut time_travel.editor,grant)?,Some(member)=>{let entry=children.member(member.key.borrowed()).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"Discard original member is absent"))?;let owners=member.owners.as_deref_mut().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"Discard original member owners are absent"))?;entry.member.visit_member(semio_plugin_time_travel::discard_decision::DiscardMemberPublication{owners,cursor,session:&mut time_travel.session,editor:&mut time_travel.editor,review_children:&mut member.review_children,children:&mut member.children,retirements:child_content_retirements,child_generation:child_content_generation,view_copy_bytes:size_of::<TimeTravelReviewChildren>()+size_of::<ChildContentRetirement>()+size_of::<u64>(),grant})?}};
                    if time_travel.session.stage!=TimeTravelStage::Editing{time_travel.ui_dirty=true;time_travel.document_dirty=true;time_travel.patch_due=true}return Ok(Some(receipt))
                }
                if grant.maximum_depth<time_travel.command_retirements.len()+1{return Ok(Some(Default::default()))}
                return time_travel.command_retirements.admit_typed_retirement(&mut time_travel.discard_cursor,effect).result.map(|receipt|Some(receipt.unwrap_or_default()))
            }
            if let Some(custody)=time_travel.pending_command.as_mut(){
                if custody.original().is_some()&&!time_travel.closing{
                    if !time_travel.command_retirements.has_reserved_slot(){if grant.maximum_depth<time_travel.command_retirements.len()+1||grant.maximum_capacity_bytes<time_travel.command_retirements.next_reserve_capacity_byte_demand()?{return Ok(Some(Default::default()))}return time_travel.command_retirements.reserve_step(effect).result.map(Some)}
                    let parent_copy=0usize;if grant.maximum_copy_bytes<parent_copy||grant.maximum_depth<2{return Ok(Some(Default::default()))}let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-parent_copy,maximum_depth:grant.maximum_depth-1,..grant};
                    if let Some((cursor,mut receipt))=custody.admit_discard(&time_travel.command_retirements,child)?{if !receipt.fits(child){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"Discard semantic frame exceeded its original caller"))}receipt.copied_bytes+=parent_copy;time_travel.discard_cursor=Some(cursor);return Ok(Some(receipt))}return Ok(Some(Default::default()))
                }
                if custody.terminal_is_empty(){let copied_bytes=0usize;if grant.maximum_depth==0||grant.maximum_copy_bytes<copied_bytes{return Ok(Some(Default::default()))}drop(time_travel.pending_command.take());return Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes,..Default::default()}))}
                return semio_plugin_ownership::bounded_ownership::plugin_settle_value(custody.close_step(effect)).map(|step|Some(step.progress()))
            }
            if time_travel.closing && (time_travel.editor.is_some() || time_travel.patch.is_some()) {
                let queue = &mut time_travel.command_retirements;
                if !queue.has_reserved_slot() { return queue.reserve_step(effect).result.map(Some); }
                let admitted = if time_travel.editor.is_some() {
                    queue.admit_owned(&mut time_travel.editor, effect)
                } else {
                    queue.admit_owned(&mut time_travel.patch, effect)
                };
                return admitted.result.map(|receipt| Some(receipt.unwrap_or_default()));
            }
            if !time_travel.command_retirements.terminal_is_empty(){let owner=&time_travel.command_retirements;if grant.maximum_items==0||grant.maximum_copy_bytes<owner.next_copy_byte_demand()?||grant.maximum_capacity_bytes<owner.next_capacity_byte_demand(grant.maximum_copy_bytes)?||grant.maximum_release_bytes<owner.next_release_byte_demand()?||grant.maximum_depth<owner.next_depth_demand()?{return Ok(Some(Default::default()))}return semio_plugin_ownership::bounded_ownership::plugin_settle_value(time_travel.command_retirements.step(grant.maximum_copy_bytes,effect)).map(|step|Some(step.progress()))}
            Ok(None)
        })().map_err(ValueError::into_fault)?;
        if let Some(receipt)=receipt{if !receipt.fits(grant){return Err(Fault::from("original TimeTravel command exceeded its caller grant"))}time_travel.command_receipt=Some((grant,receipt));return Ok(true)}Ok(false)
    }

    /// 🧾️ Prepares the owed history patch (a session change sets `patch_due`) for the next unsolicited UI progress
    /// frame. A patch that has not shipped yet is superseded by one that still carries its rows, so no row upsert is lost
    /// between two changes of one turn.
    pub(super) async fn prepare_time_travel_patch(&mut self) -> Result<(), Fault> {
        if !std::mem::take(&mut self.time_travel.patch_due) {
            return Ok(());
        }
        if let Some(previous) = self.time_travel.patch.take() {
            self.history.history_dirty_sequences.extend(previous.upserts.iter().map(|entry| entry.seq));
        }
        self.time_travel.patch = Some(self.as_render().history_patch(false).await?);
        Ok(())
    }

    /// ⏭️ Steps the replay of the store the session edits until the turn deadline: progress ticks refresh the history body
    /// at most every [`TIME_TRAVEL_PROGRESS_REFRESH_MS`]; completion hands the report to the session and swaps the
    /// preview to the replayed head; a store refusal faults the replay.
    async fn step_time_travel_replay(&mut self,grant:RetainedCloneGrant, deadline_us: u64, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        let generation = self.time_travel.session.generation;
        let stepped = match self.time_travel_run(TimeTravelStoreCommand::StepReplay { deadline_us, clock: self.time_travel.turn_clock,grant },Some(cx)).await? {
            TimeTravelStoreOutput::Stepped(stepped) => stepped,
            _ => TimeTravelReplayStep::Faulted,
        };
        let mut completed = RetainedCloneProgress::default();
        let event = match stepped {
            TimeTravelReplayStep::Pending { done, total,ownership } => {
                if ownership!=RetainedCloneProgress::default(){assert!(self.time_travel.command_receipt.is_none());self.time_travel.command_receipt=Some((grant,ownership));}
                let _ = self.time_travel.session.apply(TimeTravelEvent::ReplayProgressed { generation, done, total });
                let now_ms = semio_framework_job::default_now_ms().unwrap_or(0);
                let advanced = u64::from(done.saturating_sub(self.time_travel.refreshed_done)) * 1_000 >= u64::from(total) * TIME_TRAVEL_PROGRESS_REFRESH_PERMILLE;
                if advanced || now_ms.saturating_sub(self.time_travel.refreshed_ms) >= TIME_TRAVEL_PROGRESS_REFRESH_MS {
                    self.time_travel.refreshed_ms = now_ms;
                    self.time_travel.refreshed_done = done;
                    self.note_time_travel_changed(false, false);
                }
                return Ok(());
            }
            TimeTravelReplayStep::Unfunded => return Ok(()),
            TimeTravelReplayStep::Completed(report,ownership) => {completed=ownership;TimeTravelEvent::ReplayCompleted { generation, report }},
            TimeTravelReplayStep::Refused(error)=>{let progress=error.retained_progress();if progress!=RetainedCloneProgress::default(){assert!(self.time_travel.command_receipt.is_none());self.time_travel.command_receipt=Some((grant,progress));}return Err(error.into_fault().into())},
            TimeTravelReplayStep::Faulted => TimeTravelEvent::ReplayFaulted { generation, code: TIME_TRAVEL_REPLAY_FAULTED_CODE.to_string() },
        };
        let mut dialogs = Vec::new();
        let finished = matches!(event, TimeTravelEvent::ReplayCompleted { .. });
        self.apply_time_travel_event(event, None, &mut dialogs, identity,Some(cx)).await?;
        if finished {
            self.note_time_travel_changed(true, false);
        }
        if completed != RetainedCloneProgress::default(){assert!(self.time_travel.command_receipt.is_none());self.time_travel.command_receipt=Some((grant,completed));}
        Ok(())
    }
}

impl<'ctx,A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+'static,X:InstanceExtension> TimeTravelCtx<'ctx,A,M,X>{
 /// 🪆️ Updates the parent view from the exact published child before the session returns to its live render.
 fn publish_finalized_child(&mut self, generation: u64, revision: [u8; 32], maximum: RetainedCloneGrant, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let Some(member) = self.time_travel.member.as_mut() else { return Ok(true); };
    if member.finalized_projection { return Ok(true); }
    let key = member.key.borrowed();
    let composition = &mut self.child_composition;
    let next_generation = composition.child_content_generation.checked_add(1)
        .ok_or_else(|| Fault::from("time-travel child publication generation exhausted"))?;
    if !composition.child_content_retirements.can_insert(next_generation) { return Ok(false); }
    let entry = composition.children.member(key).ok_or_else(|| Fault::from("time-travel child publication lost its exact live member"))?;
    let grant = cx.retained_grant().restricted_by(maximum);
    let Some((replacement, work)) = cx.with_original_effect(grant, |_, effect| {
        composition.child_content_root.replace_committed_member(key, &entry.member, generation, revision, effect)
    })? else { return Ok(false); };
    cx.consume_work(work);
    let Some((next, progress)) = replacement? else { return Ok(false); };
    cx.consume_retained(progress)?;
    let previous = std::mem::replace(&mut *composition.child_content_root, next);
    composition.child_content_retirements.insert_admitted(next_generation, ChildContentRetirement::new(previous, false));
    composition.child_content_generation = next_generation;
    member.finalized_projection = true;
    Ok(true)
 }

 /// 🧾️ Session completion retains the original accepted payloads in paid retirement before publishing its empty local state.
 fn drive_time_travel_finalize_outcome(&mut self, grant: RetainedCloneGrant, cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
  use semio_framework_value::retirement::controlled::ControlledRetirement;
  use semio_framework_time_travel::TimeTravelSession;
  let Some(outcome)=self.time_travel.finalize_outcome else{return Ok(())};if self.time_travel.authoring_finalization{let d=RetirementDemand{copy_bytes:size_of::<TimeTravelCommit>()+size_of::<bool>(),depth:1,..Default::default()};let mut done=false;semio_framework_job::close_original_retained_step(cx,d,|_|{self.time_travel.finalize_outcome=None;self.time_travel.authoring_finalization=false;done=true;semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})),work:1}})?;if done{self.history.invalidate_cache();self.note_time_travel_changed(matches!(outcome,TimeTravelCommit::Finalized{..}),true);}return Ok(())}let success=matches!(outcome,TimeTravelCommit::Finalized{..});let code=match outcome{TimeTravelCommit::Stale=>TimeTravelRefusal::Stale.code(),TimeTravelCommit::Blocked=>TimeTravelRefusal::Blocked.code(),_=>TIME_TRAVEL_COMMIT_FAILED_CODE};
  if let TimeTravelCommit::Finalized { receipt } = outcome {
      if receipt.applies_to_head && !self.publish_finalized_child(receipt.generation_after, receipt.revision, grant, cx)? {
          return Ok(());
      }
  }
  let d=RetirementDemand{copy_bytes:2*size_of::<TimeTravelSession>()+size_of::<ControlledRetirement<TimeTravelSession>>()+size_of::<TimeTravelCommit>()+if success{0}else{code.len()},capacity_bytes:if success{0}else{code.len()},depth:1,..Default::default()};
  let mut completed = false;
  semio_framework_job::close_original_retained_turn(cx,d,|_|{
      let result = (|| -> Result<RetainedCloneStep, semio_framework_job::OriginalTurnPrimary> {
          if success {
              if self.time_travel.session_retirement.is_some() {
                  return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"completed time-travel Session retirement slot is occupied").into());
              }
              self.settle_time_travel_owners_at(TimeTravelStage::Inactive)?;
              let generation = self.time_travel.session.generation.wrapping_add(1);
              let base = self.time_travel.session.base;
              let original = std::mem::take(&mut self.time_travel.session);
              match ControlledRetirement::new(original) {
                  Ok(owner) => self.time_travel.session_retirement = Some(owner),
                  Err((error, original)) => {
                      self.time_travel.session = original;
                      return Err(error.into());
                  }
              }
              self.time_travel.session.generation = generation;
              self.time_travel.session.base = base;
          } else {
              let generation = self.time_travel.session.generation;
              self.time_travel.session.apply(TimeTravelEvent::FinalizeFaulted { generation, code: code.to_owned() }).map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original finalization result lost its matching Session stage"))?;
          }
          self.time_travel.finalize_outcome = None;
          completed = true;
          Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, retained_capacity_bytes: d.capacity_bytes, ..Default::default() }))
      })();
      semio_framework_value::RetainedWorkOutcome { result, work: 1 }
  })?;
  if completed { self.history.invalidate_cache(); self.note_time_travel_changed(success,true); }
  Ok(())
 }
}
