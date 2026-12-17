//! 🌱️ A paid stable destination for one original Source stock claim.
use super::*;
use semio_framework_value_control_contract::{OriginalWorkBindingIdentity,RetainedAllocationEffect};
use semio_framework_value_retained_clone::{RetirementDemand,RetainedCloneStep};
fn same_source(binding:&OriginalWorkBindingIdentity,effect:&RetainedAllocationEffect<'_>)->bool{matches!((binding.source_turn(),effect.work_source_turn()),(Some(original),Some(current)) if original.issuer()==current.issuer())}

/// 🌱️ Holds the actual initialized allocation until publication or cancellation.
pub struct OriginalStockSlotBirth<I:OriginalReturnOrigin>{backing:Option<Box<Option<OriginalReturnStockClaim<I>>>>,binding:Option<OriginalWorkBindingIdentity>}
impl<I:OriginalReturnOrigin> Default for OriginalStockSlotBirth<I>{fn default()->Self{Self{backing:None,binding:None}}}
impl<I:OriginalReturnOrigin> OriginalStockSlotBirth<I>{
 /// 📏️ Quotes the selected allocation or subsequent slot publication.
 pub fn demand(&self)->RetirementDemand{
  let copy=if self.backing.is_none(){std::mem::size_of::<Option<Box<Option<OriginalReturnStockClaim<I>>>>>()+std::mem::size_of::<Option<OriginalWorkBindingIdentity>>()}else{std::mem::size_of::<Option<OriginalStockSlot<I>>>()+std::mem::size_of::<Self>()};
  let size=if self.backing.is_none(){std::mem::size_of::<Option<OriginalReturnStockClaim<I>>>()}else{0};
  RetirementDemand{copy_bytes:copy,capacity_bytes:size,release_bytes:size,depth:1}
 }
 /// 🫴️ Allocates under original Work, then separately publishes the same stable slot.
 pub fn advance(&mut self,output:&mut Option<OriginalStockSlot<I>>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  if effect.work_source_turn().is_none()||self.binding.as_ref().is_some_and(|b|!same_source(b,effect)){return Err(bad())}
  if output.is_some(){return Err(bad())}
  let d=self.demand();let g=effect.grant();if !semio_framework_value_control_contract::retained_clone_grant_admits(g,d)||effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(P::default()))}
  if self.backing.is_none()&&effect.actual().is_some(){return Err(bad())}
  if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(P::default()))}
  if self.backing.is_none(){
   let layout=std::alloc::Layout::new::<Option<OriginalReturnStockClaim<I>>>();*effect.actual()=Some(0);
   let pointer=unsafe{std::alloc::alloc(layout)}.cast::<Option<OriginalReturnStockClaim<I>>>();if pointer.is_null(){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"original stock slot allocation failed"))}
   unsafe{pointer.write(None)};self.backing=Some(unsafe{Box::from_raw(pointer)});self.binding=Some(OriginalWorkBindingIdentity::from_effect(effect));*effect.actual()=Some(layout.size());
   Ok(RetainedCloneStep::Progress(P{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:layout.size(),..Default::default()}))
  }else{
   *output=Some(OriginalStockSlot{backing:self.backing.take(),binding:self.binding.take()});
   Ok(RetainedCloneStep::Complete(P{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
  }
 }
 /// 📏️ Quotes the actual empty backing and resident fields for cancellation.
 pub fn cancel_demand(&self)->RetirementDemand{close_demand(&self.backing,&self.binding)}
 /// ♻️ Returns a partially born empty slot to the same Source.
 pub fn cancel(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  if self.backing.is_none(){return Ok(RetainedCloneStep::Complete(P::default()))}
  close(&mut self.backing,&mut self.binding,effect)
 }
 pub fn terminal_is_empty(&self)->bool{self.backing.is_none()&&self.binding.is_none()}
}
impl<I:OriginalReturnOrigin> Drop for OriginalStockSlotBirth<I>{fn drop(&mut self){semio_framework_trace::assert_terminal_or_failed(self.terminal_is_empty(),"original stock slot birth retains its backing")}}
/// 🧺 Stable Source-bound claim destination; empty backing must retire on its original Source.
pub struct OriginalStockSlot<I:OriginalReturnOrigin>{backing:Option<Box<Option<OriginalReturnStockClaim<I>>>>,binding:Option<OriginalWorkBindingIdentity>}
impl<I:OriginalReturnOrigin> OriginalStockSlot<I>{
 /// 🫴️ Transfers the original scope claim into this stable destination under its same Source.
 pub fn transfer(&mut self,budget:&mut OriginalReturnBudget<I>,loan:&mut OriginalReturnScopeLoan<I>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<P>,ValueError>{
  if self.binding.as_ref().is_none_or(|b|!same_source(b,effect))||budget.origin.and_then(|origin|origin.source_turn())!=effect.work_source_turn(){return Err(bad())}
  let target=self.backing.as_deref_mut().ok_or_else(bad)?;if target.is_some(){return Err(bad())}
  let copy=original_return_scope_transfer_copy_bytes::<I>();let d=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
  if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
  budget.transfer_scope_credit(loan,target)?;Ok(Some(P{copied_items:1,copied_bytes:copy,..Default::default()}))
 }
 /// 📏️ Checks this exact claim row against the measured original release liability.
 pub fn qualifies_release(&self,budget:&OriginalReturnBudget<I>,effect:&RetainedAllocationEffect<'_>,required:usize)->Result<bool,ValueError>{
  if self.binding.as_ref().is_none_or(|b|!same_source(b,effect))||budget.origin.and_then(|origin|origin.source_turn())!=effect.work_source_turn(){return Err(bad())}
  let slot=self.backing.as_deref().ok_or_else(bad)?;let claim=slot.as_ref().ok_or_else(bad)?;
  budget.qualify_stock_destination(claim,slot as *const Option<OriginalReturnStockClaim<I>> as usize,std::mem::size_of::<Option<OriginalReturnStockClaim<I>>>())?;
  Ok(budget.stock_remaining(claim)?.release_bytes>=u64::try_from(required).map_err(|_|bad())?)
 }
 /// 📦️ Moves the stable owner and its live claim without changing the claim destination.
 pub fn transfer_owner(source:&mut Option<Self>,target:&mut Option<Self>,budget:&OriginalReturnBudget<I>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<P>,ValueError>{
  if target.is_some(){return Err(bad())}let owner=source.as_ref().ok_or_else(bad)?;
  if owner.binding.as_ref().is_none_or(|b|!same_source(b,effect))||budget.origin.and_then(|origin|origin.source_turn())!=effect.work_source_turn(){return Err(bad())}
  let slot=owner.backing.as_deref().ok_or_else(bad)?;let claim=slot.as_ref().ok_or_else(bad)?;
  budget.qualify_stock_destination(claim,slot as *const Option<OriginalReturnStockClaim<I>> as usize,std::mem::size_of::<Option<OriginalReturnStockClaim<I>>>())?;
  let copy=2*std::mem::size_of::<Option<Self>>();let d=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
  if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
  *target=source.take();Ok(Some(P{copied_items:1,copied_bytes:copy,..Default::default()}))
 }
    /// 📏️ Quotes the original receiving-scope claim handoff.
    pub fn return_scope_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:original_return_scope_transfer_copy_bytes::<I>(),depth:1,..Default::default()}}
 /// 🏠️ Returns the loaded stable claim to a vacant same-Source receiving scope.
 pub fn return_to_scope(&mut self,budget:&mut OriginalReturnBudget<I>,loan:&mut Option<OriginalReturnScopeLoan<I>>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<P>,ValueError>{
  if self.binding.as_ref().is_none_or(|b|!same_source(b,effect))||budget.origin.and_then(|origin|origin.source_turn())!=effect.work_source_turn(){return Err(bad())}
  let slot=self.backing.as_deref_mut().ok_or_else(bad)?;if slot.is_none()||loan.is_some(){return Err(bad())}
  let copy=original_return_scope_transfer_copy_bytes::<I>();let d=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
  if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
  budget.import_scope_credit(slot,loan)?;Ok(Some(P{copied_items:1,copied_bytes:copy,..Default::default()}))
 }
 /// 📤️ Rebinds and moves the original claim into an empty stable destination.
 pub fn transfer_out(&mut self,budget:&mut OriginalReturnBudget<I>,target:&mut Option<OriginalReturnStockClaim<I>>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<P>,ValueError>{
  if self.binding.as_ref().is_none_or(|b|!same_source(b,effect))||budget.origin.and_then(|origin|origin.source_turn())!=effect.work_source_turn()||target.is_some(){return Err(bad())}
  let source=self.backing.as_deref_mut().ok_or_else(bad)?;let from=source as *const Option<OriginalReturnStockClaim<I>> as usize;let to=target as *const Option<OriginalReturnStockClaim<I>> as usize;let claim=source.as_ref().ok_or_else(bad)?;
  budget.qualify_stock_destination(claim,from,std::mem::size_of::<Option<OriginalReturnStockClaim<I>>>())?;
  let copy=original_return_scope_transfer_copy_bytes::<I>();let d=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
  if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
  budget.rebind_stock_destination(claim,from,to,std::mem::size_of::<Option<OriginalReturnStockClaim<I>>>())?;*target=source.take();Ok(Some(P{copied_items:1,copied_bytes:copy,..Default::default()}))
 }
    /// 🪙️ Reports whether this stable destination still owns its claim.
    pub fn has_resident_claim(&self)->bool{self.backing.as_deref().is_some_and(Option::is_some)}
 /// 📏️ Quotes the actual empty backing and resident fields for close.
 pub fn close_demand(&self)->RetirementDemand{close_demand(&self.backing,&self.binding)}
 /// ♻️ Retires only an empty destination on its original Source.
 pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{close(&mut self.backing,&mut self.binding,effect)}
 pub fn terminal_is_empty(&self)->bool{self.backing.is_none()&&self.binding.is_none()}
}
impl<I:OriginalReturnOrigin> Drop for OriginalStockSlot<I>{fn drop(&mut self){semio_framework_trace::assert_terminal_or_failed(self.terminal_is_empty(),"original stock slot retains its backing")}}
fn close_demand<I:OriginalReturnOrigin>(backing:&Option<Box<Option<OriginalReturnStockClaim<I>>>>,binding:&Option<OriginalWorkBindingIdentity>)->RetirementDemand{if backing.is_none(){return RetirementDemand::default()}RetirementDemand{copy_bytes:std::mem::size_of_val(backing)+std::mem::size_of_val(binding),release_bytes:std::mem::size_of::<Option<OriginalReturnStockClaim<I>>>(),depth:1,..Default::default()}}
fn close<I:OriginalReturnOrigin>(backing:&mut Option<Box<Option<OriginalReturnStockClaim<I>>>>,binding:&mut Option<OriginalWorkBindingIdentity>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
 if backing.is_none(){return Ok(RetainedCloneStep::Complete(P::default()))}
 if binding.as_ref().is_none_or(|b|!same_source(b,effect))||backing.as_ref().is_some_and(|slot|slot.is_some()){return Err(bad())}
 let d=close_demand(backing,binding);let extent=d.release_bytes;let copy=d.copy_bytes;
 if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(P::default()))}
 drop(backing.take());*binding=None;Ok(RetainedCloneStep::Complete(P{copied_items:1,copied_bytes:copy,released_bytes:extent,..Default::default()}))
}
