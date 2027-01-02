//! 🧩️ Native job Source lifetime and return-inbox ownership engine.
/// 🏗️ Defines native Source roots inside their original private caller context.
#[macro_export]
macro_rules! define_original_job_native_source{()=>{
use super::*;
use crate::OriginalCallerReturnPlace;
use std::{any::Any,marker::PhantomData,ptr::NonNull,sync::atomic::Ordering};
/// 🧮️
pub const ORIGINAL_NATIVE_SOURCE_CAPACITY:usize=8;
const RETURNS:usize=32;
/// 🧹️
pub trait OriginalNativeRetirement:Send+'static{fn close_on_source(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>;fn close_on_recipient(&mut self,_:OriginalNativeRecipientIdentity,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.close_on_source(cx)}fn terminal_is_empty(&self)->bool;fn close_requires_execution(&self)->bool{false}}
pub(crate) trait ErasedNative:Send{fn value(&mut self)->&mut dyn Any;fn close(&mut self,id:OriginalNativeRecipientIdentity,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>;fn scope(&self)->Option<u64>;fn set_scope(&mut self,serial:u64);fn empty(&self)->bool;fn requires_execution(&self)->bool;}
struct NativeRoot<T>{value:T,scope:Option<u64>,_frame:u8}
impl<T:OriginalNativeRetirement> ErasedNative for NativeRoot<T>{fn value(&mut self)->&mut dyn Any{&mut self.value}fn close(&mut self,id:OriginalNativeRecipientIdentity,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if let Some(serial)=self.scope{OriginalNativeRetirementScope{recipient:id,serial}.validate(id,cx)?}self.value.close_on_recipient(id,cx)}fn scope(&self)->Option<u64>{self.scope}fn set_scope(&mut self,serial:u64){self.scope=Some(serial)}fn empty(&self)->bool{self.value.terminal_is_empty()}fn requires_execution(&self)->bool{self.value.close_requires_execution()}}
pub(crate) struct NativeReturn{source:Option<OriginalCallerSourceLoan>,place:OriginalCallerReturnPlace,slot:usize,generation:u64,recipient_loan:bool}
unsafe impl Send for NativeReturn{}
type NativeSlot=semio_framework_job_return_budget::native_storage::NativeSlot<dyn ErasedNative>;
type ReturnCell=semio_framework_job_return_budget::native_storage::NativeReturnCell<NativeReturn>;
pub(super) type NativeSources=semio_framework_job_return_budget::native_storage::NativeSources<NativeReturn,dyn ErasedNative,ORIGINAL_NATIVE_SOURCE_CAPACITY,RETURNS>;
/// 🪢️
pub struct OriginalNativeLease<T:OriginalNativeRetirement>{roots:NonNull<SourceRoots>,source_identity:usize,binding:crate::OriginalSourceBinding,slot:usize,generation:u64,inbox:usize,inbox_serial:u64,_type:PhantomData<fn()->T>}
/// 🪪️
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OriginalNativeRecipientIdentity{source:usize,binding:crate::OriginalSourceBinding,slot:usize,generation:u64}
impl OriginalNativeRecipientIdentity{pub fn validate_context(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;if !self.binding.matches(cx)||parent.source_identity()?!=self.source{return Err(refused("native borrow changed its original Source").into())}Ok(())}}
/// 🪪️
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OriginalNativeRecipientClosed{recipient:OriginalNativeRecipientIdentity}
impl OriginalNativeRecipientClosed{pub fn proves(&self,recipient:OriginalNativeRecipientIdentity,cx:&StepContext<'_>)->bool{recipient_proves(self.recipient,recipient,cx)}}
/// 🪦️
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OriginalNativeRetiredWitness{recipient:OriginalNativeRecipientIdentity}
impl OriginalNativeRetiredWitness{pub fn proves(&self,recipient:OriginalNativeRecipientIdentity,cx:&StepContext<'_>)->bool{recipient_proves(self.recipient,recipient,cx)}}
fn recipient_proves(owner:OriginalNativeRecipientIdentity,recipient:OriginalNativeRecipientIdentity,cx:&StepContext<'_>)->bool{owner==recipient&&owner.binding.matches(cx)&&cx.original_source_parent().and_then(OriginalCallerSourceParent::source_identity).is_ok_and(|source|source==owner.source)}
unsafe impl<T:OriginalNativeRetirement> Send for OriginalNativeLease<T>{}
/// 🔐️
pub struct OriginalNativeBorrowed<'loan,T:OriginalNativeRetirement>{value:&'loan mut T,identity:OriginalNativeRecipientIdentity,checked:bool}
impl<T:OriginalNativeRetirement> OriginalNativeBorrowed<'_,T>{pub fn recipient_identity(&self)->OriginalNativeRecipientIdentity{self.identity}pub fn validate_context(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if self.checked{return Ok(())}self.identity.validate_context(cx)}pub fn value_mut(&mut self)->&mut T{self.value}pub fn is_checked(&self)->bool{self.checked}pub fn unchecked(mut self)->Self{self.checked=false;self}pub fn checked(mut self,cx:&StepContext<'_>)->Result<Self,OriginalTurnFailure>{self.identity.validate_context(cx)?;self.checked=true;Ok(self)}pub fn reborrow(&mut self)->OriginalNativeBorrowed<'_,T>{OriginalNativeBorrowed{value:&mut *self.value,identity:self.identity,checked:self.checked}}}
/// 🧷️ A real imported retirement scope bound to the exact borrowed native recipient.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OriginalNativeRetirementScope{recipient:OriginalNativeRecipientIdentity,serial:u64}
impl OriginalNativeRetirementScope{
 /// 🔐️ Verifies the actual closing recipient and its still-restored original stock.
 pub fn validate(&self,recipient:OriginalNativeRecipientIdentity,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if !cx.original_retirement_active()||self.recipient!=recipient||cx.original_scope_retirement_recipient()!=Some(recipient)||cx.original_imported_receiving_scope_serial()!=Some(self.serial){return Err(refused("native retirement scope changed its recipient or stock").into())}recipient.validate_context(cx)}
 /// ♻️ Returns unused stock only after the actual same-recipient closed witness.
 pub fn refund(&self,witness:&OriginalNativeRecipientClosed,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.original_retirement_active()||!witness.proves(self.recipient,cx)||cx.original_scope_retirement_recipient()!=Some(self.recipient){return Err(refused("native retirement scope witness changed its recipient").into())}
  if cx.original_imported_receiving_scope_serial()==Some(self.serial){if !cx.refund_original_receiving_scope_for(self.serial,Some(self.recipient))?{return Ok(false)}}else if cx.original_receiving_scope_serial().is_some(){return Err(refused("native retirement scope changed during refund").into())}
  let bytes=std::mem::size_of::<Option<OriginalNativeRecipientIdentity>>();if !cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}cx.clear_scope_retirement_recipient(self.recipient)?;Ok(true)
 }
}
/// 🤝️
pub struct OriginalNativeBorrow<'a,T:OriginalNativeRetirement>{slots:semio_framework_value_retained_clone::retirement::controlled::RetainedOwnerGateGuard<'a,[NativeSlot;ORIGINAL_NATIVE_SOURCE_CAPACITY]>,slot:usize,source:&'a OriginalCallerSourceLoan,_type:PhantomData<fn()->T>}
impl<T:OriginalNativeRetirement> OriginalNativeBorrow<'_,T>{
 pub fn validate_context(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(self.source.validate_retirement_context(cx)?)}
 pub fn value_mut(&mut self)->&mut T{self.slots[self.slot].root.as_mut().expect("borrowed native root remains retained").value().downcast_mut::<T>().expect("sealed native root type")}
}
enum NativePairOther<'a,T:OriginalNativeRetirement>{Borrowed(&'a mut OriginalNativeLease<T>),Slot(&'a mut Option<OriginalNativeLease<T>>)}
impl<T:OriginalNativeRetirement> OriginalNativeLease<T>{
 pub fn recipient_identity(&self)->OriginalNativeRecipientIdentity{OriginalNativeRecipientIdentity{source:self.source_identity,binding:self.binding,slot:self.slot,generation:self.generation}}
 fn parent<'a>(&self,cx:&StepContext<'a>)->Result<&'a OriginalCallerSourceParent,OriginalTurnFailure>{let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;if parent.source_identity()?!=self.source_identity||!self.binding.matches(cx){return Err(refused("native loan requires its genuine admitting Source").into())}Ok(parent)}
 fn root(&self)->&SourceRoots{unsafe{self.roots.as_ref()}}
 fn source(&self)->Result<&OriginalCallerSourceLoan,OriginalTurnFailure>{let cell=&self.root().native.returns[self.inbox];if cell.state.load(Ordering::Acquire)!=2{return Err(refused("native loan has no published recipient").into())}unsafe{(&*cell.record.get()).as_ref().and_then(|record|record.source.as_ref()).ok_or_else(||refused("native loan lost its originating Source alias").into())}}
 /// 🎟️ Reserves the exact native recipient before importing retirement stock.
 pub fn reserve_retirement_recipient(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.original_retirement_active(){return Err(refused("native reservation requires original retirement").into())}self.parent(cx)?;self.source()?.validate_retirement_context(cx)?;let id=self.recipient_identity();
  if cx.original_scope_retirement_recipient()==Some(id){return Ok(true)}if cx.original_scope_retirement_recipient().is_some(){return Err(refused("native retirement scope already reserved").into())}if cx.original_receiving_scope_serial().is_some(){return Ok(false)}
  let roots=self.root();let Ok(slots)=roots.native.slots.try_lock()else{return Ok(false)};let slot=slots.get(self.slot).ok_or_else(||refused("native reservation recipient unavailable"))?;if slot.generation!=self.generation||slot.loans==0||slot.root.is_none(){return Err(refused("native reservation recipient changed").into())}
  let bytes=std::mem::size_of::<Option<OriginalNativeRecipientIdentity>>();if !cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}cx.bind_scope_retirement_recipient(id)?;Ok(true)
 }
 /// ↩️ Abandons only this same reservation before any stock enters the scope.
 pub fn cancel_retirement_reservation(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.parent(cx)?;self.source()?.validate_retirement_context(cx)?;cx.cancel_original_retirement_reservation(self.recipient_identity())}
 /// 🧷️ Binds imported Source stock to this exact live native root and returns its paid certificate.
 pub fn bind_retirement_scope(&mut self,output:&mut Option<OriginalNativeRetirementScope>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !cx.original_retirement_active(){return Err(refused("native scope binding requires original retirement").into())}self.parent(cx)?;self.source()?.validate_retirement_context(cx)?;let id=self.recipient_identity();let serial=cx.original_imported_receiving_scope_serial().ok_or_else(||refused("native scope binding requires imported stock"))?;
  if let Some(scope)=output.as_ref(){scope.validate(id,cx)?;return Ok(true)}if cx.original_scope_retirement_recipient()!=Some(id){return Err(refused("native scope lacks its exact reserved recipient").into())}
  let roots=self.root();let Ok(mut slots)=roots.native.slots.try_lock()else{return Ok(false)};let slot=slots.get_mut(self.slot).ok_or_else(||refused("native scope recipient unavailable"))?;if slot.generation!=self.generation||slot.loans==0{return Err(refused("native scope recipient changed").into())}let root=slot.root.as_mut().ok_or_else(||refused("native scope recipient unavailable"))?;if root.scope().is_some(){return Err(refused("native recipient already has retirement stock").into())}
  let bytes=std::mem::size_of::<Option<OriginalNativeRetirementScope>>()+std::mem::size_of::<Option<u64>>();if !cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}
  let scope=OriginalNativeRetirementScope{recipient:id,serial};root.set_scope(serial);*output=Some(scope);Ok(true)
 }
 /// 🔎️ Borrows only the exact live native recipient under its original Source bank gate.
 pub fn inspect_native(&self,read:impl FnOnce(&T)->RetirementDemand)->Result<Option<RetirementDemand>,ValueError>{
  let roots=self.root();let Ok(mut slots)=roots.native.slots.try_lock()else{return Ok(None)};
  let cell=&roots.native.returns[self.inbox];
  if cell.serial.load(Ordering::Acquire)!=self.inbox_serial||cell.state.load(Ordering::Acquire)!=2{return Err(refused("native observation lost its original return"))}
  let source=unsafe{(&*cell.record.get()).as_ref()}.and_then(|record|record.source.as_ref()).ok_or_else(||refused("native observation lost its original Source"))?;
  if source.source_identity()?!=self.source_identity{return Err(refused("native observation changed its original Source"))}
  let slot=slots.get_mut(self.slot).ok_or_else(||refused("native observation slot unavailable"))?;
  if slot.generation!=self.generation||slot.loans==0{return Err(refused("native observation generation changed"))}
  let native=slot.root.as_mut().and_then(|root|root.value().downcast_mut::<T>()).ok_or_else(||refused("native observation type changed"))?;
  Ok(Some(read(native)))
 }
 /// 🧵️
 pub fn borrow_native<'a>(&'a mut self,cx:&mut StepContext<'_>)->Result<Option<OriginalNativeBorrow<'a,T>>,OriginalTurnFailure>{
  self.parent(cx)?;let source=self.source()?;source.validate_retirement_context(cx)?;cx.validate_native_scope_recipient(self.recipient_identity())?;if cx.should_yield()||!metadata_fits(cx){return Ok(None)}let roots=self.root();let Ok(slots)=roots.native.slots.try_lock()else{return Ok(None)};let slot=&slots[self.slot];if slot.generation!=self.generation||slot.loans==0||slot.root.is_none(){return Err(refused("native stack borrow generation has returned").into())}cx.consume_retained(metadata())?;cx.consume_fuel(1);Ok(Some(OriginalNativeBorrow{slots,slot:self.slot,source,_type:PhantomData}))
 }
 /// 🔎️
 pub fn with_native(&mut self,cx:&mut StepContext<'_>,run:impl FnOnce(&mut T,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
  self.parent(cx)?;self.source()?.validate_retirement_context(cx)?;cx.validate_native_scope_recipient(self.recipient_identity())?;let roots=self.root();let Ok(mut slots)=roots.native.slots.try_lock()else{return Ok(false)};let slot=&mut slots[self.slot];if slot.generation!=self.generation||slot.loans==0{return Err(refused("native loan generation has no live recipient").into())}let native=slot.root.as_mut().and_then(|root|root.value().downcast_mut::<T>()).ok_or_else(||refused("native loan type differs from its original recipient"))?;run(native,cx)?;Ok(true)
 }
 /// 🔐️
 pub fn with_native_borrow(&mut self,cx:&mut StepContext<'_>,run:impl for<'loan> FnOnce(OriginalNativeBorrowed<'loan,T>,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{let identity=self.recipient_identity();self.with_native(cx,|value,cx|run(OriginalNativeBorrowed{value,identity,checked:false},cx))}
 /// 🤝️
 pub fn with_native_pair<U:OriginalNativeRetirement>(&mut self,other:&mut OriginalNativeLease<U>,cx:&mut StepContext<'_>,run:impl FnOnce(&mut T,&mut U,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{self.with_pair(NativePairOther::Borrowed(other),false,cx,|mut a,mut b,_,cx|run(a.value_mut(),b.value_mut(),cx))}
 pub fn with_native_pair_borrow<U:OriginalNativeRetirement>(&mut self,other:&mut OriginalNativeLease<U>,cx:&mut StepContext<'_>,run:impl for<'loan>FnOnce(OriginalNativeBorrowed<'loan,T>,OriginalNativeBorrowed<'loan,U>,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{self.with_pair(NativePairOther::Borrowed(other),false,cx,|a,b,_,cx|run(a,b,cx))}
 /// 📥️ The same locked bank lends its actual unique fault lease slot for final owned handoff.
 pub fn with_native_pair_slot<U:OriginalNativeRetirement>(&mut self,other:&mut Option<OriginalNativeLease<U>>,cx:&mut StepContext<'_>,run:impl for<'loan>FnOnce(OriginalNativeBorrowed<'loan,T>,OriginalNativeBorrowed<'loan,U>,&mut Option<OriginalNativeLease<U>>,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{self.with_pair(NativePairOther::Slot(other),true,cx,|a,b,slot,cx|run(a,b,slot.expect("slot lender retains its actual option"),cx))}
 fn with_pair<U:OriginalNativeRetirement>(&mut self,other:NativePairOther<'_,U>,unique:bool,cx:&mut StepContext<'_>,run:impl for<'loan>FnOnce(OriginalNativeBorrowed<'loan,T>,OriginalNativeBorrowed<'loan,U>,Option<&mut Option<OriginalNativeLease<U>>>,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{self.parent(cx)?;self.source()?.validate_retirement_context(cx)?;if cx.original_scope_retirement_recipient().is_some(){return Err(refused("native pair cannot borrow reserved retirement stock").into())}let lease=match &other{NativePairOther::Borrowed(lease)=>&**lease,NativePairOther::Slot(slot)=>slot.as_ref().ok_or_else(||refused("native pair slot is empty"))?};lease.parent(cx)?;lease.source()?.validate_retirement_context(cx)?;if self.roots!=lease.roots||self.slot==lease.slot{return Err(refused("native pair needs distinct recipients of one Source").into())}let(left_id,right_id)=(self.recipient_identity(),lease.recipient_identity());let(other_slot,other_generation)=(lease.slot,lease.generation);let roots=self.root();let Ok(mut slots)=roots.native.slots.try_lock()else{return Ok(false)};let(left,right)=if self.slot<other_slot{let(before,after)=slots.split_at_mut(other_slot);(&mut before[self.slot],&mut after[0])}else{let(before,after)=slots.split_at_mut(self.slot);(&mut after[0],&mut before[other_slot])};if left.generation!=self.generation||right.generation!=other_generation||left.loans==0||right.loans==0||unique&&(left.loans!=1||right.loans!=1){return Err(refused("native pair generations or unique loan changed").into())}let left=left.root.as_mut().and_then(|root|root.value().downcast_mut::<T>()).ok_or_else(||refused("native pair left type changed"))?;let right=right.root.as_mut().and_then(|root|root.value().downcast_mut::<U>()).ok_or_else(||refused("native pair right type changed"))?;let slot=match other{NativePairOther::Borrowed(_)=>None,NativePairOther::Slot(slot)=>Some(slot)};run(OriginalNativeBorrowed{value:left,identity:left_id,checked:false},OriginalNativeBorrowed{value:right,identity:right_id,checked:false},slot,cx)?;Ok(true)}
 /// 🎟️
 pub fn lend(&self,cx:&mut StepContext<'_>,output:&mut Option<Self>)->Result<bool,OriginalTurnFailure>{
  if output.is_some(){return Err(refused("native loan receiver must be empty").into())}let parent=self.parent(cx)?;self.source()?.validate_retirement_context(cx)?;let roots=self.root();let Ok(mut slots)=roots.native.slots.try_lock()else{return Ok(false)};let slot=&mut slots[self.slot];if slot.generation!=self.generation||slot.root.is_none(){return Err(refused("native loan generation no longer exists").into())}let loans=slot.loans.checked_add(1).ok_or_else(||refused("native recipient loan count exhausted"))?;
  let copies=std::mem::size_of::<usize>()+std::mem::size_of::<bool>()+std::mem::size_of_val(output)+std::mem::size_of::<u8>();let Some(prepared)=prepare_return(parent,roots,self.slot,self.generation,(4,copies,0),cx)?else{return Ok(false)};if !reserve_native_metadata(cx,4,copies,0)?{return Ok(false)}let inbox=prepared.index;slot.loans=loans;unsafe{(&mut*roots.native.returns[inbox].record.get()).as_mut().expect("reserved native return").recipient_loan=true};*output=Some(Self{roots:self.roots,source_identity:self.source_identity,binding:self.binding,slot:self.slot,generation:self.generation,inbox,inbox_serial:roots.native.returns[inbox].serial.load(Ordering::Acquire),_type:PhantomData});roots.native.returns[inbox].state.store(2,Ordering::Release);Ok(true)
 }
 fn capture(&self){let roots=self.root();let cell=&roots.native.returns[self.inbox];assert_eq!(cell.serial.load(Ordering::Acquire),self.inbox_serial,"native return inbox belongs to its exact birth");assert_eq!(cell.state.load(Ordering::Acquire),2,"sealed native token returns once");unsafe{(&mut*cell.record.get()).as_mut().expect("native recipient retains return").place.record_sized_return(cell.state.as_ptr()as usize,std::mem::size_of::<u8>()).expect("native return capture was prepaid before publication")};cell.state.store(3,Ordering::Release);}
 /// 📮️ Consumes the real caller slot; only the prepaid stable bank cell is written by its final Drop.
 pub fn return_slot_step(slot:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let Some(lease)=slot.as_ref()else{return Ok(true)};lease.parent(cx)?;lease.source()?.validate_retirement_context(cx)?;cx.with_original_retirement(|cx|{if !reserve_native_metadata(cx,1,std::mem::size_of_val(slot),0)?{return Ok(false)}drop(slot.take());Ok(true)})}
}
impl<T:OriginalNativeRetirement> Drop for OriginalNativeLease<T>{fn drop(&mut self){self.capture();}}
struct PreparedReturn<'a>{cell:&'a ReturnCell,index:usize}
fn native_extent(parts:&[usize])->Result<usize,OriginalTurnFailure>{parts.iter().try_fold(0usize,|total,value|total.checked_add(*value)).ok_or_else(||refused("native metadata extent overflow").into())}
fn reserve_native_metadata(cx:&mut StepContext<'_>,items:usize,bytes:usize,capacity:usize)->Result<bool,OriginalTurnFailure>{let p=RetainedCloneProgress{copied_items:items,copied_bytes:bytes,retained_capacity_bytes:capacity,..Default::default()};let grant=cx.retained_grant();if (if cx.original_retirement_active(){cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()})||grant.maximum_depth==0||!p.fits(grant)||cx.fuel_remaining()<items as u64{return Ok(false)}cx.retained_progress().checked_add(p)?;cx.consume_retained(p)?;cx.consume_fuel(items as u64);Ok(true)}
fn prepare_return<'a>(parent:&OriginalCallerSourceParent,roots:&'a SourceRoots,slot:usize,generation:u64,following:(usize,usize,usize),cx:&mut StepContext<'_>)->Result<Option<PreparedReturn<'a>>,OriginalTurnFailure>{
 let bytes=std::mem::size_of::<Option<NativeReturn>>()+std::mem::size_of::<u64>()+std::mem::size_of::<u8>();let claim=OriginalCallerReturnPlace::core_wire_sized_claim_reserve(std::mem::size_of::<u8>())?;let mut p=RetainedCloneProgress{copied_items:3+claim.items+1+following.0,copied_bytes:bytes+claim.immediate_copy_bytes+metadata().copied_bytes+following.1,retained_capacity_bytes:following.2,released_bytes:following.2,..Default::default()};let mut work=4+claim.work+following.0 as u64;if cx.should_yield()||cx.is_cancelled()||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant())||cx.fuel_remaining()<work{return Ok(None)}if !cx.admit_original_return_origin()?{return Ok(None)}let Some(index)=roots.native.reserve(||{if !reserve_native_metadata(cx,3,bytes,0)?{return Ok(None)}Ok::<_,OriginalTurnFailure>(Some(NativeReturn{source:None,place:OriginalCallerReturnPlace::empty(),slot,generation,recipient_loan:false}))})?else{return Ok(None)};let prepared=PreparedReturn{cell:&roots.native.returns[index],index};let record=unsafe{(&mut*prepared.cell.record.get()).as_mut().expect("reserved native return")};if !record.place.admit_sized(cx,prepared.cell.state.as_ptr()as usize,std::mem::size_of::<u8>())?{return Ok(None)}if !parent.admit_loan(&mut record.source,cx)?{return Ok(None)}Ok(Some(prepared))
}
fn close_return(parent:&OriginalCallerSourceParent,roots:&SourceRoots,index:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 let cell=&roots.native.returns[index];if cell.state.load(Ordering::Acquire)==0{return Ok(true)}let Ok(mut slots)=roots.native.slots.try_lock()else{return Ok(false)};let state=cell.state.load(Ordering::Acquire);if state==0{return Ok(true)}if !matches!(state,1|3){return Ok(false)}
 let record=unsafe{(&mut*cell.record.get()).as_mut().expect("admitted native return")};
 if record.recipient_loan{let slot=&mut slots[record.slot];if slot.generation!=record.generation||slot.loans==0{return Err(refused("native return generation has no original recipient").into())}if !reserve_native_metadata(cx,2,std::mem::size_of::<usize>()+std::mem::size_of::<bool>(),0)?{return Ok(false)}slot.loans-=1;record.recipient_loan=false;return Ok(false)}
 if !record.place.terminal_is_empty(){record.place.settle_return(cx)?;return Ok(false)}
 if let Some(source)=record.source.as_mut(){source.close_step(parent,cx)?;if source.terminal_is_empty()&&reserve_native_metadata(cx,1,std::mem::size_of::<Option<OriginalCallerSourceLoan>>(),0)?{record.source.take();}return Ok(false)}
 if !reserve_native_metadata(cx,2,std::mem::size_of::<Option<NativeReturn>>()+std::mem::size_of::<u8>(),0)?{return Ok(false)}unsafe{(&mut*cell.record.get()).take();}cell.state.store(0,Ordering::Release);Ok(true)
}
impl OriginalCallerSourceLoan{
 /// 📏️ Quotes the selected original native return or exact unloaned recipient retirement.
 pub fn native_recipient_retirement_demand<T:OriginalNativeRetirement>(&self,id:OriginalNativeRecipientIdentity,quote:impl FnOnce(&T)->Result<RetirementDemand,ValueError>)->Result<Option<(RetirementDemand,bool)>,ValueError>{
  if self.source_identity()?!=id.source{return Err(refused("native retirement quote changed its original Source"))}
  let roots=self.original.as_ref().ok_or_else(||refused("native retirement quote lost its original Source"))?.get();
  let Ok(mut slots)=roots.native.slots.try_lock()else{return Ok(None)};
  if let Some(cell)=roots.native.returns.iter().find(|cell|matches!(cell.state.load(Ordering::Acquire),1|3)){
   let record=unsafe{(&*cell.record.get()).as_ref()}.ok_or_else(||refused("native return quote lost its original record"))?;
   let demand=if record.recipient_loan{RetirementDemand{copy_bytes:std::mem::size_of::<usize>()+std::mem::size_of::<bool>(),depth:1,..Default::default()}}
   else if !record.place.terminal_is_empty(){RetirementDemand{depth:1,..Default::default()}}
   else if let Some(source)=record.source.as_ref(){let mut demand=source.retirement_demands();demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<OriginalCallerSourceLoan>>()).ok_or_else(||refused("native return quote overflow"))?;demand.depth=demand.depth.max(1);demand}
   else{RetirementDemand{copy_bytes:std::mem::size_of::<Option<NativeReturn>>()+std::mem::size_of::<u8>(),depth:1,..Default::default()}};
   return Ok(Some((demand,false)))
  }
  let slot=slots.get_mut(id.slot).ok_or_else(||refused("native retirement quote slot unavailable"))?;
  if slot.closed_generation>=id.generation{return Ok(Some((RetirementDemand{depth:1,..Default::default()},true)))}
  if slot.generation!=id.generation||slot.root.is_none(){return Err(refused("native retirement quote generation changed"))}
  if slot.loans!=0{return Ok(None)}
  let root=slot.root.as_mut().expect("checked original native root");
  if root.empty(){return Ok(Some((RetirementDemand{copy_bytes:std::mem::size_of::<(Option<Box<dyn ErasedNative>>,usize,u64)>(),release_bytes:slot.bytes,depth:1,..Default::default()},true)))}
  let value=root.value().downcast_mut::<T>().ok_or_else(||refused("native retirement quote type changed"))?;
  Ok(Some((quote(value)?,false)))
 }
}
impl OriginalCallerSourceParent{
 fn recipient_roots(&self,id:OriginalNativeRecipientIdentity,cx:&StepContext<'_>)->Result<&SourceRoots,OriginalTurnFailure>{self.validate_borrowed_context(cx)?;id.validate_context(cx)?;Ok(self.original.as_ref().ok_or_else(||refused("native root unavailable"))?.get())}
 /// 🪦️
 pub fn native_recipient_closed(&self,recipient:OriginalNativeRecipientIdentity,cx:&mut StepContext<'_>)->Result<Option<OriginalNativeRecipientClosed>,OriginalTurnFailure>{let roots=self.recipient_roots(recipient,cx)?;let Ok(slots)=roots.native.slots.try_lock()else{return Ok(None)};let closed=slots.get(recipient.slot).is_some_and(|slot|slot.closed_generation>=recipient.generation);if !closed||cx.retirement_should_yield()||!metadata_fits(cx){return Ok(None)}cx.consume_retained(metadata())?;cx.consume_fuel(1);Ok(Some(OriginalNativeRecipientClosed{recipient}))}
 pub fn native_retired_witness(&self,recipient:OriginalNativeRecipientIdentity,cx:&mut StepContext<'_>)->Result<Option<OriginalNativeRetiredWitness>,OriginalTurnFailure>{let roots=self.recipient_roots(recipient,cx)?;if !self.original_loans_are_returned()||roots.native.returns.iter().any(|cell|cell.state.load(Ordering::Acquire)!=0){return Ok(None)}let Ok(slots)=roots.native.slots.try_lock()else{return Ok(None)};if slots[recipient.slot].closed_generation<recipient.generation||cx.retirement_should_yield()||!metadata_fits(cx){return Ok(None)}cx.consume_retained(metadata())?;cx.consume_fuel(1);Ok(Some(OriginalNativeRetiredWitness{recipient}))}
 pub fn native_sources_pending(&self)->bool{self.original.as_ref().is_some_and(|source|source.get().native.pending())}
 /// 🎟️
 pub fn native_close_requires_execution(&self)->Option<bool>{let Some(source)=self.original.as_ref()else{return Some(false)};let native=&source.get().native;if native.returns.iter().any(|cell|matches!(cell.state.load(Ordering::Acquire),1|3)){return Some(false)}let slots=native.slots.try_lock().ok()?;Some(slots.iter().find(|slot|slot.root.is_some()&&slot.loans==0).and_then(|slot|slot.root.as_ref()).is_some_and(|root|!root.empty()&&root.requires_execution()))}
 pub fn admit_native<T:OriginalNativeRetirement>(&self,input:&mut Option<T>,output:&mut Option<OriginalNativeLease<T>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate_borrowed_context(cx)?;if let Some(loan)=output.as_ref(){loan.parent(cx)?;return Ok(true)}if !self.lending_open{return Err(refused("native birth cannot reopen a closing Source").into())}let roots=self.original.as_ref().ok_or_else(||refused("native birth Source has closed"))?.get();let Ok(mut slots)=roots.native.slots.try_lock()else{return Ok(false)};let Some(index)=slots.iter().position(|slot|slot.root.is_none()&&slot.loans==0)else{return Ok(false)};let generation=slots[index].generation.checked_add(1).ok_or_else(||refused("native recipient generation exhausted"))?;let bytes=std::mem::size_of::<NativeRoot<T>>();let copies=native_extent(&[std::mem::size_of_val(input),bytes,std::mem::size_of::<NativeSlot>(),std::mem::size_of::<bool>(),std::mem::size_of_val(output),std::mem::size_of::<u8>()])?;let demand=RetirementDemand{copy_bytes:copies,capacity_bytes:bytes,release_bytes:bytes,depth:1,..Default::default()};if cx.should_yield()||cx.is_cancelled()||cx.retained_grant().maximum_items<6||!semio_framework_value_retained_clone::retained_clone::retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(false)}if input.is_none(){return Err(refused("native birth requires its actual owned input").into())}
  let Some(prepared)=prepare_return(self,roots,index,generation,(6,copies,bytes),cx)?else{return Ok(false)};if cx.should_yield()||cx.is_cancelled()||!metadata_fits(cx)||cx.retained_grant().maximum_capacity_bytes<bytes||cx.retained_grant().maximum_release_bytes<bytes{return Ok(false)}let source_identity=self.source_identity()?;if !reserve_native_metadata(cx,6,copies,bytes)?{return Ok(false)}let inbox=prepared.index;let value=input.take().expect("validated native input");slots[index]=NativeSlot{generation,closed_generation:slots[index].closed_generation,loans:1,bytes,root:Some(Box::new(NativeRoot{value,scope:None,_frame:0}))};unsafe{(&mut*roots.native.returns[inbox].record.get()).as_mut().expect("reserved native return").recipient_loan=true};*output=Some(OriginalNativeLease{roots:NonNull::from(roots),source_identity,binding:crate::OriginalSourceBinding::borrow(cx),slot:index,generation,inbox,inbox_serial:roots.native.returns[inbox].serial.load(Ordering::Acquire),_type:PhantomData});roots.native.returns[inbox].state.store(2,Ordering::Release);Ok(true)
 }
 /// ♻️
 pub fn close_native_step(&self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.close_native_selected(None,cx)}
 fn close_native_selected(&self,target:Option<OriginalNativeRecipientIdentity>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{cx.with_original_retirement(|cx|self.close_native_retiring(target,cx))}
 fn close_native_retiring(&self,target:Option<OriginalNativeRecipientIdentity>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let targeted=target.is_some();let guarded=cx.original_scope_retirement_recipient();if guarded.is_some()&&target.is_some()&&guarded!=target{return Err(refused("native close changed the imported scope recipient").into())}let target=target.or(guarded);
  let roots=if let Some(id)=target{self.recipient_roots(id,cx)?}else{self.validate_borrowed_context(cx)?;self.original.as_ref().ok_or_else(||refused("native close requires its original Source"))?.get()};if let Some(index)=roots.native.returns.iter().position(|cell|matches!(cell.state.load(Ordering::Acquire),1|3)){close_return(self,roots,index,cx)?;return Ok(false)}let Ok(mut slots)=roots.native.slots.try_lock()else{return Ok(false)};let index=if let Some(id)=target{let slot=slots.get(id.slot).ok_or_else(||refused("native root unavailable"))?;if slot.closed_generation>=id.generation{return Ok(targeted)}if slot.generation!=id.generation||slot.root.is_none(){return Err(refused("native root unavailable").into())}if slot.loans!=0{return Ok(false)}Some(id.slot)}else{slots.iter().position(|slot|slot.root.is_some()&&slot.loans==0)};let Some(index)=index else{return Ok(slots.iter().all(|slot|slot.root.is_none())&&roots.native.returns.iter().all(|cell|cell.state.load(Ordering::Acquire)==0))};let slot=&mut slots[index];let root=slot.root.as_mut().expect("selected native root");if guarded.is_some()&&root.scope().is_none(){return Ok(false)}if !root.empty(){let id=OriginalNativeRecipientIdentity{source:self.source_identity()?,binding:crate::OriginalSourceBinding::borrow(cx),slot:index,generation:slot.generation};cx.with_original_retirement(|cx|root.close(id,cx))?;return Ok(false)}let demand=RetirementDemand{copy_bytes:std::mem::size_of::<(Option<Box<dyn ErasedNative>>,usize,u64)>(),release_bytes:slot.bytes,depth:1,..Default::default()};if cx.retirement_should_yield()||cx.retained_grant().maximum_items<3||cx.fuel_remaining()<3||!semio_framework_value_retained_clone::retained_clone::retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:3,copied_bytes:demand.copy_bytes,released_bytes:slot.bytes,..Default::default()})?;cx.consume_fuel(3);drop(slot.root.take());slot.bytes=0;slot.closed_generation=slot.generation;Ok(targeted||slots.iter().all(|slot|slot.root.is_none())&&roots.native.returns.iter().all(|cell|cell.state.load(Ordering::Acquire)==0))
 }
}
impl StepContext<'_>{
 fn validate_native_scope_recipient(&self,id:OriginalNativeRecipientIdentity)->Result<(),OriginalTurnFailure>{if self.original_scope_retirement_recipient().is_some_and(|reserved|reserved!=id){return Err(refused("native operation changed the retirement recipient").into())}Ok(())}
 pub fn original_source_children_are_returned(&self)->Result<bool,ValueError>{let parent=self.original_source_parent()?;parent.validate_borrowed_context(self)?;Ok(parent.original_loans_are_returned())}
 /// 🔎️
 pub fn original_native_recipient_closed(&mut self,recipient:OriginalNativeRecipientIdentity)->Result<Option<OriginalNativeRecipientClosed>,OriginalTurnFailure>{self.original_source_parent()?.native_recipient_closed(recipient,self)}
 pub fn original_native_retired_witness(&mut self,recipient:OriginalNativeRecipientIdentity)->Result<Option<OriginalNativeRetiredWitness>,OriginalTurnFailure>{self.original_source_parent()?.native_retired_witness(recipient,self)}
 pub fn admit_original_native<T:OriginalNativeRetirement>(&mut self,input:&mut Option<T>,output:&mut Option<OriginalNativeLease<T>>)->Result<bool,OriginalTurnFailure>{self.original_source_parent()?.admit_native(input,output,self)}
 /// ↩️ Abandons a paid pre-import reservation even after its native lease returns.
 pub fn cancel_original_retirement_reservation(&mut self,id:OriginalNativeRecipientIdentity)->Result<bool,OriginalTurnFailure>{if !self.original_retirement_active(){return Err(refused("native reservation cancellation requires original retirement").into())}let parent=self.original_source_parent()?;let roots=parent.recipient_roots(id,self)?;if self.original_scope_retirement_recipient()!=Some(id){return Err(refused("native retirement reservation changed").into())}if self.original_receiving_scope_serial().is_some(){return Err(refused("imported retirement stock cannot abandon its recipient").into())}let Ok(slots)=roots.native.slots.try_lock()else{return Ok(false)};let slot=slots.get(id.slot).ok_or_else(||refused("native reservation recipient unavailable"))?;if slot.generation!=id.generation||slot.root.as_ref().is_none_or(|root|root.scope().is_some()){return Err(refused("native reservation recipient changed").into())}let bytes=std::mem::size_of::<Option<OriginalNativeRecipientIdentity>>();if !self.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}self.clear_scope_retirement_recipient(id)?;Ok(true)}
 /// 🎯️ Retires only the exact physical recipient after funded return inbox settlement.
 pub fn close_original_native_recipient_step(&mut self,id:OriginalNativeRecipientIdentity)->Result<bool,OriginalTurnFailure>{self.original_source_parent()?.close_native_selected(Some(id),self)}
 /// 🏛️ Borrows an unloaned native root after every Source child has returned; no new lease is issued.
 pub fn with_original_native_root_step<T:OriginalNativeRetirement>(&mut self,id:OriginalNativeRecipientIdentity,run:impl FnOnce(&mut T,&mut Self)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{self.validate_native_scope_recipient(id)?;let parent=self.original_source_parent()?;let roots=parent.recipient_roots(id,self)?;if !parent.original_loans_are_returned(){return Ok(false)}if roots.native.returns.iter().any(|cell|cell.state.load(Ordering::Acquire)!=0){return Ok(false)}let Ok(mut slots)=roots.native.slots.try_lock()else{return Ok(false)};let slot=slots.get_mut(id.slot).ok_or_else(||refused("native root unavailable"))?;if slot.generation!=id.generation||slot.loans!=0{return Err(refused("native root unavailable").into())}let value=slot.root.as_mut().and_then(|root|root.value().downcast_mut::<T>()).ok_or_else(||refused("native root unavailable"))?;run(value,self)?;Ok(true)}
 pub fn close_original_native_step(&mut self)->Result<bool,OriginalTurnFailure>{self.original_source_parent()?.close_native_step(self)}
}

};}
