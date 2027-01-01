//! 📋️ Bounded, paid construction and retirement of the original diagnostic targets.
use semio_framework_replication_retained_field::{field::{Done,Flight,Reply},conclude,retained_mutation_demand_fits,retained_routed};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneClose,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
pub use semio_framework_value_paged_text::paged_text::TextReadView;
use semio_framework_value_paged_text::paged_text::TextReadCursor;
use std::{mem::{size_of,ManuallyDrop},task::Poll};

fn invalid()->ValueError{ValueError::invariant("diagnostic target list custody changed")}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}

#[derive(Clone,Copy,Default)]
struct Utf8Window{remaining:u8,low:u8,high:u8}
impl Utf8Window{
 fn complete(self)->bool{self.remaining==0}
 fn accept(&mut self,byte:u8)->Result<(),ValueError>{
  if self.remaining==u8::MAX{return Err(invalid())}if self.remaining!=0{if byte<self.low||byte>self.high{self.remaining=u8::MAX;return Err(invalid())}self.remaining-=1;self.low=0x80;self.high=0xbf;return Ok(())}
  let (remaining,low,high)=match byte{0..=0x7f=>return Ok(()),0xc2..=0xdf=>(1,0x80,0xbf),0xe0=>(2,0xa0,0xbf),0xe1..=0xec|0xee..=0xef=>(2,0x80,0xbf),0xed=>(2,0x80,0x9f),0xf0=>(3,0x90,0xbf),0xf1..=0xf3=>(3,0x80,0xbf),0xf4=>(3,0x80,0x8f),_=>{self.remaining=u8::MAX;return Err(invalid())}};
  *self=Self{remaining,low,high};Ok(())
 }
}

/// 🔐️ Converts bytes only after every byte and the logical endpoint passed streaming UTF-8 validation.
fn validated_string(bytes:Vec<u8>)->String{unsafe{String::from_utf8_unchecked(bytes)}}

/// 📋️ Owns each target, its partial copy and the original retirement cursor.
pub struct RetainedDiagnosticList{
 expected:usize,joined_bytes:usize,rows:ManuallyDrop<Option<Vec<String>>>,partial:ManuallyDrop<Option<Vec<u8>>>,binding:Option<semio_framework_value_paged_text::paged_text::TextReadIdentity>,cursor:TextReadCursor,utf8:Utf8Window,retirement:RetainedCloneClose,flight:Flight,closing:bool,transferred:bool,
}
impl RetainedDiagnosticList{
 /// 🌱️ Declares the exact number of selected source targets.
 pub fn new(expected:usize)->Self{Self{expected,joined_bytes:0,rows:ManuallyDrop::new(None),partial:ManuallyDrop::new(None),binding:None,cursor:Default::default(),utf8:Default::default(),retirement:Default::default(),flight:Default::default(),closing:false,transferred:false}}
 /// 🔢️ Counts complete targets without traversing them.
 pub fn len(&self)->usize{self.rows.as_ref().map_or(0,Vec::len)}
 /// 📏️ Counts the joined target bytes without traversing the retained list.
 pub fn joined_bytes(&self)->usize{self.joined_bytes}
 /// 👁️ Whether the next turn needs the same borrowed source.
 pub fn needs_source(&self)->bool{!self.closing&&!self.transferred&&self.rows.is_some()&&self.len()<self.expected}
 /// ✅️ Whether the complete list can be transferred.
 pub fn is_done(&self)->bool{!self.closing&&!self.transferred&&self.partial.is_none()&&self.len()==self.expected}
 /// 📐️ Quotes the next allocation, source window or target move.
 pub fn demand(&self,source:Option<TextReadView<'_>>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
  if self.closing||self.transferred||self.is_done(){return Err(invalid())}
  if self.rows.is_none(){return Ok(RetirementDemand{capacity_bytes:self.expected.checked_mul(size_of::<String>()).ok_or_else(invalid)?,..fixed(size_of::<Vec<String>>())})}
  let source=source.ok_or_else(invalid)?;if self.binding.is_some_and(|id|id!=source.identity()){return Err(invalid())}
  if self.partial.is_none(){return Ok(RetirementDemand{capacity_bytes:source.len(),..fixed(size_of::<Vec<u8>>()+size_of::<Option<semio_framework_value_paged_text::paged_text::TextReadIdentity>>()+size_of::<Utf8Window>())})}
  let pending=self.partial.as_ref().ok_or_else(invalid)?;if pending.len()==source.len(){return Ok(fixed(size_of::<String>()+size_of::<Vec<u8>>()+size_of::<usize>()+size_of::<Utf8Window>()))}
  let n=(source.len()-pending.len()).min(body.max(1)).min(1024).min(usize::try_from(max.saturating_sub(1)/3).unwrap_or(usize::MAX));
  Ok(fixed(size_of::<TextReadCursor>()+size_of::<usize>()+size_of::<Utf8Window>()+n))
 }
 /// ⏱️ Quotes the bounded work for a single list turn.
 pub fn work_demand(&self,source:Option<TextReadView<'_>>,body:usize,max:u64)->Result<u64,ValueError>{let d=self.demand(source,body,max)?;let work=if self.partial.is_some()&&source.is_some_and(|s|self.partial.as_ref().is_some_and(|p|p.len()<s.len())){let bytes=d.copy_bytes.saturating_sub(size_of::<TextReadCursor>()+size_of::<usize>()+size_of::<Utf8Window>());if bytes==0{return Ok(0)}1+3*bytes as u64}else{1};Ok(if work<=max{work}else{0})}
 /// ▶️ Advances one admitted original-source turn.
 pub fn advance_into<'r>(&mut self,source:Option<TextReadView<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.advance(source,body,max,effect,reply,false)}
 /// 🔁️ Refuses recovery when no nested source operation was left pending.
 pub fn recover_advance_into<'r>(&mut self,source:Option<TextReadView<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.advance(source,body,max,effect,reply,true)}
 fn advance<'r>(&mut self,source:Option<TextReadView<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let base=effect.performed_work();let grant=effect.grant();let mut work=0u128;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   if recover||!self.flight.idle(){return Err(invalid().into())}let demand=self.demand(source,body,max)?;if !retained_mutation_demand_fits(demand,grant)||self.work_demand(source,body,max)?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
   let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};work=1;
   if self.rows.is_none(){let mut rows=Vec::new();rows.try_reserve_exact(self.expected).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic list allocation refused"))?;progress.retained_capacity_bytes=rows.capacity()*size_of::<String>();*self.rows=Some(rows);}
   else{let source=source.ok_or_else(invalid)?;if self.partial.is_none(){let mut bytes=Vec::new();bytes.try_reserve_exact(source.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic target allocation refused"))?;progress.retained_capacity_bytes=bytes.capacity();*self.partial=Some(bytes);self.binding=Some(source.identity());self.cursor=Default::default();self.utf8=Default::default();}
   else if self.partial.as_ref().ok_or_else(invalid)?.len()==source.len(){if !self.utf8.complete(){return Err(invalid().into())}let joined=self.joined_bytes.checked_add(source.len()).and_then(|n|n.checked_add(if self.len()>0{2}else{0})).ok_or_else(invalid)?;let bytes=self.partial.take().ok_or_else(invalid)?;let text=validated_string(bytes);self.rows.as_mut().ok_or_else(invalid)?.push(text);self.joined_bytes=joined;self.binding=None;self.cursor=Default::default();self.utf8=Default::default();}
   else{let pending=self.partial.as_mut().ok_or_else(invalid)?;let n=demand.copy_bytes-size_of::<TextReadCursor>()-size_of::<usize>()-size_of::<Utf8Window>();let mut buffer=[0u8;1024];match self.cursor.copy_step(source,pending.len(),&mut buffer[..n])?{Poll::Pending=>{progress.copied_bytes-=n;},Poll::Ready(copied)=>{let mut utf8=self.utf8;work+=copied as u128;for byte in &buffer[..copied]{work+=1;if let Err(error)=utf8.accept(*byte){self.utf8=utf8;return Err(error.into())}}pending.extend_from_slice(&buffer[..copied]);work+=copied as u128;self.utf8=utf8;progress.copied_bytes-=n-copied;}}}}
   if !progress.fits(grant){return Err(invalid().with_retained_progress(progress).into())}Ok(if self.is_done(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();if let Ok(step)=&result{if step.progress().retained_capacity_bytes!=0&&effect.actual().is_none(){*effect.actual()=Some(step.progress().retained_capacity_bytes)}}conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 /// 📤️ Quotes transfer of the finished list without copying its strings.
 pub fn take_list_demand()->RetirementDemand{fixed(size_of::<Vec<String>>())}
 /// 📤️ Moves the complete list only after its transfer grant is admitted.
 pub fn take_list(&mut self,grant:RetainedCloneGrant)->Result<Option<(Vec<String>,RetainedCloneProgress)>,ValueError>{if !self.is_done(){return Err(invalid())}let d=Self::take_list_demand();if !retained_mutation_demand_fits(d,grant){return Ok(None)}self.transferred=true;Ok(Some((self.rows.take().unwrap_or_default(),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))}
 /// 📐️ Quotes one completed string move and its released vector spine.
 pub fn take_single_demand(&self)->Result<RetirementDemand,ValueError>{if !self.is_done()||self.expected!=1{return Err(invalid())}let rows=self.rows.as_ref().ok_or_else(invalid)?;Ok(RetirementDemand{release_bytes:rows.capacity().checked_mul(size_of::<String>()).ok_or_else(invalid)?,..fixed(size_of::<Vec<String>>()+size_of::<String>())})}
 /// 📤️ Moves one target and releases its now-empty vector only on a full grant.
 pub fn take_single(&mut self,grant:RetainedCloneGrant)->Result<Option<(String,RetainedCloneProgress)>,ValueError>{let d=self.take_single_demand()?;if !retained_mutation_demand_fits(d,grant){return Ok(None)}let mut rows=self.rows.take().ok_or_else(invalid)?;let text=rows.pop().ok_or_else(invalid)?;drop(rows);self.transferred=true;Ok(Some((text,RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})))}
 /// 🛑️ Starts irreversible paid retirement.
 pub fn begin_close(&mut self){self.closing=true;}
 /// 📐️ Quotes the next partial target or list retirement.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return Err(invalid())}if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<Vec<u8>>(false,&None,body)}if self.partial.is_some(){return self.retirement.next_owner_demands::<Vec<u8>>(true,&None,body)}if self.rows.is_some(){return self.retirement.next_owner_demands::<Vec<String>>(true,&None,body)}Ok(Default::default())}
 /// ⏱️ Quotes the next retirement work.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.close_demand(body)?;if !self.retirement.is_empty(){return self.retirement.next_owner_work::<Vec<u8>>(false,&None,body)}if self.partial.is_some(){return self.retirement.next_owner_work::<Vec<u8>>(true,&None,body)}if self.rows.is_some(){return self.retirement.next_owner_work::<Vec<String>>(true,&None,body)}Ok(0)}
 /// 🧹️ Retires one paid step.
 pub fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(None,body,effect,reply,false)}
 /// 🔁️ Recovers an interrupted retirement step.
 pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(None,body,effect,reply,true)}
 /// 🪪️ Retires through the original controller when the selected child requires it.
 pub fn close_original_into<'r>(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(Some(original),body,effect,reply,false)}
 /// 🔁️ Recovers the original-controller retirement route.
 pub fn recover_close_original_into<'r>(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(Some(original),body,effect,reply,true)}
 fn close<'r>(&mut self,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{let base=effect.performed_work();let grant=effect.grant();let mut work=0u128;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{if !self.closing{return Err(invalid().into())}if !recover{let d=self.close_demand(body)?;if !retained_mutation_demand_fits(d,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}if self.requires_original_birth(){return Err(invalid().into())}if self.requires_original_control()&&original.is_none(){return Err(invalid().into())}if self.retirement.is_empty(){if self.partial.is_some(){let turn=self.retirement.begin_granted(&mut self.partial,effect);work+=turn.work;if let Some(step)=turn.result?{return Ok(RetainedCloneStep::Progress(step.progress()))}}if self.rows.is_some(){let turn=self.retirement.begin_granted(&mut self.rows,effect);work+=turn.work;if let Some(step)=turn.result?{return Ok(RetainedCloneStep::Progress(step.progress()))}}return Ok(RetainedCloneStep::Complete(Default::default()))}}
 let route=if recover{self.flight.route().ok_or_else(invalid)?}else if self.requires_original_control(){2}else{1};let loan=if route==2{original.as_deref_mut()}else{None};
 let step=retained_routed!(self.flight,effect,recover,route,body,0,loan,work,|r|match route{1=>self.retirement.step_into(body,effect,r),2=>self.retirement.step_original_into(original.as_deref_mut().ok_or_else(invalid)?,body,effect,r),_=>Err(invalid())},match route{1=>self.retirement.recover_step_into(body,effect,r),2=>self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(invalid)?,body,effect,r),_=>Err(invalid())})?;Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())})})();conclude(effect,base,result,work,|step|step.progress(),reply)}
 /// 🫙️ Reports that no allocation or pending operation remains.
 pub fn terminal_is_empty(&self)->bool{self.rows.is_none()&&self.partial.is_none()&&self.retirement.is_empty()&&self.flight.idle()}
 /// 👶️ Reports whether retirement requires the original controller's birth.
 pub fn requires_original_birth(&self)->bool{self.retirement.requires_original_birth()}
 /// 🪪️ Reports whether retirement requires the original controller.
 pub fn requires_original_control(&self)->bool{self.flight.loaned().unwrap_or_else(||self.retirement.requires_original_control())}
 /// 👶️ Continues the original retirement birth.
 pub fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{self.retirement.step_original_birth(original,grant)}
}
impl Drop for RetainedDiagnosticList{fn drop(&mut self){let empty=self.terminal_is_empty();assert!(std::thread::panicking()||empty,"diagnostic target list requires paid retirement");if empty{unsafe{ManuallyDrop::drop(&mut self.rows);ManuallyDrop::drop(&mut self.partial);}}}}

#[cfg(test)]
mod tests{
 use super::Utf8Window;
 #[test]
 fn streamed_utf8_matches_the_standard_validator_across_windows(){
  let cases:&[&[u8]]=&[b"",b"ascii", "ié🧱".as_bytes(),&[0xc0,0x80],&[0xed,0xa0,0x80],&[0xf4,0x90,0x80,0x80],&[0x80],&[0xf0,0x9f,0xa7],&[0xe0,0xa0,0x80]];
  for bytes in cases{for width in 1..=4{let mut state=Utf8Window::default();let mut valid=true;for window in bytes.chunks(width){for byte in window{if state.accept(*byte).is_err(){valid=false;break}}if !valid{break}}assert_eq!(valid&&state.complete(),std::str::from_utf8(bytes).is_ok(),"{bytes:?}, width {width}");}}
 }
}
