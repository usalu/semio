//! 🧪️ Explicit stand-ins for prepared-ID control flow.
extern crate self as semio_framework_value;
extern crate self as semio_os_kernel;
extern crate self as semio_framework_value_persistent;
#[derive(Default)] pub struct DomainSelection{pub granularity:String,pub ids:Vec<String>,pub anchor_id:Option<String>}
#[derive(Default,Clone,Copy)] pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub depth:usize}
#[derive(Default,Clone,Copy)] pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize}
#[derive(Clone,Copy)] pub struct Grant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_depth:usize}
pub mod retained_clone {use super::*;pub fn retained_clone_grant_admits(g:Grant,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_depth>=d.depth}}
#[derive(Debug)] pub struct ValueError;impl ValueError{pub fn invariant(_: &str)->Self{Self} pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
pub struct RetainedAllocationEffect<'a>{pub grant:Grant,pub remaining:u64,pub performed:u64,pub actual:Option<usize>,pub marker:std::marker::PhantomData<&'a ()>}
impl RetainedAllocationEffect<'_>{pub fn actual(&mut self)->&mut Option<usize>{&mut self.actual}pub fn grant(&self)->Grant{self.grant}pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.remaining{return Ok(false)}self.remaining-=n;self.performed+=n;Ok(true)}}
pub mod work {use super::*;pub struct RetainedWorkLedger{grant:Grant,receipt:RetainedCloneProgress} impl RetainedWorkLedger{pub fn new(grant:Grant)->Self{Self{grant,receipt:Default::default()}}pub fn receipt(&self)->RetainedCloneProgress{self.receipt}pub fn contiguous<T>(&mut self,value:&mut Vec<T>,target:usize,actual:&mut Option<usize>)->Result<bool,&'static str>{let bytes=target*std::mem::size_of::<T>();if self.grant.maximum_capacity_bytes<bytes{return Ok(false)}value.try_reserve_exact(target).map_err(|_|"alloc")?;*actual=Some(value.capacity()*std::mem::size_of::<T>());self.receipt.retained_capacity_bytes=actual.unwrap();self.receipt.copied_items=1;Ok(false)}pub fn reserve_string(&mut self,value:&mut String,target:usize,actual:&mut Option<usize>)->Result<bool,&'static str>{if self.grant.maximum_capacity_bytes<target{return Ok(false)}value.try_reserve_exact(target).map_err(|_|"alloc")?;*actual=Some(value.capacity());self.receipt.retained_capacity_bytes=value.capacity();self.receipt.copied_items=1;Ok(false)}}}
pub mod paged {
 pub struct PagedUtf8<const N:usize>{pub chunks:Chunks,pub length:usize}
 pub struct Chunks(pub Vec<String>);pub struct Outcome<'a>{pub result:Result<Option<&'a String>,crate::ValueError>,pub work:u128}
 impl Chunks{pub fn len(&self)->usize{self.0.len()}pub fn get_source_step(&self,i:usize,max:u64)->Outcome<'_>{if max<2{return Outcome{result:Ok(None),work:0}}Outcome{result:Ok(self.0.get(i)),work:2}}}
 impl<const N:usize>PagedUtf8<N>{pub fn len(&self)->usize{self.length}pub fn is_empty(&self)->bool{self.length==0}pub fn retained_chunks(&self)->&Chunks{&self.chunks}}
}
#[path="draw-prepared-ids.DRAFT.rs"] mod implementation;
#[cfg(test)] mod tests{
 use super::*;use implementation::{PreparedIds,Step};
 fn effect(items:usize,copy:usize,work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant:Grant{maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:100,maximum_depth:1},remaining:work,performed:0,actual:None,marker:std::marker::PhantomData}}
 fn source()->paged::PagedUtf8<{usize::MAX}>{paged::PagedUtf8{chunks:paged::Chunks(vec!["ä".into(),"xy".into()]),length:4}}
 #[test]fn funding_and_unicode_retry_preserve_originals(){
  let mut owner=PreparedIds::new(DomainSelection{ids:Vec::with_capacity(2),..Default::default()}).ok().unwrap();let src=source();let mut text=Some(String::with_capacity(4));let mut no=effect(0,100,100);
  assert_eq!(owner.begin(&src,&mut text,&mut no).unwrap().step,Step::Pending);assert!(text.is_some());assert_eq!(no.performed,0);
  let mut yes=effect(1,100,100);assert_eq!(owner.begin(&src,&mut text,&mut yes).unwrap().step,Step::Progress);assert!(text.is_none());
  let mut tiny=effect(1,std::mem::size_of::<usize>()+1,100);assert_eq!(owner.advance(&src,&mut tiny).unwrap().step,Step::Pending);
  let mut yes=effect(1,100,100);assert_eq!(owner.advance(&src,&mut yes).unwrap().step,Step::Progress);assert_eq!(owner.advance(&src,&mut yes).unwrap().step,Step::Progress);assert_eq!(owner.advance(&src,&mut yes).unwrap().step,Step::RowReady);
  let output=owner.take_owned().unwrap();assert_eq!(output.ids,vec!["äxy"]);
 }
 #[test]fn capacity_refusal_preserves_supplied_buffer(){
  let mut owner=PreparedIds::new(DomainSelection::default()).ok().unwrap();let src=source();let mut text=Some(String::with_capacity(4));let mut e=effect(1,100,100);
  assert_eq!(owner.begin(&src,&mut text,&mut e).unwrap().step,Step::Invalid);assert!(text.is_some());assert_eq!(e.performed,0);assert!(owner.take_owned().unwrap().ids.is_empty());
 }
 #[test]fn malformed_source_never_grows_funded_string(){
  let src=paged::PagedUtf8::<{usize::MAX}>{chunks:paged::Chunks(vec!["oversized".into()]),length:1};let mut owner=PreparedIds::new(DomainSelection{ids:Vec::with_capacity(1),..Default::default()}).ok().unwrap();let mut text=Some(String::with_capacity(1));let mut e=effect(1,100,100);assert_eq!(owner.begin(&src,&mut text,&mut e).unwrap().step,Step::Progress);assert_eq!(owner.advance(&src,&mut e).unwrap().step,Step::Invalid);let result=owner.take_owned().unwrap();assert_eq!(result.ids[0],"");
 }

 #[test]fn original_birth_denial_and_capacity_receipt(){let src=source();let mut owner=PreparedIds::new(DomainSelection{ids:Vec::with_capacity(1),..Default::default()}).ok().unwrap();let mut paid=effect(1,100,100);assert_eq!(owner.begin_original(&src,&mut paid).unwrap().step,Step::Progress);let mut denied=effect(1,100,100);denied.grant.maximum_capacity_bytes=3;assert_eq!(owner.reserve_original(&mut denied).unwrap().step,Step::Pending);assert_eq!(denied.performed,0);let mut reserve=effect(1,100,100);let turn=owner.reserve_original(&mut reserve).unwrap();assert_eq!(turn.step,Step::Progress);assert!(turn.progress.retained_capacity_bytes>=4);assert_eq!(reserve.actual,Some(turn.progress.retained_capacity_bytes));assert_eq!(owner.reserve_original(&mut reserve).unwrap().step,Step::StorageReady);assert!(owner.take_owned().is_some());}

 #[test]fn vector_original_birth_requires_capacity_and_retains_observed_bytes(){let mut owner=PreparedIds::new(DomainSelection::default()).ok().unwrap();let bytes=2*std::mem::size_of::<String>();let mut denied=effect(1,100,100);denied.grant.maximum_capacity_bytes=bytes-1;assert_eq!(owner.reserve_targets(2,&mut denied).unwrap().step,Step::Pending);assert_eq!(denied.performed,0);let mut paid=effect(1,100,100);let turn=owner.reserve_targets(2,&mut paid).unwrap();assert_eq!(turn.step,Step::Progress);assert!(turn.progress.retained_capacity_bytes>=bytes);assert_eq!(paid.actual,Some(turn.progress.retained_capacity_bytes));assert_eq!(owner.reserve_targets(2,&mut paid).unwrap().step,Step::StorageReady);let mut row=effect(1,100,100);assert_eq!(owner.begin_original(&source(),&mut row).unwrap().step,Step::Progress);assert!(owner.take_owned().is_some());}

}
