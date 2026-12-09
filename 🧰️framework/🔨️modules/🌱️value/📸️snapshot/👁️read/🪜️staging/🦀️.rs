//! 🪜️ A staged Store-read source seal that any retired owner can hold between turns.
use crate::SnapshotRead;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::{OriginalEffectAction,OriginalProjectionFrame,OriginalProjectionFramePhase,OriginalSourceProjection,RetainedCloneSource,RetainedCloneSourceAdmission,retained_clone_grant_admits};
use semio_framework_value::retirement::{admit_retirement_cursor,retirement_cursor_birth_demand,retirement_cursor_birth_work,RetireOwned,RetirementCursor,RetirementStep};

/// 🎟️ Holds one exact original authority through staged source publication and cancellation.
pub struct OriginalSourceStaging<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>>{
 admission:Option<RetainedCloneSourceAdmission<T,A>>,
 projection:Option<OriginalProjectionFrame<T,A>>,
 action:Option<OriginalEffectAction<RetainedCloneStep,ValueError>>,
}
impl<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>> Default for OriginalSourceStaging<T,A>{
 fn default()->Self{Self{admission:None,projection:None,action:None}}
}
/// 📸 Stages a captured Store read using the shared original-authority lifecycle.
pub type SnapshotReadSourceStaging<T> = OriginalSourceStaging<T,SnapshotRead<T>>;
impl<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>> OriginalSourceStaging<T,A>{
 pub fn is_staged(&self)->bool{self.admission.is_some()}
 /// 🔐️ Borrows the same captured Store issuer throughout source projection and handoff.
 pub fn original_authority(&self)->Option<&A>{self.admission.as_ref().and_then(RetainedCloneSourceAdmission::original_authority).or_else(||self.projection.as_ref().and_then(OriginalProjectionFrame::original_authority))}
 /// 🧬 Moves an already validated original source admission into staging.
 pub fn begin_admission(&mut self,admission:RetainedCloneSourceAdmission<T,A>)->Result<(),(ValueError,RetainedCloneSourceAdmission<T,A>)>{
  if self.is_staged(){return Err((ValueError::invariant("original source already staging"),admission))}
  self.admission=Some(admission);Ok(())
 }
 pub fn next_demand(&self)->Result<RetirementDemand,ValueError>{
  let Some(admission)=self.admission.as_ref()else{return Ok(Default::default())};
  if let Some(stage)=admission.projection_stage(&self.projection)?{return Ok(admission.projection_stage_quote(&self.projection,stage)?.0)}
  if admission.projection_result()==Some(false){return Ok(admission.take_projection_failure_demand())}
  if admission.phase()=="ready"{return Ok(admission.take_output_demand())}
  admission.next_demand()
 }
 pub fn next_advance_work_demand(&self)->Result<u64,ValueError>{
  let Some(admission)=self.admission.as_ref()else{return Ok(0)};
  if let Some(stage)=admission.projection_stage(&self.projection)?{return Ok(admission.projection_stage_quote(&self.projection,stage)?.1)}
  if admission.projection_result()==Some(false){return Ok(1)}
  if admission.phase()=="ready"{return Ok(admission.take_output_work_demand())}
  admission.advance_work_demand()
 }
 fn fail(error:ValueError)->RetainedWorkOutcome{RetainedWorkOutcome{result:Err(error),work:0}}
 fn pending(work:u128)->RetainedWorkOutcome{RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}}
 fn projected(poll:RetainedWorkPoll<RetainedCloneStep,ValueError>)->RetainedWorkOutcome{
  match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>Self::pending(work)}
 }
 fn projected_failure(admission:&mut RetainedCloneSourceAdmission<T,A>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  let mut failure=None;
  let turn=admission.take_projection_failure(&mut failure,effect);
  RetainedWorkOutcome{result:turn.result.and_then(|step|match failure{Some(error)=>Err(error.with_retained_progress(step.progress())),None=>Ok(step)}),work:turn.work}
 }
 fn funded(effect:&RetainedAllocationEffect<'_>,d:Result<RetirementDemand,ValueError>,work:Result<u64,ValueError>)->Result<bool,ValueError>{
  Ok(retained_clone_grant_admits(effect.grant(),d?)&&effect.remaining_work_units()? >= work?)
 }
 /// 🪜️ Drives the actual captured read's projection before publishing the source.
 pub fn step(&mut self,output:&mut Option<RetainedCloneSource<T,A>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  match Self::funded(effect,self.next_demand(),self.next_advance_work_demand()){
   Ok(true)=>{},Ok(false)=>return Self::pending(0),Err(error)=>return Self::fail(error),
  }
  let Some(admission)=self.admission.as_mut()else{return Self::pending(0)};
  let selected=match admission.projection_stage(&self.projection){Ok(value)=>value,Err(error)=>return Self::fail(error)};
  let turn=if let Some(stage)=selected{
   Self::projected(admission.project_staged(&mut self.projection,&mut self.action,stage,effect))
  }else if admission.projection_result()==Some(false){Self::projected_failure(admission,effect)}
  else if admission.phase()=="ready"{admission.take_output(output,effect)}else{admission.advance(effect)};
  if admission.terminal_is_empty(){self.admission=None}
  turn
 }
 pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
  let Some(admission)=self.admission.as_ref()else{return Ok(Default::default())};
  if let Some(frame)=self.projection.as_ref(){
   return match frame.phase()?{
    OriginalProjectionFramePhase::Drive if self.action.is_some()=>Ok(frame.projection_demand()),
    OriginalProjectionFramePhase::Drive|OriginalProjectionFramePhase::TransferProducer=>frame.producer_transfer_demand(),
    OriginalProjectionFramePhase::AcceptAnswer=>admission.projection_answer_demand(frame),
    OriginalProjectionFramePhase::ReturnOwner=>admission.return_projection_owner_demand(frame),
    OriginalProjectionFramePhase::Finish=>Ok(admission.finish_projection_demand()),
   }
  }
  if admission.phase()=="ready"{return Ok(admission.take_output_demand())}
  match admission.projection_result(){
   Some(true)=>return Ok(admission.discard_projection_demand()),
   Some(false)=>return Ok(admission.take_projection_failure_demand()),
   None=>{}
  }
  admission.next_return_demand()
 }
 /// ↩️ Releases any projected answer back to its original source before returning the read or published source.
 pub fn close_step(&mut self,read:&mut Option<A>,output:&mut Option<RetainedCloneSource<T,A>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  match Self::funded(effect,self.close_demand(),self.next_work_demand()){
   Ok(true)=>{},Ok(false)=>return Self::pending(0),Err(error)=>return Self::fail(error),
  }
  let Some(admission)=self.admission.as_mut()else{return Self::pending(0)};
  let turn=if let Some(frame)=self.projection.as_mut(){
   let phase=match frame.phase(){Ok(phase)=>phase,Err(error)=>return Self::fail(error)};
   match phase{
    OriginalProjectionFramePhase::Drive if self.action.is_some()=>Self::projected(admission.project_staged(&mut self.projection,&mut self.action,2,effect)),
    OriginalProjectionFramePhase::Drive|OriginalProjectionFramePhase::TransferProducer=>{
     let turn=frame.transfer_producer(effect);
     RetainedWorkOutcome{result:turn.result.map(|p|RetainedCloneStep::Progress(p.unwrap_or_default())),work:turn.work}
    }
    OriginalProjectionFramePhase::AcceptAnswer=>admission.accept_projection(frame,effect),
    OriginalProjectionFramePhase::ReturnOwner=>admission.return_projection_owner(frame,effect),
    OriginalProjectionFramePhase::Finish=>admission.finish_projection(&mut self.projection,effect),
   }
  }else if admission.phase()=="ready"{admission.take_output(output,effect)}
  else if let Some(success)=admission.projection_result(){
   if success{admission.discard_projection(effect)}else{Self::projected_failure(admission,effect)}
  }else{
   let mut inputs=None;let turn=admission.return_inputs(&mut inputs,effect);
   if let Some((returned,()))=inputs{*read=Some(returned);}
   turn
  };
  if admission.terminal_is_empty(){self.admission=None}
  turn
 }
 pub fn next_work_demand(&self)->Result<u64,ValueError>{
  let Some(admission)=self.admission.as_ref()else{return Ok(0)};
  if let Some(frame)=self.projection.as_ref(){return match frame.phase()?{
   OriginalProjectionFramePhase::Drive if self.action.is_some()=>frame.projection_work_demand(),
   OriginalProjectionFramePhase::AcceptAnswer=>Ok(2),
   _=>Ok(1),
  }}
  if admission.phase()=="ready"{return Ok(admission.take_output_work_demand())}
  if admission.projection_result().is_some(){return Ok(1)}
  admission.return_work_demand()
 }
 pub fn terminal_is_empty(&self)->bool{self.admission.is_none()&&self.projection.is_none()&&self.action.is_none()}
}
/// 📦️ Stages a bounded-born original admission without moving its backing.
pub struct BoxedOriginalSourceStaging<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>>{
 admission:Option<Box<RetainedCloneSourceAdmission<T,A>>>,
 projection:Option<OriginalProjectionFrame<T,A>>,
 action:Option<OriginalEffectAction<RetainedCloneStep,ValueError>>,
}
impl<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>> Default for BoxedOriginalSourceStaging<T,A>{
 fn default()->Self{Self{admission:None,projection:None,action:None}}
}
impl<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>> BoxedOriginalSourceStaging<T,A>{
 const VACANT:std::mem::ManuallyDrop<Self>=std::mem::ManuallyDrop::new(Self{admission:None,projection:None,action:None});
 unsafe fn seed(target:*mut std::mem::MaybeUninit<Self>,offset:usize,count:usize){
  unsafe{std::ptr::copy_nonoverlapping((&Self::VACANT as *const std::mem::ManuallyDrop<Self>).cast::<std::mem::MaybeUninit<u8>>().add(offset),target.cast::<std::mem::MaybeUninit<u8>>().add(offset),count)}
 }
 /// 🌱️ Supplies bounded, resource-free initialization of the resident staging owner.
 pub fn seed_template()->semio_framework_value_native_owned::native_decoding::NativeSeedTemplate<Self>{unsafe{semio_framework_value_native_owned::native_decoding::NativeSeedTemplate::new("snapshot-read.staging.boxed-original-source",Self::seed)}}
 pub fn is_staged(&self)->bool{self.admission.is_some()}
 /// 🔐️ Borrows the same captured Store issuer throughout source projection and handoff.
 pub fn original_authority(&self)->Option<&A>{self.admission.as_ref().and_then(|admission|admission.original_authority()).or_else(||self.projection.as_ref().and_then(OriginalProjectionFrame::original_authority))}
 /// ♻️ Releases the same staging allocation after every child has returned.
 pub fn release_boxed_into<'r>(slot:&mut Option<Box<Self>>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
  let proof=unsafe{semio_framework_value_native_owned::owned::RetainedCursorRelease::native(Self::terminal_is_empty)};proof.boxed_into(slot,effect,reply)
 }
 /// 📏 Quotes movement of the original boxed admission pointer.
 pub fn begin_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<Box<RetainedCloneSourceAdmission<T,A>>>>(),depth:1,..Default::default()}}
 /// 📥 Admits the actual allocation without moving its resident payload.
 pub fn begin_admission(&mut self,admission:&mut Option<Box<RetainedCloneSourceAdmission<T,A>>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<semio_framework_value::RetainedCloneProgress>>{
  let before=effect.performed_work();let result=(||{if self.is_staged()||admission.is_none()||effect.work_source_turn().is_none(){return Err(pair_fault())}let d=Self::begin_demand();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.admission=admission.take();Ok(Some(pair_progress(d)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 pub fn next_demand(&self)->Result<RetirementDemand,ValueError>{
  let Some(admission)=self.admission.as_ref()else{return Ok(Default::default())};
  if admission.terminal_is_empty(){return Ok(boxed_source_admission_release_demand::<T,A>())}
  if let Some(stage)=admission.projection_stage(&self.projection)?{return Ok(admission.projection_stage_quote(&self.projection,stage)?.0)}
  if admission.projection_result()==Some(false){return Ok(admission.take_projection_failure_demand())}
  if admission.phase()=="ready"{return Ok(admission.take_output_demand())}
  admission.next_demand()
 }
 pub fn next_advance_work_demand(&self)->Result<u64,ValueError>{
  let Some(admission)=self.admission.as_ref()else{return Ok(0)};
  if admission.terminal_is_empty(){return Ok(1)}
  if let Some(stage)=admission.projection_stage(&self.projection)?{return Ok(admission.projection_stage_quote(&self.projection,stage)?.1)}
  if admission.projection_result()==Some(false){return Ok(1)}
  if admission.phase()=="ready"{return Ok(admission.take_output_work_demand())}
  admission.advance_work_demand()
 }
 fn fail(error:ValueError)->RetainedWorkOutcome{RetainedWorkOutcome{result:Err(error),work:0}}
 fn pending(work:u128)->RetainedWorkOutcome{RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}}
 fn projected(poll:RetainedWorkPoll<RetainedCloneStep,ValueError>)->RetainedWorkOutcome{
  match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>Self::pending(work)}
 }
 fn projected_failure(admission:&mut RetainedCloneSourceAdmission<T,A>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  let mut failure=None;
  let turn=admission.take_projection_failure(&mut failure,effect);
  RetainedWorkOutcome{result:turn.result.and_then(|step|match failure{Some(error)=>Err(error.with_retained_progress(step.progress())),None=>Ok(step)}),work:turn.work}
 }
 fn funded(effect:&RetainedAllocationEffect<'_>,d:Result<RetirementDemand,ValueError>,work:Result<u64,ValueError>)->Result<bool,ValueError>{
  Ok(retained_clone_grant_admits(effect.grant(),d?)&&effect.remaining_work_units()? >= work?)
 }
 /// 🪜️ Drives the actual captured read's projection before publishing the source.
 pub fn step(&mut self,output:&mut Option<RetainedCloneSource<T,A>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  match Self::funded(effect,self.next_demand(),self.next_advance_work_demand()){
   Ok(true)=>{},Ok(false)=>return Self::pending(0),Err(error)=>return Self::fail(error),
  }
  if self.admission.as_ref().is_some_and(|admission|admission.terminal_is_empty()){return self.release(effect)}
  let Some(admission)=self.admission.as_mut()else{return Self::pending(0)};
  let selected=match admission.projection_stage(&self.projection){Ok(value)=>value,Err(error)=>return Self::fail(error)};
  let turn=if let Some(stage)=selected{
   Self::projected(admission.project_staged(&mut self.projection,&mut self.action,stage,effect))
  }else if admission.projection_result()==Some(false){Self::projected_failure(admission,effect)}
  else if admission.phase()=="ready"{admission.take_output(output,effect)}else{admission.advance(effect)};
  RetainedWorkOutcome{result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())),work:turn.work}
 }
 pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
  let Some(admission)=self.admission.as_ref()else{return Ok(Default::default())};
  if admission.terminal_is_empty(){return Ok(boxed_source_admission_release_demand::<T,A>())}
  if let Some(frame)=self.projection.as_ref(){
   return match frame.phase()?{
    OriginalProjectionFramePhase::Drive if self.action.is_some()=>Ok(frame.projection_demand()),
    OriginalProjectionFramePhase::Drive|OriginalProjectionFramePhase::TransferProducer=>frame.producer_transfer_demand(),
    OriginalProjectionFramePhase::AcceptAnswer=>admission.projection_answer_demand(frame),
    OriginalProjectionFramePhase::ReturnOwner=>admission.return_projection_owner_demand(frame),
    OriginalProjectionFramePhase::Finish=>Ok(admission.finish_projection_demand()),
   }
  }
  if admission.phase()=="ready"{return Ok(admission.take_output_demand())}
  match admission.projection_result(){
   Some(true)=>return Ok(admission.discard_projection_demand()),
   Some(false)=>return Ok(admission.take_projection_failure_demand()),
   None=>{}
  }
  admission.next_return_demand()
 }
 /// ↩️ Releases any projected answer back to its original source before returning the read or published source.
 pub fn close_step(&mut self,read:&mut Option<A>,output:&mut Option<RetainedCloneSource<T,A>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  match Self::funded(effect,self.close_demand(),self.next_work_demand()){
   Ok(true)=>{},Ok(false)=>return Self::pending(0),Err(error)=>return Self::fail(error),
  }
  if self.admission.as_ref().is_some_and(|admission|admission.terminal_is_empty()){return self.release(effect)}
  let Some(admission)=self.admission.as_mut()else{return Self::pending(0)};
  let turn=if let Some(frame)=self.projection.as_mut(){
   let phase=match frame.phase(){Ok(phase)=>phase,Err(error)=>return Self::fail(error)};
   match phase{
    OriginalProjectionFramePhase::Drive if self.action.is_some()=>Self::projected(admission.project_staged(&mut self.projection,&mut self.action,2,effect)),
    OriginalProjectionFramePhase::Drive|OriginalProjectionFramePhase::TransferProducer=>{
     let turn=frame.transfer_producer(effect);
     RetainedWorkOutcome{result:turn.result.map(|p|RetainedCloneStep::Progress(p.unwrap_or_default())),work:turn.work}
    }
    OriginalProjectionFramePhase::AcceptAnswer=>admission.accept_projection(frame,effect),
    OriginalProjectionFramePhase::ReturnOwner=>admission.return_projection_owner(frame,effect),
    OriginalProjectionFramePhase::Finish=>admission.finish_projection(&mut self.projection,effect),
   }
  }else if admission.phase()=="ready"{admission.take_output(output,effect)}
  else if let Some(success)=admission.projection_result(){
   if success{admission.discard_projection(effect)}else{Self::projected_failure(admission,effect)}
  }else{
   let mut inputs=None;let turn=admission.return_inputs(&mut inputs,effect);
   if let Some((returned,()))=inputs{*read=Some(returned);}
   turn
  };
  RetainedWorkOutcome{result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())),work:turn.work}
 }
 pub fn next_work_demand(&self)->Result<u64,ValueError>{
  let Some(admission)=self.admission.as_ref()else{return Ok(0)};
  if admission.terminal_is_empty(){return Ok(1)}
  if let Some(frame)=self.projection.as_ref(){return match frame.phase()?{
   OriginalProjectionFramePhase::Drive if self.action.is_some()=>frame.projection_work_demand(),
   OriginalProjectionFramePhase::AcceptAnswer=>Ok(2),
   _=>Ok(1),
  }}
  if admission.phase()=="ready"{return Ok(admission.take_output_work_demand())}
  if admission.projection_result().is_some(){return Ok(1)}
  admission.return_work_demand()
 }
 fn release(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  let before=effect.performed_work();let mut result=None;
  let released=(||{let reply=semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut result)?;drop(release_boxed_source_admission_into(&mut self.admission,effect,reply)?);result.ok_or_else(pair_fault)?})();
  RetainedWorkOutcome{result:released,work:effect.performed_work()-before}
 }
 pub fn terminal_is_empty(&self)->bool{self.admission.is_none()&&self.projection.is_none()&&self.action.is_none()}
}
/// 🪑️ Holds boxed staging and its published source at one resident address.
pub struct ResidentOriginalSource<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>>{
 stage:BoxedOriginalSourceStaging<T,A>,source:Option<RetainedCloneSource<T,A>>,
}
impl<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>> ResidentOriginalSource<T,A>{
 const VACANT:std::mem::ManuallyDrop<Self>=std::mem::ManuallyDrop::new(Self{stage:BoxedOriginalSourceStaging{admission:None,projection:None,action:None},source:None});
 unsafe fn seed(target:*mut std::mem::MaybeUninit<Self>,offset:usize,count:usize){unsafe{std::ptr::copy_nonoverlapping((&Self::VACANT as *const std::mem::ManuallyDrop<Self>).cast::<std::mem::MaybeUninit<u8>>().add(offset),target.cast::<std::mem::MaybeUninit<u8>>().add(offset),count)}}
 /// 🌱️ Seeds only vacant fields through bounded native backing.
 pub fn seed_template()->semio_framework_value_native_owned::native_decoding::NativeSeedTemplate<Self>{unsafe{semio_framework_value_native_owned::native_decoding::NativeSeedTemplate::new("snapshot-read.staging.resident-original-source",Self::seed)}}
 /// 📏 Quotes movement of the exact boxed admission pointer.
 pub fn begin_demand()->RetirementDemand{BoxedOriginalSourceStaging::<T,A>::begin_demand()}
 /// 📥 Admits the exact original boxed admission to its resident stage.
 pub fn begin_admission(&mut self,admission:&mut Option<Box<RetainedCloneSourceAdmission<T,A>>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<semio_framework_value::RetainedCloneProgress>>{if !self.terminal_is_empty(){return RetainedWorkOutcome{result:Err(pair_fault()),work:0}}self.stage.begin_admission(admission,effect)}
 pub fn stage_quote(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((self.stage.next_demand()?,self.stage.next_advance_work_demand()?))}
 pub fn stage_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{self.stage.step(&mut self.source,effect)}
 pub fn staging_terminal(&self)->bool{self.stage.terminal_is_empty()}
 pub fn source_terminal(&self)->Option<bool>{self.source.as_ref().map(RetainedCloneSource::terminal_is_empty)}
 /// 👁 Borrows only the source actually published into this resident.
 pub fn source(&self)->Result<semio_framework_value::retained_clone::RetainedCloneRef<'_,T>,ValueError>{if !self.stage.terminal_is_empty(){return Err(pair_fault())}self.source.as_ref().ok_or_else(pair_fault)?.try_borrow()}
 pub fn cancel_quote(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((self.stage.close_demand()?,self.stage.next_work_demand()?))}
 pub fn cancel_step(&mut self,authority:&mut Option<A>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{self.stage.close_step(authority,&mut self.source,effect)}
 pub fn handback_quote(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{if !self.stage.terminal_is_empty(){return Err(pair_fault())}pair_handback_quote(self.source.as_ref().ok_or_else(pair_fault)?,body)}
 /// 📤 Hands back the actual authority under its original invocation and recovery mode.
 pub fn handback_into<'r>(&mut self,authority:&mut Option<A>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,recover:bool)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{if !self.stage.terminal_is_empty(){return Err(pair_fault())}let source=self.source.as_mut().ok_or_else(pair_fault)?;if recover{source.recover_take_authority_into(authority,body,effect,reply)}else{source.take_authority_into(authority,body,effect,reply)}}
 /// 📏 Quotes terminal source header retirement without releasing live authority.
 pub fn clear_source_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<RetainedCloneSource<T,A>>>(),depth:1,..Default::default()}}
 pub fn clear_source(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{let before=effect.performed_work();let result=(||{if self.source.is_none(){return Ok(RetainedCloneStep::Complete(Default::default()))}if !self.stage.terminal_is_empty()||!self.source.as_ref().is_some_and(RetainedCloneSource::terminal_is_empty){return Err(pair_fault())}let d=Self::clear_source_demand();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.source=None;Ok(RetainedCloneStep::Complete(pair_progress(d)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 pub fn terminal_is_empty(&self)->bool{self.stage.terminal_is_empty()&&self.source.is_none()}
 /// ♻️ Releases this same allocation after its real source and staging are empty.
 pub fn release_boxed_into<'r>(slot:&mut Option<Box<Self>>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{let proof=unsafe{semio_framework_value_native_owned::owned::RetainedCursorRelease::native(Self::terminal_is_empty)};proof.boxed_into(slot,effect,reply)}
}
/// 🪢 Authenticates two independently backed original sources across paid handback.
pub struct ResidentOriginalSourcePair{first:usize,second:usize,first_source:(u64,usize,usize,usize),second_source:(u64,usize,usize,usize),issuer:semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity,pending:Option<(semio_framework_value::retained_clone::OriginalEffectInvocationIdentity,u8)>}
impl ResidentOriginalSourcePair{
 /// 📏 Quotes only the bounded source-binding header.
 pub fn receive_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<Self>>(),depth:1,..Default::default()}}
 /// 📥 Binds the exact resident allocations after both sources are published.
 pub fn receive<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>,U:RetireOwned+Sync,B:RetireOwned+Sync+OriginalSourceProjection<U>>(first:&ResidentOriginalSource<T,A>,second:&ResidentOriginalSource<U,B>,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<semio_framework_value::RetainedCloneProgress>>{
  let before=effect.performed_work();let result=(||{if out.is_some(){return Err(pair_fault())}let first_source=first.source()?.reference_identity();let second_source=second.source()?.reference_identity();let issuer=effect.work_source_turn().ok_or_else(pair_fault)?.issuer();let d=Self::receive_demand();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}*out=Some(Self{first:first as *const _ as usize,second:second as *const _ as usize,first_source,second_source,issuer,pending:None});Ok(Some(pair_progress(d)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 fn check<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>,U:RetireOwned+Sync,B:RetireOwned+Sync+OriginalSourceProjection<U>>(&self,first:&ResidentOriginalSource<T,A>,second:&ResidentOriginalSource<U,B>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if self.first!=first as *const _ as usize||self.second!=second as *const _ as usize||effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer)||first.source().is_ok_and(|source|source.reference_identity()!=self.first_source)||second.source().is_ok_and(|source|source.reference_identity()!=self.second_source){return Err(pair_fault())}Ok(())}
 /// 👁 Borrows both exact published sources under their issuing Source.
 pub fn sources<'a,'b,T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>,U:RetireOwned+Sync,B:RetireOwned+Sync+OriginalSourceProjection<U>>(&self,first:&'a ResidentOriginalSource<T,A>,second:&'b ResidentOriginalSource<U,B>,effect:&RetainedAllocationEffect<'_>)->Result<(semio_framework_value::retained_clone::RetainedCloneRef<'a,T>,semio_framework_value::retained_clone::RetainedCloneRef<'b,U>),ValueError>{self.check(first,second,effect)?;if self.pending.is_some(){return Err(pair_fault())}Ok((first.source()?,second.source()?))}
 /// 📤 Hands back the first exact authority through the original reply scope.
 pub fn first_handback_into<'r,T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>,U:RetireOwned+Sync,B:RetireOwned+Sync+OriginalSourceProjection<U>>(&mut self,first:&mut ResidentOriginalSource<T,A>,second:&ResidentOriginalSource<U,B>,out:&mut Option<A>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,recover:bool)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{self.check(first,second,effect)?;let invocation=effect.invocation().ok_or_else(pair_fault)?;let mode=if recover{semio_framework_value::retained_clone::OriginalEffectCallbackMode::Recover}else{semio_framework_value::retained_clone::OriginalEffectCallbackMode::Receive};if invocation.mode()!=mode||recover!=self.pending.is_some(){return Err(pair_fault())}let mut scope=reply.scope(&mut self.pending,(invocation.identity(),1))?;drop(first.handback_into(out,body,effect,scope.borrow()?,recover)?);Ok(scope.forwarded())}
 /// 📤 Hands back the second exact authority through the original reply scope.
 pub fn second_handback_into<'r,T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>,U:RetireOwned+Sync,B:RetireOwned+Sync+OriginalSourceProjection<U>>(&mut self,first:&ResidentOriginalSource<T,A>,second:&mut ResidentOriginalSource<U,B>,out:&mut Option<B>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,recover:bool)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{self.check(first,second,effect)?;let invocation=effect.invocation().ok_or_else(pair_fault)?;let mode=if recover{semio_framework_value::retained_clone::OriginalEffectCallbackMode::Recover}else{semio_framework_value::retained_clone::OriginalEffectCallbackMode::Receive};if invocation.mode()!=mode||recover!=self.pending.is_some(){return Err(pair_fault())}let mut scope=reply.scope(&mut self.pending,(invocation.identity(),2))?;drop(second.handback_into(out,body,effect,scope.borrow()?,recover)?);Ok(scope.forwarded())}
 /// ♻️ Clears only a settled binding after both real source authorities returned.
 pub fn close<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>,U:RetireOwned+Sync,B:RetireOwned+Sync+OriginalSourceProjection<U>>(out:&mut Option<Self>,first:&ResidentOriginalSource<T,A>,second:&ResidentOriginalSource<U,B>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{let before=effect.performed_work();let result=(||{let Some(pair)=out.as_ref()else{return Ok(RetainedCloneStep::Complete(Default::default()))};pair.check(first,second,effect)?;if pair.pending.is_some()||!first.staging_terminal()||!second.staging_terminal()||first.source_terminal()==Some(false)||second.source_terminal()==Some(false){return Err(pair_fault())}let d=Self::receive_demand();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*out=None;Ok(RetainedCloneStep::Complete(pair_progress(d)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}
impl Drop for ResidentOriginalSourcePair{fn drop(&mut self){assert!(std::thread::panicking()||self.pending.is_none(),"resident source pair retains its original reply")}}

impl<T:RetireOwned+Sync> OriginalSourceStaging<T,SnapshotRead<T>>{
 /// 📥 Stages the exact captured Store read after validating its live alias.
 pub fn begin(&mut self,read:SnapshotRead<T>)->Result<(),(ValueError,SnapshotRead<T>)>{
  if self.is_staged(){return Err((ValueError::invariant("snapshot read already staging"),read))}
  self.admission=Some(read.source_admission()?);Ok(())
 }
}
/// 📏 Quotes release of the original boxed admission after its owned state is empty.
pub fn boxed_source_admission_release_demand<T:RetireOwned+Sync,A:RetireOwned+Sync>() -> RetirementDemand {
 RetirementDemand{copy_bytes:std::mem::size_of::<Option<Box<RetainedCloneSourceAdmission<T,A>>>>(),release_bytes:std::mem::size_of::<RetainedCloneSourceAdmission<T,A>>(),depth:1,..Default::default()}
}
/// ♻️ Releases only an actually terminal boxed original admission.
pub fn release_boxed_source_admission_into<'r,T:RetireOwned+Sync,A:RetireOwned+Sync>(slot:&mut Option<Box<RetainedCloneSourceAdmission<T,A>>>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
 let proof=unsafe{semio_framework_value_native_owned::owned::RetainedCursorRelease::native(RetainedCloneSourceAdmission::<T,A>::terminal_is_empty)};
 proof.boxed_into(slot,effect,reply)
}
/// 🪢 Retains two original source admissions until both exact authorities can be handed back.
pub struct OriginalSourcePair<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>,U:RetireOwned+Sync,B:RetireOwned+Sync+OriginalSourceProjection<U>>{
 first:OriginalSourceStaging<T,A>,second:OriginalSourceStaging<U,B>,
 first_source:Option<RetainedCloneSource<T,A>>,second_source:Option<RetainedCloneSource<U,B>>,
 issuer:semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity,cancelling:bool,pending:Option<(semio_framework_value::retained_clone::OriginalEffectInvocationIdentity,u8)>,
}
impl<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>,U:RetireOwned+Sync,B:RetireOwned+Sync+OriginalSourceProjection<U>> OriginalSourcePair<T,A,U,B>{
 /// 📏 Quotes fixed pair custody and both input-slot moves.
 pub fn receive_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<RetainedCloneSourceAdmission<T,A>>>()+size_of::<Option<RetainedCloneSourceAdmission<U,B>>>(),depth:1,..Default::default()}}
 /// 📥 Admits both validated original admissions without losing either on denial.
 pub fn receive(first:&mut Option<RetainedCloneSourceAdmission<T,A>>,second:&mut Option<RetainedCloneSourceAdmission<U,B>>,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<semio_framework_value::RetainedCloneProgress>>{
  let before=effect.performed_work();let result=(||{if out.is_some()||first.is_none()||second.is_none(){return Err(pair_fault());}let issuer=effect.work_source_turn().ok_or_else(pair_fault)?.issuer();let d=Self::receive_demand();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None);}
   let a=OriginalSourceStaging{admission:first.take(),projection:None,action:None};let b=OriginalSourceStaging{admission:second.take(),projection:None,action:None};
   *out=Some(Self{first:a,second:b,first_source:None,second_source:None,issuer,cancelling:false,pending:None});Ok(Some(pair_progress(d)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 fn check(&self,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer){return Err(pair_fault());}Ok(())}
 /// ✅ Reports whether both staged admissions have settled.
 pub fn staging_terminal(&self)->bool{self.first.terminal_is_empty()&&self.second.terminal_is_empty()}
 /// 🔎 Reports the exact published source slots and their handback completion.
 pub fn first_source_terminal(&self)->Option<bool>{self.first_source.as_ref().map(RetainedCloneSource::terminal_is_empty)}
 /// 🔎 Reports the second published source slot and its handback completion.
 pub fn second_source_terminal(&self)->Option<bool>{self.second_source.as_ref().map(RetainedCloneSource::terminal_is_empty)}
 /// 📏 Quotes the next selected source publication.
 pub fn stage_quote(&self)->Result<(RetirementDemand,u64),ValueError>{if self.cancelling||self.pending.is_some(){return Err(pair_fault());}if !self.first.terminal_is_empty(){return Ok((self.first.next_demand()?,self.first.next_advance_work_demand()?));}if !self.second.terminal_is_empty(){return Ok((self.second.next_demand()?,self.second.next_advance_work_demand()?));}Ok((RetirementDemand::default(),0))}
 /// 🪜 Publishes the first source and then the second under the original Source issuer.
 pub fn stage_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{if let Err(error)=self.check(effect){return RetainedWorkOutcome{result:Err(error),work:0};}if self.cancelling||self.pending.is_some(){return RetainedWorkOutcome{result:Err(pair_fault()),work:0};}let turn=if !self.first.terminal_is_empty(){self.first.step(&mut self.first_source,effect)}else if !self.second.terminal_is_empty(){self.second.step(&mut self.second_source,effect)}else{return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}};RetainedWorkOutcome{result:turn.result.map(|step|if self.staging_terminal(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())}),work:turn.work}}
 /// 👁 Borrows both issued sources only after their original admissions are settled.
 pub fn sources(&self,effect:&RetainedAllocationEffect<'_>)->Result<(semio_framework_value::retained_clone::RetainedCloneRef<'_,T>,semio_framework_value::retained_clone::RetainedCloneRef<'_,U>),ValueError>{self.check(effect)?;if self.cancelling||self.pending.is_some()||!self.first.terminal_is_empty()||!self.second.terminal_is_empty(){return Err(pair_fault());}Ok((self.first_source.as_ref().ok_or_else(pair_fault)?.try_borrow()?,self.second_source.as_ref().ok_or_else(pair_fault)?.try_borrow()?))}
 /// 📏 Quotes the fixed cancellation transition.
 pub fn begin_cancel_demand(&self)->RetirementDemand{if self.cancelling{RetirementDemand::default()}else{RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()}}}
 /// 🛑 Begins ordered cancellation under the issuing Source.
 pub fn begin_cancel(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<semio_framework_value::RetainedCloneProgress>{let before=effect.performed_work();let result=(||{self.check(effect)?;if self.pending.is_some(){return Err(pair_fault());}semio_framework_value::retained_clone::start_retained_close(&mut self.cancelling,effect).result})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 📏 Quotes return of the next partially staged admission during cancellation.
 pub fn cancel_quote(&self)->Result<(RetirementDemand,u64),ValueError>{if !self.cancelling||self.pending.is_some(){return Err(pair_fault());}if !self.second.terminal_is_empty(){return Ok((self.second.close_demand()?,self.second.next_work_demand()?));}if !self.first.terminal_is_empty(){return Ok((self.first.close_demand()?,self.first.next_work_demand()?));}Ok((RetirementDemand::default(),0))}
 /// ↩ Cancels the second and then first admission, preserving original authority destinations.
 pub fn cancel_step(&mut self,first:&mut Option<A>,second:&mut Option<B>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{if let Err(error)=self.check(effect){return RetainedWorkOutcome{result:Err(error),work:0};}if !self.cancelling||self.pending.is_some(){return RetainedWorkOutcome{result:Err(pair_fault()),work:0};}let turn=if !self.second.terminal_is_empty(){self.second.close_step(second,&mut self.second_source,effect)}else if !self.first.terminal_is_empty(){self.first.close_step(first,&mut self.first_source,effect)}else{return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}};RetainedWorkOutcome{result:turn.result.map(|step|if self.staging_terminal(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())}),work:turn.work}}
 /// 🧾 Quotes the first issued source's exact authority handback.
 pub fn first_handback_quote(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{if !self.first.terminal_is_empty(){return Err(pair_fault());}pair_handback_quote(self.first_source.as_ref().ok_or_else(pair_fault)?,body)}
 /// 📤 Hands back the first exact authority, retaining its original pending reply.
 pub fn first_handback_into<'r>(&mut self,out:&mut Option<A>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,recover:bool)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{self.check(effect)?;if !self.first.terminal_is_empty(){return Err(pair_fault());}let invocation=effect.invocation().ok_or_else(pair_fault)?;let mode=if recover{semio_framework_value::retained_clone::OriginalEffectCallbackMode::Recover}else{semio_framework_value::retained_clone::OriginalEffectCallbackMode::Receive};if invocation.mode()!=mode||recover!=self.pending.is_some(){return Err(pair_fault());}let key=(invocation.identity(),1);let source=self.first_source.as_mut().ok_or_else(pair_fault)?;let mut scope=reply.scope(&mut self.pending,key)?;let done=if recover{source.recover_take_authority_into(out,body,effect,scope.borrow()?)}else{source.take_authority_into(out,body,effect,scope.borrow()?)}?;drop(done);Ok(scope.forwarded())}
 /// 🧾 Quotes the second issued source's exact authority handback.
 pub fn second_handback_quote(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{if !self.second.terminal_is_empty(){return Err(pair_fault());}pair_handback_quote(self.second_source.as_ref().ok_or_else(pair_fault)?,body)}
 /// 📤 Hands back the second exact authority, retaining its original pending reply.
 pub fn second_handback_into<'r>(&mut self,out:&mut Option<B>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,recover:bool)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{self.check(effect)?;if !self.second.terminal_is_empty(){return Err(pair_fault());}let invocation=effect.invocation().ok_or_else(pair_fault)?;let mode=if recover{semio_framework_value::retained_clone::OriginalEffectCallbackMode::Recover}else{semio_framework_value::retained_clone::OriginalEffectCallbackMode::Receive};if invocation.mode()!=mode||recover!=self.pending.is_some(){return Err(pair_fault());}let key=(invocation.identity(),2);let source=self.second_source.as_mut().ok_or_else(pair_fault)?;let mut scope=reply.scope(&mut self.pending,key)?;let done=if recover{source.recover_take_authority_into(out,body,effect,scope.borrow()?)}else{source.take_authority_into(out,body,effect,scope.borrow()?)}?;drop(done);Ok(scope.forwarded())}
 /// 📏 Quotes one already-empty source slot or the completely empty pair.
 pub fn clear_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
 /// ♻ Clears one terminal source slot, then the completely empty pair.
 pub fn clear(out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{let before=effect.performed_work();let result=(||{let Some(pair)=out.as_mut()else{return Ok(RetainedCloneStep::Complete(Default::default()));};pair.check(effect)?;if pair.pending.is_some(){return Err(pair_fault());}if !pair.first.terminal_is_empty()||!pair.second.terminal_is_empty(){return Err(pair_fault());}let second=pair.second_source.as_ref().is_some_and(RetainedCloneSource::terminal_is_empty);let first=pair.first_source.as_ref().is_some_and(RetainedCloneSource::terminal_is_empty);if !second&&!first&&(pair.first_source.is_some()||pair.second_source.is_some()){return Err(pair_fault());}let d=Self::clear_demand();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
  if second{pair.second_source=None;}else if first{pair.first_source=None;}else{*out=None;return Ok(RetainedCloneStep::Complete(pair_progress(d)));}Ok(RetainedCloneStep::Progress(pair_progress(d)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}
fn pair_handback_quote<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>>(source:&RetainedCloneSource<T,A>,body:usize)->Result<(RetirementDemand,u64),ValueError>{let copy=source.next_take_copy_byte_demand()?;Ok((RetirementDemand{copy_bytes:copy,capacity_bytes:source.next_take_capacity_byte_demand(body)?,release_bytes:source.next_take_release_byte_demand()?,depth:source.next_take_depth_demand()?},source.next_take_work_demand(body)?))}
fn pair_progress(d:RetirementDemand)->semio_framework_value::RetainedCloneProgress{semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn pair_fault()->ValueError{ValueError::invariant("dual original source changed its issuer, phase or custody")}
fn admit_child<R:RetireOwned>(slot:&mut Option<R>,effect:&mut RetainedAllocationEffect<'_>)->RetirementStep{let turn=admit_retirement_cursor(slot,effect);match turn.result{Ok(Some((cursor,progress)))=>RetirementStep::ChildProgress(cursor,progress,turn.work),Ok(None)=>RetirementStep::BudgetExhausted,Err(error)=>RetirementStep::Failure(error.into(),turn.work)}}
#[doc(hidden)]
pub struct StagingCursor<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>>{staging:OriginalSourceStaging<T,A>,base:Option<A>,source:Option<RetainedCloneSource<T,A>>}
impl<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>> RetireOwned for OriginalSourceStaging<T,A>{
 type RetirementCursor=StagingCursor<T,A>;
 fn retirement_seed(self)->Self::RetirementCursor{StagingCursor{staging:self,base:None,source:None}}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<StagingCursor<T,A>>())}
 fn controlled_retirement_supported()->bool{true}
}
impl<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>> RetirementCursor for StagingCursor<T,A>{
 fn next_demand(&self,_body:usize)->Result<RetirementDemand,ValueError>{
  if self.staging.is_staged(){return self.staging.close_demand()}
  if let Some(source)=self.source.as_ref(){return retirement_cursor_birth_demand(source)}
  if let Some(base)=self.base.as_ref(){return retirement_cursor_birth_demand(base)}
  Ok(Default::default())
 }
 fn close_into<'r>(&mut self,_body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetirementStep,semio_framework_value::OriginalRetirementFailure>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetirementStep,semio_framework_value::OriginalRetirementFailure>,semio_framework_value::ValueError>{Ok(reply.complete(Ok(self.close_sync(effect))))}
    fn recover_close_into<'r>(&mut self,_body:usize,_:&mut semio_framework_value::RetainedAllocationEffect<'_>,_:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetirementStep,semio_framework_value::OriginalRetirementFailure>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetirementStep,semio_framework_value::OriginalRetirementFailure>,semio_framework_value::ValueError>{Err(semio_framework_value::ValueError::invariant("synchronous close has no unrecorded callback"))}
 fn next_computational_work(&self,_body:usize)->Result<u64,ValueError>{if self.staging.is_staged(){return self.staging.next_work_demand()}Ok(if self.source.is_some()||self.base.is_some(){retirement_cursor_birth_work()}else{0})}
 fn terminal_is_empty(&self)->bool{self.staging.terminal_is_empty()&&self.base.is_none()&&self.source.is_none()}
 fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
 fn next_work_byte_demand(&self)->Result<usize,ValueError>{Ok(self.next_demand(0)?.copy_bytes)}
 fn next_birth_bytes(&self,body:usize)->Option<usize>{self.next_demand(body).ok().map(|demand|demand.capacity_bytes)}
 fn next_close_byte_demand(&self)->Option<usize>{self.next_demand(0).ok().map(|demand|demand.release_bytes)}
 fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(self.next_demand(0)?.depth)}
}
impl<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>> StagingCursor<T,A>{
 fn close_sync(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->RetirementStep{let grant=effect.grant();
  if self.staging.is_staged(){
   let turn=self.staging.close_step(&mut self.base,&mut self.source,effect);
   return match turn.result{Ok(step)=>RetirementStep::Progress(step.progress(),turn.work),Err(error)=>RetirementStep::Failure(error.into(),turn.work)};
  }
  if grant.maximum_items==0||effect.maximum_work_units()==0{return RetirementStep::BudgetExhausted;}
  if self.source.is_some(){return admit_child(&mut self.source,effect);}
  if self.base.is_some(){return admit_child(&mut self.base,effect);}
  RetirementStep::Complete(0)
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
