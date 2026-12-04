# Shaped native authorities for the composed preparation law.
from pathlib import Path
native=r"""
pub struct OriginalEffectReply<'a,T,E>{slot:&'a mut Option<Result<T,E>>,as_progress:bool}
pub struct OriginalEffectReplyComplete<'a,T,E>{_p:std::marker::PhantomData<&'a mut Option<Result<T,E>>>}
impl<'a> OriginalEffectReply<'a,RetainedCloneStep,ValueError>{
 pub fn borrow(slot:&'a mut Option<Result<RetainedCloneStep,ValueError>>)->Result<Self,ValueError>{if slot.is_some(){return Err(ValueError::invariant("occupied"))}Ok(Self{slot,as_progress:false})}
 pub fn progress(mut self)->Self{self.as_progress=true;self}
 pub fn complete(self,result:Result<RetainedCloneStep,ValueError>)->OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>{*self.slot=Some(if self.as_progress{result.map(|s|RetainedCloneStep::Progress(s.progress()))}else{result});OriginalEffectReplyComplete{_p:std::marker::PhantomData}}
}
#[derive(Default)]pub struct RetainedCloneClose{value:Option<Box<dyn std::any::Any>>}
impl RetainedCloneClose{
 pub fn is_empty(&self)->bool{self.value.is_none()}pub fn requires_original_birth(&self)->bool{false}pub fn requires_original_control(&self)->bool{false}
 pub fn step_original_birth(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:Grant)->OriginalRetirementPoll{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0})}
 pub fn next_owner_demands<T>(&self,_:bool,_:&Option<()>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:8,depth:1,..Default::default()})}
 pub fn next_owner_work<T>(&self,_:bool,_:&Option<()>,_:usize)->Result<u64,ValueError>{Ok(1)}
 pub fn begin_granted<T:'static>(&mut self,slot:&mut Option<T>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneStep>>{e.performed(1).unwrap();self.value=slot.take().map(|v|Box::new(v) as Box<dyn std::any::Any>);RetainedWorkOutcome{result:Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress{copied_bytes:8,..Default::default()}))),work:1}}
 fn step<'a>(&mut self,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'a,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>,ValueError>{if e.remaining_work_units()?<1||e.grant().maximum_copy_bytes<8{return Ok(r.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}e.performed(1)?;self.value.take();Ok(r.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_bytes:8,..Default::default()}))))}
 pub fn step_into<'a>(&mut self,_:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'a,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>,ValueError>{self.step(e,r)}
 pub fn recover_step_into<'a>(&mut self,b:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'a,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>,ValueError>{self.step_into(b,e,r)}
 pub fn step_original_into<'a>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,b:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'a,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>,ValueError>{self.step_into(b,e,r)}
 pub fn recover_step_original_into<'a>(&mut self,l:&mut OriginalRetirementCloseLoan<'_>,b:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'a,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>,ValueError>{self.step_original_into(l,b,e,r)}
}
"""
def augment(s):
 s=s.replace('pub mod retained_clone {','pub mod retained_clone {use super::*;'+native,1)
 s+="""pub type OriginalRetirementFailure=ValueError;pub struct OriginalRetirementCloseLoan<'a>{_p:std::marker::PhantomData<&'a()>}pub enum RetainedWorkPoll<T>{Complete(RetainedWorkOutcome<T>)}pub type OriginalRetirementPoll=RetainedWorkPoll<RetainedCloneStep>;"""
 return s
