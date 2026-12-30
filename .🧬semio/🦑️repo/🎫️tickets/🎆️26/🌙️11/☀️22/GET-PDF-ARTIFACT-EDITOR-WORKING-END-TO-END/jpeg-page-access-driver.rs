//! 🧪 Synthetic preallocated trees and effect; lookup methods are extracted live.
#![allow(dead_code,unused_imports)]
extern crate self as semio_framework_value;extern crate self as semio_framework_value_control_contract;
use std::mem::size_of;const FANOUT:usize=16;const PAGE_BYTES:usize=4096;
#[derive(Debug)]enum PagedListRefusalKind{OwnershipLimit,InvariantViolated}
#[derive(Debug)]pub struct PagedListError{kind:PagedListRefusalKind,reason:&'static str}
#[derive(Debug)]pub struct ValueError;pub enum ValueRefusalKind{InvariantViolated}
impl ValueError{fn literal(_:ValueRefusalKind,_:&str)->Self{Self}}impl From<PagedListError> for ValueError{fn from(_:PagedListError)->Self{Self}}
#[derive(Clone,Copy,Default)]pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
pub struct RetainedWorkOutcome<T,E>{pub result:Result<T,E>,pub work:u128}
#[derive(Clone,Copy)]struct Grant{items:usize,copy:usize,depth:usize,work:u64}
pub struct RetainedAllocationEffect<'a>{g:Grant,performed:u64,marker:std::marker::PhantomData<&'a mut ()>}
impl RetainedAllocationEffect<'_>{fn funds(&self,d:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(self.g.items>0&&self.g.copy>=d.copy_bytes&&self.g.depth>=d.depth&&self.g.work-self.performed>=w)}fn performed(&mut self,w:u64)->Result<bool,ValueError>{if self.g.work-self.performed<w{return Ok(false)}self.performed+=w;Ok(true)}fn performed_work(&self)->u128{u128::from(self.performed)}}
// @EXTRACT@
mod access{// @CANDIDATE@
}
fn branch<T:Copy>(height:usize,page:usize,items:usize,value:T)->Page<T>{if height==0{return Page::Leaf{items:vec![value;items],slots:items}}let mut children:[Vec<Page<T>>;16]=std::array::from_fn(|_|Vec::new());let slot=(page>>((height-1)*4))&15;children[slot].push(branch(height-1,page,items,value));Page::Branch{height,children}}
fn tree<T:Copy>(page:usize,value:T)->PagedList<T,{usize::MAX}>{let items=(4096/size_of::<T>()).max(1);let height=if page==0{0}else if page<16{1}else{2};PagedList{root:vec![branch(height,page,items,value)],length:(page+1)*items,capacity:(page+1)*items,allocated:0,payload_page_bytes:4096,reservation_epoch:0}}
fn effect(g:Grant)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{g,performed:0,marker:Default::default()}}
fn exercise<T:access::JpegPageValue+PartialEq+std::fmt::Debug>(page:usize,old:T,new:T){let mut list=tree(page,old);let index=page*(4096/size_of::<T>());let read=access::quote(&list,index,false).unwrap();let write=access::quote(&list,index,true).unwrap();let lookup=list.get_source_work_demand(index).unwrap();assert_eq!(read.work,lookup);assert_eq!(write.work,lookup+1);assert_eq!(read.demand.depth,list.height()+1);assert_eq!(write.demand.copy_bytes,size_of::<T>());let original=list.get_source_step(index,lookup).result.unwrap().unwrap() as *const T;
 let mut e=effect(Grant{items:1,copy:usize::MAX,depth:read.demand.depth,work:read.work-1});let t=access::read(&list,index,&mut e);assert!(t.result.unwrap().is_none());assert_eq!(t.work,0);
 let mut e=effect(Grant{items:1,copy:usize::MAX,depth:read.demand.depth-1,work:read.work});let t=access::read(&list,index,&mut e);assert!(t.result.unwrap().is_none());assert_eq!(t.work,0);
 let mut e=effect(Grant{items:1,copy:usize::MAX,depth:read.demand.depth,work:read.work});let t=access::read(&list,index,&mut e);assert_eq!(t.work,u128::from(read.work));assert_eq!(*t.result.unwrap().unwrap(),old);
 for g in [Grant{items:0,copy:write.demand.copy_bytes,depth:write.demand.depth,work:write.work},Grant{items:1,copy:write.demand.copy_bytes-1,depth:write.demand.depth,work:write.work},Grant{items:1,copy:write.demand.copy_bytes,depth:write.demand.depth-1,work:write.work},Grant{items:1,copy:write.demand.copy_bytes,depth:write.demand.depth,work:write.work-1}]{let mut e=effect(g);let t=access::write(&mut list,index,new,&mut e);assert!(t.result.unwrap().is_none());assert_eq!(t.work,0);let r=list.get_source_step(index,lookup);let v=r.result.unwrap().unwrap();assert_eq!(*v,old);assert_eq!(v as *const T,original)}
 let mut e=effect(Grant{items:1,copy:write.demand.copy_bytes,depth:write.demand.depth,work:write.work});let t=access::write(&mut list,index,new,&mut e);assert_eq!(t.work,u128::from(write.work));assert_eq!(t.result.unwrap().unwrap().copied_bytes,size_of::<T>());let r=list.get_source_step(index,lookup);assert_eq!(r.work,u128::from(lookup));let v=r.result.unwrap().unwrap();assert_eq!(*v,new);assert_eq!(v as *const T,original);println!("item_bytes={} page={} depth={} read_work={} write_work={}",size_of::<T>(),page,read.demand.depth,read.work,write.work);}
#[test]fn boundary_work_and_state(){for page in [0,1,15,16]{exercise(page,3u8,9u8);exercise(page,[3i32;64],[9i32;64]);}}
#[test]fn absent_index_refuses_before_work(){let list=tree(0,7u8);let mut e=effect(Grant{items:1,copy:100,depth:16,work:100});let t=access::read(&list,list.length,&mut e);assert!(t.result.is_err());assert_eq!(t.work,0)}

#[test]fn broken_path_records_partial_work_before_refusal(){let mut list=tree(1,7u8);let Page::Branch{children,..}=&mut list.root[0]else{panic!("fixture")};children[0].push(Page::Leaf{items:vec![4u8;4096],slots:4096});children[1].clear();let first=list.get_source_step(0,100).result.unwrap().unwrap() as *const u8;let mut e=effect(Grant{items:1,copy:100,depth:16,work:100});let t=access::write(&mut list,4096,9,&mut e);assert!(t.result.is_err());assert_eq!(t.work,5);let v=list.get_source_step(0,100).result.unwrap().unwrap();assert_eq!(*v,4);assert_eq!(v as *const u8,first);let mut e=effect(Grant{items:1,copy:100,depth:16,work:100});let t=access::read(&list,4096,&mut e);assert!(t.result.is_err());assert_eq!(t.work,5);}
