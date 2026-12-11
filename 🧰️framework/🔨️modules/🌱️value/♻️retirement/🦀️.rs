//! ♻️ Explicit, incremental typed-owner retirement shared by artifact factories and host codecs.

use crate::ErasedSnapshotRetirement;
use crate::retained_clone::RetainedCloneGrant;
use std::{marker::PhantomData, mem::ManuallyDrop, sync::Arc};

#[path="📦️box/🦀️.rs"]
pub mod original_box;
use original_box::BoxedOwner;

#[path="⚖️result/🦀️.rs"]
mod original_result;
#[doc(hidden)]
pub use original_result::OriginalResult;

#[path="🧾️outcome/🦀️.rs"]
mod retained_outcome;

#[path="🧭️support/🦀️.rs"]
pub mod support;

#[path="🪞️shell/🦀️.rs"]
pub mod shell;
pub use shell::{RetirementShell,ShellCursor};
pub use support::RetirementSupport;

/// 🏠️ Proves a specific synchronous native cursor allocator for this exact original-owner type.
pub struct NativeOriginalRetirementAdmission<O:'static>{admit:fn(&mut Option<O>,&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(Box<dyn RetirementCursor>,crate::RetainedCloneProgress)>>}
impl<O:'static> Copy for NativeOriginalRetirementAdmission<O>{}
impl<O:'static> Clone for NativeOriginalRetirementAdmission<O>{fn clone(&self)->Self{*self}}
impl<O:'static> NativeOriginalRetirementAdmission<O>{
 /// 🔐️ Authenticates a callback-free native allocator whose direct output cannot unwind before publication.
 ///
 /// # Safety
 /// The function must call no user code, never unwind, preserve the initialized input on refusal, and price every native header and real allocator effect on the supplied original sink.
 pub const unsafe fn new(admit:fn(&mut Option<O>,&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(Box<dyn RetirementCursor>,crate::RetainedCloneProgress)>>)->Self{Self{admit}}
 /// 📬️ Deposits the exact native child owner immediately under the caller's original invocation.
 pub fn admit_into<'r>(&self,original:&mut Option<O>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'r,RetirementStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'r,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{
  if effect.invocation().is_none(){return Err(crate::ValueError::invariant("native original admission requires its original invocation"))}let turn=(self.admit)(original,effect);Ok(match turn.result{Ok(Some((owner,progress)))=>reply.complete(Ok(RetirementStep::ChildProgress(owner,progress,turn.work))),Ok(None)=>reply.complete(Ok(RetirementStep::Progress(Default::default(),turn.work))),Err(error)=>reply.complete(Err(error.into()))})
 }
}

/// 🔗️ Binds the native allocator to the genuine unique shared original slot.
pub type NativeSharedRetirementAdmission<T> = NativeOriginalRetirementAdmission<arc_custody::original::SharedOriginal<T>>;
/// 📦️ Binds the native allocator to the genuine unique Box original slot.
pub type NativeBoxedRetirementAdmission<T> = NativeOriginalRetirementAdmission<original_box::BoxOriginal<T>>;

pub trait RetireOwned: Send + 'static {
    /// 🛂️ Borrows the original owner before any retirement move.
    fn retirement_ready(&self)->bool{true}
    type RetirementCursor:RetirementCursor+'static;
    /// 🌱️ Builds only inline state after defining allocation admission; this producer must not allocate, release, call out or unwind.
    fn retirement_seed(self)->Self::RetirementCursor;
    fn retirement_birth_bytes(&self)->Option<usize>{self.retirement_ready().then_some(size_of::<Self::RetirementCursor>())}
    /// ❄️ Quotes the heap bytes released when this owner is dropped cold, without any ladder step; `None` when it needs retirement steps. Plain inline owners release no heap.
    fn retirement_cold_bytes(&self)->Option<usize> where Self:Sized{(!std::mem::needs_drop::<Self>()&&(Self::retirement_element_copy_bytes()!=0||size_of::<Self>()==0)).then_some(0)}
    /// ❄️ Drops a cold owner at once and returns the exact bytes its quote declared; any other owner comes back unchanged.
    fn retirement_cold_release(self)->Result<usize,Self> where Self:Sized{match self.retirement_cold_bytes(){Some(bytes)=>{drop(self);Ok(bytes)},None=>Err(self)}}
    /// 🏡️ Quotes a native cursor that drains this same initialized shared allocation in place.
    fn shared_original_demands(&self)->Result<Option<crate::RetirementDemand>,crate::ValueError> where Self:Sized+Sync{Ok(None)}
    /// 🪙️ Quotes the actual authored in-place shared cursor constructor.
    fn shared_original_work_demand(&self)->Result<Option<u64>,crate::ValueError> where Self:Sized+Sync{Ok(None)}
    /// 🪪️ Supplies only an explicitly verified callback-free native admission; unknown implementations remain absent.
    fn native_shared_original_admission()->Option<NativeSharedRetirementAdmission<Self>> where Self:Sized+Sync{None}
    /// 🏠️ Admits one exact shared original without extracting its complete inline value; refusal retains the original slot.
    fn shared_original_retirement(_original:&mut Option<arc_custody::original::SharedOriginal<Self>>,_effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(Box<dyn RetirementCursor>,crate::retained_clone::RetainedCloneProgress)>> where Self:Sized+Sync{crate::RetainedWorkOutcome{result:Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"owner has no in-place shared original retirement")),work:0}}
    /// 📦️ Quotes field-wise retirement on this exact unique Box allocation when explicitly authored.
    fn boxed_original_demands(&self)->Result<Option<crate::RetirementDemand>,crate::ValueError> where Self:Sized{Ok(None)}
    /// 📦️ Quotes the actual authored in-place unique cursor constructor.
    fn boxed_original_work_demand(&self)->Result<Option<u64>,crate::ValueError> where Self:Sized{Ok(None)}
    /// 🪪️ Supplies only an explicitly verified callback-free native Box admission.
    fn native_boxed_original_admission()->Option<NativeBoxedRetirementAdmission<Self>> where Self:Sized{None}
    /// 🎟️ Transfers unique original allocation custody only after its actual cursor birth is funded.
    fn boxed_original_retirement(_original:&mut Option<original_box::BoxOriginal<Self>>,_effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(Box<dyn RetirementCursor>,crate::retained_clone::RetainedCloneProgress)>> where Self:Sized{crate::RetainedWorkOutcome{result:Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"owner has no in-place original Box retirement")),work:0}}
    /// 🔐️ Whether this owner retires through a controlled cursor whose births and releases are priced up front. Required, never defaulted: an owner that forgot to declare it was refused by every factory that demands controlled retirement, and the refusal only surfaced after a fixture deadline.
    fn controlled_retirement_supported() -> bool;
    /// 🪢️ Composite owners propagate this borrowed type path; authored terminal owners retain their defining capability verdict.
    fn controlled_retirement_supported_in(_path:&RetirementSupport<'_>)->bool where Self:Sized{Self::controlled_retirement_supported()}
    /// 🧮️ Declares an element's complete inline payload work before a collection discards it.
    fn retirement_element_copy_bytes() -> usize { 0 }
    /// ⚡️ Declares that every value of this type is always ready, so collections skip their per-element readiness scan.
    fn retirement_always_ready() -> bool { false }
}



/// 📏️ Source-slot extraction and defining seed initialization count their complete native inline headers once.
pub fn retirement_cursor_birth_demand<T:RetireOwned>(original:&T)->Result<crate::RetirementDemand,crate::ValueError>{
 if !original.retirement_ready()||!T::controlled_retirement_supported(){return Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"original cursor seed is not ready"))}
 let capacity_bytes=std::mem::size_of::<T::RetirementCursor>();if original.retirement_birth_bytes()!=Some(capacity_bytes){return Err(crate::ValueError::literal(crate::ValueRefusalKind::InvariantViolated,"original cursor birth differs from its defining layout"))}
 let copy_bytes=std::mem::size_of::<Option<T>>().checked_add(capacity_bytes).ok_or_else(||crate::ValueError::literal(crate::ValueRefusalKind::OwnershipLimit,"original cursor header transfer overflow"))?;
 Ok(crate::RetirementDemand{copy_bytes,capacity_bytes,depth:1,..Default::default()})
}

pub fn retirement_cursor_birth_work()->u64{4}

pub use crate::retirement_contract::{forward_original_value_reply,record_retirement_work};

/// 🏗️ Admits one exact cursor allocation before consuming its original resident input.
pub fn admit_retirement_cursor<T:RetireOwned>(original:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(Box<dyn RetirementCursor>,crate::RetainedCloneProgress)>>{
 let Some(value)=original.as_ref()else{return crate::RetainedWorkOutcome{result:Ok(None),work:0}};
 let refusal=|kind,message|crate::RetainedWorkOutcome{result:Err(crate::ValueError::literal(kind,message)),work:0};
 let demand=match retirement_cursor_birth_demand(value){Ok(demand)=>demand,Err(error)=>return crate::RetainedWorkOutcome{result:Err(error),work:0}};let layout=std::alloc::Layout::new::<T::RetirementCursor>();
 let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_capacity_bytes<layout.size()||grant.maximum_copy_bytes<demand.copy_bytes||effect.maximum_work_units()==0{return crate::RetainedWorkOutcome{result:Ok(None),work:0}}
 if effect.actual().is_some(){return refusal(crate::ValueRefusalKind::InvariantViolated,"original cursor allocation marker is already occupied")}
 let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return crate::RetainedWorkOutcome{result:Err(error),work}};
 let pointer=if layout.size()==0{std::ptr::NonNull::<T::RetirementCursor>::dangling()}else{
  *effect.actual()=Some(0);let raw=unsafe{std::alloc::alloc(layout)};if !raw.is_null(){*effect.actual()=Some(layout.size())}
  let Some(pointer)=std::ptr::NonNull::new(raw.cast::<T::RetirementCursor>())else{return crate::RetainedWorkOutcome{result:Err(crate::ValueError::literal(crate::ValueRefusalKind::AllocationFailed,"original cursor allocation failed")),work}};pointer
 };
 let value=original.take().expect("admitted original cursor input");let owner=unsafe{pointer.as_ptr().write(value.retirement_seed());Box::from_raw(pointer.as_ptr())};
 crate::RetainedWorkOutcome{result:Ok(Some((owner,crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:layout.size(),..Default::default()}))),work}
}

/// 🦜️ Composes a composite's page-wise element width: its full padded size when it has no drop glue and every component declares its own plain width, otherwise zero so collections retire it element-wise. See [`RetireOwned::retirement_element_copy_bytes`].
pub fn composite_copy_bytes<T>(components: &[usize]) -> usize {
    if std::mem::needs_drop::<T>() || components.contains(&0) { 0 } else { size_of::<T>() }
}

/// ❄️ The most bytes one cold close step may quote: one page, the smallest turn any caller funds. The choice between cold and ladder depends on the owner alone, never on a body or grant, so every quote and its step agree; a larger value retires through its ladder.
pub const COLD_RELEASE_CEILING_BYTES:usize=65_536;

pub enum RetirementStep {
    Pending(u128),
    Progress(crate::retained_clone::RetainedCloneProgress,u128),
    Child(Box<dyn RetirementCursor>),
    ChildProgress(Box<dyn RetirementCursor>,crate::retained_clone::RetainedCloneProgress,u128),
    Bytes(usize),
    ProcessedBytes(usize),
    Advanced,
    Failure(crate::OriginalRetirementFailure,u128),
    Complete(u128),
    BudgetExhausted,
}

impl RetirementStep {
    /// ⏱️ Reads explicit child work or the intrinsic bounded action, never a physical currency.
    pub fn work(&self)->u128{match self{Self::Pending(work)|Self::Progress(_,work)|Self::ChildProgress(_,_,work)|Self::Failure(_,work)|Self::Complete(work)=>*work,Self::BudgetExhausted=>0,Self::Child(_)|Self::Bytes(_)|Self::ProcessedBytes(_)|Self::Advanced=>1}}
}

/// 🧳️ Transfers exclusive retirement custody across threads; shared access belongs to an explicit owner gate.
pub trait RetirementCursor: Send {
    /// 📥️ Records the actual ordinary child reply in its caller-owned slot before return.
    fn close_into<'reply>(&mut self,body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>,_reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,std::any::type_name::<Self>()))}
    /// 🔁️ Recovers only the existing original invocation without replaying a child.
    fn recover_close_into<'reply>(&mut self,body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>,_reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement owner has no borrowed close recovery"))}
    /// 🧵️ Lends the same original controller into the actual child reply producer.
    fn close_original_into<'reply>(&mut self,_original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{if self.requires_original_control(){return Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement owner has no borrowed original close producer"))}self.close_into(body,effect,reply)}
    /// 🪡️ Recovers the original-controller child under its unchanged invocation.
    fn recover_close_original_into<'reply>(&mut self,_original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{if self.requires_original_control(){return Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement owner has no borrowed original close recovery"))}self.recover_close_into(body,effect,reply)}

    /// 👶️ Selects an owned original birth before any ordinary receiving effect opens.
    fn requires_original_birth(&self)->bool{false}
    fn close_original_birth_step(&mut self,_original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,_grant:RetainedCloneGrant)->RetirementStep{RetirementStep::Failure(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement cursor has no selected original birth").into(),0)}
    /// 🪪️ Reports whether the selected child must retain its original decoder loan.
    fn requires_original_control(&self)->bool{false}
    /// 🧷️ Forwards the same original control only when this cursor implements that authority.
    fn close_step_controlled(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,_control:&mut dyn crate::OriginalRetirementControl)->RetirementStep{let _grant=effect.grant();RetirementStep::Failure(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement cursor lacks original controlled closure").into(),0)}
    /// 🧵️ Forwards the same original decoder loan without creating another authority.
    fn close_original_step(&mut self,_original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{let _grant=effect.grant();RetirementStep::Failure(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement cursor lacks original closure").into(),0)}
    /// ⛽️ Quotes the selected original closure action before its effects.
    fn next_computational_work(&self,_body:usize)->Result<u64,crate::ValueError>{Ok(u64::from(!self.terminal_is_empty()))}
    /// 🎟️ Borrows one original next-action quote without recursively re-querying individual currencies.
    fn next_demand(&self, maximum_body_bytes: usize) -> Result<crate::RetirementDemand, crate::ValueError> {
        Ok(crate::RetirementDemand { copy_bytes: self.next_selected_work_byte_demand(maximum_body_bytes)?, capacity_bytes: self.next_birth_bytes(maximum_body_bytes).unwrap_or(0), release_bytes: self.next_close_byte_demand().unwrap_or(0), depth: self.next_depth_demand()? })
    }

    fn terminal_is_empty(&self) -> bool;
    /// 🪆️ Admits the next structural cursor slot before a typed owner can return it.
    fn next_depth_demand(&self) -> Result<usize, crate::ValueError> { Ok(usize::from(!self.terminal_is_empty())) }
    fn next_close_byte_demand(&self) -> Option<usize> {
        None
    }
    fn next_work_byte_demand(&self)->Result<usize,crate::ValueError> {Ok(0)}
    /// 🎯️ Quotes payload work for the same event selected by the incoming body grant.
    fn next_selected_work_byte_demand(&self,_maximum_body_bytes:usize)->Result<usize,crate::ValueError> {self.next_work_byte_demand()}
    /// 💼️ Declares a separately funded child when a complete inline item exceeds this work grant.
    fn allows_admitted_narrow_work(&self) -> bool { false }
    fn next_birth_bytes(&self, _maximum_bytes: usize) -> Option<usize> { None }
    fn terminal_release_bytes(&self) -> Option<usize> { None }
}

/// 📦️ A boxed cursor retires exactly as the cursor it owns.
impl RetirementCursor for Box<dyn RetirementCursor> {
    fn requires_original_birth(&self)->bool{(**self).requires_original_birth()}
    fn close_original_birth_step(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->RetirementStep{(**self).close_original_birth_step(original,grant)}
    fn requires_original_control(&self)->bool{(**self).requires_original_control()}
    fn close_step_controlled(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,control:&mut dyn crate::OriginalRetirementControl)->RetirementStep{(**self).close_step_controlled(body,effect,control)}
    fn close_original_step(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{(**self).close_original_step(original,body,effect)}
    fn next_computational_work(&self,body:usize)->Result<u64,crate::ValueError>{(**self).next_computational_work(body)}
    fn next_demand(&self,maximum_body_bytes:usize)->Result<crate::RetirementDemand,crate::ValueError>{(**self).next_demand(maximum_body_bytes)}
    fn close_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{(**self).close_into(body,effect,reply)}
    fn recover_close_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{(**self).recover_close_into(body,effect,reply)}
    fn close_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{(**self).close_original_into(original,body,effect,reply)}
    fn recover_close_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{(**self).recover_close_original_into(original,body,effect,reply)}
    fn terminal_is_empty(&self)->bool{(**self).terminal_is_empty()}
    fn next_depth_demand(&self)->Result<usize,crate::ValueError>{(**self).next_depth_demand()}
    fn next_close_byte_demand(&self)->Option<usize>{(**self).next_close_byte_demand()}
    fn next_work_byte_demand(&self)->Result<usize,crate::ValueError>{(**self).next_work_byte_demand()}
    fn next_selected_work_byte_demand(&self,maximum_body_bytes:usize)->Result<usize,crate::ValueError>{(**self).next_selected_work_byte_demand(maximum_body_bytes)}
    fn allows_admitted_narrow_work(&self)->bool{(**self).allows_admitted_narrow_work()}
    fn next_birth_bytes(&self,maximum_bytes:usize)->Option<usize>{(**self).next_birth_bytes(maximum_bytes)}
    fn terminal_release_bytes(&self)->Option<usize>{(**self).terminal_release_bytes()}
}

/// 🎞️ Measures the fixed constructor allocations of a deferred field sequence.
pub fn sequence_birth_bytes(fields: &[usize]) -> Option<usize> {
    fields.iter().try_fold(size_of::<Sequence>().checked_add(fields.len().checked_mul(size_of::<Box<dyn RetirementCursor>>())?)?, |total, bytes| total.checked_add(*bytes))
}

/// 💎️ Measures the exact inline ownership retained by one deferred field Box.
pub const fn deferred_birth_bytes<T: RetireOwned>() -> usize { size_of::<Deferred<T>>() }

/// 🏗️ Borrows the exact field type when a declarative owner measures its deferred scaffold.
pub fn deferred_birth_bytes_for<T: RetireOwned>(_: &T) -> usize { deferred_birth_bytes::<T>() }

/// 🍃️ Measures the exact scalar retirement scaffold allocation.
pub const fn leaf_birth_bytes<T: Copy + Send + 'static>() -> usize { size_of::<Leaf<T>>() }

#[doc(hidden)]
pub struct Leaf<T: Copy + Send + 'static> {
    value: Option<T>,
}

#[cfg(test)]
#[path="🧪️tests/⏱️effect/🦀️.rs"]
pub(crate) mod effect_fixture;

/// 📮️ Implements the synchronous original reply of a cursor whose inherent `close_step(body,effect)` returns a [`RetirementStep`].
#[doc(hidden)]
#[macro_export]
macro_rules! native_retirement_reply{
 ()=>{
  fn close_into<'reply>(&mut self,body:usize,effect:&mut $crate::RetainedAllocationEffect<'_>,reply:$crate::retirement::__control::OriginalEffectReply<'reply,$crate::retirement::RetirementStep,$crate::OriginalRetirementFailure>)->Result<$crate::retirement::__control::OriginalEffectReplyComplete<'reply,$crate::retirement::RetirementStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{
   if effect.invocation().is_none(){return Err($crate::ValueError::invariant("native retirement requires its original producer invocation"))}
   let step=Self::close_step(self,body,effect);Ok(match step{$crate::retirement::RetirementStep::Failure(error,_)=>reply.complete(Err(error)),step=>reply.complete(Ok(step))})
  }
 };
}
#[doc(hidden)]
pub use semio_framework_value_control_contract as __control;

impl<T: Copy + Send + 'static> RetirementCursor for Leaf<T> {
    native_retirement_reply!();

    fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(self.value.is_some()))}
    fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{Ok(crate::RetirementDemand{copy_bytes:if self.value.is_some(){size_of::<Option<T>>()}else{0},depth:usize::from(self.value.is_some()),..Default::default()})}

    
    fn terminal_is_empty(&self) -> bool {
        self.value.is_none()
    }
    fn next_work_byte_demand(&self)->Result<usize,crate::ValueError>{Ok(self.next_demand(0)?.copy_bytes)}
    fn next_close_byte_demand(&self) -> Option<usize> { Some(0) }
    fn next_birth_bytes(&self, _: usize) -> Option<usize> { Some(0) }
    fn terminal_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
}
impl<T: Copy + Send + 'static> Leaf<T> {
 /// 🔦️ The scalar the cursor still holds.
 pub fn value(&self)->Option<T>{self.value}
 pub fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{if self.value.is_none(){return RetirementStep::Complete(0)}let demand=self.next_demand(0).expect("leaf header demand");if effect.maximum_work_units()==0||effect.grant().maximum_items==0||!crate::retained_clone::retained_clone_grant_admits(effect.grant(),demand){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};self.value=None;RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)}
}


pub fn leaf<T:Copy+Send+'static>(value:T)->Leaf<T>{Leaf{value:Some(value)}}

#[macro_export]
macro_rules! artifact_retire_leaf {
    ($($type:ty),+ $(,)?) => {$ (
        impl $crate::retirement::RetireOwned for $type {
            type RetirementCursor=$crate::retirement::Leaf<Self>;
            fn retirement_seed(self)->Self::RetirementCursor{$crate::retirement::leaf(self)}
            fn retirement_birth_bytes(&self) -> Option<usize> { Some($crate::retirement::leaf_birth_bytes::<$type>()) }
            fn controlled_retirement_supported() -> bool { true }
            fn retirement_element_copy_bytes() -> usize { std::mem::size_of::<$type>() }
            fn retirement_always_ready() -> bool { true }
        }
    )+ };
}

#[macro_export]
macro_rules! artifact_retirement_sequence {
    ($($field:expr),* $(,)?) => { $crate::retirement::sequence(vec![$($crate::retirement::RetireOwned::retirement($field)),*]) };
}

/// 🛑️ A nested owner may be dropped unsettled only while unwinding or while an explicit abandon releases its whole stalled close.
pub(crate) fn unsettled_drop_allowed()->bool{std::thread::panicking()||controlled::abandoning()}
#[path="🧱️record/🦀️.rs"]
pub mod record;
#[macro_export]
macro_rules! artifact_retire_struct {
 ($type:ty { $($field:ident),+ $(,)? })=>{
  impl $crate::retirement::RetireOwned for $type{
   type RetirementCursor=$crate::retirement::record::RetirementRecord<Self>;
   fn retirement_ready(&self)->bool{true $(&& $crate::retirement::RetireOwned::retirement_ready(&self.$field))+}
   fn retirement_seed(self)->Self::RetirementCursor{
    let Self{$($field),+}=self;let original=Self{$($field),+};
    unsafe{$crate::retirement::record::RetirementRecord::new(original,[$(stringify!($field)),+].len(),|root,ordinal|{let mut index=0;$(if ordinal==index{return $crate::retirement::record::field_birth_demand(&*::std::ptr::addr_of!((*root).$field))}index+=1;)+let _=index;Err($crate::ValueError::literal($crate::ValueRefusalKind::InvariantViolated,"record field ordinal exceeded its declaration"))},|root,ordinal,effect|{let mut index=0;$(if ordinal==index{return $crate::retirement::record::admit_field(::std::ptr::addr_of_mut!((*root).$field),effect)}index+=1;)+let _=index;$crate::retirement::RetirementStep::Failure($crate::ValueError::literal($crate::ValueRefusalKind::InvariantViolated,"record field ordinal exceeded its declaration").into(),0)},|root,ordinal|{let mut index=0;$(if index>=ordinal{::std::ptr::drop_in_place(::std::ptr::addr_of_mut!((*root).$field))}index+=1;)+let _=index;})}
   }
   fn controlled_retirement_supported()->bool{$crate::retirement::support::controlled_retirement_supported::<Self>()}
   fn controlled_retirement_supported_in(path:&$crate::retirement::RetirementSupport<'_>)->bool{let original=::std::mem::MaybeUninit::<Self>::uninit();let root=original.as_ptr();true $(&& $crate::retirement::record::field_supported(unsafe{::std::ptr::addr_of!((*root).$field)},path))+}
  }
 };
}


/// 🌿️ Empty inline field metadata owns no child or allocation.
#[doc(hidden)]
pub struct RetirementFieldsEnd;
impl RetirementCursor for RetirementFieldsEnd{
    native_retirement_reply!();

 fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(0)}
 fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{Ok(Default::default())}
 
 fn terminal_is_empty(&self)->bool{true}
 fn next_close_byte_demand(&self)->Option<usize>{Some(0)}
 fn next_birth_bytes(&self,_:usize)->Option<usize>{Some(0)}
 fn terminal_release_bytes(&self)->Option<usize>{Some(0)}
}
impl RetirementFieldsEnd{
 fn close_step(&mut self,body:usize,_:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{RetirementStep::Complete(0)}
}

/// 🌳️ Concrete field seeds retain every original inline without building a vector of boxes. Every behaviour lives in the non-generic `pair_*` cores below, so one record shape costs thin forwarders instead of a full copy per field chain.
#[doc(hidden)]
pub struct RetirementFieldsPair<L:RetirementCursor,R:RetirementCursor>{left:L,right:R,right_started:bool}
type PairReply<'reply>=Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>;
type PairEffectReply<'reply>=semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>;
type PairLoan<'a>=semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'a>;
enum PairInvoke<'a,'b>{Controlled(&'a mut dyn crate::OriginalRetirementControl),Original(&'a mut PairLoan<'b>)}
fn pair_active<'a>(left:&'a dyn RetirementCursor,right:&'a dyn RetirementCursor,started:bool)->Option<&'a dyn RetirementCursor>{if started{Some(right)}else if left.terminal_is_empty(){None}else{Some(left)}}
fn pair_empty(right:&dyn RetirementCursor,started:bool)->bool{started&&right.terminal_is_empty()}
fn pair_next_work(left:&dyn RetirementCursor,right:&dyn RetirementCursor,started:bool,body:usize)->Result<u64,crate::ValueError>{if pair_empty(right,started){return Ok(0)}pair_active(left,right,started).map_or(Ok(1),|child|child.next_computational_work(body))}
fn pair_next_demand(left:&dyn RetirementCursor,right:&dyn RetirementCursor,started:bool,body:usize)->Result<crate::RetirementDemand,crate::ValueError>{if pair_empty(right,started){return Ok(Default::default())}let Some(child)=pair_active(left,right,started)else{return Ok(crate::retained_close_start_demand(started))};let mut demand=child.next_demand(body)?;demand.depth=demand.depth.checked_add(1).ok_or_else(||crate::ValueError::literal(crate::ValueRefusalKind::DepthLimit,"retirement field depth overflow"))?;Ok(demand)}
fn pair_reply<'a,'reply>(left:&'a mut (dyn RetirementCursor+'a),right:&'a mut (dyn RetirementCursor+'a),started:&mut bool,original:Option<&mut PairLoan<'_>>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:PairEffectReply<'reply>,recover:bool)->PairReply<'reply>{
 if effect.invocation().is_none(){return Err(crate::ValueError::invariant("retirement field requires its original producer invocation"))}
 if !recover{
  if pair_empty(&*right,*started){return Ok(reply.complete(Ok(RetirementStep::Complete(0))))}
  if !*started&&left.terminal_is_empty(){let turn=crate::start_retained_close(started,effect);return Ok(match turn.result{Ok(progress)=>reply.complete(Ok(RetirementStep::Progress(progress,turn.work))),Err(error)=>reply.complete(Err(error.into()))})}
  if !crate::retained_clone::retained_clone_grant_admits(effect.grant(),pair_next_demand(&*left,&*right,*started,body)?){return Ok(reply.complete(Ok(RetirementStep::BudgetExhausted)))}
 }
 let grant=RetainedCloneGrant{maximum_depth:effect.grant().maximum_depth.checked_sub(1).ok_or_else(||crate::ValueError::literal(crate::ValueRefusalKind::DepthLimit,"retirement field child depth absent"))?,..effect.grant()};let maximum=effect.remaining_work_units()?;let mut effect=effect.reborrow(grant,maximum)?;
 let child=if *started{right}else{left};
 match original{Some(original)=>if recover{child.recover_close_original_into(original,body,&mut effect,reply)}else{child.close_original_into(original,body,&mut effect,reply)},None=>if recover{child.recover_close_into(body,&mut effect,reply)}else{child.close_into(body,&mut effect,reply)}}
}
fn pair_step<'a>(left:&'a mut (dyn RetirementCursor+'a),right:&'a mut (dyn RetirementCursor+'a),started:&mut bool,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,invoke:PairInvoke<'_,'_>)->RetirementStep{
 if pair_empty(&*right,*started){return RetirementStep::Complete(0)}
 let grant=effect.grant();let work=match pair_next_work(&*left,&*right,*started,body){Ok(work)=>work,Err(error)=>return RetirementStep::Failure(error.into(),0)};if effect.maximum_work_units()<work{return RetirementStep::BudgetExhausted}
 if !*started&&left.terminal_is_empty(){let turn=crate::start_retained_close(started,effect);return match turn.result{Ok(progress)=>RetirementStep::Progress(progress,turn.work),Err(error)=>RetirementStep::Failure(error.into(),turn.work)}}
 let demand=match pair_next_demand(&*left,&*right,*started,body){Ok(demand)=>demand,Err(error)=>return RetirementStep::Failure(error.into(),0)};if !crate::retained_clone::retained_clone_grant_admits(grant,demand){return RetirementStep::BudgetExhausted}
 let grant=RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant};let mut nested=effect.nested(grant);
 let child=if *started{right}else{left};
 match invoke{PairInvoke::Controlled(control)=>child.close_step_controlled(body,&mut nested,control),PairInvoke::Original(original)=>child.close_original_step(original,body,&mut nested)}
}
fn pair_birth_step<'a>(left:&'a mut (dyn RetirementCursor+'a),right:&'a mut (dyn RetirementCursor+'a),started:bool,original:&mut PairLoan<'_>,grant:RetainedCloneGrant)->RetirementStep{
 if !pair_active(&*left,&*right,started).is_some_and(RetirementCursor::requires_original_birth)||grant.maximum_depth==0{return RetirementStep::BudgetExhausted}
 let child=if started{right}else{left};child.close_original_birth_step(original,RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant})
}
impl<L:RetirementCursor,R:RetirementCursor> RetirementFieldsPair<L,R>{
 pub fn new(left:L,right:R)->Self{Self{left,right,right_started:false}}
}
impl<L:RetirementCursor,R:RetirementCursor> RetirementCursor for RetirementFieldsPair<L,R>{
 fn close_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:PairEffectReply<'reply>)->PairReply<'reply>{pair_reply(&mut self.left,&mut self.right,&mut self.right_started,None,body,effect,reply,false)}
 fn recover_close_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:PairEffectReply<'reply>)->PairReply<'reply>{pair_reply(&mut self.left,&mut self.right,&mut self.right_started,None,body,effect,reply,true)}
 fn close_original_into<'reply>(&mut self,original:&mut PairLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:PairEffectReply<'reply>)->PairReply<'reply>{pair_reply(&mut self.left,&mut self.right,&mut self.right_started,Some(original),body,effect,reply,false)}
 fn recover_close_original_into<'reply>(&mut self,original:&mut PairLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:PairEffectReply<'reply>)->PairReply<'reply>{pair_reply(&mut self.left,&mut self.right,&mut self.right_started,Some(original),body,effect,reply,true)}
 fn requires_original_birth(&self)->bool{pair_active(&self.left,&self.right,self.right_started).is_some_and(RetirementCursor::requires_original_birth)}
 fn close_original_birth_step(&mut self,original:&mut PairLoan<'_>,grant:RetainedCloneGrant)->RetirementStep{pair_birth_step(&mut self.left,&mut self.right,self.right_started,original,grant)}
 fn requires_original_control(&self)->bool{pair_active(&self.left,&self.right,self.right_started).is_some_and(RetirementCursor::requires_original_control)}
 fn next_computational_work(&self,body:usize)->Result<u64,crate::ValueError>{pair_next_work(&self.left,&self.right,self.right_started,body)}
 fn next_demand(&self,body:usize)->Result<crate::RetirementDemand,crate::ValueError>{pair_next_demand(&self.left,&self.right,self.right_started,body)}
 fn close_step_controlled(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,control:&mut dyn crate::OriginalRetirementControl)->RetirementStep{pair_step(&mut self.left,&mut self.right,&mut self.right_started,body,effect,PairInvoke::Controlled(control))}
 fn close_original_step(&mut self,original:&mut PairLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{pair_step(&mut self.left,&mut self.right,&mut self.right_started,body,effect,PairInvoke::Original(original))}
 fn terminal_is_empty(&self)->bool{pair_empty(&self.right,self.right_started)}
 fn next_work_byte_demand(&self)->Result<usize,crate::ValueError>{Ok(self.next_demand(0)?.copy_bytes)}
 fn next_birth_bytes(&self,body:usize)->Option<usize>{self.next_demand(body).ok().map(|demand|demand.capacity_bytes)}
 fn next_close_byte_demand(&self)->Option<usize>{self.next_demand(0).ok().map(|demand|demand.release_bytes)}
 fn next_depth_demand(&self)->Result<usize,crate::ValueError>{Ok(self.next_demand(0)?.depth)}
 fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}

#[macro_export]
macro_rules! retirement_fields_type{
 ()=>{$crate::retirement::RetirementFieldsEnd};
 ($one:ty $(,)?)=>{$crate::retirement::Deferred<$one>};
 ($head:ty,$($tail:ty),+ $(,)?)=>{$crate::retirement::RetirementFieldsPair<$crate::retirement::Deferred<$head>,$crate::retirement_fields_type!($($tail),+)>};
}
#[macro_export]
macro_rules! retirement_fields_seed{
 ()=>{$crate::retirement::RetirementFieldsEnd};
 ($one:expr $(,)?)=>{$crate::retirement::deferred($one)};
 ($head:expr,$($tail:expr),+ $(,)?)=>{$crate::retirement::RetirementFieldsPair::new($crate::retirement::deferred($head),$crate::retirement_fields_seed!($($tail),+))};
}

artifact_retire_leaf!(&'static str, (), bool, char, u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, f32, f64);
artifact_retire_leaf!(semio_framework_trace::OperationId);
artifact_retire_leaf!(semio_framework_value_paged_list::PagedListReservationSelection,semio_framework_value_paged_list::PagedListReservationKind,semio_framework_value_paged_list::PagedListSelectionHeader);

#[doc(hidden)]
pub struct Bytes(ManuallyDrop<Vec<u8>>,bool);
impl RetirementCursor for Bytes {
    native_retirement_reply!();

    fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(!self.1))}
    fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{Ok(crate::RetirementDemand{copy_bytes:if self.1{0}else if !self.0.is_empty(){size_of::<usize>()}else if self.0.capacity()!=0{size_of::<Vec<u8>>()}else{size_of::<bool>()},release_bytes:if self.0.is_empty()&&!self.1{self.0.capacity()}else{0},depth:usize::from(!self.1),..Default::default()})}

    
    fn terminal_is_empty(&self) -> bool { self.1 }
    fn next_work_byte_demand(&self)->Result<usize,crate::ValueError>{Ok(self.next_demand(0)?.copy_bytes)}
    fn next_close_byte_demand(&self) -> Option<usize> { Some(if self.0.is_empty(){self.0.capacity()}else{0}) }
    fn next_birth_bytes(&self, _: usize) -> Option<usize> { Some(0) }
    fn terminal_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
}
impl Bytes {
 /// 🧷️ The original backing the cursor still holds.
 pub fn original(&self)->&Vec<u8>{&self.0}
 pub fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{if self.1{return RetirementStep::Complete(0)}let demand=self.next_demand(0).expect("byte owner header demand");if effect.maximum_work_units()==0||effect.grant().maximum_items==0||!crate::retained_clone::retained_clone_grant_admits(effect.grant(),demand){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};if !self.0.is_empty(){self.0.truncate(0)}else if self.0.capacity()!=0{drop(std::mem::take(&mut*self.0))}else{self.1=true}RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()},work)}
}

impl Drop for Bytes {
    fn drop(&mut self) {
        assert!(unsettled_drop_allowed()|| self.1, "owned bytes retired before terminal-empty");
        unsafe { ManuallyDrop::drop(&mut self.0) };
    }
}
impl RetireOwned for String {
    type RetirementCursor=Bytes;
    fn retirement_seed(self)->Self::RetirementCursor{bytes(self.into_bytes())}
    fn retirement_cold_bytes(&self)->Option<usize>{Some(self.capacity())}
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Bytes>()) }
    fn controlled_retirement_supported() -> bool { true }
}
impl RetireOwned for std::path::PathBuf {
    type RetirementCursor=Bytes;
    fn retirement_seed(self)->Self::RetirementCursor{bytes(self.into_os_string().into_encoded_bytes())}
    fn retirement_cold_bytes(&self)->Option<usize>{Some(self.capacity())}
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Bytes>()) }
    fn controlled_retirement_supported() -> bool { true }
}
/// 🧱️ Owned octets whose canonical JSON form is one padded base64 text, received in bulk text pages.
#[repr(transparent)]
pub struct NativeOctets(pub Vec<u8>);
impl RetireOwned for NativeOctets {
    type RetirementCursor=Bytes;
    fn retirement_seed(self)->Self::RetirementCursor{bytes(self.0)}
    fn retirement_cold_bytes(&self)->Option<usize>{Some(self.0.capacity())}
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Bytes>()) }
    fn controlled_retirement_supported() -> bool { true }
}
/// 📦️ Quotes the actual byte-buffer cursor birth independently of any UTF8 completeness.
pub const fn bytes_birth_bytes()->usize{size_of::<Bytes>()}
/// 📩️ Retains the original byte allocation after its receiving parent admits this natural cursor birth.
pub fn bytes(original:Vec<u8>)->Bytes{Bytes(ManuallyDrop::new(original),false)}

/// 📚️ Drains trivial elements as bounded logical work; the original backing allocation remains whole until terminal release.
#[path="📋️collection/🦀️.rs"]
mod collection;
pub use collection::{Collection,DequeCollection,COLD_SLICE_ELEMENTS};

fn retirement_input_step<T:RetireOwned>(slot:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{let turn=admit_retirement_cursor(slot,effect);match turn.result{Ok(Some((cursor,progress)))=>RetirementStep::ChildProgress(cursor,progress,turn.work),Ok(None)=>RetirementStep::BudgetExhausted,Err(error)=>RetirementStep::Failure(error.into(),turn.work)}}



#[doc(hidden)]
pub struct VectorIterator<T:RetireOwned>(ManuallyDrop<std::vec::IntoIter<T>>);
impl<T:RetireOwned> RetirementCursor for VectorIterator<T> {
    fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(!self.terminal_is_empty()))}
    fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"original consumed iterator does not expose its backing release"))}

    
    fn terminal_is_empty(&self)->bool {self.0.len()==0}
}
impl<T:RetireOwned> VectorIterator<T> {
 fn close_step(&mut self,body:usize,_:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{RetirementStep::Failure(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"consumed iterator backing release is not observable").into(),0)}
}

impl<T:RetireOwned> Drop for VectorIterator<T> {fn drop(&mut self) {assert!(std::thread::panicking() || self.0.len()==0,"owned iterator retired before terminal-empty");unsafe {ManuallyDrop::drop(&mut self.0)}}}
/// 🔓️ Stays uncontrolled on purpose: a consumed `Vec` iterator hides its backing capacity, so its release cannot be quoted exactly; it is only an internal cursor field of parents that price their own scaffold, never a payload, snapshot or factory input.
impl<T:RetireOwned> RetireOwned for std::vec::IntoIter<T> {type RetirementCursor=VectorIterator<T>;fn retirement_seed(self)->Self::RetirementCursor {VectorIterator(ManuallyDrop::new(self))} fn controlled_retirement_supported()->bool{false}}

/// 🧺️ Drains one hashed element per turn; the standard table backing is not priced, only the element scaffolds and this cursor shell.
/// 📏️ Exact bytes of the standard hash table backing that holds `capacity` slots of `T`: buckets are the next power of two the load factor admits, the control bytes follow the slots after one group of padding (a 16-byte SSE2 group on x86, 8 bytes elsewhere). The retirement law in `🛂️manifest/🧪️tests/🪟️resolved-host-context` measures it against the real allocator.
fn std_hash_table_bytes<T>(capacity:usize)->usize{
    if capacity==0{return 0}
    const GROUP:usize=if cfg!(all(any(target_arch="x86",target_arch="x86_64"),target_feature="sse2")){16}else{8};
    let buckets=if capacity<8{capacity+1}else{capacity*8/7};
    (buckets*size_of::<T>()).next_multiple_of(align_of::<T>().max(GROUP))+buckets+GROUP
}

/// 🌀️ Drains one hashed element per turn; its terminal release is the cursor shell plus the standard table backing the iterator still owns.
#[doc(hidden)]
pub struct UnorderedSet<T: RetireOwned>{head:ManuallyDrop<Option<T>>,rest:ManuallyDrop<std::collections::hash_set::IntoIter<T>>,table_bytes:usize}
impl<T: RetireOwned> UnorderedSet<T> {
    fn new(rest:std::collections::hash_set::IntoIter<T>,table_bytes:usize)->Self {Self{head:ManuallyDrop::new(None),rest:ManuallyDrop::new(rest),table_bytes}}
}
impl<T: RetireOwned> RetirementCursor for UnorderedSet<T> {
    native_retirement_reply!();
    fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(!self.terminal_is_empty()))}
    fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{if let Some(value)=self.head.as_ref(){return retirement_cursor_birth_demand(value)}Ok(crate::RetirementDemand{copy_bytes:if self.rest.len()==0{0}else{size_of::<Self>()},depth:usize::from(self.rest.len()!=0),..Default::default()})}

    fn next_close_byte_demand(&self) -> Option<usize> { Some(0) }
    
    fn terminal_is_empty(&self)->bool {self.head.is_none()&&self.rest.len()==0}
    fn next_birth_bytes(&self,body:usize)->Option<usize>{self.next_demand(body).ok().map(|d|d.capacity_bytes)}
    fn terminal_release_bytes(&self)->Option<usize> {Some(size_of::<Self>()+self.table_bytes)}
}
impl<T: RetireOwned> UnorderedSet<T> {
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{if self.head.is_some(){return retirement_input_step(&mut self.head,effect)}if self.rest.len()==0{return RetirementStep::Complete(0)}let grant=effect.grant();let demand=self.next_demand(0).expect("hashed input metadata demand");if effect.maximum_work_units()==0||grant.maximum_items==0||!crate::retained_clone::retained_clone_grant_admits(grant,demand){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};*self.head=self.rest.next();RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)}
}

impl<T: RetireOwned> Drop for UnorderedSet<T> {
    fn drop(&mut self) {assert!(unsettled_drop_allowed()|| self.terminal_is_empty(),"owned set retired before terminal-empty");unsafe {ManuallyDrop::drop(&mut self.head);ManuallyDrop::drop(&mut self.rest)};}
}
impl<T: RetireOwned + std::hash::Hash + Eq> RetireOwned for std::collections::HashSet<T> {
    type RetirementCursor=UnorderedSet<T>;
    fn retirement_seed(self)->Self::RetirementCursor{let table=std_hash_table_bytes::<T>(self.capacity());UnorderedSet::new(self.into_iter(),table)}
    fn retirement_birth_bytes(&self)->Option<usize> {Some(size_of::<UnorderedSet<T>>())}
    fn controlled_retirement_supported()->bool{support::controlled_retirement_supported::<Self>()}fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool{path.supports::<T>()}
}

/// 🗺️ Drains one hashed entry per turn; its terminal release is the cursor shell plus the standard table backing the iterator still owns.
#[doc(hidden)]
pub struct UnorderedMap<K: RetireOwned,V: RetireOwned>{head:ManuallyDrop<Option<(K,V)>>,rest:ManuallyDrop<std::collections::hash_map::IntoIter<K,V>>,table_bytes:usize}
impl<K: RetireOwned,V: RetireOwned> UnorderedMap<K,V> {
    fn new(rest:std::collections::hash_map::IntoIter<K,V>,table_bytes:usize)->Self {Self{head:ManuallyDrop::new(None),rest:ManuallyDrop::new(rest),table_bytes}}
}
impl<K: RetireOwned,V: RetireOwned> RetirementCursor for UnorderedMap<K,V> {
    native_retirement_reply!();
    fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(!self.terminal_is_empty()))}
    fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{if let Some(value)=self.head.as_ref(){return retirement_cursor_birth_demand(value)}Ok(crate::RetirementDemand{copy_bytes:if self.rest.len()==0{0}else{size_of::<Self>()},depth:usize::from(self.rest.len()!=0),..Default::default()})}

    fn next_close_byte_demand(&self) -> Option<usize> { Some(0) }
    
    fn terminal_is_empty(&self)->bool {self.head.is_none()&&self.rest.len()==0}
    fn next_birth_bytes(&self,body:usize)->Option<usize>{self.next_demand(body).ok().map(|d|d.capacity_bytes)}
    fn terminal_release_bytes(&self)->Option<usize> {Some(size_of::<Self>()+self.table_bytes)}
}
impl<K: RetireOwned,V: RetireOwned> UnorderedMap<K,V> {
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{if self.head.is_some(){return retirement_input_step(&mut self.head,effect)}if self.rest.len()==0{return RetirementStep::Complete(0)}let grant=effect.grant();let demand=self.next_demand(0).expect("hashed input metadata demand");if effect.maximum_work_units()==0||grant.maximum_items==0||!crate::retained_clone::retained_clone_grant_admits(grant,demand){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};*self.head=self.rest.next();RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)}
}

impl<K: RetireOwned,V: RetireOwned> Drop for UnorderedMap<K,V> {
    fn drop(&mut self) {assert!(unsettled_drop_allowed()|| self.terminal_is_empty(),"owned map retired before terminal-empty");unsafe {ManuallyDrop::drop(&mut self.head);ManuallyDrop::drop(&mut self.rest)};}
}
impl<K: RetireOwned + std::hash::Hash + Eq,V: RetireOwned> RetireOwned for std::collections::HashMap<K,V> {
    type RetirementCursor=UnorderedMap<K,V>;
    fn retirement_seed(self)->Self::RetirementCursor{let table=std_hash_table_bytes::<(K,V)>(self.capacity());UnorderedMap::new(self.into_iter(),table)}
    fn retirement_birth_bytes(&self)->Option<usize> {Some(size_of::<UnorderedMap<K,V>>())}
    fn controlled_retirement_supported()->bool{support::controlled_retirement_supported::<Self>()}fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool{path.supports::<K>()&&path.supports::<V>()}
}

/// 🔃️ Drains one ordered element per turn; the standard node backing is not priced, only the element scaffolds and this cursor shell.
#[doc(hidden)]
pub struct OrderedSet<T: RetireOwned + Ord>(ManuallyDrop<std::collections::BTreeSet<T>>,ManuallyDrop<Option<T>>);
impl<T: RetireOwned + Ord> RetirementCursor for OrderedSet<T> {
    native_retirement_reply!();
    fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(!self.terminal_is_empty()))}
    fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{if let Some(value)=self.1.as_ref(){return retirement_cursor_birth_demand(value)}Ok(crate::RetirementDemand{copy_bytes:if self.0.is_empty(){0}else{size_of::<Self>()},depth:usize::from(!self.0.is_empty()),..Default::default()})}

    fn next_close_byte_demand(&self) -> Option<usize> { Some(0) }
    
    fn terminal_is_empty(&self)->bool {self.0.is_empty()&&self.1.is_none()}
    fn next_birth_bytes(&self,body:usize)->Option<usize>{self.next_demand(body).ok().map(|d|d.capacity_bytes)}
    fn terminal_release_bytes(&self)->Option<usize> {Some(size_of::<Self>())}
}
impl<T: RetireOwned + Ord> OrderedSet<T> {
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{if self.1.is_some(){return retirement_input_step(&mut self.1,effect)}if self.0.is_empty(){return RetirementStep::Complete(0)}let demand=self.next_demand(0).expect("ordered input metadata demand");if effect.maximum_work_units()==0||effect.grant().maximum_items==0||!crate::retained_clone::retained_clone_grant_admits(effect.grant(),demand){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};*self.1=self.0.pop_first();RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)}
}

impl<T: RetireOwned + Ord> Drop for OrderedSet<T> {
    fn drop(&mut self) {assert!(unsettled_drop_allowed()|| self.0.is_empty(),"owned ordered set retired before terminal-empty");unsafe {ManuallyDrop::drop(&mut self.1);ManuallyDrop::drop(&mut self.0)};}
}
impl<T: RetireOwned + Ord> RetireOwned for std::collections::BTreeSet<T> {
    type RetirementCursor=OrderedSet<T>;
    fn retirement_seed(self)->Self::RetirementCursor{OrderedSet(ManuallyDrop::new(self),ManuallyDrop::new(None))}
    fn retirement_birth_bytes(&self)->Option<usize> {Some(size_of::<OrderedSet<T>>())}
    fn controlled_retirement_supported()->bool{support::controlled_retirement_supported::<Self>()}fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool{path.supports::<T>()}
}
impl<T: RetireOwned + Ord> RetireOwned for std::collections::BinaryHeap<T> {
    type RetirementCursor=<Vec<T> as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor {self.into_vec().retirement_seed()}
    fn retirement_birth_bytes(&self)->Option<usize> {Some(size_of::<Collection<T>>())}
    fn controlled_retirement_supported()->bool{support::controlled_retirement_supported::<Self>()}fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool{path.supports::<T>()}
}
impl<T: RetireOwned> RetireOwned for std::cmp::Reverse<T> {
    type RetirementCursor=T::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor {self.0.retirement_seed()}
    fn retirement_birth_bytes(&self)->Option<usize> {self.0.retirement_birth_bytes()}
    fn controlled_retirement_supported()->bool{support::controlled_retirement_supported::<Self>()}fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool{path.supports::<T>()}
    fn retirement_element_copy_bytes()->usize {T::retirement_element_copy_bytes()}
}

/// 📇️ Drains one ordered entry per turn; the standard node backing is not priced, only the entry scaffolds and this cursor shell.
#[doc(hidden)]
pub struct OrderedMap<K: RetireOwned + Ord, V: RetireOwned>(ManuallyDrop<std::collections::BTreeMap<K, V>>,ManuallyDrop<Option<(K,V)>>);
impl<K: RetireOwned + Ord, V: RetireOwned> RetirementCursor for OrderedMap<K, V> {
    native_retirement_reply!();
    fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(!self.terminal_is_empty()))}
    fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{if let Some(value)=self.1.as_ref(){return retirement_cursor_birth_demand(value)}Ok(crate::RetirementDemand{copy_bytes:if self.0.is_empty(){0}else{size_of::<Self>()},depth:usize::from(!self.0.is_empty()),..Default::default()})}

    fn next_close_byte_demand(&self) -> Option<usize> { Some(0) }
    
    fn terminal_is_empty(&self) -> bool {
        self.0.is_empty()&&self.1.is_none()
    }
    fn next_birth_bytes(&self,body:usize)->Option<usize>{self.next_demand(body).ok().map(|d|d.capacity_bytes)}
    fn terminal_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
}
impl<K: RetireOwned + Ord, V: RetireOwned> OrderedMap<K, V> {
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{if self.1.is_some(){return retirement_input_step(&mut self.1,effect)}if self.0.is_empty(){return RetirementStep::Complete(0)}let demand=self.next_demand(0).expect("ordered input metadata demand");if effect.maximum_work_units()==0||effect.grant().maximum_items==0||!crate::retained_clone::retained_clone_grant_admits(effect.grant(),demand){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};*self.1=self.0.pop_first();RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)}
}

impl<K: RetireOwned + Ord, V: RetireOwned> Drop for OrderedMap<K, V> {
    fn drop(&mut self) {
        assert!(unsettled_drop_allowed()|| self.0.is_empty(), "owned ordered map retired before terminal-empty");
        unsafe { ManuallyDrop::drop(&mut self.1);ManuallyDrop::drop(&mut self.0) };
    }
}
impl<K: RetireOwned + Ord, V: RetireOwned> RetireOwned for std::collections::BTreeMap<K, V> {
    type RetirementCursor=OrderedMap<K, V>;
    fn retirement_seed(self)->Self::RetirementCursor{
        OrderedMap(ManuallyDrop::new(self),ManuallyDrop::new(None))}
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<OrderedMap<K, V>>()) }
    /// ❄️ An ordered map is cold when every key and value is: its quote is the sum of theirs (the standard node backing is not priced, as in its cursor), so a small map of plain or text entries releases in the one step of the page that holds it.
    fn retirement_cold_bytes(&self)->Option<usize>{if self.len()>collection::COLD_ELEMENT_SCAN{return None}self.iter().try_fold(0usize,|sum,(key,value)|sum.checked_add(key.retirement_cold_bytes()?)?.checked_add(value.retirement_cold_bytes()?))}
    fn retirement_cold_release(self)->Result<usize,Self>{if self.retirement_cold_bytes().is_none(){return Err(self)}let mut sum=0usize;for (key,value) in self{sum=sum.saturating_add(match key.retirement_cold_release(){Ok(bytes)=>bytes,Err(_)=>unreachable!("a cold quote covers every key")}).saturating_add(match value.retirement_cold_release(){Ok(bytes)=>bytes,Err(_)=>unreachable!("a cold quote covers every value")})}Ok(sum)}
    fn controlled_retirement_supported()->bool{support::controlled_retirement_supported::<Self>()}fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool{path.supports::<K>()&&path.supports::<V>()}
}
impl<T: RetireOwned> RetireOwned for Option<T> {
    fn retirement_ready(&self)->bool{self.as_ref().is_none_or(RetireOwned::retirement_ready)}
    type RetirementCursor=Optional<T>;
    fn retirement_seed(self)->Self::RetirementCursor{
        Optional { original:ManuallyDrop::new(Some(self)) }}
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Optional<T>>()) }
    fn retirement_cold_bytes(&self)->Option<usize>{self.as_ref().map_or(Some(0),RetireOwned::retirement_cold_bytes)}
    fn retirement_cold_release(self)->Result<usize,Self>{match self{None=>Ok(0),Some(value)=>value.retirement_cold_release().map_err(Some)}}
    fn controlled_retirement_supported()->bool{support::controlled_retirement_supported::<Self>()}fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool{path.supports::<T>()}
    fn retirement_element_copy_bytes() -> usize { composite_copy_bytes::<Self>(&[T::retirement_element_copy_bytes()]) }
}
#[doc(hidden)]
pub struct Optional<T:RetireOwned>{original:ManuallyDrop<Option<Option<T>>>}
impl<T:RetireOwned> RetirementCursor for Optional<T>{
 native_retirement_reply!();
 fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(self.original.is_some()))}
 fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{match self.original.as_ref(){None=>Ok(Default::default()),Some(None)=>Ok(crate::RetirementDemand{copy_bytes:size_of::<Option<Option<T>>>(),depth:1,..Default::default()}),Some(Some(value))=>{let mut demand=retirement_cursor_birth_demand(value)?;demand.depth+=1;Ok(demand)}}}
 
 fn terminal_is_empty(&self)->bool{self.original.is_none()}
 fn next_work_byte_demand(&self)->Result<usize,crate::ValueError>{Ok(self.next_demand(0)?.copy_bytes)}
 fn next_birth_bytes(&self,body:usize)->Option<usize>{self.next_demand(body).ok().map(|demand|demand.capacity_bytes)}
 fn next_close_byte_demand(&self)->Option<usize>{Some(0)}
 fn next_depth_demand(&self)->Result<usize,crate::ValueError>{Ok(self.next_demand(0)?.depth)}
 fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}
impl<T:RetireOwned> Optional<T>{
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{
  if self.original.is_none(){return RetirementStep::Complete(0)}let grant=effect.grant();let demand=match self.next_demand(body){Ok(demand)=>demand,Err(error)=>return RetirementStep::Failure(error.into(),0)};
  if effect.maximum_work_units()==0||!crate::retained_clone::retained_clone_grant_admits(grant,demand){return RetirementStep::BudgetExhausted}
  if self.original.as_ref().is_some_and(Option::is_none){let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};self.original.take();return RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)}
  let mut child=effect.nested(RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant});
  let turn=admit_retirement_cursor(self.original.as_mut().expect("original optional slot retained"),&mut child);match turn.result{Ok(Some((cursor,progress)))=>RetirementStep::ChildProgress(cursor,progress,turn.work),Ok(None)=>RetirementStep::BudgetExhausted,Err(error)=>RetirementStep::Failure(error.into(),turn.work)}
 }
}

impl<T:RetireOwned> Drop for Optional<T>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"optional original abandoned before terminal-empty");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.original)}}}}
/// 📏️ Prices the concrete cursor that retains an original typed box.
pub const fn boxed_owner_birth_bytes<T:RetireOwned>()->usize{size_of::<BoxedOwner<T>>()}
impl<T: RetireOwned> RetireOwned for Box<T> {
    fn retirement_ready(&self)->bool{T::retirement_ready(self.as_ref())}
    type RetirementCursor=BoxedOwner<T>;
    fn retirement_seed(self)->Self::RetirementCursor{ BoxedOwner::new(self)}
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<BoxedOwner<T>>()) }
    fn retirement_cold_bytes(&self)->Option<usize>{T::retirement_cold_bytes(&**self)?.checked_add(size_of::<T>())}
    fn retirement_cold_release(self)->Result<usize,Self>{if self.retirement_cold_bytes().is_none(){return Err(self)}match (*self).retirement_cold_release(){Ok(bytes)=>Ok(bytes.saturating_add(size_of::<T>())),Err(_)=>unreachable!("a cold quote covers the boxed value")}}
    fn controlled_retirement_supported()->bool{support::controlled_retirement_supported::<Self>()}fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool{path.supports::<T>()}
}
macro_rules! retire_tuple {
    ($($type:ident:$index:tt),+) => {
        impl<$($type:RetireOwned),+> RetireOwned for ($($type,)+) {
            type RetirementCursor=crate::retirement_fields_type!($($type),+);
            fn retirement_ready(&self)->bool{true$(&&self.$index.retirement_ready())+}
            fn retirement_cold_bytes(&self)->Option<usize>{Some(0usize)$(.and_then(|sum|sum.checked_add(self.$index.retirement_cold_bytes()?)))+}
            fn retirement_cold_release(self)->Result<usize,Self>{if self.retirement_cold_bytes().is_none(){return Err(self)}let mut sum=0usize;$(sum=sum.saturating_add(match self.$index.retirement_cold_release(){Ok(bytes)=>bytes,Err(_)=>unreachable!("a cold quote covers every element")});)+Ok(sum)}
            fn retirement_seed(self)->Self::RetirementCursor{crate::retirement_fields_seed!($(self.$index),+)}
            fn retirement_birth_bytes(&self)->Option<usize>{self.retirement_ready().then_some(size_of::<Self::RetirementCursor>())}
            fn controlled_retirement_supported()->bool {crate::retirement::support::controlled_retirement_supported::<Self>()}fn controlled_retirement_supported_in(path:&crate::retirement::RetirementSupport<'_>)->bool{true$(&&path.supports::<$type>())+}
            fn retirement_element_copy_bytes()->usize {composite_copy_bytes::<Self>(&[$($type::retirement_element_copy_bytes()),+])}
        }
    };
}
retire_tuple!(A:0,B:1);
retire_tuple!(A:0,B:1,C:2);
retire_tuple!(A:0,B:1,C:2,D:3);
retire_tuple!(A:0,B:1,C:2,D:3,E:4);
retire_tuple!(A:0,B:1,C:2,D:3,E:4,F:5);
retire_tuple!(A:0,B:1,C:2,D:3,E:4,F:5,G:6);
retire_tuple!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7);
retire_tuple!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8);
retire_tuple!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9);
retire_tuple!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9,K:10);
retire_tuple!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9,K:10,L:11);

/// 🧱️ Drains a fixed array of owning elements one child cursor per turn, last element first; plain elements retire as one item per block that the copy quote fully determines.
#[doc(hidden)]
pub struct FixedArray<T:RetireOwned,const N:usize>{items:ManuallyDrop<[Option<T>;N]>,remaining:usize}
impl<T:RetireOwned,const N:usize> RetirementCursor for FixedArray<T,N>{
 native_retirement_reply!();
 fn next_computational_work(&self,body:usize)->Result<u64,crate::ValueError>{self.next_demand(body)?;Ok(u64::from(self.remaining!=0))}
 fn next_demand(&self,body:usize)->Result<crate::RetirementDemand,crate::ValueError>{if self.remaining==0{return Ok(Default::default())}let header=size_of::<usize>();if plain_elements::<T>(){let count=self.remaining.min(body.saturating_sub(header)/size_of::<Option<T>>()).max(1);let copy_bytes=count.checked_mul(size_of::<Option<T>>()).and_then(|n|n.checked_add(header)).ok_or_else(||crate::ValueError::invariant("fixed array discard extent overflow"))?;return Ok(crate::RetirementDemand{copy_bytes,depth:1,..Default::default()})}let mut demand=retirement_cursor_birth_demand(self.items[self.remaining-1].as_ref().expect("original array frontier"))?;demand.copy_bytes=demand.copy_bytes.checked_add(header).ok_or_else(||crate::ValueError::invariant("fixed array frontier extent overflow"))?;Ok(demand)}
 fn next_close_byte_demand(&self)->Option<usize>{Some(0)}
 fn terminal_is_empty(&self)->bool{self.remaining==0}
 fn next_birth_bytes(&self,body:usize)->Option<usize>{self.next_demand(body).ok().map(|d|d.capacity_bytes)}
 fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}
impl<T:RetireOwned,const N:usize> FixedArray<T,N>{
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{
  if self.remaining==0{return RetirementStep::Complete(0)}let grant=effect.grant();if grant.maximum_items==0{return RetirementStep::BudgetExhausted}
  if plain_elements::<T>(){let demand=match self.next_demand(body){Ok(demand)=>demand,Err(error)=>return RetirementStep::Failure(error.into(),0)};if !crate::retained_clone_grant_admits(grant,demand){return RetirementStep::BudgetExhausted}let count=self.remaining.min((demand.copy_bytes-size_of::<usize>())/size_of::<Option<T>>());if count==0||grant.maximum_depth==0||effect.remaining_work_units().is_ok_and(|n|n==0){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};let end=self.remaining-count;for slot in &mut self.items[end..self.remaining]{*slot=None}self.remaining=end;return RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:count*size_of::<Option<T>>()+size_of::<usize>(),..Default::default()},work)}
  let demand=match self.next_demand(body){Ok(d)=>d,Err(error)=>return RetirementStep::Failure(error.into(),0)};if !crate::retained_clone_grant_admits(grant,demand){return RetirementStep::BudgetExhausted}let mut step=retirement_input_step(&mut self.items[self.remaining-1],effect);if self.items[self.remaining-1].is_none(){self.remaining-=1;match &mut step{RetirementStep::ChildProgress(_,p,_)|RetirementStep::Progress(p,_)=>p.copied_bytes+=size_of::<usize>(),_=>{}}}step
 }
}

impl<T: RetireOwned, const N: usize> Drop for FixedArray<T, N> {
    fn drop(&mut self) {
        let empty=self.terminal_is_empty();assert!(std::thread::panicking() || empty, "owned fixed array retired before terminal-empty");
        if empty{unsafe { ManuallyDrop::drop(&mut self.items) }};
    }
}
fn plain_elements<T: RetireOwned>() -> bool { !std::mem::needs_drop::<T>() && size_of::<T>()!=0 && T::retirement_element_copy_bytes()==size_of::<T>() }

impl<T: RetireOwned, const N: usize> RetireOwned for [T; N] {
 type RetirementCursor=FixedArray<T,N>;
 fn retirement_seed(self)->Self::RetirementCursor{FixedArray{items:ManuallyDrop::new(self.map(Some)),remaining:N}}
 fn retirement_ready(&self)->bool{self.iter().all(RetireOwned::retirement_ready)}
 fn controlled_retirement_supported()->bool{support::controlled_retirement_supported::<Self>()}
 fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool{path.supports::<T>()}
 fn retirement_element_copy_bytes()->usize{if plain_elements::<T>(){size_of::<Self>()}else{0}}
 /// ❄️ A fixed array is cold when every element is: the elements release together in one step, so a persistent page of sealed rows retires without one ladder step per row.
 fn retirement_cold_bytes(&self)->Option<usize>{if !std::mem::needs_drop::<Self>(){return (Self::retirement_element_copy_bytes()!=0||size_of::<Self>()==0).then_some(0)}self.iter().try_fold(0usize,|sum,element|sum.checked_add(element.retirement_cold_bytes()?))}
 fn retirement_cold_release(self)->Result<usize,Self>{if self.retirement_cold_bytes().is_none(){return Err(self)}if !std::mem::needs_drop::<Self>(){drop(self);return Ok(0)}let mut sum=0usize;for element in self{sum=sum.saturating_add(match element.retirement_cold_release(){Ok(bytes)=>bytes,Err(_)=>unreachable!("a cold quote covers every element")})}Ok(sum)}
}

struct Sequence(ManuallyDrop<Vec<Box<dyn RetirementCursor>>>);
impl RetirementCursor for Sequence {
    fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(!self.0.is_empty()))}
    fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{Ok(crate::RetirementDemand{depth:usize::from(!self.0.is_empty()),..Default::default()})}

    
    fn terminal_is_empty(&self) -> bool {
        self.0.is_empty()
    }
    fn next_birth_bytes(&self, _: usize) -> Option<usize> { Some(0) }
    fn next_close_byte_demand(&self)->Option<usize>{Some(0)}
    fn terminal_release_bytes(&self) -> Option<usize> { size_of::<Self>().checked_add(self.0.capacity().checked_mul(size_of::<Box<dyn RetirementCursor>>())?) }
}
impl Sequence {
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{let grant=effect.grant();
        if grant.maximum_items == 0 { return RetirementStep::BudgetExhausted; }
        self.0.pop().map_or(RetirementStep::Complete(0), RetirementStep::Child)
    }
}

impl Drop for Sequence {
    fn drop(&mut self) {
        assert!(unsettled_drop_allowed()|| self.0.is_empty(), "owned field sequence retired before terminal-empty");
        unsafe { ManuallyDrop::drop(&mut self.0) };
    }
}
pub fn sequence(fields: Vec<Box<dyn RetirementCursor>>) -> Box<dyn RetirementCursor> {
    Box::new(Sequence(ManuallyDrop::new(fields)))
}

#[doc(hidden)]
pub struct Deferred<T:RetireOwned>{original:ManuallyDrop<Option<T>>}
impl<T:RetireOwned> RetirementCursor for Deferred<T>{
 native_retirement_reply!();
    fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(self.original.is_some()))}
    fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{let Some(original)=self.original.as_ref()else{return Ok(Default::default())};if let Some(release_bytes)=self.cold(){return Ok(crate::RetirementDemand{release_bytes,depth:1,..Default::default()})}let mut demand=retirement_cursor_birth_demand(original)?;demand.depth+=1;Ok(demand)}
 

 fn terminal_is_empty(&self)->bool{self.original.is_none()}
 fn next_work_byte_demand(&self)->Result<usize,crate::ValueError>{Ok(0)}
 fn next_birth_bytes(&self,_:usize)->Option<usize>{if self.cold().is_some(){return Some(0)}self.original.as_ref().map_or(Some(0),RetireOwned::retirement_birth_bytes)}
 fn next_close_byte_demand(&self)->Option<usize>{Some(self.cold().unwrap_or(0))}
 fn next_depth_demand(&self)->Result<usize,crate::ValueError>{Ok(if self.original.is_none(){0}else if self.cold().is_some(){1}else{2})}
 fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}
impl<T:RetireOwned> Deferred<T>{
 /// ❄️ Quotes the heap a cold field releases when it is dropped at once instead of walking its own cursor.
 fn cold(&self)->Option<usize>{self.original.as_ref()?.retirement_cold_bytes().filter(|bytes|*bytes<=COLD_RELEASE_CEILING_BYTES)}
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{
  if self.original.is_none(){return RetirementStep::Complete(0)}let grant=effect.grant();
  if let Some(quote)=self.cold(){
   if grant.maximum_items==0||grant.maximum_depth<1||grant.maximum_release_bytes<quote||effect.maximum_work_units()==0{return RetirementStep::BudgetExhausted}
   let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};
   let Some(value)=self.original.take()else{return RetirementStep::Complete(work)};
   return match value.retirement_cold_release(){Ok(released_bytes)=>RetirementStep::Progress(crate::retained_clone::RetainedCloneProgress{copied_items:1,released_bytes,..Default::default()},work),Err(value)=>{*self.original=Some(value);RetirementStep::Failure(crate::ValueError::invariant("cold field lost its quote before its release").into(),work)}}
  }
  if grant.maximum_depth<2{return RetirementStep::BudgetExhausted}
  let mut child=effect.nested(RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant});
  let turn=admit_retirement_cursor(&mut self.original,&mut child);match turn.result{Ok(Some((cursor,progress)))=>RetirementStep::ChildProgress(cursor,progress,turn.work),Ok(None)=>RetirementStep::BudgetExhausted,Err(error)=>RetirementStep::Failure(error.into(),turn.work)}
 }
}

impl<T:RetireOwned> Drop for Deferred<T>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"deferred original abandoned before terminal-empty");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.original)}}}}
pub fn deferred<T:RetireOwned>(value:T)->Deferred<T>{Deferred{original:ManuallyDrop::new(Some(value))}}

/// 🖼️ Borrows the exact erased ownership frame before its original value moves.
pub const fn owned_retirement_birth_bytes<T: RetireOwned>() -> usize { controlled::controlled_retirement_birth_bytes::<T>() }

/// ↩️ Returns the original owner when its erased frame has not been admitted.
pub fn admit_owned_retirement<T:RetireOwned>(value:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(Box<dyn ErasedSnapshotRetirement>,crate::retained_clone::RetainedCloneProgress)>,crate::ValueError>{let turn=controlled::admit_typed_controlled_retirement(value,effect);crate::RetainedWorkOutcome{result:turn.result.map(|owner|owner.map(|(owner,progress)|(owner as Box<dyn ErasedSnapshotRetirement>,progress))),work:turn.work}}

/// 🖱️ Keeps the exact original in its caller slot until its installed issuer admits the whole frame.


/// 🔀️ Moves one exact erased turn into the typed cursor frontier without rebuilding its failure.
pub fn erased_cursor_turn(poll:crate::OriginalRetirementPoll)->RetirementStep{match poll{crate::RetainedWorkPoll::Pending{work}=>RetirementStep::Pending(work),crate::RetainedWorkPoll::Complete(turn)=>match turn.result{Err(error)=>RetirementStep::Failure(error,turn.work),Ok(crate::retained_clone::RetainedCloneStep::Complete(progress))if progress==crate::retained_clone::RetainedCloneProgress::default()=>RetirementStep::Complete(turn.work),Ok(crate::retained_clone::RetainedCloneStep::Progress(progress)|crate::retained_clone::RetainedCloneStep::Complete(progress))=>RetirementStep::Progress(progress,turn.work)}}}

pub struct ErasedCursor(Box<dyn ErasedSnapshotRetirement>);
impl RetirementCursor for ErasedCursor {
    fn requires_original_control(&self)->bool{self.0.requires_original_control()}
    fn close_step_controlled(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,control:&mut dyn crate::OriginalRetirementControl)->RetirementStep{let grant=effect.grant();erased_cursor_turn(crate::close_owner_controlled(self.0.as_mut(),body,&mut effect.nested(grant),control))}
    fn close_original_step(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{let grant=effect.grant();erased_cursor_turn(crate::close_owner_original(self.0.as_mut(),original,body,&mut effect.nested(grant)))}
    fn next_computational_work(&self,body:usize)->Result<u64,crate::ValueError>{self.0.next_computational_work(body)}
    fn next_demand(&self,body:usize)->Result<crate::RetirementDemand,crate::ValueError>{self.0.next_demand(body)}

    
    fn terminal_is_empty(&self)->bool {self.0.terminal_is_empty()}
    fn next_work_byte_demand(&self)->Result<usize,crate::ValueError> {self.0.next_copy_byte_demand()}
    fn next_selected_work_byte_demand(&self,body:usize)->Result<usize,crate::ValueError> {Ok(self.0.next_demand(body)?.copy_bytes)}
    fn next_birth_bytes(&self,copy:usize)->Option<usize> {self.0.next_capacity_byte_demand(copy).ok()}
    fn next_close_byte_demand(&self)->Option<usize> {self.0.next_release_byte_demand().ok()}
    fn next_depth_demand(&self)->Result<usize,crate::ValueError> {self.0.next_depth_demand()}
    fn terminal_release_bytes(&self)->Option<usize> {self.0.terminal_is_empty().then_some(size_of::<Self>()+size_of_val(self.0.as_ref()))}
}
impl ErasedCursor {
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{let grant=effect.grant();erased_cursor_turn(crate::close_owner(self.0.as_mut(),body,&mut effect.nested(grant)))}
}


/// ⏩️ Transfers an existing admitted retirement into its typed parent frontier.
/// 🧮️ Declares the existing erased cursor shell before its parent admits ownership.
pub const fn erased_cursor_birth_bytes()->usize {size_of::<ErasedCursor>()}
pub fn erased_cursor(value:Box<dyn ErasedSnapshotRetirement>)->Box<dyn RetirementCursor> {Box::new(ErasedCursor(value))}
/// 🎟️ An admitted erased retirement ticket is itself a retirement owner, so records can hold it by field.
impl RetireOwned for Box<dyn ErasedSnapshotRetirement> {
    type RetirementCursor=ErasedCursor;
    fn retirement_seed(self)->Self::RetirementCursor {ErasedCursor(self)}
    fn retirement_birth_bytes(&self)->Option<usize> {Some(erased_cursor_birth_bytes())}
    fn controlled_retirement_supported()->bool {true}
}

pub use semio_framework_value_allocation_return as allocation_return;

#[path = "🎮️controlled/🦀️.rs"]
pub mod controlled;

#[path="🔗️arc-custody/🦀️.rs"]
pub mod arc_custody;
#[path="🔐️mutex/🦀️.rs"]
mod owned_mutex;



#[path="🎟️turn/🦀️.rs"]
pub mod turn;





#[path="🎟️frame/🦀️.rs"]
pub mod frame;

#[doc(hidden)]
pub struct PagedListRetirement<T: RetireOwned, const N: usize> {
    owner: ManuallyDrop<crate::list::PagedList<T, N>>,
    released: bool,
    octet_pages: bool,
    pending:ManuallyDrop<Option<T>>,
    detached:Option<Vec<T>>,
}

impl<const N: usize> PagedListRetirement<u8, N> {
    /// 🛡️ Preserves page-sized retirement for native octets without reclassifying any typed list.
    #[doc(hidden)]
    pub fn from_octets(owner: crate::list::PagedList<u8,N>) -> Self {
        Self { owner: ManuallyDrop::new(owner), released: false, octet_pages: true, pending: ManuallyDrop::new(None), detached: None }
    }
}

impl<T: RetireOwned, const N: usize> RetirementCursor for PagedListRetirement<T, N> {
 native_retirement_reply!();
    fn next_computational_work(&self,body:usize)->Result<u64,crate::ValueError>{self.next_demand(body)?;Ok(u64::from(!self.released))}
    fn next_demand(&self, body: usize) -> Result<crate::RetirementDemand, crate::ValueError> {
        if self.released{return Ok(Default::default())}
        if let Some(page)=self.detached.as_ref(){return Ok(crate::RetirementDemand{release_bytes:if size_of::<T>()==0{0}else{page.capacity()*size_of::<T>()},depth:1,..Default::default()})}
        if self.pending.is_none()&&!self.owner.is_empty()&&!std::mem::needs_drop::<T>()&&size_of::<T>()!=0&&T::retirement_element_copy_bytes()==size_of::<T>(){return self.owner.plain_tail_discard_demand(usize::MAX,body).map(|d|d.physical).map_err(Into::into)}
        if let Some(value)=self.pending.as_ref(){return retirement_cursor_birth_demand(value)}
        if !self.owner.is_empty(){return Ok(crate::RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()})}if self.owner.is_empty(){if self.owner.terminal_is_empty(){return Ok(crate::RetirementDemand{copy_bytes:size_of::<crate::list::PagedList<T,N>>()+size_of::<bool>(),depth:1,..Default::default()})}let detaches=self.owner.next_release_detaches(crate::list::PAGE_BYTES).map_err(crate::ValueError::from)?;return Ok(crate::RetirementDemand{copy_bytes:self.owner.next_release_copy_byte_demand().map_err(crate::ValueError::from)?,release_bytes:if detaches{0}else{self.owner.next_release_allocation_bytes().map_err(crate::ValueError::from)?},depth:self.owner.next_release_depth_demand().map_err(crate::ValueError::from)?,..Default::default()})}
        Ok(crate::RetirementDemand {
            copy_bytes: self.next_selected_work_byte_demand(body)?,
            capacity_bytes: self.next_birth_bytes(body).ok_or_else(|| crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner, "original paged child lacks a birth quote"))?,
            release_bytes: self.next_close_byte_demand().unwrap_or(0),
            depth: self.next_depth_demand()?,
        })
    }
    

    fn terminal_is_empty(&self) -> bool {
        self.released&&self.pending.is_none()
    }

    fn next_work_byte_demand(&self)->Result<usize,crate::ValueError> {Ok(if !self.released && !self.owner.is_empty() && !std::mem::needs_drop::<T>() { size_of::<T>() } else { 0 })}
    fn next_selected_work_byte_demand(&self,maximum_body_bytes:usize)->Result<usize,crate::ValueError> {
        let atom=self.next_work_byte_demand()?;
        if maximum_body_bytes<atom{return Ok(if self.next_birth_bytes(maximum_body_bytes).is_some_and(|bytes|bytes!=0){0}else{atom})}
        let width=size_of::<T>();
        Ok(if width==0||atom==0{0}else{(maximum_body_bytes/width).min(self.owner.len())*width})
    }

    fn allows_admitted_narrow_work(&self)->bool { !self.released&&!self.owner.is_empty()&&!std::mem::needs_drop::<T>()&&self.owner.get(self.owner.len()-1).is_some_and(|value|value.retirement_birth_bytes().is_some_and(|bytes|bytes!=0)) }

    fn next_close_byte_demand(&self) -> Option<usize> {
        if let Some(page)=self.detached.as_ref(){return Some(page.capacity()*size_of::<T>())}
        if self.released || !self.owner.is_empty() || self.owner.terminal_is_empty() || self.owner.next_release_detaches(crate::list::PAGE_BYTES).ok()? {
            Some(0)
        } else {
            self.owner.next_release_allocation_bytes().ok()
        }
    }
    fn next_birth_bytes(&self, maximum_bytes: usize) -> Option<usize> {
        if self.released || self.owner.is_empty() || (!std::mem::needs_drop::<T>() && size_of::<T>() != 0 && maximum_bytes >= size_of::<T>()) { Some(0) }
        else { self.owner.get(self.owner.len() - 1)?.retirement_birth_bytes() }
    }
    fn terminal_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
}
impl<T: RetireOwned, const N: usize> PagedListRetirement<T, N> {
    /// 🛡️ Retires a list of flat no-drop elements page by page (the generalisation of `from_octets`); a list of any other element is handed back unchanged.
    #[doc(hidden)]
    pub fn from_plain_pages(owner: crate::list::PagedList<T,N>) -> Result<Self, crate::list::PagedList<T,N>> {
        if !plain_elements::<T>() { return Err(owner) }
        Ok(Self { owner: ManuallyDrop::new(owner), released: false, octet_pages: true, pending: ManuallyDrop::new(None), detached: None })
    }
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{let grant=effect.grant();
        if self.released{return RetirementStep::Complete(0)}if grant.maximum_items==0||effect.maximum_work_units()==0{return RetirementStep::BudgetExhausted}
        if self.detached.is_some(){let demand=match self.next_demand(body){Ok(demand)=>demand,Err(error)=>return RetirementStep::Failure(error.into(),0)};if !crate::retained_clone::retained_clone_grant_admits(grant,demand){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};let page=self.detached.take().expect("detached page checked");let released_bytes=self.owner.release_detached_page(page);return RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,released_bytes,..Default::default()},work)}if self.pending.is_some(){return retirement_input_step(&mut self.pending,effect)}
        if !self.owner.is_empty()&&!std::mem::needs_drop::<T>()&&size_of::<T>()!=0&&T::retirement_element_copy_bytes()==size_of::<T>(){
          let turn=if self.octet_pages { self.owner.discard_plain_tail_page(effect) } else { self.owner.discard_plain_tail(effect) };
          return match turn.result{Ok(p)if p!=Default::default()=>RetirementStep::Progress(p,turn.work),Ok(_)=>RetirementStep::BudgetExhausted,Err(error)=>RetirementStep::Failure(error.into(),turn.work)}
        }
        if !self.owner.is_empty(){let demand=match self.next_demand(body){Ok(demand)=>demand,Err(error)=>return RetirementStep::Failure(error.into(),0)};if !crate::retained_clone::retained_clone_grant_admits(grant,demand){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};*self.pending=self.owner.pop();return RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)}
        if self.owner.terminal_is_empty(){let demand=match self.next_demand(body){Ok(demand)=>demand,Err(error)=>return RetirementStep::Failure(error.into(),0)};if !crate::retained_clone::retained_clone_grant_admits(grant,demand){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};unsafe{ManuallyDrop::drop(&mut self.owner)};self.released=true;return RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)}
        if self.owner.next_release_detaches(crate::list::PAGE_BYTES).unwrap_or(false){let demand=match self.next_demand(body){Ok(demand)=>demand,Err(error)=>return RetirementStep::Failure(error.into(),0)};if !crate::retained_clone::retained_clone_grant_admits(grant,demand){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};let Some(page)=self.owner.detach_empty_page()else{return RetirementStep::Failure(crate::ValueError::literal(crate::ValueRefusalKind::InvariantViolated,"quoted page detach lost its page").into(),work)};self.detached=Some(page);return RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)}
        let turn=self.owner.release_empty_page(effect);match turn.result{Ok(crate::list::PagedListReleaseOutcome::Denied)=>RetirementStep::BudgetExhausted,Ok(crate::list::PagedListReleaseOutcome::Ready(progress))=>RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:usize::from(progress.progressed),copied_bytes:progress.placed_bytes,released_bytes:progress.released_allocation_bytes,..Default::default()},turn.work),Err(crate::list::PagedListReleaseFailure::Work(error))=>RetirementStep::Failure(error.into(),turn.work),Err(crate::list::PagedListReleaseFailure::Release(error))=>RetirementStep::Failure(crate::ValueError::from(error).into(),turn.work)}
    }
}


impl<T: RetireOwned, const N: usize> Drop for PagedListRetirement<T, N> {
    fn drop(&mut self) {
        assert!(unsettled_drop_allowed()|| self.released, "paged list retired before terminal-empty");
    }
}

impl<T: RetireOwned, const N: usize> RetireOwned for crate::list::PagedList<T, N> {
    type RetirementCursor=PagedListRetirement<T, N>;
    fn retirement_seed(self)->Self::RetirementCursor{
        PagedListRetirement { owner: ManuallyDrop::new(self), released: false, octet_pages: false, pending:ManuallyDrop::new(None), detached:None }}
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<PagedListRetirement<T, N>>()) }
    fn retirement_cold_bytes(&self)->Option<usize>{
        if !std::mem::needs_drop::<T>(){return (T::retirement_element_copy_bytes()!=0||size_of::<T>()==0).then(||self.allocated_bytes())}
        if self.len()>collection::COLD_ELEMENT_SCAN{return None}
        self.iter().try_fold(self.allocated_bytes(),|sum,element|sum.checked_add(element.retirement_cold_bytes()?))
    }
    fn retirement_cold_release(self)->Result<usize,Self>{
        let Some(quote)=self.retirement_cold_bytes()else{return Err(self)};
        if !std::mem::needs_drop::<T>(){drop(self);return Ok(quote)}
        let mut sum=self.allocated_bytes();
        for element in self{sum=sum.saturating_add(match element.retirement_cold_release(){Ok(bytes)=>bytes,Err(_)=>unreachable!("a cold quote covers every element")})}
        Ok(sum)
    }
    fn controlled_retirement_supported() -> bool { true }
}


#[doc(hidden)]
pub struct OwnedAtomicU64Retirement(Option<std::sync::atomic::AtomicU64>);
impl RetireOwned for std::sync::atomic::AtomicU64{
 type RetirementCursor=OwnedAtomicU64Retirement;
    fn retirement_seed(self)->Self::RetirementCursor{OwnedAtomicU64Retirement(Some(self))}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<OwnedAtomicU64Retirement>())}
 fn controlled_retirement_supported()->bool{true}
}
impl RetirementCursor for OwnedAtomicU64Retirement{
 native_retirement_reply!();
 fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(u64::from(self.0.is_some()))}
 fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{Ok(crate::RetirementDemand{copy_bytes:if self.0.is_some(){size_of::<Option<std::sync::atomic::AtomicU64>>()}else{0},depth:usize::from(self.0.is_some()),..Default::default()})}
 
 fn terminal_is_empty(&self)->bool{self.0.is_none()}
 fn terminal_release_bytes(&self)->Option<usize>{self.0.is_none().then_some(size_of::<Self>())}
}
impl OwnedAtomicU64Retirement{
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{let grant=effect.grant();if self.0.is_none(){return RetirementStep::Complete(0)}let demand=self.next_demand(0).expect("atomic owner header demand");if effect.maximum_work_units()==0||grant.maximum_items==0||!crate::retained_clone::retained_clone_grant_admits(grant,demand){return RetirementStep::BudgetExhausted}let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};self.0=None;RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)}
}


































