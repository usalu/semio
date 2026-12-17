#![allow(dead_code,private_interfaces)]
use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct Counting;
static MEASURE:AtomicBool=AtomicBool::new(false);
static ALLOCATED:AtomicUsize=AtomicUsize::new(0);
static RELEASED:AtomicUsize=AtomicUsize::new(0);
unsafe impl std::alloc::GlobalAlloc for Counting {
 unsafe fn alloc(&self,l:std::alloc::Layout)->*mut u8 {let p=std::alloc::System.alloc(l);if !p.is_null()&&MEASURE.load(Ordering::Relaxed){ALLOCATED.fetch_add(l.size(),Ordering::Relaxed);}p}
 unsafe fn dealloc(&self,p:*mut u8,l:std::alloc::Layout){if MEASURE.load(Ordering::Relaxed){RELEASED.fetch_add(l.size(),Ordering::Relaxed);}std::alloc::System.dealloc(p,l)}
}
#[global_allocator] static ALLOCATOR:Counting=Counting;
use std::mem::size_of;
#[derive(Default,Clone,Copy,Debug)] pub struct RetainedCloneGrant {maximum_items:usize,maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize,maximum_depth:usize}
#[derive(Default,Clone,Copy,Debug)] pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
#[derive(Debug)] struct ValueError; impl ValueError{fn invariant(_: &str)->Self{Self}}
#[derive(Debug)] enum CloseStep{Pending{progress:RetainedCloneProgress},Complete{progress:RetainedCloneProgress},Blocked}
mod semio_framework_value {
 pub use super::{RetainedCloneGrant,RetainedCloneProgress};
 #[derive(Default,Clone,Copy)] pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
 pub mod retained_clone {use super::*;pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}}
}
struct RetainedAllocationEffect<'a>{g:RetainedCloneGrant,actual:&'a mut Option<usize>,work:usize}
impl RetainedAllocationEffect<'_>{fn grant(&self)->RetainedCloneGrant{self.g} fn actual(&mut self)->&mut Option<usize>{self.actual} fn remaining_work_units(&self)->Result<u64,()>{Ok(self.work as u64)} fn performed(&mut self,_:u64)->Result<bool,()>{if self.work==0{return Ok(false)}self.work-=1;Ok(true)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] struct PreparedRasterGeneration{slot:u16,epoch:u64}
struct Credit{slot:u16,epoch:u64}
#[derive(Clone,Copy)] struct Claim{width:u32,height:u32,byte_len:usize,page_capacity:usize,rows_per_page:usize}
struct PreparedRasterReservation{key:String,credit:Option<Credit>,claim:Option<Claim>,source_bytes:usize}
impl PreparedRasterReservation {fn reject_with_retained(self,_:&str,s:Vec<u8>,r:Vec<u8>)->PreparedRasterRejected{PreparedRasterRejected{source:s,retained:r,key:self.key,credit:self.credit}}}
struct PreparedRasterRejected{source:Vec<u8>,retained:Vec<u8>,key:String,credit:Option<Credit>}
impl PreparedRasterRejected{fn terminal_is_empty(&self)->bool{self.key.is_empty()&&self.source.capacity()==0&&self.retained.capacity()==0&&self.credit.is_none()} fn next_close_demands(&self,_:usize)->Result<RetainedCloneGrant,ValueError>{Ok(full())} fn close_step(&mut self,_:RetainedCloneGrant)->Result<CloseStep,ValueError>{self.source=Vec::new();self.retained=Vec::new();self.key.clear();self.credit=None;Ok(CloseStep::Pending{progress:Default::default()})}}
struct PreparedRasterPage(u64);
struct RasterContentIdentity;impl RasterContentIdentity{fn pixels(_:u32,_:u32,_:usize)->Option<Self>{Some(Self)}}
struct PreparedRasterPages{slots:Vec<PreparedRasterPage>,backing:Vec<u8>,page_capacity:usize,rows_per_page:u32,width:u32,height:u32,byte_len:usize,content_identity:RasterContentIdentity,source_generation:PreparedRasterGeneration,frame_generation:u64,credit:Option<Credit>,backing_released:bool,key_released:bool,close_phase:u8}
struct PreparedRasterProducer{key:String,source:Vec<u8>,retained_source:Vec<u8>,pages:Option<PreparedRasterPages>,frame_generation:Option<u64>,source_released:bool,retained_source_released:bool,closing:bool}
impl PreparedRasterProducer{fn begin_close(&mut self){self.closing=true} fn terminal_is_empty(&self)->bool{self.pages.is_none()&&self.key.is_empty()} fn next_close_demands(&self,_:usize)->Result<RetainedCloneGrant,ValueError>{Ok(full())} fn close_step(&mut self,_:RetainedCloneGrant)->Result<CloseStep,ValueError>{self.pages=None;self.key.clear();self.source=Vec::new();self.retained_source=Vec::new();Ok(CloseStep::Pending{progress:Default::default()})}}
include!("prepared-raster-finalization-dec13.rs");
fn full()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:100000,maximum_capacity_bytes:100000,maximum_release_bytes:100000,maximum_depth:4}}
fn owner()->PreparedRasterFinalize{let r=PreparedRasterReservation{key:"canvas".into(),credit:Some(Credit{slot:4,epoch:7}),claim:Some(Claim{width:1,height:1,byte_len:4,page_capacity:2,rows_per_page:1}),source_bytes:0};PreparedRasterFinalize::new(r,vec![1,2,3,4],Vec::new(),1,1)}
#[test] fn paid_allocation_identity_and_one_handoff(){let mut o=owner();let id=o.identity().unwrap();let mut marker=None;let mut e=RetainedAllocationEffect{g:RetainedCloneGrant::default(),actual:&mut marker,work:1};assert!(matches!(o.step(&mut e),PreparedRasterFinalizeStep::Pending(_)));assert!(marker.is_none());let mut e=RetainedAllocationEffect{g:full(),actual:&mut marker,work:1};match o.step(&mut e){PreparedRasterFinalizeStep::Pending(p)=>assert_eq!(p.retained_capacity_bytes,2*size_of::<PreparedRasterPage>()),_=>panic!()};assert_eq!(marker,Some(2*size_of::<PreparedRasterPage>()));marker=None;let mut e=RetainedAllocationEffect{g:full(),actual:&mut marker,work:1};assert!(matches!(o.step(&mut e),PreparedRasterFinalizeStep::Ready(_)));assert!(o.take_result(PreparedRasterGeneration{slot:4,epoch:8},full()).is_none());let (p,_)=o.take_result(id,full()).unwrap();assert_eq!(p.key,"canvas");assert!(o.take_result(id,full()).is_none());}
#[test] fn cancelled_after_allocation_retains_and_releases(){let mut o=owner();let mut marker=None;let mut e=RetainedAllocationEffect{g:full(),actual:&mut marker,work:1};o.step(&mut e);o.begin_close();assert!(matches!(o.close_step(RetainedCloneGrant::default()).unwrap(),CloseStep::Blocked));assert!(!o.terminal_is_empty());for _ in 0..10{if o.terminal_is_empty(){break}o.close_step(full()).unwrap();}assert!(o.terminal_is_empty());}

#[test] fn allocation_and_release_match_physical_observation(){
 let mut o=owner();let mut marker=None;let mut e=RetainedAllocationEffect{g:full(),actual:&mut marker,work:1};
 ALLOCATED.store(0,Ordering::Relaxed);MEASURE.store(true,Ordering::Relaxed);let step=o.step(&mut e);MEASURE.store(false,Ordering::Relaxed);
 let observed=ALLOCATED.load(Ordering::Relaxed);match step{PreparedRasterFinalizeStep::Pending(p)=>assert_eq!(p.retained_capacity_bytes,observed),_=>panic!()};assert_eq!(marker,Some(observed));
 o.begin_close();RELEASED.store(0,Ordering::Relaxed);MEASURE.store(true,Ordering::Relaxed);let step=o.close_step(full()).unwrap();MEASURE.store(false,Ordering::Relaxed);
 match step{CloseStep::Pending{progress}=>assert_eq!(progress.released_bytes,RELEASED.load(Ordering::Relaxed)),_=>panic!()};
}

#[test] fn malformed_and_occupied_marker_preserve_input(){
 let r=PreparedRasterReservation{key:"bad".into(),credit:Some(Credit{slot:1,epoch:1}),claim:Some(Claim{width:1,height:1,byte_len:4,page_capacity:2,rows_per_page:1}),source_bytes:0};
 let mut bad=PreparedRasterFinalize::new(r,vec![1,2],Vec::new(),1,1); let mut marker=None;let mut e=RetainedAllocationEffect{g:full(),actual:&mut marker,work:1};assert!(matches!(bad.step(&mut e),PreparedRasterFinalizeStep::Fault(_, _)));assert_eq!(bad.source.as_ref().unwrap(),&[1,2]);assert!(bad.reservation.is_some());
 let mut occupied=owner();let mut marker=Some(99);let mut e=RetainedAllocationEffect{g:full(),actual:&mut marker,work:1};assert!(matches!(occupied.step(&mut e),PreparedRasterFinalizeStep::Fault(_, _)));assert_eq!(marker,Some(99));assert!(occupied.reservation.is_some());assert_eq!(occupied.slots.capacity(),0);
}
