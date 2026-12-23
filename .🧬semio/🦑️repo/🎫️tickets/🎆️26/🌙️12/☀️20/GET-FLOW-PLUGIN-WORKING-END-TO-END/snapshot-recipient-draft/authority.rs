//! 🪶️ Same-instance snapshot recipients preserve actual partial ownership across receiving turns.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use super::{admitted,refusal,refusal_code,release,settle_parked,HostAllocation};
use crate::{sqlite_wire,Fault};
use crate::pure;
use semio_framework_io_control::{IoNativeDirection,IoRunControl};
use semio_framework_value::{ValueError,ValueRefusalKind,ErasedSnapshotRetirement,RetainedCloneGrant,RetainedCloneProgress,retirement::controlled::ControlledRetirement};
use semio_framework_value_native_owned::{native_decoding::NativeDecodeControl, native_decoding::NativeForwardedDecodeControl, native_decoding::allocation::NativeForwardedDecodeReceipt, native_decoding::NativeDecodeRetirementRecipient};
use semio_framework_value::native_encoding::{NativeEncodeControl,NativeForwardedEncodeControl,allocation::NativeForwardedEncodeReceipt,NativeEncodeRetirementRecipient,NativeAllocationRequest};
use std::{cell::{RefCell,Cell},mem::size_of,rc::Rc};
use semio_framework_value::{RetainedWorkPoll};
use semio_framework_value_native_owned::native_decoding::NativeAllocationAuthority;
use semio_framework_job::OriginalRetirementPump;
use semio_framework_job_receiving::{OriginalJobConstructionDriver,OriginalJobConstructionRecipient,OriginalJobWorkDriver,OriginalJobWorkRecipient};
use semio_framework_value_native_owned::native_decoding::{OriginalConstructionAuthority,OriginalWorkAuthority};

/// ⛽️ The work one component operation may perform: the sum of the items, copy bytes and capacity bytes its original grant still allows after the operation frame.
fn work_ceiling(grant:RetainedCloneGrant)->u64{[grant.maximum_items,grant.maximum_copy_bytes,grant.maximum_capacity_bytes].into_iter().fold(0,|total,part|total.saturating_add(u64::try_from(part).unwrap_or(u64::MAX)))}
/// 🪪️ Lends one native direction the Work and construction its child grant funds, for exactly one operation; both authorities end before the control detaches.
macro_rules! lent{
 ($control:expr,$grant:expr,$spent:expr,$operation:expr)=>{{
  let fuel=work_ceiling($grant);let mut ready=||true;let mut received=RetainedCloneProgress::default();
  let mut recipient=OriginalJobConstructionRecipient::new($grant,Default::default(),$spent,&mut received);
  OriginalConstructionAuthority::new(OriginalJobConstructionDriver).with_loan(&mut recipient,|construction|OriginalWorkAuthority::new(OriginalJobWorkDriver).with_loan(&mut OriginalJobWorkRecipient::new(&fuel,&mut ready),|work|$control.with_work_recipient(work,|control|control.with_construction_recipient(construction,$operation))))??
 }};
}
#[derive(semio_framework_value::RetireOwned)]
pub enum SnapshotOutput{File(sqlite_wire::SnapshotFileResult),Payload(sqlite_wire::SnapshotPayloadResult),Fault(Fault)}
/// 📤️ Keeps the exact returned wire owner until all canonical fields have original reservations.
pub trait SnapshotReturn:Sized{
 fn retain(self)->SnapshotOutput;
 fn borrow(owner:&SnapshotOutput)->Option<&Self>;
 fn take(owner:SnapshotOutput)->Option<Self>;
 fn pending(owner:sqlite_wire::SnapshotRetirement)->Self;
 fn reserve(&self,component:bool,cursor:&mut u8)->Result<(),ValueError>;
}
fn reserve_bytes(bytes:usize)->Result<(),ValueError>{if bytes==0{Ok(())}else{admitted(pure::operation_reserve_return(pure::OperationReturnAllocation::Bytes,bytes as u64))}}
fn reserve_fields(first_kind:pure::OperationReturnAllocation,first:usize,second:usize,cursor:&mut u8)->Result<(),ValueError>{if *cursor==0{if first!=0{admitted(pure::operation_reserve_return(first_kind,first as u64))?;}*cursor=1;}if *cursor==1{reserve_bytes(second)?;*cursor=2;}Ok(())}
fn reserve_rejection(value:&sqlite_wire::SnapshotRejection,cursor:&mut u8)->Result<(),ValueError>{reserve_fields(pure::OperationReturnAllocation::StringBytes,value.message.len(),value.diagnostics.len(),cursor)}
impl SnapshotReturn for sqlite_wire::SnapshotFileResult{
 fn retain(self)->SnapshotOutput{SnapshotOutput::File(self)}
 fn borrow(owner:&SnapshotOutput)->Option<&Self>{if let SnapshotOutput::File(value)=owner{Some(value)}else{None}}
 fn take(owner:SnapshotOutput)->Option<Self>{if let SnapshotOutput::File(value)=owner{Some(value)}else{None}}
 fn pending(owner:sqlite_wire::SnapshotRetirement)->Self{Self::Pending(owner)}
 fn reserve(&self,component:bool,cursor:&mut u8)->Result<(),ValueError>{if !component{return Ok(())}match self{Self::Done(value)=>reserve_fields(pure::OperationReturnAllocation::Bytes,value.bytes.len(),value.diagnostics.len(),cursor),Self::Rejected(value)=>reserve_rejection(value,cursor),Self::Pending(_)=>Ok(())}}
}
impl SnapshotReturn for sqlite_wire::SnapshotPayloadResult{
 fn retain(self)->SnapshotOutput{SnapshotOutput::Payload(self)}
 fn borrow(owner:&SnapshotOutput)->Option<&Self>{if let SnapshotOutput::Payload(value)=owner{Some(value)}else{None}}
 fn take(owner:SnapshotOutput)->Option<Self>{if let SnapshotOutput::Payload(value)=owner{Some(value)}else{None}}
 fn pending(owner:sqlite_wire::SnapshotRetirement)->Self{Self::Pending(owner)}
 fn reserve(&self,component:bool,cursor:&mut u8)->Result<(),ValueError>{if !component{return Ok(())}match self{Self::Done(value)=>reserve_fields(pure::OperationReturnAllocation::Bytes,value.bytes.len(),value.diagnostics.len(),cursor),Self::Rejected(value)=>reserve_rejection(value,cursor),Self::Pending(_)=>Ok(())}}
}
enum NativeReceipt{Decode(NativeForwardedDecodeReceipt),Encode(NativeForwardedEncodeReceipt)}
struct SnapshotOperation{ticket:u64,maximum:usize,owned:usize,body:usize,grant:RetainedCloneGrant,progress:RetainedCloneProgress,decoding:bool,return_cursor:u8,refusal:u32,native:Option<NativeReceipt>,decode:NativeDecodeRetirementRecipient,encode:NativeEncodeRetirementRecipient,input:ControlledRetirement<Option<sqlite_wire::SnapshotInputOwner>>,output:ControlledRetirement<Option<SnapshotOutput>>,ledger:Rc<Cell<usize>>,authority:Option<NativeAllocationAuthority<HostAllocation>>}
thread_local!{static SNAPSHOT:RefCell<Option<Box<SnapshotOperation>>>=const{RefCell::new(None)};static NEXT_TICKET:Cell<u64>=const{Cell::new(0)};}
fn demand(owner:&dyn ErasedSnapshotRetirement,body:usize)->Result<sqlite_wire::SnapshotDemands,ValueError>{Ok(sqlite_wire::SnapshotDemands{items:1,copy_bytes:owner.next_copy_byte_demand()?as u64,capacity_bytes:owner.next_capacity_byte_demand(body)?as u64,release_bytes:owner.next_release_byte_demand()?as u64,depth:owner.next_depth_demand()?as u64})}
impl SnapshotOperation{
 fn native_owner(&self)->&dyn ErasedSnapshotRetirement{if self.decoding{&self.decode}else{&self.encode}}
 fn non_native_owner(&self)->&dyn ErasedSnapshotRetirement{if !self.input.terminal_is_empty(){&self.input}else{&self.output}}
 fn status(&self,body:usize)->Result<sqlite_wire::SnapshotRetirement,ValueError>{let native=self.native_owner();let native_pending=!native.terminal_is_empty();let output_pending=!self.non_native_owner().terminal_is_empty();let demands=if native_pending{demand(native,body)?}else if output_pending{demand(self.non_native_owner(),body)?}else{sqlite_wire::SnapshotDemands{items:1,copy_bytes:size_of::<Option<Box<Self>>>()as u64,release_bytes:size_of::<Self>()as u64,depth:1,..Default::default()}};Ok(sqlite_wire::SnapshotRetirement{ticket:self.ticket,owned_bytes:self.owned as u64,refusal:self.refusal,native_pending,output_pending,terminal:false,demands})}
}
impl Drop for SnapshotOperation{fn drop(&mut self){assert!(std::thread::panicking()||(self.decode.terminal_is_empty()&&self.encode.terminal_is_empty()&&self.input.terminal_is_empty()&&self.output.terminal_is_empty()),"snapshot component lost actual retained receiving ownership");}}
/// 👓️ Returns only the actual same-instance ticket and physical next demands.
pub fn snapshot_retirement(body:usize)->Result<sqlite_wire::SnapshotRetirement,ValueError>{SNAPSHOT.with(|slot|slot.borrow().as_ref().map_or(Ok(sqlite_wire::SnapshotRetirement{terminal:true,..Default::default()}),|state|state.status(body)))}
/// 🧾️ Exposes the original immutable production grant and accepted physical receipts separately from close turns.
pub fn snapshot_original_progress(ticket:u64)->Result<(RetainedCloneGrant,RetainedCloneProgress),ValueError>{SNAPSHOT.with(|slot|{let slot=slot.borrow();let state=slot.as_ref().ok_or_else(||refusal(4))?;if state.ticket!=ticket{return Err(refusal(4))}Ok((state.grant,state.progress))})}
fn reservation(owned:&Cell<usize>,maximum:usize,bytes:usize)->Result<(),ValueError>{let previous=owned.get();let next=previous.checked_add(bytes).filter(|next|*next<=maximum).ok_or_else(||refusal(2))?;admitted(pure::operation_allocation(bytes as u64,previous as u64,next as u64,maximum as u64))?;owned.set(next);Ok(())}
/// 🌱️ Holds real native recipient slots and denied output in the component that allocated them.
pub fn with_snapshot_authority<T:SnapshotReturn>(input:&mut Option<sqlite_wire::SnapshotInput>,direction:IoNativeDirection,component:bool,operation:impl FnOnce(&mut sqlite_wire::SnapshotInputOwner,&mut IoRunControl<'_,'_>,&mut semio_framework_io_sqlite_snapshot::SqliteSnapshotControl<'_>)->Result<T,Fault>)->Result<Result<T,Fault>,ValueError>{
 settle_parked();
 let original=input.as_ref().ok_or_else(||refusal(4))?;let grant=original.native.native()?;let limits=original.limits.native().map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot SQL bounds exceed address space"))?;
 if SNAPSHOT.with(|slot|slot.borrow().is_some()){return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"same snapshot instance still owns its original retirement ticket"))}
 let maximum=usize::try_from(pure::operation_begin().map_err(refusal)?).map_err(|_|refusal(2))?.min(grant.maximum_capacity_bytes);
 let frame=size_of::<SnapshotOperation>();
 if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_capacity_bytes<frame{admitted(pure::operation_finish(0))?;return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot component recipient frame exceeds original grant"))}
 let ledger=Rc::new(Cell::new(0usize));reservation(&ledger,maximum,frame)?;
 let ticket=NEXT_TICKET.with(|next|{let ticket=next.get().checked_add(1).ok_or_else(||refusal(4))?;next.set(ticket);Ok::<_,ValueError>(ticket)})?;
 let output=ControlledRetirement::new(None::<SnapshotOutput>).map_err(|(error,_)|error)?;
 let input_owner=ControlledRetirement::new(None::<sqlite_wire::SnapshotInputOwner>).map_err(|(error,_)|error)?;
 SNAPSHOT.with(|slot|{let mut state=Box::new(SnapshotOperation{ticket,maximum,owned:frame,body:grant.maximum_copy_bytes,grant,progress:RetainedCloneProgress{copied_items:1,retained_capacity_bytes:frame,..Default::default()},decoding:matches!(direction,IoNativeDirection::Decode),return_cursor:0,refusal:0,native:None,decode:NativeDecodeRetirementRecipient::new(),encode:NativeEncodeRetirementRecipient::new(),input:input_owner,output,ledger:ledger.clone(),authority:Some(NativeAllocationAuthority::new(HostAllocation::reserving(Default::default(),ledger.clone(),maximum)))});*state.input.original_mut().unwrap()=Some(sqlite_wire::SnapshotInputOwner{wire:input.take(),dialect:None,route:None,payload:None,hop:None});*slot.borrow_mut()=Some(state);});
 let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_capacity_bytes:grant.maximum_capacity_bytes-frame,maximum_depth:grant.maximum_depth-1,..grant};

 SNAPSHOT.with(|slot|{
  let mut slot=slot.borrow_mut();let state=slot.as_mut().unwrap();
  let report=|completed:usize,total:usize|pure::operation_progress(completed as u64,total as u64,ledger.get()as u64)==0;
  let mut authority=state.authority.take().ok_or_else(||refusal(4))?;
  let mut sql_authority=NativeAllocationAuthority::new(HostAllocation::reserving(Default::default(),ledger.clone(),maximum));
  let s=&mut **state;let (decode,encode,input,progress,native_slot)=(&mut s.decode,&mut s.encode,&mut s.input,&mut s.progress,&mut s.native);
  let outcome=sql_authority.with_send_loan(&mut (),|sql_loan|authority.with_send_loan(&mut (),|native_loan|->Result<Result<T,Fault>,ValueError>{
   let mut sql_observer=|next:semio_framework_io_sqlite_snapshot::SqliteSnapshotProgress|report(next.completed,next.total);
   let mut sql=semio_framework_io_sqlite_snapshot::SqliteSnapshotControl::new_forwarded(&mut sql_observer,limits,sql_loan);
   match direction{
    IoNativeDirection::Decode=>{let mut observe=|next:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|report(next.completed,next.total);let mut native=NativeDecodeControl::new_forwarded(maximum,&mut observe,native_loan);native.install_retirement_recipient(decode)?;let ceiling=maximum.saturating_sub(frame);let result=native.scoped_maximum(ceiling,|control|{let mut spent=RetainedCloneProgress::default();let result=lent!(control,child,&mut spent,|control|{let mut run=IoRunControl::decoding(control,child);let result=operation(input.original_mut().unwrap().as_mut().unwrap(),&mut run,&mut sql);*progress=progress.checked_add(run.progress())?;Ok::<_,ValueError>(result)});*progress=progress.checked_add(spent)?;result});*native_slot=Some(NativeReceipt::Decode(match native.detach(){Ok(receipt)=>receipt,Err((error,_))=>return Err(error)}));result},
    IoNativeDirection::Encode=>{let mut observe=|next:semio_framework_value::native_encoding::NativeEncodeProgress|report(next.completed,next.total);let mut native=NativeEncodeControl::new_forwarded(maximum,&mut observe,native_loan);native.install_retirement_recipient(encode)?;let ceiling=maximum.saturating_sub(frame);let result=native.scoped_maximum(ceiling,|control|{let mut spent=RetainedCloneProgress::default();let result=lent!(control,child,&mut spent,|control|{let mut run=IoRunControl::encoding(control,child);let result=operation(input.original_mut().unwrap().as_mut().unwrap(),&mut run,&mut sql);*progress=progress.checked_add(run.progress())?;Ok::<_,ValueError>(result)});*progress=progress.checked_add(spent)?;result});*native_slot=Some(NativeReceipt::Encode(match native.detach(){Ok(receipt)=>receipt,Err((error,_))=>return Err(error)}));result},
   }
  }).and_then(|inner|inner)).and_then(|inner|inner);
  state.authority=Some(authority);release(sql_authority);
  let result=outcome;
  state.owned=ledger.get();state.progress.retained_capacity_bytes=state.owned;
  match result{
   Err(error)=>{state.refusal=refusal_code(error.kind);let finished=admitted(pure::operation_finish(state.owned as u64));finished?;Ok(Ok(T::pending(state.status(state.body)?)))},
   Ok(Err(fault))=>{*state.output.original_mut().unwrap()=Some(SnapshotOutput::Fault(fault));admitted(pure::operation_finish(state.owned as u64))?;Ok(Ok(T::pending(state.status(state.body)?)))},
   Ok(Ok(output))=>{*state.output.original_mut().unwrap()=Some(output.retain());let reserved=T::borrow(state.output.original_mut().unwrap().as_ref().unwrap()).unwrap().reserve(component,&mut state.return_cursor);let finished=admitted(pure::operation_finish(state.owned as u64));if reserved.is_err()||finished.is_err(){return Ok(Ok(T::pending(state.status(state.body)?)))}let original=state.output.take_original().flatten().ok_or_else(||refusal(4))?;Ok(Ok(T::take(original).ok_or_else(||refusal(4))?))},
  }
 })
}
/// 📤️ Reattempts the canonical handoff of the original result without reconstructing its backing.
pub fn snapshot_take<T:SnapshotReturn>(ticket:u64,component:bool)->Result<Result<T,Fault>,ValueError>{
 SNAPSHOT.with(|slot|{let mut slot=slot.borrow_mut();let state=slot.as_mut().ok_or_else(||refusal(4))?;if state.ticket!=ticket{return Err(refusal(4))}let Some(output)=state.output.original_mut().and_then(|output|output.as_ref())else{admitted(pure::operation_finish(state.owned as u64))?;return Ok(Ok(T::pending(state.status(state.body)?)))};
 if let Some(output)=T::borrow(output){let reserved=output.reserve(component,&mut state.return_cursor);let finished=admitted(pure::operation_finish(state.owned as u64));if reserved.is_err()||finished.is_err(){return Ok(Ok(T::pending(state.status(state.body)?)))}let original=state.output.take_original().flatten().ok_or_else(||refusal(4))?;return Ok(Ok(T::take(original).ok_or_else(||refusal(4))?))}
 admitted(pure::operation_finish(state.owned as u64))?;let original=state.output.take_original().flatten().ok_or_else(||refusal(4))?;match original{SnapshotOutput::Fault(fault)=>Ok(Err(fault)),_=>Err(refusal(4))}
 })
}
/// ♻️ Applies one original grant to actual recipient or returned output, preserving denied custody.
thread_local!{static CLOSE_CLOCK:Cell<u64>=const{Cell::new(0)};}
fn close_clock()->Option<u64>{pure::operation_clock_us(CLOSE_CLOCK.get())}
pub fn snapshot_close(ticket:u64,grant:RetainedCloneGrant,budget:sqlite_wire::SnapshotCloseBudget)->Result<(sqlite_wire::SnapshotRetirement,RetainedCloneProgress,u32),ValueError>{
 SNAPSHOT.with(|slot|{
  let mut slot=slot.borrow_mut();let state=slot.as_mut().ok_or_else(||refusal(4))?;if state.ticket!=ticket{return Err(refusal(4))}let quoted=state.status(grant.maximum_copy_bytes)?;
  let fits=grant.maximum_items>=quoted.demands.items as usize&&grant.maximum_copy_bytes>=quoted.demands.copy_bytes as usize&&grant.maximum_capacity_bytes>=quoted.demands.capacity_bytes as usize&&grant.maximum_release_bytes>=quoted.demands.release_bytes as usize&&grant.maximum_depth>=quoted.demands.depth as usize;
  if !fits{admitted(pure::operation_finish(state.owned as u64))?;return Ok((quoted,Default::default(),0))}
  if !quoted.native_pending&&!quoted.output_pending{let progress=RetainedCloneProgress{copied_items:1,copied_bytes:quoted.demands.copy_bytes as usize,released_bytes:size_of::<SnapshotOperation>(),..Default::default()};let owned=state.owned;admitted(pure::operation_finish(owned as u64))?;if let Some(authority)=state.authority.take(){release(authority);}drop(slot.take());return Ok((sqlite_wire::SnapshotRetirement{ticket,owned_bytes:owned as u64,terminal:true,..Default::default()},progress,0))}
  let ledger=state.ledger.clone();let body=grant.maximum_copy_bytes;
  let Some(receipt)=state.native.take()else{return Err(refusal(4))};let mut receipt=Some(receipt);
  let mut authority=state.authority.take().ok_or_else(||refusal(4))?;
  let s=&mut **state;let (decode,encode,input,output,native_slot)=(&mut s.decode,&mut s.encode,&mut s.input,&mut s.output,&mut s.native);
  CLOSE_CLOCK.set(budget.clock_binding);settle_parked();
  let ran=OriginalRetirementPump::new().turn(budget.fuel,budget.deadline_us,close_clock,grant).and_then(|mut turn|turn.with_effect(|effect|->Result<semio_framework_value::OriginalRetirementPoll,ValueError>{
   authority.with_send_loan(&mut (),|loan|match receipt.take().ok_or_else(||refusal(4))?{
    NativeReceipt::Decode(taken)=>{let mut observe=|next:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|pure::operation_progress(next.completed as u64,next.total as u64,ledger.get()as u64)==0;let mut native=match NativeForwardedDecodeControl::rebind(taken,&mut observe,loan,decode){Ok(native)=>native,Err((error,taken))=>{*native_slot=Some(NativeReceipt::Decode(taken));return Err(error)}};let ceiling=native.maximum_bytes().min(native.owned_bytes().saturating_add(grant.maximum_capacity_bytes));let result=native.scoped_maximum(ceiling,|control|if quoted.native_pending{let birth=control.with_retirement::<_,ValueError>(grant,|original|Ok(original.requires_original_birth().then(||original.close_original_birth_step(grant))))?;Ok(match birth{Some(poll)=>poll,None=>control.close_retirement_recipient(body,effect)})}else{control.charge(quoted.demands.capacity_bytes as usize)?;Ok::<_,ValueError>(if !input.terminal_is_empty(){input.step(body,effect)}else{output.step(body,effect)})});*native_slot=Some(NativeReceipt::Decode(match native.detach(){Ok(receipt)=>receipt,Err((error,_))=>return Err(error)}));result},
    NativeReceipt::Encode(taken)=>{let mut observe=|next:semio_framework_value::native_encoding::NativeEncodeProgress|pure::operation_progress(next.completed as u64,next.total as u64,ledger.get()as u64)==0;let mut native=match NativeForwardedEncodeControl::rebind(taken,&mut observe,loan,encode){Ok(native)=>native,Err((error,taken))=>{*native_slot=Some(NativeReceipt::Encode(taken));return Err(error)}};let ceiling=native.maximum_bytes().min(native.owned_bytes().saturating_add(grant.maximum_capacity_bytes));let result=native.scoped_maximum(ceiling,|control|if quoted.native_pending{Ok(encode_close_poll(control,body,effect))}else{control.charge(quoted.demands.capacity_bytes as usize)?;Ok::<_,ValueError>(if !input.terminal_is_empty(){input.step(body,effect)}else{output.step(body,effect)})});*native_slot=Some(NativeReceipt::Encode(match native.detach(){Ok(receipt)=>receipt,Err((error,_))=>return Err(error)}));result},
   }).and_then(|inner|inner)
  }));
  if let Some(unused)=receipt.take(){state.native=Some(unused);}
  state.authority=Some(authority);
  state.owned=ledger.get();let finished=admitted(pure::operation_finish(state.owned as u64));
  let (progress,mut cause)=match ran{
   Ok(None)=>(Default::default(),0),
   Ok(Some((Ok(RetainedWorkPoll::Pending{..}),_)))=>(Default::default(),0),
   Ok(Some((Ok(RetainedWorkPoll::Complete(outcome)),_)))=>match outcome.result{Ok(step)=>(step.progress(),0),Err(failure)=>{let error=failure.into_value_error();(error.retained_progress(),refusal_code(error.kind))}},
   Ok(Some((Err(error),_)))|Err(error)=>(error.retained_progress(),refusal_code(error.kind)),
  };
  if let Err(error)=finished{if cause==0{cause=refusal_code(error.kind);}}Ok((state.status(state.body)?,progress,cause))
 })
}
/// ♻️ Settles one reply-shaped encoder recipient close as the poll its caller expects.
fn encode_close_poll(native:&mut NativeEncodeControl<'_>,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
 let mut slot=None;
 let recorded=semio_framework_value::retirement::__control::OriginalEffectReply::borrow(&mut slot).and_then(|reply|native.close_retirement_recipient_into(body,effect,reply).map(|_|()));
 let result=match recorded{Ok(())=>slot.take().expect("encoder close records its reply"),Err(error)=>Err(semio_framework_value::OriginalRetirementFailure::from(error))};
 RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result,work:effect.performed_work()})
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
