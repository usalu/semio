//! 🧪 Types and painted-layer witness around verbatim extracted framework cursor and helpers.
#![allow(dead_code, unused_variables, private_bounds, private_interfaces)]
use std::{mem::size_of, sync::Arc, alloc::{GlobalAlloc, Layout, System}, sync::atomic::{AtomicUsize, Ordering}};
struct Meter;
static FREED: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 { unsafe { System.alloc(layout) } }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) { FREED.fetch_add(layout.size(), Ordering::SeqCst); unsafe { System.dealloc(pointer, layout) } }
}
#[global_allocator] static ALLOCATOR: Meter = Meter;
#[derive(Clone,Copy,Debug,Default)] pub struct RetirementDemand { copy_bytes:usize, capacity_bytes:usize, release_bytes:usize, depth:usize }
#[derive(Clone,Copy,Debug,Default)] pub struct RetainedCloneGrant { maximum_items:usize, maximum_copy_bytes:usize, maximum_capacity_bytes:usize, maximum_release_bytes:usize, maximum_depth:usize }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct RetainedCloneProgress { copied_items:usize, copied_bytes:usize, retained_capacity_bytes:usize, released_bytes:usize }
pub mod retained_clone { pub use crate::RetainedCloneProgress; pub fn retained_clone_grant_admits(g:crate::RetainedCloneGrant,d:crate::RetirementDemand)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth} }
#[derive(Debug)] pub struct ValueError;
#[derive(Clone,Copy)] pub enum ValueRefusalKind { UnsupportedOwner, InvariantViolated, OwnershipLimit, AllocationFailed, WorkLimit }
impl ValueError { fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self} fn invariant(_:&'static str)->Self{Self} }
pub struct RetainedWorkOutcome<T> { result:Result<T,ValueError>, work:u128 }
pub struct RetainedAllocationEffect<'a> { grant:RetainedCloneGrant, maximum:u64, performed:u128, hook:Option<fn()>, actual:&'a mut Option<usize> }
impl RetainedAllocationEffect<'_> {
 fn grant(&self)->RetainedCloneGrant{self.grant}
 fn maximum_work_units(&self)->u64{self.maximum}
 fn performed_work(&self)->u128{self.performed}
 fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.performed+u128::from(n)>u128::from(self.maximum){return Ok(false)}self.performed+=u128::from(n);if let Some(hook)=self.hook.take(){hook()}Ok(true)}
 fn actual(&mut self)->&mut Option<usize>{self.actual}
}
#[macro_export] macro_rules! native_retirement_reply { () => {} }
trait RetireOwned:Send+Sized+'static {
 type RetirementCursor:RetirementCursor+'static;
 fn retirement_seed(self)->Self::RetirementCursor;
 fn retirement_birth_bytes(&self)->Option<usize>;
 fn retirement_ready(&self)->bool{true}
 fn controlled_retirement_supported()->bool;
 fn retirement_cold_bytes(&self)->Option<usize>{None}
 fn retirement_cold_release(self)->Result<usize,Self>{Err(self)}
}
trait RetirementCursor:Send {
 fn close_layer(&mut self,grant:RetainedCloneGrant)->RetainedCloneProgress{panic!("stub cursor cannot close layer")}
 fn next_computational_work(&self,body:usize)->Result<u64,ValueError>;
 fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>;
 fn terminal_is_empty(&self)->bool;
 fn next_work_byte_demand(&self)->Result<usize,ValueError>;
 fn next_close_byte_demand(&self)->Option<usize>;
 fn next_birth_bytes(&self,body:usize)->Option<usize>;
 fn terminal_release_bytes(&self)->Option<usize>;
}
enum RetirementStep { Complete(u128), ChildProgress(Box<dyn RetirementCursor>,RetainedCloneProgress,u128), BudgetExhausted, Failure(ValueError,u128), Progress(RetainedCloneProgress,u128) }
// @EXTRACT@
#[derive(Debug)] struct Layer { source:String, cold_ready:bool }
struct LayerCursor { source:Option<String> }
impl RetireOwned for Layer {
 type RetirementCursor=LayerCursor;
 fn retirement_seed(self)->Self::RetirementCursor{LayerCursor{source:Some(self.source)}}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<LayerCursor>())}
 fn controlled_retirement_supported()->bool{true}
 fn retirement_cold_bytes(&self)->Option<usize>{self.cold_ready.then_some(self.source.capacity())}
 fn retirement_cold_release(self)->Result<usize,Self>{if !self.cold_ready{return Err(self)}let bytes=self.source.capacity();drop(self);Ok(bytes)}
}
impl RetirementCursor for LayerCursor {
 fn close_layer(&mut self,grant:RetainedCloneGrant)->RetainedCloneProgress{let bytes=self.source.as_ref().map_or(0,String::capacity);if grant.maximum_items==0||grant.maximum_release_bytes<bytes||grant.maximum_depth==0{return Default::default()}drop(self.source.take());RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}}
 fn next_computational_work(&self,_:usize)->Result<u64,ValueError>{Ok(1)}
 fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{release_bytes:self.source.as_ref().map_or(0,String::capacity),depth:1,..Default::default()})}
 fn terminal_is_empty(&self)->bool{self.source.is_none()}
 fn next_work_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn next_close_byte_demand(&self)->Option<usize>{Some(self.source.as_ref().map_or(0,String::capacity))}
 fn next_birth_bytes(&self,_:usize)->Option<usize>{Some(0)}
 fn terminal_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
}
fn full()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:8}}
fn step(cursor:&mut ArcLeaseRetirement<Layer>,grant:RetainedCloneGrant,work:u64)->(RetirementStep,u128,Option<usize>){let mut actual=None;let mut effect=RetainedAllocationEffect{grant,maximum:work,performed:0,hook:None,actual:&mut actual};let result=cursor.close_step(0,&mut effect);(result,effect.performed_work(),actual)}
fn finish_child(mut child:Box<dyn RetirementCursor>,capacity:usize){
 let refused=child.close_layer(RetainedCloneGrant{maximum_release_bytes:capacity-1,..full()});assert_eq!(refused,RetainedCloneProgress::default());assert!(!child.terminal_is_empty());
 let before=FREED.load(Ordering::SeqCst);let receipt=child.close_layer(full());let freed=FREED.load(Ordering::SeqCst)-before;assert_eq!(receipt.released_bytes,capacity);assert_eq!(freed,capacity);assert!(child.terminal_is_empty());
 let frame=child.terminal_release_bytes().unwrap();let before=FREED.load(Ordering::SeqCst);drop(child);assert_eq!(FREED.load(Ordering::SeqCst)-before,frame);
}
fn make()->Arc<Layer>{Arc::new(Layer{source:String::from("data:image/jpeg;base64,stable"),cold_ready:true})}
#[test]
fn last_owner_requires_quote_and_elects_original_payload_before_child_birth(){
 let mut lease=ArcLease::new(make());let pointer=lease.get().unwrap().source.as_ptr();let capacity=lease.get().unwrap().source.capacity();assert!(lease.get().unwrap().source.starts_with("data:image/jpeg"));assert_eq!(lease.addr(),Arc::as_ptr(lease.0.as_ref().unwrap()) as usize);let owner=lease.0.take().unwrap();assert!(lease.get().is_err());let mut cursor=ArcLeaseRetirement::lease(owner);let d=cursor.next_demand(0).unwrap();assert!(d.copy_bytes>0&&d.release_bytes>0);
 for g in [RetainedCloneGrant{maximum_items:0,..full()},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..full()},RetainedCloneGrant{maximum_release_bytes:d.release_bytes-1,..full()},RetainedCloneGrant{maximum_depth:0,..full()}]{let(x,work,_)=step(&mut cursor,g,1);assert!(matches!(x,RetirementStep::BudgetExhausted));assert_eq!(work,0);assert!(!cursor.terminal_is_empty());assert_eq!(cursor.source.as_ref().unwrap().source.as_ptr(),pointer);}
 let(x,work,_)=step(&mut cursor,full(),0);assert!(matches!(x,RetirementStep::BudgetExhausted));assert_eq!(work,0);
 let before=FREED.load(Ordering::SeqCst);let(x,work,_)=step(&mut cursor,full(),1);let actual=FREED.load(Ordering::SeqCst)-before;
 let RetirementStep::Progress(receipt,reported)=x else{panic!("expected Arc close")};assert_eq!(work,1);assert_eq!(reported,1);assert_eq!(receipt.released_bytes,d.release_bytes);assert_eq!(actual,receipt.released_bytes);assert!(cursor.source.is_none());assert_eq!(cursor.payload.as_ref().unwrap().source.as_ptr(),pointer);assert_eq!(cursor.payload.as_ref().unwrap().source.capacity(),capacity);
 let child_d=cursor.next_demand(0).unwrap();assert!(child_d.capacity_bytes>0);
 let(x,_,_)=step(&mut cursor,RetainedCloneGrant{maximum_capacity_bytes:child_d.capacity_bytes-1,..full()},1);assert!(matches!(x,RetirementStep::BudgetExhausted));assert!(cursor.payload.is_some());
 let(x,work,actual)=step(&mut cursor,full(),1);let RetirementStep::ChildProgress(mut child,receipt,reported)=x else{panic!("expected child birth")};assert_eq!(work,1);assert_eq!(reported,1);assert_eq!(actual,Some(child_d.capacity_bytes));assert_eq!(receipt.retained_capacity_bytes,child_d.capacity_bytes);assert!(cursor.terminal_is_empty());assert!(!child.terminal_is_empty());
 let layer=child.as_mut();assert_eq!(layer.next_close_byte_demand(),Some(capacity));finish_child(child,capacity);
}
#[test]
fn other_owner_remains_readable_and_last_owner_elects_after_cache_eviction(){
 let owner=make();let pointer=owner.source.as_ptr();let other=Arc::clone(&owner);let mut first=ArcLeaseRetirement::lease(owner);
 let before=FREED.load(Ordering::SeqCst);let(x,work,_)=step(&mut first,full(),1);let actual=FREED.load(Ordering::SeqCst)-before;let RetirementStep::Progress(receipt,_)=x else{panic!("expected shared close")};assert_eq!(receipt.released_bytes,0);assert_eq!(actual,0);assert_eq!(work,1);assert!(first.terminal_is_empty());assert_eq!(other.source.as_ptr(),pointer);assert_eq!(other.source,"data:image/jpeg;base64,stable");let capacity=other.source.capacity();
 let mut last=ArcLeaseRetirement::lease(other);let(x,_,_)=step(&mut last,full(),1);assert!(matches!(x,RetirementStep::Progress(_,1)));assert!(last.payload.is_some());let(x,_,_)=step(&mut last,full(),1);let RetirementStep::ChildProgress(child,_,_)=x else{panic!("expected last payload")};assert!(last.terminal_is_empty());finish_child(child,capacity);
}
#[test]
fn alias_eviction_before_export_close_elects_the_export_owner(){
 let owner=make();let cached=Arc::clone(&owner);let ptr=owner.source.as_ptr();let capacity=owner.source.capacity();let mut export=ArcLeaseRetirement::lease(owner);drop(cached);let(x,_,_)=step(&mut export,full(),1);assert!(matches!(x,RetirementStep::Progress(_,1)));assert_eq!(export.payload.as_ref().unwrap().source.as_ptr(),ptr);let(x,_,_)=step(&mut export,full(),1);let RetirementStep::ChildProgress(child,_,_)=x else{panic!("expected payload")};finish_child(child,capacity);
}

#[test]
fn weak_reference_keeps_header_after_last_strong_payload_election(){
 let owner=make();let capacity=owner.source.capacity();let weak=Arc::downgrade(&owner);let mut cursor=ArcLeaseRetirement::lease(owner);let quote=cursor.next_demand(0).unwrap();assert_eq!(quote.release_bytes,0);
 let before=FREED.load(Ordering::SeqCst);let(x,_,_)=step(&mut cursor,full(),1);let actual=FREED.load(Ordering::SeqCst)-before;let RetirementStep::Progress(receipt,_)=x else{panic!("expected Arc close")};assert_eq!(receipt.released_bytes,0);assert_eq!(actual,0);assert!(weak.upgrade().is_none());
 let(x,_,_)=step(&mut cursor,full(),1);let RetirementStep::ChildProgress(child,_,_)=x else{panic!("expected child")};finish_child(child,capacity);let before=FREED.load(Ordering::SeqCst);drop(weak);assert_eq!(FREED.load(Ordering::SeqCst)-before,shared_retirement_allocation_bytes::<Layer>());
}

static INTERLEAVED_ALIAS:std::sync::Mutex<Option<Arc<Layer>>>=std::sync::Mutex::new(None);
static INTERLEAVED_WEAK:std::sync::Mutex<Option<std::sync::Weak<Layer>>>=std::sync::Mutex::new(None);
fn downgrade_then_release_other_owner(){let other=INTERLEAVED_ALIAS.lock().unwrap().take().unwrap();*INTERLEAVED_WEAK.lock().unwrap()=Some(Arc::downgrade(&other));drop(other);}
#[test]
fn weak_created_between_quote_and_election_can_overstate_header_release(){
 let owner=make();let capacity=owner.source.capacity();*INTERLEAVED_ALIAS.lock().unwrap()=Some(Arc::clone(&owner));let mut cursor=ArcLeaseRetirement::lease(owner);let quote=cursor.next_demand(0).unwrap();assert!(quote.release_bytes>0);
 let mut actual=None;let mut effect=RetainedAllocationEffect{grant:full(),maximum:1,performed:0,hook:Some(downgrade_then_release_other_owner),actual:&mut actual};let before=FREED.load(Ordering::SeqCst);let observed=cursor.close_step(0,&mut effect);let freed=FREED.load(Ordering::SeqCst)-before;let RetirementStep::Progress(receipt,_)=observed else{panic!("expected Arc close")};assert_eq!(receipt.released_bytes,quote.release_bytes);assert_eq!(freed,0);assert!(cursor.payload.is_some());
 let(step,_,_)=step(&mut cursor,full(),1);let RetirementStep::ChildProgress(child,_,_)=step else{panic!("expected child")};finish_child(child,capacity);
 let weak=INTERLEAVED_WEAK.lock().unwrap().take().unwrap();let before=FREED.load(Ordering::SeqCst);drop(weak);assert_eq!(FREED.load(Ordering::SeqCst)-before,quote.release_bytes);
}

static COLD_INTERLEAVE:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
fn cold_interleave(){if COLD_INTERLEAVE.swap(false,Ordering::SeqCst){let other=INTERLEAVED_ALIAS.lock().unwrap().take().unwrap();drop(other);}}
fn cold_quote_guard(lease:&ArcLease<Layer>)->Option<usize>{
 let Some(source)=lease.0.as_ref() else{return Some(0)};
 if Arc::strong_count(source)!=1||Arc::weak_count(source)!=0{return None}
 shared_retirement_allocation_bytes::<Layer>().checked_add(source.retirement_cold_bytes()?)
}
fn cold_guard(mut lease:ArcLease<Layer>)->Result<usize,ArcLease<Layer>>{
 let Some(source)=lease.0.as_mut() else{return Ok(0)};
 let Some(payload)=Arc::get_mut(source) else{return Err(lease)};
 let Some(bytes)=payload.retirement_cold_bytes() else{return Err(lease)};
 let source=lease.0.take().unwrap();let payload=Arc::into_inner(source).expect("exclusive source");let actual=payload.retirement_cold_release().expect("cold quote");assert_eq!(actual,bytes);Ok(shared_retirement_allocation_bytes::<Layer>()+actual)
}
#[test]
fn cold_quote_zero_then_other_alias_drops_releases_unquoted_payload(){
 let owner=make();let capacity=owner.source.capacity();let other=Arc::clone(&owner);let lease=ArcLease::new(owner);assert_eq!(lease.retirement_cold_bytes(),Some(0));*INTERLEAVED_ALIAS.lock().unwrap()=Some(other);COLD_INTERLEAVE.store(true,Ordering::SeqCst);
 let before=FREED.load(Ordering::SeqCst);let result=lease.retirement_cold_release().unwrap();let freed=FREED.load(Ordering::SeqCst)-before;assert_eq!(result,shared_retirement_allocation_bytes::<Layer>()+capacity);assert_eq!(freed,result);assert!(result>0);
}
#[test]
fn cold_quote_zero_then_unavailable_payload_panics_on_last_owner(){
 let owner=Arc::new(Layer{source:String::from("noncold"),cold_ready:false});let other=Arc::clone(&owner);let lease=ArcLease::new(owner);assert_eq!(lease.retirement_cold_bytes(),Some(0));*INTERLEAVED_ALIAS.lock().unwrap()=Some(other);COLD_INTERLEAVE.store(true,Ordering::SeqCst);
 let result=std::panic::catch_unwind(||lease.retirement_cold_release());assert!(result.is_err());
}
#[test]
fn exclusive_guard_refuses_shared_or_weak_without_taking_original(){
 let owner=make();let pointer=owner.source.as_ptr();let other=Arc::clone(&owner);let lease=ArcLease::new(owner);assert_eq!(cold_quote_guard(&lease),None);let lease=match cold_guard(lease){Err(lease)=>lease,Ok(_)=>panic!("shared owner was taken")};assert_eq!(lease.get().unwrap().source.as_ptr(),pointer);drop(other);
 let weak=Arc::downgrade(lease.0.as_ref().unwrap());assert_eq!(cold_quote_guard(&lease),None);let lease=match cold_guard(lease){Err(lease)=>lease,Ok(_)=>panic!("weak owner was taken")};assert_eq!(lease.get().unwrap().source.as_ptr(),pointer);drop(weak);
 let quote=cold_quote_guard(&lease).unwrap();assert!(quote>0);let before=FREED.load(Ordering::SeqCst);let released=cold_guard(lease).unwrap();assert_eq!(released,quote);assert_eq!(FREED.load(Ordering::SeqCst)-before,released);
}
#[test]
fn exclusive_guard_refuses_unpriced_payload_before_removal(){
 let owner=Arc::new(Layer{source:String::from("noncold"),cold_ready:false});let ptr=owner.source.as_ptr();let mut lease=match cold_guard(ArcLease::new(owner)){Err(lease)=>lease,Ok(_)=>panic!("unpriced payload taken")};assert_eq!(lease.get().unwrap().source.as_ptr(),ptr);
 let owner=lease.0.take().unwrap();let cap=owner.source.capacity();let mut cursor=ArcLeaseRetirement::lease(owner);let(_close,_,_)=step(&mut cursor,full(),1);let(step,_,_)=step(&mut cursor,full(),1);let RetirementStep::ChildProgress(child,_,_)=step else{panic!("expected child")};finish_child(child,cap);
}

#[test]
fn release_guard_alone_cannot_repair_an_already_issued_zero_quote(){
 let owner=make();let other=Arc::clone(&owner);let lease=ArcLease::new(owner);assert_eq!(lease.retirement_cold_bytes(),Some(0));assert_eq!(cold_quote_guard(&lease),None);drop(other);
 let released=cold_guard(lease).unwrap();assert!(released>0);
}

fn cold_quote_with_upgrade_interleaving(lease:&ArcLease<Layer>)->Option<usize>{
 let source=lease.0.as_ref()?;if Arc::strong_count(source)!=1{return None}
 let weak=INTERLEAVED_WEAK.lock().unwrap().take().unwrap();let alias=weak.upgrade().unwrap();drop(weak);*INTERLEAVED_ALIAS.lock().unwrap()=Some(alias);
 if Arc::weak_count(source)!=0{return None}
 shared_retirement_allocation_bytes::<Layer>().checked_add(source.retirement_cold_bytes()?)
}
#[test]
fn split_count_quote_can_succeed_before_release_guard_refuses(){
 let owner=make();let weak=Arc::downgrade(&owner);*INTERLEAVED_WEAK.lock().unwrap()=Some(weak);let lease=ArcLease::new(owner);
 let quote=cold_quote_with_upgrade_interleaving(&lease).expect("separate observations see one strong and zero weak");
 let lease=match cold_guard(lease){Err(lease)=>lease,Ok(_)=>panic!("other strong must block get_mut")};assert_eq!(lease.get().unwrap().source,"data:image/jpeg;base64,stable");
 drop(INTERLEAVED_ALIAS.lock().unwrap().take());assert_eq!(cold_quote_guard(&lease),Some(quote));assert_eq!(cold_guard(lease).unwrap(),quote);
}

fn cold_disabled_quote(lease:&ArcLease<Layer>)->Option<usize>{if lease.0.is_none(){Some(0)}else{None}}
fn cold_disabled_release(lease:ArcLease<Layer>)->Result<usize,ArcLease<Layer>>{if lease.0.is_none(){Ok(0)}else{Err(lease)}}
#[test]
fn conservative_cold_disable_preserves_live_alias_across_count_changes(){
 let owner=make();let capacity=owner.source.capacity();let pointer=owner.source.as_ptr();let other=Arc::clone(&owner);let lease=ArcLease::new(owner);assert_eq!(cold_disabled_quote(&lease),None);drop(other);assert_eq!(cold_disabled_quote(&lease),None);
 let mut lease=match cold_disabled_release(lease){Err(lease)=>lease,Ok(_)=>panic!("live source was dropped")};assert_eq!(lease.get().unwrap().source.as_ptr(),pointer);
 let owner=lease.0.take().unwrap();let mut cursor=ArcLeaseRetirement::lease(owner);let(_,_,_)=step(&mut cursor,full(),1);let(result,_,_)=step(&mut cursor,full(),1);let RetirementStep::ChildProgress(child,_,_)=result else{panic!("expected child")};finish_child(child,capacity);
 let empty=ArcLease::<Layer>(None);assert_eq!(cold_disabled_quote(&empty),Some(0));assert_eq!(cold_disabled_release(empty).unwrap(),0);
}
