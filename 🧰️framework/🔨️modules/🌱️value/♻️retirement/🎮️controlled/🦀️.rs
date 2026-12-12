//! 🎮️ Admitted typed-owner retirement with a native paged cursor frontier.

use super::{RetireOwned, RetirementCursor, RetirementStep};
use crate::{ValueError, ValueRefusalKind, list::PagedList, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
use std::mem::ManuallyDrop;


thread_local! { static ABANDONING: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
/// 🛑️ True while an explicit abandon releases nested owners whose close protocol can no longer run, so their terminal asserts stand down.
pub(crate) fn abandoning() -> bool { ABANDONING.with(|depth| depth.get() > 0) }

/// 🚦️ Keeps retained-owner exclusion inline and refuses contention without parking or allocating.
pub struct RetainedOwnerGate<T> { occupied:std::sync::atomic::AtomicBool,value:std::cell::UnsafeCell<T> }
unsafe impl<T:Send> Send for RetainedOwnerGate<T> {}
unsafe impl<T:Send> Sync for RetainedOwnerGate<T> {}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct RetainedOwnerGateBusy;
pub struct RetainedOwnerGateGuard<'a,T> {gate:&'a RetainedOwnerGate<T>,exclusive:std::marker::PhantomData<&'a mut T>}
impl<T> RetainedOwnerGate<T> {
    pub const fn new(value:T)->Self {Self{occupied:std::sync::atomic::AtomicBool::new(false),value:std::cell::UnsafeCell::new(value)}}
    pub fn try_lock(&self)->Result<RetainedOwnerGateGuard<'_,T>,RetainedOwnerGateBusy> {
        self.occupied.compare_exchange(false,true,std::sync::atomic::Ordering::Acquire,std::sync::atomic::Ordering::Relaxed).map(|_|RetainedOwnerGateGuard{gate:self,exclusive:std::marker::PhantomData}).map_err(|_|RetainedOwnerGateBusy)
    }
    /// 🪪️ Checks the actual borrowed guard without exposing the protected owner.
    pub fn owns_guard(&self,guard:&RetainedOwnerGateGuard<'_,T>)->bool{std::ptr::eq(self,guard.gate)}
    pub fn get_mut(&mut self)->&mut T {self.value.get_mut()}
    pub fn into_inner(self)->T {self.value.into_inner()}
}
impl<T> std::ops::Deref for RetainedOwnerGateGuard<'_,T> {type Target=T;fn deref(&self)->&T {unsafe{&*self.gate.value.get()}}}
impl<T> std::ops::DerefMut for RetainedOwnerGateGuard<'_,T> {fn deref_mut(&mut self)->&mut T {unsafe{&mut*self.gate.value.get()}}}
impl<T> Drop for RetainedOwnerGateGuard<'_,T> {fn drop(&mut self){self.gate.occupied.store(false,std::sync::atomic::Ordering::Release)}}

/// 🏛️ Erases only the owner type while preserving each independent retirement authority.
pub trait ErasedControlledRetirement: Send {
    /// 📥️ Lends the original caller reply into this actual controlled owner.
    fn step_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>;
    /// 🔁️ Recovers the same original child without replay.
    fn recover_step_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>;
    fn step_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>;
    fn recover_step_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>;

    fn requires_original_birth(&self)->bool;
    fn step_original_birth(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll;
    fn requires_original_control(&self)->bool;
    fn step_controlled(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,control:&mut dyn crate::OriginalRetirementControl)->crate::OriginalRetirementPoll;
    fn step_original(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll;
    fn next_demand(&self, maximum_body_bytes: usize) -> Result<crate::RetirementDemand, ValueError>;
    fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll;
    fn step_progress(&self) -> RetainedCloneProgress;
    fn last_turn_work(&self)->u128;
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError>;
    fn next_capacity_byte_demand(&self, maximum_body_bytes: usize) -> Result<usize, ValueError>;
    fn next_release_byte_demand(&self) -> Result<usize, ValueError>;
    fn next_depth_demand(&self) -> Result<usize, ValueError>;
    fn terminal_is_empty(&self) -> bool;
    fn frame_release_bytes(&self) -> usize;
}

/// 📏️ Borrows the exact frame allocation before original typed ownership transfers.
pub const fn controlled_retirement_birth_bytes<T: RetireOwned>() -> usize { size_of::<ControlledRetirement<T>>() }

/// 🎟️ Admits the exact typed frame before allocation and returns original ownership on refusal.
pub fn admit_controlled_retirement<T:RetireOwned>(value:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(Box<dyn ErasedControlledRetirement>,RetainedCloneProgress)>,ValueError>{let turn=admit_typed_controlled_retirement(value,effect);crate::RetainedWorkOutcome{result:turn.result.map(|owner|owner.map(|(owner,progress)|(owner as Box<dyn ErasedControlledRetirement>,progress))),work:turn.work}}

pub fn controlled_retirement_birth_demand<T:RetireOwned>(value:&T)->Result<crate::RetirementDemand,ValueError>{if !T::controlled_retirement_supported()||!value.retirement_ready(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"typed retirement owner is not ready"))}Ok(crate::RetirementDemand{copy_bytes:size_of::<Option<T>>()+size_of::<ControlledRetirement<T>>(),capacity_bytes:size_of::<ControlledRetirement<T>>(),depth:1,..Default::default()})}
mod empty_owner{
 use std::mem::size_of;
 pub trait Sealed:Sized{fn take_empty(&mut self)->Self;fn already_empty(&self)->bool;}
 impl<T> Sealed for Vec<T>{fn take_empty(&mut self)->Self{std::mem::take(self)}fn already_empty(&self)->bool{self.is_empty()&&(size_of::<T>()==0||self.capacity()==0)}}
 impl<T,const N:usize> Sealed for crate::list::PagedList<T,N>{fn take_empty(&mut self)->Self{std::mem::take(self)}fn already_empty(&self)->bool{self.terminal_is_empty()}}
}
/// 🥡️ Defining empty collections replace their original headers without arbitrary default callbacks.
pub trait RetainedEmptyOwner:RetireOwned+empty_owner::Sealed{}
impl<T:RetireOwned> RetainedEmptyOwner for Vec<T>{}
impl<T:RetireOwned,const N:usize> RetainedEmptyOwner for crate::list::PagedList<T,N>{}
fn admit_frame_slot(demand:crate::RetirementDemand,effect:&mut crate::RetainedAllocationEffect<'_>,layout:std::alloc::Layout)->Result<(Option<std::ptr::NonNull<u8>>,u128),(ValueError,u128)>{if effect.maximum_work_units()==0||effect.grant().maximum_items==0||!crate::retained_clone::retained_clone_grant_admits(effect.grant(),demand){return Ok((None,0))}if effect.actual().is_some(){return Err((ValueError::literal(ValueRefusalKind::InvariantViolated,"typed frame allocator marker occupied"),0))}
 let work=match super::record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return Err((error,work))};*effect.actual()=Some(0);let raw=unsafe{std::alloc::alloc(layout)};if !raw.is_null(){*effect.actual()=Some(layout.size())}let Some(pointer)=std::ptr::NonNull::new(raw)else{return Err((ValueError::literal(ValueRefusalKind::AllocationFailed,"typed retirement frame allocation failed"),work))};Ok((Some(pointer),work))
}
fn admit_frame<T:RetireOwned>(demand:crate::RetirementDemand,effect:&mut crate::RetainedAllocationEffect<'_>,take:impl FnOnce()->T)->crate::RetainedWorkOutcome<Option<(Box<ControlledRetirement<T>>,RetainedCloneProgress)>,ValueError>{let layout=std::alloc::Layout::new::<ControlledRetirement<T>>();match admit_frame_slot(demand,effect,layout){Err((error,work))=>crate::RetainedWorkOutcome{result:Err(error),work},Ok((None,work))=>crate::RetainedWorkOutcome{result:Ok(None),work},Ok((Some(pointer),work))=>{let owner=unsafe{pointer.cast::<ControlledRetirement<T>>().as_ptr().write(ControlledRetirement::retain(take()));Box::from_raw(pointer.cast::<ControlledRetirement<T>>().as_ptr())};crate::RetainedWorkOutcome{result:Ok(Some((owner,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:layout.size(),released_bytes:0}))),work}}}}
pub fn admit_typed_controlled_retirement<T:RetireOwned>(value:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(Box<ControlledRetirement<T>>,RetainedCloneProgress)>,ValueError>{let Some(original)=value.as_ref()else{return crate::RetainedWorkOutcome{result:Ok(None),work:0}};let demand=match controlled_retirement_birth_demand(original){Ok(demand)=>demand,Err(error)=>return crate::RetainedWorkOutcome{result:Err(error),work:0}};admit_frame(demand,effect,||value.take().expect("admitted typed frame source"))}
/// 👁️ Reads only the defining collection's empty-header witness.
pub fn empty_retirement_is_terminal<T:RetainedEmptyOwner>(value:&T)->bool{empty_owner::Sealed::already_empty(value)}
pub fn admit_empty_controlled_retirement<T:RetainedEmptyOwner>(value:&mut T,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(Box<ControlledRetirement<T>>,RetainedCloneProgress)>,ValueError>{if empty_owner::Sealed::already_empty(value){return crate::RetainedWorkOutcome{result:Ok(None),work:0}}let mut demand=match controlled_retirement_birth_demand(value){Ok(demand)=>demand,Err(error)=>return crate::RetainedWorkOutcome{result:Err(error),work:0}};demand.copy_bytes=size_of::<T>()+size_of::<ControlledRetirement<T>>();admit_frame(demand,effect,||empty_owner::Sealed::take_empty(value))}

impl<T: RetireOwned> crate::ErasedSnapshotRetirement for ControlledRetirement<T> {
    fn native_header_release(&self)->Option<crate::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{crate::RetirementHeaderRelease::native(self,0,0)})}
 fn close_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.step_into(body,effect,reply)}
 fn recover_close_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.recover_step_into(body,effect,reply)}
 fn close_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.step_original_into(original,body,effect,reply)}
 fn recover_close_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.recover_step_original_into(original,body,effect,reply)}
    fn requires_original_birth(&self)->bool{ControlledRetirement::requires_original_birth(self)}
    fn close_original_birth_step(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{ControlledRetirement::step_original_birth(self,original,grant)}
    fn requires_original_control(&self)->bool{ControlledRetirement::requires_original_control(self)}
    fn cold_close_quote(&self)->Option<(usize,u64)>{if !self.core.original_is_untouched(&*self.value){return None}self.value.as_ref()?.retirement_cold_bytes().filter(|bytes|*bytes<=super::COLD_RELEASE_CEILING_BYTES).map(|bytes|(bytes,1))}
    fn cold_close(&mut self)->Option<usize>{self.cold_close_quote()?;let value=self.value.take()?;match value.retirement_cold_release(){Ok(bytes)=>Some(bytes),Err(value)=>{self.value.0=Some(value);None}}}
    fn close_step_controlled(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,control:&mut dyn crate::OriginalRetirementControl)->crate::OriginalRetirementPoll{self.close_controlled(body,effect,control)}
    fn close_original_step(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.close_original_loan(original,body,effect)}
    fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{ControlledRetirement::next_computational_work(self,body)}
    fn next_demand(&self, body: usize) -> Result<crate::RetirementDemand, ValueError> { ControlledRetirement::next_demand(self, body) }
    fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll {self.step(body,effect)}
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Self::next_copy_byte_demand(self) }
    fn next_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> { Self::next_capacity_byte_demand(self, copy) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Self::next_release_byte_demand(self) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Self::next_depth_demand(self) }

    fn terminal_is_empty(&self) -> bool { Self::terminal_is_empty(self) }
}

pub use semio_framework_value_retirement_frontier::borrowed_child_step;
use semio_framework_value_retirement_frontier::{ControlledCore,Invoke,OriginalSlot,Reserve,refusal};

/// 🧷️ Presents the original owner slot to the shared frontier machine without exposing the owner type.
struct Slot<T>(Option<T>);
impl<T> std::ops::Deref for Slot<T>{type Target=Option<T>;fn deref(&self)->&Option<T>{&self.0}}
impl<T> std::ops::DerefMut for Slot<T>{fn deref_mut(&mut self)->&mut Option<T>{&mut self.0}}

impl<T:RetireOwned> OriginalSlot for Slot<T>{
    fn present(&self)->bool{self.0.is_some()}
    fn ready(&self)->bool{self.0.as_ref().is_none_or(RetireOwned::retirement_ready)}
    fn supported(&self)->bool{T::controlled_retirement_supported()}
    fn birth_demand(&self)->Result<crate::RetirementDemand,ValueError>{match &self.0{Some(value)=>super::retirement_cursor_birth_demand(value),None=>Err(refusal("controlled retirement has no original to quote"))}}
    fn cold_bytes(&self)->Option<usize>{self.0.as_ref()?.retirement_cold_bytes().filter(|bytes|*bytes<=super::COLD_RELEASE_CEILING_BYTES)}
    fn cold_drop(&mut self)->Option<usize>{match self.0.take()?.retirement_cold_release(){Ok(bytes)=>Some(bytes),Err(value)=>{self.0=Some(value);None}}}
    fn admit(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(Box<dyn RetirementCursor>,RetainedCloneProgress)>>{super::admit_retirement_cursor(&mut self.0,effect)}
}

/// 🎮️ Owns one original typed value inline beside the non-generic retirement frontier.
pub struct ControlledRetirement<T: RetireOwned> {
    value: ManuallyDrop<Slot<T>>,
    core: ControlledCore,
}

impl<T: RetireOwned> ControlledRetirement<T> {
    /// 🌱️ Creates an empty inline owner with no retained retirement frontier.
    pub fn empty()->Self {Self{value:ManuallyDrop::new(Slot(None)),core:ControlledCore::new()}}

    /// 🧭️ Borrows the original slot without changing its retirement state.
    pub fn original_slot(&self)->&Option<T>{&self.value}

    /// ✍️ Borrows the original slot only before a frontier has taken custody.
    pub fn original_slot_mut(&mut self)->Option<&mut Option<T>>{if self.core.can_surrender_original()&&self.core.close_invocation.is_none()&&self.core.child_reply.is_none()&&self.core.child_work.is_none(){Some(&mut self.value)}else{None}}

    /// 🆕️ Retains the input inline without constructing a retirement scaffold.
    pub fn new(value: T) -> Result<Self, (ValueError, T)> {
        if !T::controlled_retirement_supported() { return Err((ValueError::literal(ValueRefusalKind::UnsupportedOwner, "typed owner has no controlled retirement authority"), value)); }
        Ok(Self::retain(value))
    }

    /// 🫴️ Keeps an unfinished original inline so unsupported retirement can refuse without losing custody.
    pub fn retain(value:T)->Self {Self{value:ManuallyDrop::new(Slot(Some(value))),core:ControlledCore::new()}}

    /// 👁️ Borrows the original typed owner before retirement cursor construction.
    pub fn original(&self) -> Option<&T> { self.value.as_ref() }
    /// 🔒️ Quotes whether the original can transfer before any retirement scaffold is retained.
    pub fn original_is_untouched(&self) -> bool { self.core.original_is_untouched(&*self.value) }
    /// ✍️ Mutates the original typed owner before retirement cursor construction.
    pub fn original_mut(&mut self) -> Option<&mut T> { self.value.as_mut() }
    /// 🎁️ Transfers an untouched original while retaining its empty admitted frame.
    pub fn take_original(&mut self) -> Option<T> { if self.core.can_surrender_original() { self.value.take() } else { None } }

    /// 🎰️ Reserves one frontier cursor slot through the caller's reservation strategy, recording the physical receipt of the turn.
    pub fn reserve_cursor_slot(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>,reserve:Reserve<'_>)->Result<Option<RetainedCloneStep>,ValueError>{self.core.reserve_cursor_slot_with(effect,reserve)}
    /// 🪑️ Reports whether the next cursor push already owns its reserved slot.
    pub fn has_reserved_slot(&self) -> bool { self.core.cursors.has_reserved_slot() }
    pub fn terminal_is_empty(&self) -> bool { self.core.terminal_is_empty(&*self.value) }
    /// 🛑️ Releases a close that can no longer progress: the memory is dropped, never leaked, and the unbalanced retirement is the caller's typed refusal to report.
    pub fn abandon(mut self) {
        ABANDONING.with(|depth| depth.set(depth.get() + 1));
        let released = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { ManuallyDrop::drop(&mut self.value); self.core.abandon_release(); }));
        ABANDONING.with(|depth| depth.set(depth.get() - 1));
        std::mem::forget(self);
        drop(released);
    }

    /// 🔂️ Visits only the original active child once and preserves one actual body hint.
    pub fn next_demand(&self, body:usize)->Result<crate::RetirementDemand,ValueError>{self.core.next_demand(&*self.value,body)}
    /// ⛽️ Quotes the selected native retirement operation or its original child.
    pub fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{self.core.next_computational_work(&*self.value,body)}
    /// 🧩️ Borrows all currencies from the same selected source, structural birth, payload or physical release event.
    pub fn selected_demand(&self,body:usize)->Result<crate::RetirementDemand,ValueError>{self.next_demand(body)}
    /// 🧷️ Loans the original typed frontier while its complete selected quote is admitted or refused.
    pub fn select(&mut self,body:usize)->Result<crate::RetirementSelection<'_,Self>,ValueError>{crate::select_retirement_cursor(self,body)}
    /// 🧮️ Borrows the active payload work without charging future constructor movement as input copying.
    pub fn next_copy_byte_demand(&self) -> Result<usize, ValueError> {Ok(self.next_demand(self.core.close_body.unwrap_or(0))?.copy_bytes)}
    /// ⏭️ Exposes the next complete constructor allocation before the caller grants it.
    pub fn next_capacity_byte_demand(&self, maximum_body_bytes: usize) -> Result<usize, ValueError> {Ok(self.next_demand(maximum_body_bytes)?.capacity_bytes)}
    /// 📦️ Exposes the next complete physical release before the caller grants it.
    pub fn next_release_byte_demand(&self) -> Result<usize, ValueError> {Ok(self.next_demand(self.core.close_body.unwrap_or(0))?.release_bytes)}
    /// 🪆️ Borrows the per-turn nesting depth of the top cursor; the explicit paged frontier is heap-iterative and never counts as call depth.
    pub fn next_depth_demand(&self) -> Result<usize, ValueError> {Ok(self.next_demand(self.core.close_body.unwrap_or(0))?.depth)}

    pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step(&mut *self.value,body,effect)}
    fn requires_original_control(&self)->bool{self.core.requires_original_control(&*self.value)}
    fn close_controlled(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,control:&mut dyn crate::OriginalRetirementControl)->crate::OriginalRetirementPoll{self.core.close_controlled(&mut *self.value,body,effect,control)}
    fn close_original_loan(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.close_original_loan(&mut *self.value,original,body,effect)}

    /// 📬️ Drives one defining child producer while its actual reply stays in this frontier.
    pub fn step_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.core.step_reply(&mut *self.value,None,body,effect,reply,false)}
    /// 🔁️ Recovers the same original action and any reply recorded before unwind.
    pub fn recover_step_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.core.step_reply(&mut *self.value,None,body,effect,reply,true)}
    pub fn step_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.core.step_reply(&mut *self.value,Some(original),body,effect,reply,false)}
    pub fn recover_step_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.core.step_reply(&mut *self.value,Some(original),body,effect,reply,true)}

    /// ⏲️ Actual work of the most recent invoked turn, including genuine failed actions.
    pub fn last_turn_work(&self)->u128{self.core.last_work}
    /// 🧾️ The physical receipt of the last original turn, including a retained allocation on failure.
    pub fn step_progress(&self) -> RetainedCloneProgress { self.core.step_progress }
    /// 👶️ Selects only the live frontier cursor that already owns the original birth.
    pub fn requires_original_birth(&self)->bool{self.core.requires_original_birth(&*self.value)}
    /// 🧵️ Drives the selected birth directly through the original loan before any ordinary effect.
    pub fn step_original_birth(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{self.core.step_original_birth(&mut *self.value,original,grant)}
}




impl<T: RetireOwned> Drop for ControlledRetirement<T> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "controlled retirement abandoned before terminal-empty");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.value); self.core.release(); } }
    }
}

impl<T: RetireOwned> ErasedControlledRetirement for ControlledRetirement<T> {
 fn step_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{ControlledRetirement::step_into(self,body,effect,reply)}
 fn recover_step_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{ControlledRetirement::recover_step_into(self,body,effect,reply)}
 fn step_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{
  ControlledRetirement::step_original_into(self,original,body,effect,reply)
 }
 fn recover_step_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{ControlledRetirement::recover_step_original_into(self,original,body,effect,reply)}

    fn requires_original_birth(&self)->bool{ControlledRetirement::requires_original_birth(self)}
    fn step_original_birth(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{ControlledRetirement::step_original_birth(self,original,grant)}
    fn requires_original_control(&self)->bool{ControlledRetirement::requires_original_control(self)}
    fn step_controlled(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,control:&mut dyn crate::OriginalRetirementControl)->crate::OriginalRetirementPoll{let grant=effect.grant();crate::ErasedSnapshotRetirement::close_step_controlled(self,body,&mut effect.nested(grant),control)}
    fn step_original(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{
        let grant=effect.grant();
        crate::ErasedSnapshotRetirement::close_original_step(self,original,body,&mut effect.nested(grant))
    }
    fn next_demand(&self, body: usize) -> Result<crate::RetirementDemand, ValueError> { ControlledRetirement::next_demand(self, body) }
    fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{ControlledRetirement::step(self,body,effect)}
    fn step_progress(&self) -> RetainedCloneProgress { ControlledRetirement::step_progress(self) }
    fn last_turn_work(&self)->u128{ControlledRetirement::last_turn_work(self)}
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { ControlledRetirement::next_copy_byte_demand(self) }
    fn next_capacity_byte_demand(&self, maximum_body_bytes: usize) -> Result<usize, ValueError> { ControlledRetirement::next_capacity_byte_demand(self, maximum_body_bytes) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { ControlledRetirement::next_release_byte_demand(self) }
    fn terminal_is_empty(&self) -> bool { ControlledRetirement::terminal_is_empty(self) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { ControlledRetirement::next_depth_demand(self) }
    fn frame_release_bytes(&self) -> usize { size_of::<Self>() }
}

impl<T: RetireOwned> RetireOwned for ControlledRetirement<T> {
    fn retirement_ready(&self)->bool{self.value.as_ref().is_none_or(RetireOwned::retirement_ready)}
    type RetirementCursor=Self;
    fn retirement_seed(self)->Self::RetirementCursor{self}
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
    fn controlled_retirement_supported()->bool{crate::retirement::support::controlled_retirement_supported::<Self>()}fn controlled_retirement_supported_in(path:&crate::retirement::RetirementSupport<'_>)->bool{path.supports::<T>()}
}

impl<T: RetireOwned> RetirementCursor for ControlledRetirement<T> {
    native_retirement_reply!();
    fn requires_original_control(&self)->bool{ControlledRetirement::requires_original_control(self)}
    fn close_step_controlled(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,control:&mut dyn crate::OriginalRetirementControl)->RetirementStep{let grant=effect.grant();super::erased_cursor_turn(crate::ErasedSnapshotRetirement::close_step_controlled(self,body,&mut effect.nested(grant),control))}
    fn close_original_step(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{let grant=effect.grant();super::erased_cursor_turn(crate::ErasedSnapshotRetirement::close_original_step(self,original,body,&mut effect.nested(grant)))}
    fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{ControlledRetirement::next_computational_work(self,body)}
    fn next_demand(&self, body: usize) -> Result<crate::RetirementDemand, ValueError> { ControlledRetirement::next_demand(self, body) }
    
    fn terminal_is_empty(&self) -> bool { ControlledRetirement::terminal_is_empty(self) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { ControlledRetirement::next_depth_demand(self) }
    fn next_work_byte_demand(&self)->Result<usize,ValueError> {self.next_copy_byte_demand()}
    fn next_selected_work_byte_demand(&self,body:usize)->Result<usize,ValueError> {Ok(self.selected_demand(body)?.copy_bytes)}
    fn allows_admitted_narrow_work(&self)->bool{true}
    fn next_close_byte_demand(&self) -> Option<usize> { self.next_release_byte_demand().ok() }
    fn next_birth_bytes(&self, maximum_bytes: usize) -> Option<usize> { self.next_capacity_byte_demand(maximum_bytes).ok() }
    fn terminal_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
}
impl<T: RetireOwned> ControlledRetirement<T> {
 fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{super::erased_cursor_turn(self.step(body,effect))}
}





