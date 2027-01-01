use semio_framework_value::ValueRefusalKind as PublicationRefusalKind;
use semio_framework_job as job;

#[derive(Clone, Copy)]
struct RetirementExit {
    reason: &'static str,
    demand: Option<RetirementDemand>,
    grant: Option<RetainedCloneGrant>,
    counts: [(&'static str, u64); 2],
}

std::thread_local! {
    static RETIRE_EXIT: std::cell::Cell<Option<(u64, RetirementExit)>> = const { std::cell::Cell::new(None) };
}

impl<A:ArtifactApp> MountedTypedCommandFullOperation<A>{
 /// 🧭️ Remembers why this operation's granted retirement last made no progress, so a stalled retirement names its exact exit in the typed-operation diagnostic.
 pub fn note_retire_exit(&self, reason:&'static str, demand:Option<RetirementDemand>, grant:Option<RetainedCloneGrant>, counts:[(&'static str,u64);2]) {
    let id = self.operation.operation.0;
    RETIRE_EXIT.with(|slot| {
        if slot.get().is_none_or(|(operation, _)| operation != id) {
            slot.set(Some((id, RetirementExit { reason, demand, grant, counts })));
        }
    });
 }
 /// 🧹️ Forgets the previous attempt's exit so the next attempt names only its own innermost cause.
 pub fn clear_retire_exit(&self){RETIRE_EXIT.with(|slot| if slot.get().is_some_and(|(id,_)| id==self.operation.operation.0) {slot.set(None)});}
 /// 🧭️ The last recorded granted-retirement exit of this operation.
 pub fn last_retire_exit(&self)->String {
    RETIRE_EXIT.with(|slot| match slot.get() {
        Some((id, RetirementExit { reason, demand, grant, counts })) if id == self.operation.operation.0 =>
            format!("{reason} demand={demand:?} grant={grant:?} counts={counts:?}"),
        _ => "none".into(),
    })
 }
}

/// 🔎️ Names the retained original fault inside the value refusal that reports it, so a failing close prints its real cause.
fn retained_fault_reason(context:&str,original:&Fault)->String{format!("{context}: [{}] {}{}",original.code.0,original.message,original.causes.iter().map(|cause|format!(" <- {cause:?}")).collect::<String>())}

#[derive(Clone,Copy,PartialEq,Eq)]
/// 🔭️ Where a pending publication outcome stands: not yet captured, captured, or released.
pub enum PendingPublicationOutcomePhase{Uncaptured,Captured,Released}
#[derive(Clone,Copy,PartialEq,Eq)]
enum PendingPublicationDisposition{Accepted,Rejected,Lenient}
#[doc(hidden)]
pub struct PendingPublicationOutcome{pub phase:PendingPublicationOutcomePhase,pub disposition:PendingPublicationDisposition,pub report:Option<ArtifactBoundedToolFault>}
impl PendingPublicationOutcome{
 pub const fn new()->Self{Self{phase:PendingPublicationOutcomePhase::Uncaptured,disposition:PendingPublicationDisposition::Accepted,report:None}}
 pub fn pending(&self)->bool{self.phase!=PendingPublicationOutcomePhase::Uncaptured}
 fn copy_demand(&self)->usize{if self.report.is_some(){semio_plugin_decl_app::borrowed_report_copy_bytes()}else{0}}
}
fn drained_emission<A: ArtifactApp>(original: &ArtifactToolCompletionValue<A>) -> bool {
    let ArtifactToolCompletionValue::Emit(Ok(emit), ephemeral) = original else { return false; };
    let semio_plugin_decl_emission::Emit {
        artifact_mutations, artifact_mutation_pages, config_mutations, window_config_mutations,
        draft_mutations, transaction, transaction_phase: _, effects, extension_invocations, events,
        ui_scope, child_emits, owned_child_emits, child_preparations, interaction_writes, ephemeral_writes, tasks,
    } = emit;
    let semio_plugin_decl_app::app_emission::EphemeralEmit { presence, transient, window_transient } = ephemeral;
    fn empty<T>(items: &Vec<T>) -> bool { items.is_empty() && (size_of::<T>() == 0 || items.capacity() == 0) }
    artifact_mutation_pages.is_none() && transaction.is_none()
        && matches!(ui_scope, semio_framework::kernel::UiDirtyScope::None | semio_framework::kernel::UiDirtyScope::Full)
        && empty(artifact_mutations) && empty(config_mutations) && empty(window_config_mutations)
        && empty(draft_mutations) && empty(effects) && empty(extension_invocations) && empty(events)
        && empty(child_emits) && empty(owned_child_emits) && child_preparations.capacity() == 0
        && empty(interaction_writes) && empty(ephemeral_writes) && empty(tasks) && empty(presence)
        && empty(transient) && empty(window_transient)
}

impl<A:ArtifactApp> MountedTypedCommandFullOperation<A>{
 fn store_refusal_for_capture(&self)->Option<&str>{
  if self.pending_publication_outcome.pending()||self.terminal_fault.is_some(){return None}
  match self.pending_artifact_publication.as_ref()?{
   PendingArtifactStorePublication::WindowTransient(_)=>None,
   owner=>owner.fault(),
  }
 }

 pub fn close_fault_pending(&self)->bool{self.retained_close_fault.is_some()||self.retained_close_fault_retirement.is_some()||self.retained_close_fault_refusal.is_some()}
 pub fn close_fault_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.retained_close_fault_refusal.is_some(){return Ok(RetirementDemand{depth:1,..Default::default()});}
  if let Some(owner)=self.retained_close_fault_retirement.as_ref(){return store::os_store::snapshot_read::artifact_retirement_box_demands(owner,body);}
  if self.retained_close_fault.is_some()&&self.terminal_fault.is_none(){return Ok(RetirementDemand{copy_bytes:semio_plugin_decl_app::borrowed_report_copy_bytes(),depth:1,..Default::default()});}
  store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.retained_close_fault)
 }
 pub fn close_fault_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  let grant=effect.grant();let demand=self.close_fault_demands(grant.maximum_copy_bytes)?;
  if !plugin_grant_funds(demand,grant)||self.retained_close_fault_refusal.is_some(){return Ok(RetainedCloneStep::Progress(Default::default()));}
  if let Some(original)=self.retained_close_fault.as_ref(){if self.terminal_fault.is_none(){self.terminal_fault=Some(semio_plugin_decl_app::borrowed_report(original.origin,&original.code.0,original.severity,&original.message,original.retryable));if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}}
  let result=if self.retained_close_fault_retirement.is_some(){semio_plugin_ownership::bounded_ownership::plugin_settle_value(store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.retained_close_fault_retirement,effect.grant().maximum_copy_bytes,effect))}else{store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.retained_close_fault,&mut self.retained_close_fault_retirement,effect).result};
  match result{Ok(step)=>Ok(RetainedCloneStep::Progress(step.progress())),Err(original)=>{self.retained_close_fault_refusal=Some(original);Ok(RetainedCloneStep::Progress(Default::default()))}}
 }

 pub fn granted_retirement_ready(&self)->bool{!self.child_receipt_pending()&&self.pending_stream_abort.is_none()&&self.stream_abort_resident.terminal_is_empty()&&self.result_page.is_none()&&self.page_publication.terminal_is_empty()&&(self.stage==MountedTypedCommandFullOperationStage::Retiring||self.pending_artifact_publication.as_ref().is_some_and(PendingArtifactStorePublication::is_closing)||self.pending_child_publication.as_ref().is_some_and(|owner|matches!(owner.phase,PendingChildGroupPublicationPhase::Acknowledged|PendingChildGroupPublicationPhase::Closing)))}
 pub fn granted_retirement_pending(&self)->bool{self.pending_artifact_publication.as_ref().is_some_and(PendingArtifactStorePublication::is_closing)||self.pending_child_publication.as_ref().is_some_and(|owner|matches!(owner.phase,PendingChildGroupPublicationPhase::Acknowledged|PendingChildGroupPublicationPhase::Closing))||(self.stage==MountedTypedCommandFullOperationStage::Retiring&&(!self.publication_failure.terminal_is_empty()||!self.actor_capture_pending.terminal_is_empty()||self.actor_capture.is_some()||self.reserved_producer.is_some()||self.raw_input.is_some()||self.pending_artifact_publication.is_some()||self.pending_child_publication.is_some()||self.publication.is_some()||self.publication_retirement.is_some()||self.completion.is_some()||self.completion_retirement.is_some()||self.output_chunks.is_some()||self.output_retirement.is_some()))}
 pub fn granted_retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.publication_failure.terminal_is_empty(){return self.publication_failure.close_demands(body)}
  if !self.actor_capture_pending.terminal_is_empty(){return Ok(self.actor_capture_pending.close_demand())}
  if let Some(owner)=self.actor_capture.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else{Ok(owner.next_demand(body)?)};}
  if let Some(producer)=self.reserved_producer.as_ref(){
   if producer.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<ArtifactReservedToolJob>(),depth:1,..Default::default()});}
   return Ok(RetirementDemand{copy_bytes:job::InteractiveJob::next_close_copy_byte_demand(producer)?,capacity_bytes:job::InteractiveJob::next_close_capacity_byte_demand(producer,body)?,release_bytes:job::InteractiveJob::next_close_release_byte_demand(producer)?,depth:job::InteractiveJob::next_close_depth_demand(producer)?});
  }
  if let Some(raw)=self.raw_input.as_ref(){
   if raw.terminal_is_empty(){return Ok(RetirementDemand{release_bytes:original_reserved_arc_frame_bytes::<std::sync::Mutex<Option<semio_framework::action_bus::RetainedToolWireInput>>>(),depth:1,..Default::default()});}
   return raw.retirement_demands();
  }
  if self.publication_recovery_scope.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<job::OriginalNativeReceivingOutcome<Result<(),semio_framework_value::OriginalReceivingPrimary>>>>().checked_mul(2).ok_or_else(||ValueError::invariant("original native outcome close extent overflow"))?,depth:1,..Default::default()})}
  if self.store_refusal_for_capture().is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<PendingPublicationOutcome>(),depth:1,..Default::default()});}
  if let Some(owner)=self.pending_artifact_publication.as_ref(){if owner.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:self.pending_publication_outcome.copy_demand(),release_bytes:owner.frame_release_bytes(),depth:1,..Default::default()});}if owner.requires_receiving_recovery(){return owner.receiving_recovery_demand(body);}return owner.retirement_demands(body);}
  if let Some(owner)=self.pending_child_publication.as_ref(){if owner.phase!=PendingChildGroupPublicationPhase::Closing||owner.terminal_is_empty(){return Ok(RetirementDemand{depth:1,..Default::default()});}let mut demand=owner.retirement_demands(body)?;demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::literal(PublicationRefusalKind::DepthLimit,"original mounted child publication depth overflow"))?;return Ok(demand);}
  if let Some(owner)=self.publication_retirement.as_ref(){if owner.terminal_is_empty(){return Ok(RetirementDemand{release_bytes:size_of_val(&**owner),depth:1,..Default::default()});}return Ok(owner.next_demand(self.original_emission_body.unwrap_or(body))?);}
  if let Some(original)=self.publication.as_ref(){
   if drained_emission(original) { return Ok(RetirementDemand { copy_bytes: size_of_val(&self.publication), depth: 1, ..Default::default() }); }
   return A::completion_retirement_demand(original);
  }
  if let Some(completion)=self.completion.as_ref().or_else(||self.completion_retirement.as_ref().and_then(|owner|owner.original())){if let Some(demand)=completion.claimed_download_close_demand(body)?{return Ok(demand)}}
  if let Some(owner)=self.completion_retirement.as_ref(){return Ok(owner.next_demand(body)?);}
  if self.completion.is_some(){return Ok(RetirementDemand{depth:1,..Default::default()});}
  if let Some(owner)=self.output_retirement.as_ref(){return Ok(owner.next_demand(body)?);}
  Ok(RetirementDemand{depth:usize::from(self.output_chunks.is_some()),..Default::default()})
 }
 pub fn granted_retirement_step(&mut self,cx:&mut job::StepContext<'_>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,job::OriginalTurnFailure>{
  use semio_framework_value::retained_clone::RetainedCloneStep;
  if !self.granted_retirement_ready(){self.note_retire_exit("granted retirement not ready",None,None,Default::default());return Ok(RetainedCloneStep::Progress(Default::default()));}
  if self.publication_ownership_progress.is_some(){self.note_retire_exit("unreturned preparation receipt",None,None,Default::default());return Ok(RetainedCloneStep::Progress(Default::default()));}
  if self.original_retirement_receipt.is_some(){self.note_retire_exit("unreturned retirement receipt",None,None,Default::default());return Ok(RetainedCloneStep::Progress(Default::default()));}
  let demand=self.granted_retirement_demands(grant.maximum_copy_bytes)?;
  if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{self.note_retire_exit("quote not funded by the grant",Some(demand),Some(grant),Default::default());return Ok(RetainedCloneStep::Progress(Default::default()));}
  if !self.publication_failure.terminal_is_empty(){let Some((turn,_))=cx.with_original_effect(grant,|_,effect|self.publication_failure.close_step(effect))?else{return Ok(RetainedCloneStep::Progress(Default::default()))};cx.consume_work(turn.work);return turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(Into::into)}
  if !self.actor_capture_pending.terminal_is_empty(){if cx.retirement_should_yield(){return Ok(RetainedCloneStep::Progress(Default::default()))}let turn=self.actor_capture_pending.close_step(grant);cx.consume_work(turn.work);return turn.result.map_err(Into::into)}
  if let Some(owner)=self.actor_capture.as_mut(){if cx.retirement_should_yield(){return Ok(RetainedCloneStep::Progress(Default::default()))}if owner.terminal_is_empty(){self.actor_capture.take();cx.consume_fuel(1);return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}return semio_plugin_ownership::bounded_ownership::plugin_effect_close::<semio_framework_value::ValueError>(cx,grant,|effect|semio_plugin_ownership::bounded_ownership::plugin_settle_value(owner.step(grant.maximum_copy_bytes,effect))).map(|step|RetainedCloneStep::Progress(step.progress())).map_err(Into::into)}
  if let Some(producer)=self.reserved_producer.as_mut(){
   if producer.terminal_is_empty(){drop(self.reserved_producer.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<ArtifactReservedToolJob>(),..Default::default()}));}
   producer.begin_close();
   let step=cx.with_retained_loan(grant,|same|job::InteractiveJob::close_step(producer,same))?;
   return match step{
    job::InteractiveJobCloseStep::Pending{progress}|job::InteractiveJobCloseStep::Complete{progress}=>{if !progress.fits(grant){return Err(ValueError::literal(PublicationRefusalKind::InvariantViolated,"reserved producer exceeded its original retirement grant").into());}Ok(RetainedCloneStep::Progress(progress))},
    job::InteractiveJobCloseStep::Blocked=>Ok(RetainedCloneStep::Progress(Default::default())),
   };
  }
  if let Some(raw)=self.raw_input.as_ref(){
   if raw.terminal_is_empty(){let bytes=original_reserved_arc_frame_bytes::<std::sync::Mutex<Option<semio_framework::action_bus::RetainedToolWireInput>>>();drop(self.raw_input.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}));}
   let step=raw.close_step(grant)?;
   return match step{PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)=>{if !progress.fits(grant){return Err(ValueError::literal(PublicationRefusalKind::InvariantViolated,"original raw input exceeded full retirement grant").with_retained_progress(progress).into());}Ok(RetainedCloneStep::Progress(progress))},PluginLifecycleStep::AwaitingInput{..}|PluginLifecycleStep::Blocked{..}=>Ok(RetainedCloneStep::Progress(Default::default()))};
  }
  if self.publication_recovery_scope.is_some(){
   let bytes=demand.copy_bytes;
   let work=u64::try_from(bytes).ok().and_then(|n|n.checked_add(1)).ok_or_else(||ValueError::invariant("original native outcome handoff work overflow"))?;
   if cx.retirement_should_yield()||cx.fuel_remaining()<work{return Ok(RetainedCloneStep::Progress(Default::default()))}
   let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};
   cx.retained_progress().checked_add(progress)?;
   let outcome=self.publication_recovery_scope.take().expect("checked native Source outcome");
   let failure=!outcome.call.as_ref().is_ok_and(|child|child.is_ok())||outcome.source_refusal.is_some();
   cx.consume_fuel(work);let receipt=cx.consume_retained(progress);
   if failure{let mut failure=job::OriginalTurnFailure::from(job::OriginalTurnPrimary::NativeRetirementSource(outcome));failure.effects=progress;failure.receipt_refusal=receipt.err();return Err(failure)}
   receipt?;return Ok(RetainedCloneStep::Progress(progress))
  }
  if let Some(message)=self.store_refusal_for_capture(){
   if cx.retirement_should_yield(){return Ok(RetainedCloneStep::Progress(Default::default()))}
   let report=semio_plugin_decl_app::borrowed_report(FaultOrigin::Plugin,"interactive-job.publication-rejected",semio_framework::Severity::Error,message,false);
   self.pending_publication_outcome=PendingPublicationOutcome{phase:PendingPublicationOutcomePhase::Captured,disposition:PendingPublicationDisposition::Rejected,report:Some(report)};
   cx.consume_fuel(1);
   return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));
  }
  if let Some(owner)=self.pending_artifact_publication.as_mut(){
   if owner.terminal_is_empty(){
    let bytes=owner.frame_release_bytes();
    self.pending_artifact_publication.take();
    if let Some(report)=self.pending_publication_outcome.report.take(){
     self.terminal_fault=Some(report);
     self.pending_publication_outcome=PendingPublicationOutcome::new();
     if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();}
    }
    return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:bytes,..Default::default()}));
   }
   owner.continue_close();
   if owner.requires_receiving_recovery(){
    let before=cx.retained_progress();
    let called=cx.with_native_retirement_receiving_value(&mut self.publication_recovery_scope,(grant,cx.fuel_remaining()),|native,issued,_|{let turn=owner.recover_receiving(native,issued.maximum_copy_bytes);Ok(turn.result.map(|_|()))})?;
    if !called{return Ok(RetainedCloneStep::Progress(Default::default()))}
    let after=cx.retained_progress();
    let progress=RetainedCloneProgress{copied_items:after.copied_items.checked_sub(before.copied_items).ok_or_else(||ValueError::invariant("original Source item receipt regressed"))?,copied_bytes:after.copied_bytes.checked_sub(before.copied_bytes).ok_or_else(||ValueError::invariant("original Source copy receipt regressed"))?,retained_capacity_bytes:after.retained_capacity_bytes.checked_sub(before.retained_capacity_bytes).ok_or_else(||ValueError::invariant("original Source capacity receipt regressed"))?,released_bytes:after.released_bytes.checked_sub(before.released_bytes).ok_or_else(||ValueError::invariant("original Source release receipt regressed"))?};
    return Ok(RetainedCloneStep::Progress(progress))
   }
   let step=if owner.requires_original_control(){semio_plugin_ownership::bounded_ownership::plugin_controlled_effect_close::<semio_framework_value::ValueError>(cx,grant,|effect,control|owner.close_step_controlled(effect,control))?}else{semio_plugin_ownership::bounded_ownership::plugin_effect_close::<semio_framework_value::ValueError>(cx,grant,|effect|semio_plugin_ownership::bounded_ownership::plugin_settle_value(owner.close_step(effect)))?};
   return Ok(RetainedCloneStep::Progress(step.progress()));
  }
  if let Some(owner)=self.pending_child_publication.as_mut(){
   if owner.phase!=PendingChildGroupPublicationPhase::Closing{owner.begin_close();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));}
   if owner.terminal_is_empty(){drop(self.pending_child_publication.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));}
   let child=RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant};
   if owner.requires_original_control(){let step=semio_plugin_ownership::bounded_ownership::plugin_controlled_effect_close::<semio_framework_value::ValueError>(cx,child,|effect,control|owner.close_step_controlled(effect,control))?;let progress=step.progress();if !progress.fits(child)||matches!(step,RetainedCloneStep::Complete(_))&&!owner.terminal_is_empty(){return Err(ValueError::literal(PublicationRefusalKind::InvariantViolated,"original mounted child decoder invalid completion receipt").with_retained_progress(progress).into())}return Ok(RetainedCloneStep::Progress(progress))}
   let step=owner.close_step(cx,child)?;
   return match step{PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)=>{if !progress.fits(child)||matches!(step,PluginLifecycleStep::Complete(_))&&!owner.terminal_is_empty(){return Err(ValueError::literal(PublicationRefusalKind::InvariantViolated,"original mounted child publication invalid completion receipt").with_retained_progress(progress).into());}Ok(RetainedCloneStep::Progress(progress))},PluginLifecycleStep::AwaitingInput{..}|PluginLifecycleStep::Blocked{..}=>Ok(RetainedCloneStep::Progress(Default::default()))};
  }
  if self.publication_retirement.is_some(){let selected=semio_framework_value::select_factory_ticket(&mut self.publication_retirement,self.original_emission_body.unwrap_or(grant.maximum_copy_bytes))?;return semio_plugin_ownership::bounded_ownership::plugin_effect_close::<semio_framework_value::ValueError>(cx,grant,|effect|semio_plugin_ownership::bounded_ownership::plugin_settle_value(selected.step(effect))).map_err(Into::into);}
  if self.publication.as_ref().is_some_and(drained_emission) {
   if cx.retirement_should_yield() { return Ok(RetainedCloneStep::Progress(Default::default())); }
   drop(self.publication.take());
   cx.consume_fuel(1);
   return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
  }
  if self.publication.is_some(){
   let step=semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx,grant,demand,|_,effect|{let turn=A::admit_completion_retirement(&mut self.publication,effect);let progress=match turn.result?{Some((owner,progress))=>{self.publication_retirement=Some(owner);progress},None=>Default::default()};Ok((PluginLifecycleStep::Progress(progress),false))}).map_err(job::OriginalTurnFailure::from)?;
   return Ok(RetainedCloneStep::Progress(match step{PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)=>progress,_=>Default::default()}));
  }
  if let Some(completion)=self.completion.as_ref().or_else(||self.completion_retirement.as_ref().and_then(|owner|owner.original())){
   if completion.claimed_download_close_demand(grant.maximum_copy_bytes)?.is_some(){
    let before=cx.retained_progress();completion.close_claimed_download_original(cx)?;
    return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?));
   }
  }
  if let Some(owner) = self.completion_retirement.as_mut() {
   let body = grant.maximum_copy_bytes;
   let mut work_ceiling = None;
   let step = semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx, grant, |effect| {
    work_ceiling = Some(effect.maximum_work_units());
    semio_plugin_ownership::bounded_ownership::plugin_settle_value(owner.step(body, effect))
   })?;
   if owner.terminal_is_empty() {
    self.completion_retirement.take();
   } else if let Some(work_ceiling) = work_ceiling {
    if step.progress() == RetainedCloneProgress::default() {
     let demand = owner.next_demand(body);
     let work = owner.next_computational_work(body);
     self.note_retire_exit("completion retirement step made no progress",demand.ok(),Some(grant),[("work",work.unwrap_or(u64::MAX)),("work ceiling",work_ceiling)]);
    }
   } else {
    self.note_retire_exit("completion retirement effect not admitted",None,Some(grant),[("fuel",cx.fuel_remaining()),("source turn",u64::from(cx.original_source_turn_identity().is_some()))]);
   }
   return Ok(RetainedCloneStep::Progress(step.progress()));
  }
  if let Some(original)=self.completion.take(){match ControlledRetirement::new(original){Ok(owner)=>self.completion_retirement=Some(owner),Err((error,original))=>{self.completion=Some(original);return Err(error.into());}}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));}
  if let Some(owner)=self.output_retirement.as_mut(){let step=semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|semio_plugin_ownership::bounded_ownership::plugin_settle_value(owner.step(grant.maximum_copy_bytes,effect)))?;if owner.terminal_is_empty(){self.output_retirement.take();}return Ok(RetainedCloneStep::Progress(step.progress()));}
  if self.output_chunks.as_ref().and_then(ArtifactOutputChunks::drained_close_demands).is_some_and(|(demand, work)| plugin_grant_funds(demand, grant) && cx.fuel_remaining() >= work) {
   let Some((progress, work)) = cx.with_original_effect(grant, |_, effect| ArtifactOutputChunks::close_drained_original(&mut self.output_chunks, effect))? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
   cx.consume_work(work);
   return Ok(RetainedCloneStep::Progress(progress?));
  }
  if let Some(original)=self.output_chunks.take(){match ControlledRetirement::new(original){Ok(owner)=>self.output_retirement=Some(owner),Err((error,original))=>{self.output_chunks=Some(original);return Err(error.into());}}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));}
  Ok(RetainedCloneStep::Complete(Default::default()))
 }
}
/// 🧷️ Admits the original fixture caller whose source binding the blank mounted operations carry.
#[cfg(any(test, feature = "artifact-app-testing"))]
fn fixture_source_caller()->(job::OriginalJobFixtureCaller,job::OriginalSourceBinding){
 let mut caller=job::OriginalJobFixtureCaller::admit(job::OperationId(17),job::Generation(9),FIXTURE_STOCK,||Some(1),u64::MAX,100_000);
 let binding=caller.turn(FIXTURE_STOCK,|cx|Ok(job::OriginalSourceBinding::borrow(cx))).unwrap();
 (caller,binding)
}
#[cfg(any(test, feature = "artifact-app-testing"))]
const FIXTURE_STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
/// 🧱️ A blank mounted operation for laws that read one retained field of it.
#[doc(hidden)]
#[cfg(any(test, feature = "artifact-app-testing"))]
pub fn test_blank_mounted_operation<A:ArtifactApp>()->MountedTypedCommandFullOperation<A>{
 let(mut caller,binding)=fixture_source_caller();caller.retire(FIXTURE_STOCK);
 blank_mounted_operation(binding,None)
}
#[cfg(any(test, feature = "artifact-app-testing"))]
fn blank_mounted_operation<A:ArtifactApp>(binding:job::OriginalSourceBinding,child:Option<PendingChildGroupPublication<A>>)->MountedTypedCommandFullOperation<A>{
 MountedTypedCommandFullOperation::<A>{verb:String::new(),meta:ActionMeta{ expected_document_revision:None,actor:Default::default(),instance_id:19,view_state:None},operation:job::Operation::new(job::OperationId(23),job::RevisionId(0),job::Generation(1),0),mounted_origin:None,source_identity:binding,document_incarnation: None, genesis_committed_incarnation: None, archive_committed_incarnation: None, canonical_revision:[0;32],artifact_generation:0,config_generation:0,draft_generation:0,presence_generation:0,transient_generation:0,window_config_authority:None,window_transient_authority:None,publication_lanes:&[],contract:Some(semio_framework::ToolExecutionContract::bounded_first_step(1 << 20, 1 << 20, 1 << 20, 1 << 20, 7_999)),session:None,session_rejected:None,producer_source:None,producer_request:None,producer_request_retirement:None,reserved_producer:None,reserved_construction:Default::default(),completion:None,completion_retirement:None,publication_retirement:None,output_retirement:None,raw_input:None,output_chunks:None,cancellation_lease:None,identity:None,identity_progress:semio_framework_value::native_encoding::NativeEncodeProgress{completed:0,total:0,owned_bytes:0},worker_semantic_pending:false,worker_outcome_pending:false, original_read_wake: None, original_read_wake_retirement: None, retain_composed_result: false,worker_fault_capture:None,terminal_seen:child.is_some(),worker_resume_pending:false,publication:None,tool_stage:crate::typed_operation::OriginalToolSettlementStage::Capture,tool_press_result:None,pending_artifact_publication:None,publication_failure:Default::default(),pending_publication_outcome:PendingPublicationOutcome::new(),pending_window_config_receipt:None,cancellation_retirement:None,pending_child_publication:child,owned_child_group:None,owned_child_committed:false,owned_child_result_pending:false,admission_generation:1, picker_custody: false, outbound_binding: None,committed_witness:None,parent_run_authority:None,captured_child_content:None,captured_child_content_generation:0,page_publication:crate::typed_operation::MountedPagePublication::new(),result_page:None,result_page_presented:false,result_sequence:0,publication_progress:0,publication_checkpoint:None,publication_ownership_progress:None,original_retirement_receipt:None,publication_recovery_scope:None,actor_capture:None,actor_capture_pending:semio_plugin_mounted_owner::actor_capture::ActorCapture::new(),publication_stall_streak:0,ui_pending:false,progress:None,progress_pending:false,user_cancel_requested:false,published_artifact:false,published_config:false,published_window_config:false,command_logged:false,interaction_revalidated:false, ordinary_serial: false,retained_close_fault:None,retained_close_fault_retirement:None,retained_close_fault_refusal:None,terminal_fault:None,diagnostics:None,stage:MountedTypedCommandFullOperationStage::Publishing,original_emission_caller:None,original_emission_decoder:None,original_emission_body:None,pending_stream_abort:None,stream_abort_resident:Default::default(),stream_abort_completed:false}
}
/// 🚨️ An operation retains a structural refusal exactly when its close fault or its refused owner can never retire: the language-agnostic corpus decides which retained causes are structural.
#[doc(hidden)]
#[cfg(any(test, feature = "artifact-app-testing"))]
pub fn test_retained_structural_refusal<A:ArtifactApp>(){
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../🚨️structural-refusal/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let structural=corpus["structuralRefusalKinds"].as_array().unwrap().iter().map(|kind|kind.as_str().unwrap()).collect::<Vec<_>>();
 assert_eq!(structural,["UnsupportedOwner","InvariantViolated"]);
 for row in corpus["cases"].as_array().unwrap(){
  let mut mounted=test_blank_mounted_operation::<A>();mounted.verb="setSnapshotValue".into();
  if let Some(refusal)=row["refusal"].as_object(){
   let kind=match refusal["kind"].as_str().unwrap(){"OwnershipLimit"=>PublicationRefusalKind::OwnershipLimit,"UnsupportedOwner"=>PublicationRefusalKind::UnsupportedOwner,"InvariantViolated"=>PublicationRefusalKind::InvariantViolated,other=>panic!("corpus kind {other} has no fixture mapping")};
   mounted.retained_close_fault_refusal=Some(ValueError::new(kind,refusal["message"].as_str().unwrap().to_string()));
  }
  if let Some(fault)=row["closeFault"].as_object(){
   mounted.retained_close_fault=Some(Fault::new(FaultOrigin::Plugin,FaultCode::new(fault["code"].as_str().unwrap()),fault["message"].as_str().unwrap()));
  }
  assert_eq!(mounted.retained_structural_refusal(),row["expected"].as_str().map(str::to_owned),"{}",row["name"]);
 }
}
#[doc(hidden)]
#[cfg(any(test, feature = "artifact-app-testing"))]
pub fn test_original_mounted_child_frontier<A:ArtifactApp>(original:impl FnOnce()->Vec<A::Mutation>,grant:RetainedCloneGrant,policy:semio_plugin_mounted_owner::MountedOwnerPolicyV1,close_result_page:impl FnOnce(&mut TypedOperationResultPage,RetainedCloneGrant,&mut job::StepContext<'_>)->Result<TypedOperationResultToken,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>){
 let(mut caller,binding)=fixture_source_caller();
 let(mut mounted,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{
  let mut child=PendingChildGroupPublication::<A>::new(original(),vec![ChildEmit::open("original","child",0)],Some(protocol::TransactionRef{id:"original".repeat(1171),tool:"original-tool".into()})).unwrap();child.begin_dispatch().unwrap();child.commit(ChildPublicationResultV1{invocation_id:"original-invocation".repeat(457),committed_members:1,child_content_generation:1}).unwrap();
  let mut mounted=blank_mounted_operation(binding,Some(child));
  mounted.queue_page(TypedOperationResultPage::try_new(mounted.next_token(),TypedOperationResultLane::Child,b"").unwrap()).unwrap();mounted
 });
 let held=heap.requested_bytes-heap.released_bytes;let original=mounted.pending_child_publication.as_ref().unwrap().artifact_mutations.as_ptr();
 assert!(!mounted.granted_retirement_ready());let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|mounted.granted_retirement_step(cx,grant)).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(mounted.pending_child_publication.as_ref().unwrap().artifact_mutations.as_ptr(),original);
 let mut projected=None;
 for _ in 0..100000 {
  caller.turn(policy.preparation,|cx|{
   let demand=mounted.result_page_presentation_demands()?;
   let (step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx,policy.preparation,demand,|_,effect|{let(page,progress)=mounted.take_result_page(effect)?;let complete=page.is_some();projected=page;Ok((if complete{PluginLifecycleStep::Complete(progress)}else{PluginLifecycleStep::Progress(progress)},complete))}));
   let progress=match step?{PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)=>progress,_=>Default::default()};
   assert!(progress.fits(policy.preparation));assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));Ok(())
  }).unwrap();
  if projected.is_some(){break}
 }
 let mut page=projected.expect("actual producer page presentation");let token=caller.turn(policy.close,|cx|Ok(close_result_page(&mut page,policy.close,cx).expect("actual producer page closure"))).unwrap();assert!(mounted.acknowledge_result_page(token).unwrap());
 for _ in 0..100000 {
  if !mounted.result_page_retirement_pending(){break}
  let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(policy.close,|cx|mounted.advance_acknowledged_result_page(cx)).unwrap());
  let progress=match step{PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)=>progress,_=>Default::default()};
  assert!(progress.fits(policy.close));assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));
 }
 assert!(!mounted.result_page_retirement_pending());
assert!(mounted.granted_retirement_ready());assert_eq!(mounted.pending_child_publication.as_ref().unwrap().phase,PendingChildGroupPublicationPhase::Acknowledged);
 let mut births=0;let mut released=0;let mut turns=0;let mut separate_removal=false;
 while mounted.pending_child_publication.is_some(){
  let(demand,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||mounted.granted_retirement_demands(grant.maximum_copy_bytes).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  for denied in [Some(RetainedCloneGrant{maximum_items:0,..grant}),Some(RetainedCloneGrant{maximum_depth:demand.depth-1,..grant}),(demand.copy_bytes>0).then_some(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes.saturating_sub(1),..grant}),(demand.capacity_bytes>0).then_some(RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes.saturating_sub(1),..grant}),(demand.release_bytes>0).then_some(RetainedCloneGrant{maximum_release_bytes:demand.release_bytes.saturating_sub(1),..grant})].into_iter().flatten(){let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|mounted.granted_retirement_step(cx,denied)).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
  let terminal=mounted.pending_child_publication.as_ref().unwrap().terminal_is_empty();let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|mounted.granted_retirement_step(cx,grant)).unwrap());assert!(matches!(step,semio_framework_value::retained_clone::RetainedCloneStep::Progress(_)));let receipt=step.progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));if terminal{assert!(mounted.pending_child_publication.is_none());assert_eq!(receipt,RetainedCloneProgress{copied_items:1,..Default::default()});separate_removal=true;}else{assert!(mounted.pending_child_publication.is_some());}births+=heap.requested_bytes;released+=heap.released_bytes;turns+=1;assert!(turns<100000);
 }
 assert!(separate_removal);assert_eq!(released,held+births);caller.retire(FIXTURE_STOCK);let((),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(mounted));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
}
/// 🧪️ Quotes the real segmented-output retirement using the body that its mounted turn executes.
#[doc(hidden)]
#[cfg(any(test, feature = "artifact-app-testing"))]
pub fn test_mounted_output_retirement_body<A:ArtifactApp>(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let number=|key:&str|fixture[key].as_u64().unwrap() as usize;
 let chunks=number("chunks");let width=number("chunkBytes");let body=number("turnBody");let emission=number("emissionBody");
 let output=ArtifactOutputChunks::new(chunks*width);for _ in 0..chunks{output.push(vec![7;width]).unwrap();}
 let(mut caller,binding)=fixture_source_caller();let mut mounted=blank_mounted_operation::<A>(binding,None);
 mounted.stage=MountedTypedCommandFullOperationStage::Retiring;mounted.original_emission_body=Some(emission);mounted.output_retirement=Some(ControlledRetirement::new(output).unwrap_or_else(|_|panic!("output retirement admission")));
 let grant=RetainedCloneGrant{maximum_copy_bytes:body,..FIXTURE_STOCK};let mut distinguished=false;
 for turn in 0..10000{
  let Some(owner)=mounted.output_retirement.as_ref()else{break};
  let expected=owner.next_demand(body).unwrap();let other=owner.next_demand(emission).unwrap();
  let narrow=expected!=other&&plugin_grant_funds(expected,grant);
  if narrow{distinguished=true;assert_eq!(mounted.granted_retirement_demands(body).unwrap(),expected,"mounted quote must use the executed output body");}
  let selected=if narrow{grant}else{FIXTURE_STOCK};let demand=mounted.granted_retirement_demands(selected.maximum_copy_bytes).unwrap();
  assert!(plugin_grant_funds(demand,selected),"turn {turn}: demand {demand:?} exceeds {selected:?}");
  let step=caller.turn(selected,|cx|mounted.granted_retirement_step(cx,selected)).unwrap();assert_ne!(step.progress(),RetainedCloneProgress::default(),"turn {turn}: funded output retirement made no progress, demand={demand:?} narrow={narrow} grant={selected:?} exit={}",mounted.last_retire_exit());
 }
 assert!(distinguished,"fixture must expose a body-sensitive real output demand");assert!(mounted.output_retirement.is_none(),"output retirement must terminate");caller.retire(FIXTURE_STOCK);
}
