//! 📃 Writes canonical borrowed JSON into separately funded byte pages.
use super::{JsonBorrowedSinkCursor,JsonBorrowedSinkStep,JsonWriteSource};
use semio_framework_value::{NativeEncodeControl,PagedListReservationFailure,PagedListReservationOutcome,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes};

/// 🫗 Keeps traversal state separate from the caller-owned paged output.
pub struct JsonBorrowedPagesCursor{sink:JsonBorrowedSinkCursor}
impl JsonBorrowedPagesCursor{
 pub fn empty(maximum_depth:usize)->Result<Self,ValueError>{Ok(Self{sink:JsonBorrowedSinkCursor::empty(maximum_depth)?})}
 pub fn is_complete(&self)->bool{self.sink.is_complete()}
 pub fn terminal_is_empty(&self)->bool{self.sink.terminal_is_empty()}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.sink.close_demands(body)}
 pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{self.sink.close_step(effect)}
 pub fn next_demands<const N:usize>(&self,output:&PagedBytes<N>,body:usize)->Result<RetirementDemand,ValueError>{
  if self.is_complete(){return Ok(Default::default())}
  if output.cold_free_slots()==0{return output.byte_backing_demand()}
  let count=output.cold_free_slots().min(256).min(body/2);
  let mut d=self.sink.next_demands(count,body.saturating_sub(count))?;
  d.copy_bytes=d.copy_bytes.checked_add(count).ok_or_else(||ValueError::invariant("paged JSON copy demand overflow"))?;Ok(d)
 }
 pub fn step<S:JsonWriteSource+?Sized,const N:usize>(&mut self,source:&S,output:&mut PagedBytes<N>,control:&mut NativeEncodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<JsonBorrowedSinkStep>{
  let before=effect.performed_work();let grant=effect.grant();let idle=||RetainedWorkOutcome{work:0,result:Ok(JsonBorrowedSinkStep{written_bytes:0,progress:RetainedCloneProgress::default(),complete:self.is_complete()})};
  if self.is_complete(){return idle()}
  match effect.remaining_work_units(){Ok(0)=>return idle(),Ok(_)=>{},Err(error)=>return RetainedWorkOutcome{work:0,result:Err(error)}}
  let demand=match self.next_demands(output,grant.maximum_copy_bytes){Ok(v)=>v,Err(error)=>return RetainedWorkOutcome{work:0,result:Err(error)}};
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return idle()}
  if output.cold_free_slots()==0{
   let turn=output.retained_bytes_mut().reserve_one(effect);
   let result=match turn.result{
    Ok(PagedListReservationOutcome::Denied)=>Ok(JsonBorrowedSinkStep{written_bytes:0,progress:Default::default(),complete:false}),
    Ok(PagedListReservationOutcome::Ready(p))=>Ok(JsonBorrowedSinkStep{written_bytes:0,progress:RetainedCloneProgress{copied_items:usize::from(p.progressed),copied_bytes:p.placed_bytes,retained_capacity_bytes:p.allocated_bytes,released_bytes:p.released_allocation_bytes},complete:false}),
    Err(PagedListReservationFailure::Allocation{error,copied_bytes})=>Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()})),
    Err(PagedListReservationFailure::Work(error))=>Err(error),
   };return RetainedWorkOutcome{work:turn.work,result};
  }
  let publishes=self.sink.pending_bytes()!=0;
  if publishes&&grant.maximum_items<2{return idle()}
  if publishes{match effect.remaining_work_units(){Ok(n) if n>=2=>{},Ok(_)=>return idle(),Err(error)=>return RetainedWorkOutcome{work:0,result:Err(error)}}}
  let count=output.cold_free_slots().min(256).min(grant.maximum_copy_bytes/2);let mut bytes=[0u8;256];
  let child=RetainedCloneGrant{maximum_items:grant.maximum_items-usize::from(publishes),maximum_copy_bytes:grant.maximum_copy_bytes-count,..grant};
  if effect.actual().is_some(){return RetainedWorkOutcome{work:0,result:Err(ValueError::invariant("paged JSON allocation marker occupied"))}}
  match effect.performed(1){Ok(true)=>{},Ok(false)=>return idle(),Err(error)=>return RetainedWorkOutcome{work:0,result:Err(error)}}
  let turn=self.sink.step(source,&mut bytes[..count],child,1,control);
  let result=match turn.result{
   Ok(mut step)=>{if step.progress.retained_capacity_bytes!=0{*effect.actual()=Some(step.progress.retained_capacity_bytes)}
    if step.written_bytes!=0{match effect.performed(1){Ok(true)=>{},Ok(false)=>return RetainedWorkOutcome{work:turn.work,result:Err(ValueError::invariant("paged JSON publication work refused").with_retained_progress(step.progress))},Err(error)=>return RetainedWorkOutcome{work:turn.work,result:Err(error.with_retained_progress(step.progress))}}}
    if output.cold_push_slice(&bytes[..step.written_bytes])!=step.written_bytes{return RetainedWorkOutcome{work:effect.performed_work()-before,result:Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"paged JSON lost reserved backing").with_retained_progress(step.progress))}}
    step.progress.copied_items+=usize::from(step.written_bytes!=0);step.progress.copied_bytes+=step.written_bytes;Ok(step)
   },
   Err(error)=>{let p=error.retained_progress();if p.retained_capacity_bytes!=0{*effect.actual()=Some(p.retained_capacity_bytes)}Err(error)}
  };RetainedWorkOutcome{work:effect.performed_work()-before,result}
 }
 /// 📦️ Advances bounded actions within one original effect until its budget, allocation or scheduler boundary.
 pub fn step_batch<S:JsonWriteSource+?Sized,const N:usize>(&mut self,source:&S,output:&mut PagedBytes<N>,control:&mut NativeEncodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>,maximum_actions:usize,should_continue:&mut impl FnMut()->bool)->RetainedWorkOutcome<JsonBorrowedSinkStep>{
  let before=effect.performed_work();let grant=effect.grant();let mut progress=RetainedCloneProgress::default();let mut written=0usize;
  for _ in 0..maximum_actions{
   if self.is_complete()||effect.actual().is_some()||!should_continue(){break}
   let remaining=RetainedCloneGrant{maximum_items:grant.maximum_items.saturating_sub(progress.copied_items),maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(progress.copied_bytes),maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(progress.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(progress.released_bytes),..grant};
   let available=match effect.remaining_work_units(){Ok(value)=>value,Err(error)=>return RetainedWorkOutcome{work:effect.performed_work()-before,result:Err(error.with_retained_progress(progress))}};if available==0{break}
   let turn=match effect.reborrow(remaining,available){Ok(mut child)=>self.step(source,output,control,&mut child),Err(error)=>return RetainedWorkOutcome{work:effect.performed_work()-before,result:Err(error.with_retained_progress(progress))}};
   let p=match &turn.result{Ok(step)=>step.progress,Err(error)=>error.retained_progress()};
   progress=match progress.checked_add(p){Ok(value)=>value,Err(error)=>return RetainedWorkOutcome{work:effect.performed_work()-before,result:Err(error.with_retained_progress(progress))}};
   match turn.result{Ok(step)=>{written+=step.written_bytes;if step.complete||turn.work==0{break}},Err(error)=>return RetainedWorkOutcome{work:effect.performed_work()-before,result:Err(error.with_retained_progress(progress))}}
  }
  RetainedWorkOutcome{work:effect.performed_work()-before,result:Ok(JsonBorrowedSinkStep{written_bytes:written,progress,complete:self.is_complete()})}
 }

}
