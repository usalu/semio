//! 🧵️ Bounded, paid construction and retirement of a multi-segment diagnostic message.
//! String construction is unchecked only after each copied byte passes Utf8Check and every segment ends at a scalar boundary.
use super::utf8::Utf8Check;
use semio_framework_replication_retained_field::{field::{Done,Flight,Reply},conclude,retained_mutation_demand_fits,retained_routed};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneClose,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
use semio_framework_value_paged_text::paged_text::{TextReadView,TextReadCursor};
use std::{mem::{size_of,ManuallyDrop},task::Poll};

fn invalid()->ValueError{ValueError::invariant("diagnostic message custody changed")}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}

/// 🧵️ Owns one exact-size message and its incremental source cursor.
pub struct RetainedDiagnosticMessage{
 total:usize,start:usize,partial:ManuallyDrop<Option<Vec<u8>>>,complete:ManuallyDrop<Option<String>>,binding:Option<semio_framework_value_paged_text::paged_text::TextReadIdentity>,cursor:TextReadCursor,utf8:Utf8Check,retirement:RetainedCloneClose,flight:Flight,closing:bool,transferred:bool,failed:bool,segment_done:bool,
}
impl RetainedDiagnosticMessage{
 /// 🌱️ Declares the exact final byte length without allocating.
 pub fn new(total:usize)->Self{Self{total,start:0,partial:ManuallyDrop::new(None),complete:ManuallyDrop::new(None),binding:None,cursor:Default::default(),utf8:Default::default(),retirement:Default::default(),flight:Default::default(),closing:false,transferred:false,failed:false,segment_done:false}}
 /// ✅️ Reports that the current segment was fully validated.
 pub fn segment_done(&self)->bool{!self.closing&&!self.transferred&&!self.failed&&self.segment_done}
 /// 📐️ Quotes allocation, source binding, a bounded copy, or segment completion.
 pub fn demand(&self,source:TextReadView<'_>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
  if self.closing||self.transferred||self.failed||self.segment_done||self.binding.is_some_and(|id|id!=source.identity()){return Err(invalid())}
  if self.start.checked_add(source.len()).is_none_or(|end|end>self.total){return Err(invalid())}
  if self.partial.is_none(){return Ok(RetirementDemand{capacity_bytes:self.total,..fixed(size_of::<Vec<u8>>()+size_of::<Option<semio_framework_value_paged_text::paged_text::TextReadIdentity>>())})}
  if self.binding.is_none(){return Ok(fixed(size_of::<Option<semio_framework_value_paged_text::paged_text::TextReadIdentity>>()+size_of::<TextReadCursor>()+size_of::<Utf8Check>()))}
  let offset=self.partial.as_ref().ok_or_else(invalid)?.len().checked_sub(self.start).ok_or_else(invalid)?;if offset==source.len(){return Ok(fixed(size_of::<bool>()))}if offset>source.len(){return Err(invalid())}
  let n=(source.len()-offset).min(body.max(1)).min(1024).min(usize::try_from(max.saturating_sub(1)/2).unwrap_or(usize::MAX));Ok(fixed(size_of::<TextReadCursor>()+size_of::<Utf8Check>()+size_of::<usize>()+size_of::<bool>()+n))
 }
 /// ⏱️ Quotes the bounded work of one construction turn.
 pub fn work_demand(&self,source:TextReadView<'_>,body:usize,max:u64)->Result<u64,ValueError>{let d=self.demand(source,body,max)?;let copying=self.binding.is_some()&&self.partial.as_ref().is_some_and(|p|p.len().saturating_sub(self.start)<source.len());let work=if copying{let n=d.copy_bytes.saturating_sub(size_of::<TextReadCursor>()+size_of::<Utf8Check>()+size_of::<usize>()+size_of::<bool>()) as u64;if n==0{0}else{1+2*n}}else{1};Ok(if work<=max{work}else{0})}
 /// ▶️ Advances one admitted segment turn.
 pub fn advance_into<'r>(&mut self,source:TextReadView<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.advance(source,body,max,effect,reply,false)}
 /// 🔁️ Refuses recovery when no nested source operation is pending.
 pub fn recover_advance_into<'r>(&mut self,source:TextReadView<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.advance(source,body,max,effect,reply,true)}
 fn advance<'r>(&mut self,source:TextReadView<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let base=effect.performed_work();let grant=effect.grant();let mut work=0u128;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   if recover||!self.flight.idle(){return Err(invalid().into())}let demand=self.demand(source,body,max)?;if !retained_mutation_demand_fits(demand,grant)||self.work_demand(source,body,max)?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
   let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};work=1;
   if self.partial.is_none(){let mut bytes=Vec::new();bytes.try_reserve_exact(self.total).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic message allocation refused"))?;progress.retained_capacity_bytes=bytes.capacity();*self.partial=Some(bytes);self.binding=Some(source.identity());}
   else if self.binding.is_none(){self.binding=Some(source.identity());self.cursor=Default::default();self.utf8=Default::default();}
   else if self.partial.as_ref().ok_or_else(invalid)?.len()-self.start==source.len(){if !self.utf8.complete(){self.failed=true;return Err(invalid().with_retained_progress(progress).into())}self.segment_done=true;}
   else{let pending=self.partial.as_mut().ok_or_else(invalid)?;let n=demand.copy_bytes-size_of::<TextReadCursor>()-size_of::<Utf8Check>()-size_of::<usize>()-size_of::<bool>();let mut buffer=[0u8;1024];match self.cursor.copy_step(source,pending.len()-self.start,&mut buffer[..n]){Err(error)=>{self.failed=true;progress.copied_bytes-=n;return Err(error.with_retained_progress(progress).into())},Ok(Poll::Pending)=>{progress.copied_bytes-=n;},Ok(Poll::Ready(copied))=>{work+=copied as u128;progress.copied_bytes-=n-copied;for &byte in &buffer[..copied]{work+=1;if !self.utf8.push(byte){self.failed=true;progress.copied_bytes-=copied;return Err(invalid().with_retained_progress(progress).into())}}pending.extend_from_slice(&buffer[..copied]);}}}
   if !progress.fits(grant){return Err(invalid().with_retained_progress(progress).into())}Ok(if self.segment_done(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();if let Ok(step)=&result{if step.progress().retained_capacity_bytes!=0&&effect.actual().is_none(){*effect.actual()=Some(step.progress().retained_capacity_bytes)}}conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 /// 📐️ Quotes release of the completed segment binding.
 pub fn next_segment_demand()->RetirementDemand{fixed(size_of::<usize>()+size_of::<Option<semio_framework_value_paged_text::paged_text::TextReadIdentity>>() + size_of::<bool>())}
 /// ⏭️ Admits another segment after a completed segment.
 pub fn next_segment(&mut self,grant:RetainedCloneGrant)->Result<Option<RetainedCloneProgress>,ValueError>{if !self.segment_done(){return Err(invalid())}let d=Self::next_segment_demand();if !retained_mutation_demand_fits(d,grant){return Ok(None)}self.start=self.partial.as_ref().ok_or_else(invalid)?.len();self.binding=None;self.segment_done=false;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
 /// 📤️ Quotes final transfer of the exact-size validated message.
 pub fn take_demand()->RetirementDemand{fixed(size_of::<String>()+size_of::<Vec<u8>>()+size_of::<bool>())}
 /// 📤️ Moves the completed exact-size message after admission.
 pub fn take(&mut self,grant:RetainedCloneGrant)->Result<Option<(String,RetainedCloneProgress)>,ValueError>{let empty=self.total==0&&self.partial.is_none()&&!self.closing&&!self.transferred&&!self.failed;if !empty&&(!self.segment_done()||self.partial.as_ref().is_none_or(|bytes|bytes.len()!=self.total)){return Err(invalid())}let d=Self::take_demand();if !retained_mutation_demand_fits(d,grant){return Ok(None)}let bytes=if empty{Vec::new()}else{self.partial.take().ok_or_else(invalid)?};self.transferred=true;Ok(Some((unsafe{String::from_utf8_unchecked(bytes)},RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))}
 /// 🛑️ Starts irreversible paid retirement.
 pub fn begin_close(&mut self){self.closing=true;}
 /// 📐️ Quotes the next partial or complete text retirement.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return Err(invalid())}if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<Vec<u8>>(false,&None,body)}if self.partial.is_some(){return self.retirement.next_owner_demands::<Vec<u8>>(true,&None,body)}if self.complete.is_some(){return self.retirement.next_owner_demands::<String>(true,&None,body)}Ok(Default::default())}
 /// ⏱️ Quotes the next retirement work.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.close_demand(body)?;if !self.retirement.is_empty(){return self.retirement.next_owner_work::<Vec<u8>>(false,&None,body)}if self.partial.is_some(){return self.retirement.next_owner_work::<Vec<u8>>(true,&None,body)}if self.complete.is_some(){return self.retirement.next_owner_work::<String>(true,&None,body)}Ok(0)}
 /// 🧹️ Retires one paid step.
 pub fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(None,body,effect,reply,false)}
 /// 🔁️ Recovers an interrupted retirement step.
 pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(None,body,effect,reply,true)}
 /// 🪪️ Retires through the original controller when the selected child requires it.
 pub fn close_original_into<'r>(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(Some(original),body,effect,reply,false)}
 /// 🔁️ Recovers the original-controller retirement route.
 pub fn recover_close_original_into<'r>(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(Some(original),body,effect,reply,true)}
 fn close<'r>(&mut self,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{let base=effect.performed_work();let grant=effect.grant();let mut work=0u128;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{if !self.closing{return Err(invalid().into())}if !recover{let d=self.close_demand(body)?;if !retained_mutation_demand_fits(d,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}if self.requires_original_birth(){return Err(invalid().into())}if self.requires_original_control()&&original.is_none(){return Err(invalid().into())}if self.retirement.is_empty(){if self.partial.is_some(){let turn=self.retirement.begin_granted(&mut self.partial,effect);work+=turn.work;if let Some(step)=turn.result?{return Ok(RetainedCloneStep::Progress(step.progress()))}}if self.complete.is_some(){let turn=self.retirement.begin_granted(&mut self.complete,effect);work+=turn.work;if let Some(step)=turn.result?{return Ok(RetainedCloneStep::Progress(step.progress()))}}return Ok(RetainedCloneStep::Complete(Default::default()))}}
 let route=if recover{self.flight.route().ok_or_else(invalid)?}else if self.requires_original_control(){2}else{1};let loan=if route==2{original.as_deref_mut()}else{None};
 let step=retained_routed!(self.flight,effect,recover,route,body,0,loan,work,|r|match route{1=>self.retirement.step_into(body,effect,r),2=>self.retirement.step_original_into(original.as_deref_mut().ok_or_else(invalid)?,body,effect,r),_=>Err(invalid())},match route{1=>self.retirement.recover_step_into(body,effect,r),2=>self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(invalid)?,body,effect,r),_=>Err(invalid())})?;Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())})})();conclude(effect,base,result,work,|step|step.progress(),reply)}
 /// 🫙️ Reports that no allocation or pending operation remains.
 pub fn terminal_is_empty(&self)->bool{self.complete.is_none()&&self.partial.is_none()&&self.retirement.is_empty()&&self.flight.idle()}
 /// 👶️ Reports whether retirement requires the original controller's birth.
 pub fn requires_original_birth(&self)->bool{self.retirement.requires_original_birth()}
 /// 🪪️ Reports whether retirement requires the original controller.
 pub fn requires_original_control(&self)->bool{self.flight.loaned().unwrap_or_else(||self.retirement.requires_original_control())}
 /// 👶️ Continues the original retirement birth.
 pub fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{self.retirement.step_original_birth(original,grant)}
}
impl Drop for RetainedDiagnosticMessage{fn drop(&mut self){let empty=self.terminal_is_empty();assert!(std::thread::panicking()||empty,"diagnostic message requires paid retirement");if empty{unsafe{ManuallyDrop::drop(&mut self.complete);ManuallyDrop::drop(&mut self.partial);}}}}
