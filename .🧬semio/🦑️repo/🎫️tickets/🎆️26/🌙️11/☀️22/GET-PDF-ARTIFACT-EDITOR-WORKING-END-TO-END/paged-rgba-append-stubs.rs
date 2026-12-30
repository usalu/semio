//! 🧪 Typed effect and prebuilt page topology around verbatim PagedList append methods.
#![allow(dead_code,private_interfaces)]
extern crate self as semio_framework_value_control_contract;
use std::mem::size_of;
const FANOUT:usize=16; const PAGE_BYTES:usize=4096;
#[derive(Clone,Copy,Debug)]enum PagedListRefusalKind{OwnershipLimit}
#[derive(Clone,Copy,Debug)]struct PagedListError{kind:PagedListRefusalKind,reason:&'static str}
#[derive(Debug)]pub struct ValueError;pub enum ValueRefusalKind{OwnershipLimit,WorkLimit}
impl ValueError{fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self}fn invariant(_:&'static str)->Self{Self}}
impl From<PagedListError> for ValueError{fn from(_:PagedListError)->Self{Self}}
#[derive(Clone,Copy,Default,Debug)]pub struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
#[derive(Clone,Copy,Default,Debug)]pub struct RetainedCloneGrant{maximum_items:usize,maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize,maximum_depth:usize}
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
#[derive(Debug)]pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{result:Result<T,E>,work:u128}
pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}
pub struct RetainedAllocationEffect<'a>{grant:RetainedCloneGrant,remaining:u64,work:u128,fail_after:Option<u128>,_marker:std::marker::PhantomData<&'a ()>}
impl RetainedAllocationEffect<'_>{fn grant(&self)->RetainedCloneGrant{self.grant}fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}fn performed_boundary(&self)->u128{self.work}fn performed_since(&self,b:u128)->Result<u128,ValueError>{Ok(self.work-b)}fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.fail_after.is_some_and(|x|self.work>=x){return Ok(false)}if n>self.remaining{return Ok(false)}self.remaining-=n;self.work+=u128::from(n);Ok(true)}}
// @EXTRACT@
fn full()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:32}}
fn prebuilt(page:usize)->PagedList<[u8;4],{usize::MAX}>{
 let mut root=Vec::new();let leaf=Page::Leaf{items:Vec::with_capacity(1024),slots:1024};
 if page==0{root.push(leaf)}else if page<16{let mut children:[Vec<Page<[u8;4]>>;16]=std::array::from_fn(|_|Vec::new());children[page].push(leaf);root.push(Page::Branch{height:1,children})}else{assert_eq!(page,16);let mut inner:[Vec<Page<[u8;4]>>;16]=std::array::from_fn(|_|Vec::new());inner[0].push(leaf);let mut outer:[Vec<Page<[u8;4]>>;16]=std::array::from_fn(|_|Vec::new());outer[1].push(Page::Branch{height:1,children:inner});root.push(Page::Branch{height:2,children:outer})}
 PagedList{root,length:page*1024,capacity:(page+1)*1024,allocated:0,payload_page_bytes:PAGE_BYTES,reservation_epoch:0}
}
fn effect(g:RetainedCloneGrant,fuel:u64,stop:Option<u128>)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant:g,remaining:fuel,work:0,fail_after:stop,_marker:Default::default()}}
#[test]fn real_append_quotes_and_donors_at_page_tree_boundaries(){
 for (page,depth) in [(0,3),(1,4),(15,4),(16,5)]{
  let mut list=prebuilt(page);let d=list.push_reserved_source_demand().unwrap();let w=list.push_reserved_source_work_demand().unwrap();assert_eq!(d.depth,depth);assert!(d.copy_bytes>4&&d.copy_bytes<1024*1024);assert!(w<4096);let before=list.length;
  for (g,fuel) in [(RetainedCloneGrant{maximum_items:0,..full()},w),(RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..full()},w),(RetainedCloneGrant{maximum_depth:d.depth-1,..full()},w),(full(),w-1)]{let mut donor=Some([17,31,43,255]);let mut e=effect(g,fuel,None);let turn=list.push_reserved_effect(&mut donor,&mut e);assert!(matches!(turn.result,Ok(RetainedCloneStep::Progress(_))));assert_eq!(turn.work,0);assert_eq!(donor,Some([17,31,43,255]));assert_eq!(list.length,before);}
  let mut donor=Some([17,31,43,255]);let mut e=effect(full(),w,None);let turn=list.push_reserved_effect(&mut donor,&mut e);let Ok(RetainedCloneStep::Complete(p))=turn.result else{panic!("fully funded append did not complete")};assert_eq!(turn.work,u128::from(w));assert_eq!(p.copied_bytes,d.copy_bytes);assert!(donor.is_none());assert_eq!(list.length,before+1);
 }
 assert_eq!(PAGE_BYTES/size_of::<[u8;4]>(),1024);assert!(size_of::<Page<[u8;4]>>()<=1024*1024);
}
#[test]fn work_refusal_mid_path_retains_donor_and_returns_actual_work(){
 let mut list=prebuilt(16);let work=list.push_reserved_source_work_demand().unwrap();let before=list.length;let mut donor=Some([9,8,7,6]);let mut e=effect(full(),work,Some(2));let turn=list.push_reserved_effect(&mut donor,&mut e);assert!(turn.result.is_err());assert_eq!(turn.work,2);assert_eq!(list.length,before);assert_eq!(donor,Some([9,8,7,6]));
}
