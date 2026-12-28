/// 🏭️ Mounted tool production retains one original request or its actual preborn interactive job.
impl<A:ArtifactApp> MountedTypedCommandFullOperation<A>{
 fn validate_original_producer_source(&self,cx:&semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
  if let Some(caller)=self.original_emission_caller.as_ref(){if !self.source_identity.matches(cx)||self.original_emission_decoder!=cx.native_receiving_identity(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original emission requires its exact mounted source and receiving recipient").into())}if !caller.terminal_is_empty(){if self.stage==MountedTypedCommandFullOperationStage::Retiring{caller.validate_retirement_context(cx)?;}else{caller.validate_context(cx)?;}}}
  if self.producer_source.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original tool producer requires the same source roots, clock and deadline").into())}Ok(())
 }
 fn original_reserved_producer_pending(&self)->bool{(self.reserved_producer.is_some()||!self.reserved_construction.terminal_is_empty())&&!self.terminal_seen&&self.session.is_none()&&self.session_rejected.is_none()}
 /// 🏗️ Whether this worker still owes its producer build, which only the operation's own publication turn funds: a one-item maintenance loan cannot carry it.
 pub fn producer_build_pending(&self)->bool{(self.producer_request.is_some()||self.original_reserved_producer_pending())&&!self.user_cancel_requested&&!self.terminal_seen}
 fn original_producer_pending(&self)->bool{self.producer_request.is_some()||self.producer_request_retirement.is_some()||self.original_reserved_producer_pending()}
 fn original_producer_retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.original_reserved_producer_pending(){return Ok(RetirementDemand{depth:1,..Default::default()})}
  if let Some(request)=self.producer_request.as_ref(){if let Some(demand)=request.construction_retirement_demands(body)?{return Ok(demand)}}
  semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.producer_request,&self.producer_request_retirement,body)
 }
 fn retire_original_producer(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant)->Result<PluginLifecycleStep,semio_framework_job::OriginalTurnFailure>{
  let reserved=self.original_reserved_producer_pending();self.user_cancel_requested=true;self.terminal_seen=true;
  if reserved{if self.stage!=MountedTypedCommandFullOperationStage::Retiring{self.stage=MountedTypedCommandFullOperationStage::Publishing;}if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();}return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  if let Some(request)=self.producer_request.as_mut(){
   if request.construction_retirement_demands(grant.maximum_copy_bytes)?.is_some(){
    let before=cx.retained_progress();
    request.retire_construction(cx)?;
    return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?));
   }
  }
  let step=semio_plugin_ownership::bounded_ownership::plugin_effect_close::<semio_framework_value::ValueError>(cx,grant,|effect|semio_plugin_ownership::bounded_ownership::plugin_settle_value(semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.producer_request,&mut self.producer_request_retirement,effect)))?;
  if !self.original_producer_pending(){if self.stage!=MountedTypedCommandFullOperationStage::Retiring{self.stage=MountedTypedCommandFullOperationStage::Publishing;}if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();}}
  Ok(PluginLifecycleStep::Progress(step.progress()))
 }
 fn drive_original_producer(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<PluginLifecycleStep,semio_framework_job::OriginalTurnFailure>{
  let before=cx.retained_progress();let mut candidate=None;
  let result=if self.producer_request.is_some(){semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobRequest::build_or_resume(&mut self.producer_request,&mut candidate,self.reserved_construction.admission(),cx)}else{ArtifactReservedToolJob::admit_mounted(&mut self.reserved_producer,&mut self.reserved_construction,&self.operation,cx).map(|born|{let ready=born.is_some();candidate=born;ready})};
  if let Some(job)=candidate{self.session_rejected=Some(semio_plugin_ownership::reserved_job_session::RefusedWorkerSource::pending(job,(self.source_identity.operation(),self.source_identity.generation())));}
  if result.is_err(){self.user_cancel_requested=true;self.terminal_seen=true;}
  match result{
   Ok(true)if self.session_rejected.is_none()=>return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original producer completed without retaining its job").into()),
   Err(failure)=>return Err(failure),
   _=>{}
  }
  Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))
 }
}
