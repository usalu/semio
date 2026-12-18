//! 📮️ Actor-local owners return to their exact pinned Source-funded home before settlement.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
use std::mem::{ManuallyDrop,size_of};
fn refused()->ValueError{ValueError::literal(ValueRefusalKind::OwnershipLimit,"actor return differs from its actual Source or pinned donor")}
/// 📮️ One Source prepays the exact inline home replacement and the exact caller donor reset.
#[repr(C)]
#[derive(Clone,Copy)]
struct ActorReturnMetadata{written:bool,binding:Option<OriginalSourceBinding>,address:usize,donor_address:usize}
#[repr(C)]
struct ActorReturnTarget<T>{owner:Option<T>,borrowed:bool,metadata:ActorReturnMetadata}
pub struct OriginalActorReturnSlot<T>{target:ManuallyDrop<ActorReturnTarget<T>>,home:ManuallyDrop<semio_framework_job::OriginalCallerReturnPlace>,donor:ManuallyDrop<semio_framework_job::OriginalCallerReturnPlace>,metadata:ManuallyDrop<semio_framework_job::OriginalCallerReturnPlace>}
impl<T> OriginalActorReturnSlot<T>{
 pub const fn empty()->Self{Self{target:ManuallyDrop::new(ActorReturnTarget{owner:None,borrowed:false,metadata:ActorReturnMetadata{written:false,binding:None,address:0,donor_address:0}}),home:ManuallyDrop::new(semio_framework_job::OriginalCallerReturnPlace::empty()),donor:ManuallyDrop::new(semio_framework_job::OriginalCallerReturnPlace::empty()),metadata:ManuallyDrop::new(semio_framework_job::OriginalCallerReturnPlace::empty())}}
 pub fn peek(&self)->Option<&T>{if self.target.borrowed{None}else{self.target.owner.as_ref()}}
 /// ✏️ Mutably borrows the settled owner in place at its pinned address.
 pub fn peek_mut(&mut self)->Option<&mut T>{if self.target.borrowed{None}else{self.target.owner.as_mut()}}
 /// 📬️ Whether a written return still needs its Source receipts settled.
 pub fn return_is_pending(&self)->bool{self.target.metadata.written||(self.metadata.is_admitted()&&self.target.metadata.donor_address==0)}
 /// 📍️ Whether the pinned donor must remain in place for this slot.
 pub fn donor_is_referenced(&self)->bool{self.target.metadata.donor_address!=0}
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;let m=self.target.metadata;if m.address!=0&&m.address!=self as*const Self as usize||m.binding.is_some_and(|binding|!binding.matches(cx)){return Err(refused().into())}if self.metadata.is_admitted(){self.metadata.qualify_sized(cx,&self.target.metadata as*const ActorReturnMetadata as usize,size_of::<ActorReturnMetadata>())?;}Ok(())}
 fn pay(cx:&mut StepContext<'_>,bytes:usize)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if (if cx.original_retirement_active(){cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()})||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0||cx.fuel_remaining()==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)}
 fn prepare(place:&mut semio_framework_job::OriginalCallerReturnPlace,address:usize,bytes:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !place.is_admitted()&&!place.admit_sized(cx,address,bytes)?{return Ok(false)}place.qualify_sized(cx,address,bytes)?;if !place.capture_is_preissued()&&!place.preissue_capture(cx,address,bytes)?{return Ok(false)}Ok(true)}
 /// 🎟️ An empty home is still an acquired loan; all owner placement follows the final fallible receipt.
 pub fn lend_step(&mut self,out:&mut Option<T>,acquired:&mut bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if *acquired||out.is_some()||self.target.borrowed{return Err(refused().into())}
  if (self.target.metadata.written||(self.metadata.is_admitted()&&self.target.metadata.donor_address==0))&&!self.settle_step(cx)?{return Ok(false)}
  let address=self as*mut Self as usize;if self.target.metadata.address==0{if !Self::pay(cx,size_of::<Option<OriginalSourceBinding>>()+size_of::<usize>())?{return Ok(false)}self.target.metadata.address=address;self.target.metadata.binding=Some(OriginalSourceBinding::borrow(cx));}
  let donor=out as*mut Option<T> as usize;if self.target.metadata.donor_address==0{if !Self::pay(cx,size_of::<usize>())?{return Ok(false)}self.target.metadata.donor_address=donor;}if donor!=self.target.metadata.donor_address{return Err(refused().into())}
  let missing=usize::from(!self.home.is_admitted())+usize::from(!self.donor.is_admitted())+usize::from(!self.metadata.is_admitted());if missing>0&&!semio_framework_job::OriginalCallerReturnPlace::reserve_rows(cx,missing)?{return Ok(false)}
  let target=&*self.target as*const ActorReturnTarget<T> as usize;let metadata=&self.target.metadata as*const ActorReturnMetadata as usize;
  if !Self::prepare(&mut self.home,target,size_of::<ActorReturnTarget<T>>(),cx)?||!Self::prepare(&mut self.donor,donor,size_of::<Option<T>>(),cx)?||!Self::prepare(&mut self.metadata,metadata,size_of::<ActorReturnMetadata>(),cx)?{return Ok(false)}
  if !Self::pay(cx,size_of::<ActorReturnTarget<T>>()+size_of::<Option<T>>()+size_of::<bool>())?{return Ok(false)}let m=self.target.metadata;let old=std::mem::replace(&mut*self.target,ActorReturnTarget{owner:None,borrowed:true,metadata:m});*out=old.owner;*acquired=true;Ok(true)
 }
 /// ⚡️ Checks every refusal before the two preissued exact destination writes.
 fn validate_return(&self,out:&Option<T>)->Result<(),ValueError>{let m=self.target.metadata;if m.address!=self as*const Self as usize||m.donor_address!=out as*const Option<T> as usize||!self.target.borrowed||m.written||self.target.owner.is_some()||!self.home.capture_is_preissued()||!self.donor.capture_is_preissued()||!self.metadata.capture_is_preissued(){return Err(refused())}Ok(())}
 pub fn return_owner(&mut self,out:&mut Option<T>)->Result<(),ValueError>{self.validate_return(out)?;let mut m=self.target.metadata;m.written=true;*self.target=ActorReturnTarget{owner:out.take(),borrowed:false,metadata:m};Ok(())}
 /// 📤️ The final local observer bit follows every fallible Source and destination check.
 pub fn return_owner_step(&mut self,out:&mut Option<T>,written:&mut bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;self.validate_return(out)?;if *written{return Err(refused().into())}if !Self::pay(cx,size_of::<bool>())?{return Ok(false)}let mut m=self.target.metadata;m.written=true;*self.target=ActorReturnTarget{owner:out.take(),borrowed:false,metadata:m};*written=true;Ok(true)}
 fn settle_place(place:&mut semio_framework_job::OriginalCallerReturnPlace,address:usize,bytes:usize,written:bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if place.terminal_is_empty(){return Ok(true)}place.qualify_sized(cx,address,bytes)?;if !written&&place.capture_is_preissued()&&!place.cancel_preissued_capture(cx,address,bytes)?{return Ok(false)}place.settle_return(cx)}
 /// 🧾️ Preissued capture alone is not proof that the inline owner was actually written.
 pub fn settle_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.terminal_is_empty(){return Ok(true)}self.validate(cx)?;if self.target.borrowed{return Ok(false)}
  let m=self.target.metadata;let target=&*self.target as*const ActorReturnTarget<T> as usize;let metadata=&self.target.metadata as*const ActorReturnMetadata as usize;
  if !Self::settle_place(&mut self.home,target,size_of::<ActorReturnTarget<T>>(),m.written,cx)?||!Self::settle_place(&mut self.donor,m.donor_address,size_of::<Option<T>>(),m.written,cx)?{return Ok(false)}
  if m.written {if !self.metadata.capture_is_preissued(){return Err(refused().into())}let empty=self.target.owner.is_none();self.target.metadata=ActorReturnMetadata{written:false,binding:if empty{None}else{m.binding},address:if empty{0}else{m.address},donor_address:0};}
  if !self.metadata.terminal_is_empty(){if m.written||m.donor_address==0{return self.metadata.settle_return(cx)}if !Self::settle_place(&mut self.metadata,metadata,size_of::<ActorReturnMetadata>(),false,cx)?{return Ok(false)}}
  if !m.written&&(m.donor_address!=0||(m.address!=0&&self.target.owner.is_none())){let empty=self.target.owner.is_none();if !Self::pay(cx,size_of::<ActorReturnMetadata>())?{return Ok(false)}self.target.metadata=ActorReturnMetadata{written:false,binding:if empty{None}else{m.binding},address:if empty{0}else{m.address},donor_address:0};}Ok(true)
 }
 pub fn terminal_is_empty(&self)->bool{let m=self.target.metadata;self.target.owner.is_none()&&!self.target.borrowed&&!m.written&&self.home.terminal_is_empty()&&self.donor.terminal_is_empty()&&self.metadata.terminal_is_empty()&&m.binding.is_none()&&m.address==0&&m.donor_address==0}
}
impl<T> Drop for OriginalActorReturnSlot<T>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"actor inline return requires actual same-Source observation and controlled owner retirement")}}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::RetainedCloneGrant;
 fn clock()->Option<u64>{Some(1)}
 #[test]
 fn inline_return_uses_actual_source_claims_and_preserves_empty_loan_and_foreign_failure(){
  let grant=RetainedCloneGrant{maximum_items:100000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(681),Generation(1),grant,clock,1000000,100000);
  let mut foreign=OriginalJobFixtureCaller::admit(OperationId(682),Generation(1),grant,clock,1000000,100000);
  let mut slot=OriginalActorReturnSlot::<u64>::empty();let mut out=None;let mut acquired=false;
  assert!(!caller.turn(RetainedCloneGrant{maximum_items:0,..grant},|cx|slot.lend_step(&mut out,&mut acquired,cx)).unwrap());assert!(!acquired);assert!(slot.terminal_is_empty());
  for _ in 0..64{if caller.turn(grant,|cx|slot.lend_step(&mut out,&mut acquired,cx)).unwrap(){break}}assert!(acquired&&out.is_none());assert!(slot.peek().is_none());
  let mut wrong=Some(9);assert!(slot.return_owner(&mut wrong).is_err());assert_eq!(wrong,Some(9));out=Some(7);let mut written=false;assert!(foreign.turn(grant,|cx|slot.return_owner_step(&mut out,&mut written,cx)).is_err());assert_eq!(out,Some(7));assert!(!written);assert_eq!(foreign.receipt(),Default::default());assert!(!caller.turn(RetainedCloneGrant{maximum_items:0,..grant},|cx|slot.return_owner_step(&mut out,&mut written,cx)).unwrap());assert_eq!(out,Some(7));assert!(!written);assert_eq!(caller.receipt(),Default::default());assert!(caller.turn(grant,|cx|slot.return_owner_step(&mut out,&mut written,cx)).unwrap());assert!(written);assert!(out.is_none());assert_eq!(slot.peek(),Some(&7));assert!(slot.return_owner(&mut out).is_err());
  assert!(foreign.turn(grant,|cx|slot.settle_step(cx)).is_err());assert_eq!(slot.peek(),Some(&7));
  let mut settled=false;for _ in 0..64{if caller.turn(grant,|cx|slot.settle_step(cx)).unwrap(){settled=true;break}}assert!(settled);
  acquired=false;for _ in 0..64{if caller.turn(grant,|cx|slot.lend_step(&mut out,&mut acquired,cx)).unwrap(){break}}assert!(acquired);assert_eq!(out,Some(7));caller.turn(grant,|cx|{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<u64>>(),..Default::default()})?;cx.consume_fuel(1);out.take();Ok(())}).unwrap();slot.return_owner(&mut out).unwrap();
  caller.cancel().cancel_now();for _ in 0..64{if slot.terminal_is_empty(){break}caller.turn(grant,|cx|cx.with_original_retirement(|cx|slot.settle_step(cx))).unwrap();}assert!(slot.terminal_is_empty());drop(slot);caller.retire(grant);foreign.retire(grant);
 }
#[derive(Debug,PartialEq)]struct Big([u64;400]);
 /// 🧪️ One turn of the production lifecycle: a fresh donor, settle the returned owner, lend, and hand the owner back at the end.
 fn production_turn(caller:&mut OriginalJobFixtureCaller,slot:&mut OriginalActorReturnSlot<Big>,business:RetainedCloneGrant,epoch:u64,donors:&mut Vec<Box<Option<Big>>>)->Option<Box<Option<Big>>>{
  donors.push(Box::new(None));let mut acquired=false;let donor=donors.last_mut().unwrap();
  caller.refreshed_turn(business,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally()?;if !slot.settle_step(cx)?{return Ok(())}slot.lend_step(donor,&mut acquired,cx)?;Ok(())}).unwrap();
if acquired{donors.pop()}else{None}
 }
 #[test]
 fn retained_owner_returns_and_lends_again_on_every_later_turn_within_a_small_turn_grant(){
  let stock=RetainedCloneGrant{maximum_items:100000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
  for business in [RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<16,..stock}]{
   let mut caller=OriginalJobFixtureCaller::admit(OperationId(683),Generation(1),stock,clock,1000000,100000);
   let mut born=false;for _ in 0..32{caller.turn(OriginalJobFixtureCaller::table_birth(),|cx|{cx.bind_original_source_epoch(1)?;born=cx.admit_original_return_origin()?;Ok(())}).unwrap();if born{break}}assert!(born);
   let mut slot=OriginalActorReturnSlot::<Big>::empty();let mut parked=vec![];let mut epoch=1;
   for round in 0..300u64{
    let mut lent=None;for _ in 0..48{epoch+=1;lent=production_turn(&mut caller,&mut slot,business,epoch,&mut parked);if lent.is_some(){break}}
    let mut donor=lent.unwrap_or_else(||panic!("round {round} never settled and lent again within {business:?}"));
    assert_eq!(donor.take(),if round==0{None}else{Some(Big([(round-1)%7;400]))});*donor=Some(Big([round%7;400]));slot.return_owner(&mut donor).unwrap();parked.push(donor);
   }
   let mut lent=None;for _ in 0..48{epoch+=1;lent=production_turn(&mut caller,&mut slot,business,epoch,&mut parked);if lent.is_some(){break}}
   let mut donor=lent.unwrap();donor.take();slot.return_owner(&mut donor).unwrap();
   caller.cancel().cancel_now();for _ in 0..64{if slot.terminal_is_empty(){break}caller.refreshed_turn(business,|cx|cx.with_original_retirement(|cx|slot.settle_step(cx))).unwrap();}assert!(slot.terminal_is_empty());drop(slot);
   for _ in 0..64{if caller.terminal_is_empty(){break}caller.retire_step(stock).unwrap();}assert!(caller.terminal_is_empty());
  }
 }
}
