#![allow(dead_code)]
extern crate self as semio_framework_value;
#[derive(Clone,Copy,Default)] pub struct RetirementDemand {pub copy_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Default)] pub struct RetainedCloneGrant {pub maximum_copy_bytes:usize,pub maximum_depth:usize}
pub mod retained_clone {pub fn retained_clone_grant_admits(g:super::RetainedCloneGrant,d:super::RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth}}
#[derive(Debug)] pub struct ValueError;
impl ValueError{pub fn invariant(_:&str)->Self{Self}}
impl From<PagedError> for ValueError{fn from(_:PagedError)->Self{Self}}
#[derive(Debug)] pub struct PagedError;
#[derive(Default)] pub struct RetainedCloneProgress;
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
pub enum PagedListReservationOutcome<T>{Denied,Ready(T)}
pub struct PagedListReservationFailure;
pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{pub result:Result<T,E>,pub work:u128}
pub struct RetainedAllocationEffect<'a>{work:u128,limit:u64,grant:RetainedCloneGrant,_l:std::marker::PhantomData<&'a ()>}
impl RetainedAllocationEffect<'_>{
 fn new(limit:u64,copy:usize)->Self{Self{work:0,limit,grant:RetainedCloneGrant{maximum_copy_bytes:copy,maximum_depth:8},_l:std::marker::PhantomData}}
 pub fn performed_work(&self)->u128{self.work}
 pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.limit-self.work as u64)}
 pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.remaining_work_units()?{return Ok(false)}self.work+=n as u128;Ok(true)}
 pub fn grant(&self)->RetainedCloneGrant{self.grant}
}
pub struct PagedList<T,const N:usize>{nodes:Vec<T>,reserved:bool}
impl<T,const N:usize> PagedList<T,N>{
 pub fn with_page_items(_:usize)->Self{Self{nodes:vec![],reserved:false}}
 pub fn len(&self)->usize{self.nodes.len()}
 pub fn reserve_one_funded(&mut self,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<PagedListReservationOutcome<RetainedCloneProgress>,PagedListReservationFailure>{if !e.performed(1).unwrap(){return RetainedWorkOutcome{result:Ok(PagedListReservationOutcome::Denied),work:0}}self.reserved=true;RetainedWorkOutcome{result:Ok(PagedListReservationOutcome::Ready(RetainedCloneProgress)),work:1}}
 pub fn push_reserved_effect(&mut self,v:&mut Option<T>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{if !self.reserved||!e.performed(1).unwrap() {return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress)),work:0}}self.nodes.push(v.take().unwrap());self.reserved=false;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress)),work:1}}
 pub fn get_source_work_demand(&self,i:usize)->Result<u64,PagedError>{if i<self.len(){Ok(4)}else{Err(PagedError)}}
 pub fn next_get_depth_demand(&self,_:usize)->Result<usize,PagedError>{Ok(1)}
 pub fn get_source_step(&self,i:usize,_:u64)->RetainedWorkOutcome<Option<&T>,PagedError>{RetainedWorkOutcome{result:Ok(self.nodes.get(i)),work:4}}
 pub fn get_mut_source_step(&mut self,i:usize,_:u64)->RetainedWorkOutcome<Option<&mut T>,PagedError>{RetainedWorkOutcome{result:Ok(self.nodes.get_mut(i)),work:4}}
}
mod staged {
 #[derive(Default)] pub(super) struct MasterNode{children:[Option<std::num::NonZeroU32>;16]}
 __CANDIDATE__
 pub(super) fn check(){
  let mut a=PaidMasterPages::<32>::new(2);
  let mut e=RetainedAllocationEffect::new(1,1000);assert!(a.reserve(&mut e).result.is_ok());
  let mut root=Some(MasterNode::default());let mut e=RetainedAllocationEffect::new(1,1000);assert!(a.append(&mut root,&mut e).result.is_ok());
  let mut e=RetainedAllocationEffect::new(4,1000);assert_eq!(a.child(0,3,&mut e).result.unwrap(),None);assert_eq!(e.performed_work(),0);
  let mut e=RetainedAllocationEffect::new(5,0);assert_eq!(a.child(0,3,&mut e).result.unwrap(),None);
  let mut e=RetainedAllocationEffect::new(5,1000);assert_eq!(a.child(0,3,&mut e).result.unwrap(),Some(None));assert_eq!(e.performed_work(),5);
  let id=std::num::NonZeroU32::new(1).unwrap();let mut e=RetainedAllocationEffect::new(5,1000);assert_eq!(a.link(0,3,id,&mut e).result.unwrap(),Some(true));assert_eq!(e.performed_work(),5);
  let mut e=RetainedAllocationEffect::new(5,1000);assert_eq!(a.link(0,3,id,&mut e).result.unwrap(),Some(false));
  println!("actual adapter with mocked page/effect bindings: reserve append read denial link conflict passed");
 }
}
fn main(){staged::check()}
