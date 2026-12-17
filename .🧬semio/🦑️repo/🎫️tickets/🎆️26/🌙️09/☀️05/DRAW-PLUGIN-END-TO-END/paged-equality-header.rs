//! 🧳️ Paid immutable paged pair header for a future original equality cursor.
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneProgress,RetainedCloneStep,retained_clone_grant_admits};
use semio_framework_value_control_contract::OriginalWorkBindingIdentity;
use semio_framework_value_persistent::list::PagedList;

type Witness=((usize,usize),(usize,usize));
fn witness<T,const N:usize>(left:&PagedList<T,N>,right:&PagedList<T,N>)->Witness{((left as *const _ as usize,left.len()),(right as *const _ as usize,right.len()))}
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"paged equality lost its original pair or work source")}

/// 🪪️ Holds only paid scalar identity; the caller retains both original immutable source loans.
pub struct PagedPairHeader{pair:Option<Witness>,work:Option<OriginalWorkBindingIdentity>}
impl PagedPairHeader{
 pub const fn new()->Self{Self{pair:None,work:None}}
 pub fn terminal_is_empty(&self)->bool{self.pair.is_none()&&self.work.is_none()}
 pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()}}
 pub fn verify<T,const N:usize>(&self,left:&PagedList<T,N>,right:&PagedList<T,N>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
  if self.pair!=Some(witness(left,right))||!self.work.is_some_and(|work|work.matches_effect(effect)){return Err(invalid())}Ok(())
 }
 pub fn open<T,const N:usize>(&mut self,left:&PagedList<T,N>,right:&PagedList<T,N>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,ValueError>{
  let before=effect.performed_work();let result=(||{if !self.terminal_is_empty()||effect.work_source_turn().is_none(){return Err(invalid())}let d=Self::demand();if effect.remaining_work_units()?<1||!retained_clone_grant_admits(effect.grant(),d){return Ok(RetainedCloneStep::Progress(Default::default()))}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"paged pair header exceeded work"))}self.pair=Some(witness(left,right));self.work=Some(OriginalWorkBindingIdentity::from_effect(effect));Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,ValueError>{
  let before=effect.performed_work();let result=(||{if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}if !self.work.is_some_and(|work|work.matches_effect(effect)){return Err(invalid())}let d=Self::demand();if effect.remaining_work_units()?<1||!retained_clone_grant_admits(effect.grant(),d){return Ok(RetainedCloneStep::Progress(Default::default()))}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"paged pair header close exceeded work"))}self.pair=None;self.work=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}
impl Drop for PagedPairHeader{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"paged equality header requires original paid close")}}
