//! 🧪 Typed stubs and preallocated pages; framework append is extracted separately.
#![allow(dead_code,private_interfaces,unused_imports)]
extern crate self as semio_framework_value_control_contract;
extern crate self as semio_framework_value;
extern crate self as semio_framework_pixels;
extern crate self as semio_plugin;
use std::mem::size_of;
const FANOUT:usize=16; const PAGE_BYTES:usize=4096;
static FAIL_RESERVE:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
#[derive(Clone,Copy,Debug)]enum PagedListRefusalKind{OwnershipLimit}
#[derive(Clone,Copy,Debug)]struct PagedListError{kind:PagedListRefusalKind,reason:&'static str}
#[derive(Clone,Copy,Debug)]pub struct ValueError;pub enum ValueRefusalKind{OwnershipLimit,WorkLimit,InvalidValue}
impl ValueError{fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self}fn invariant(_:&'static str)->Self{Self}}
impl From<PagedListError> for ValueError{fn from(_:PagedListError)->Self{Self}}
#[derive(Clone,Copy,Default,Debug)]pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Default,Debug)]pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
impl RetainedCloneProgress{fn checked_add(self,o:Self)->Result<Self,ValueError>{Ok(Self{copied_items:self.copied_items.checked_add(o.copied_items).ok_or(ValueError)?,copied_bytes:self.copied_bytes.checked_add(o.copied_bytes).ok_or(ValueError)?,retained_capacity_bytes:self.retained_capacity_bytes.checked_add(o.retained_capacity_bytes).ok_or(ValueError)?,released_bytes:self.released_bytes.checked_add(o.released_bytes).ok_or(ValueError)?})}fn saturating_add(self,o:Self)->Self{Self{copied_items:self.copied_items.saturating_add(o.copied_items),copied_bytes:self.copied_bytes.saturating_add(o.copied_bytes),retained_capacity_bytes:self.retained_capacity_bytes.saturating_add(o.retained_capacity_bytes),released_bytes:self.released_bytes.saturating_add(o.released_bytes)}}fn fits(self,g:RetainedCloneGrant)->bool{self.copied_items<=g.maximum_items&&self.copied_bytes<=g.maximum_copy_bytes&&self.retained_capacity_bytes<=g.maximum_capacity_bytes&&self.released_bytes<=g.maximum_release_bytes}}
#[derive(Debug)]pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{pub result:Result<T,E>,pub work:u128}
pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}
pub struct RetainedAllocationEffect<'a>{grant:RetainedCloneGrant,maximum:u64,start:u128,shared:std::rc::Rc<std::cell::Cell<u128>>,_marker:std::marker::PhantomData<&'a mut ()>}
impl RetainedAllocationEffect<'_>{pub fn grant(&self)->RetainedCloneGrant{self.grant}pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.maximum.saturating_sub((self.shared.get()-self.start) as u64))}pub fn funds(&self,d:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(self.grant,d)&&self.remaining_work_units()?>=w)}pub fn performed_boundary(&self)->u128{self.shared.get()}pub fn performed_work(&self)->u128{self.shared.get()-self.start}pub fn performed_since(&self,b:u128)->Result<u128,ValueError>{Ok(self.shared.get()-b)}pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.remaining_work_units()?{return Ok(false)}self.shared.set(self.shared.get()+u128::from(n));Ok(true)}pub fn reborrow(&mut self,g:RetainedCloneGrant,w:u64)->Result<RetainedAllocationEffect<'_>,ValueError>{if w>self.remaining_work_units()?||g.maximum_items>self.grant.maximum_items||g.maximum_copy_bytes>self.grant.maximum_copy_bytes||g.maximum_capacity_bytes>self.grant.maximum_capacity_bytes||g.maximum_release_bytes>self.grant.maximum_release_bytes||g.maximum_depth>self.grant.maximum_depth{return Err(ValueError)}Ok(RetainedAllocationEffect{grant:g,maximum:w,start:self.shared.get(),shared:self.shared.clone(),_marker:Default::default()})}}
pub enum PagedListReservationOutcome<T>{Denied,Ready(T)}
pub struct PagedListAllocationError{pub allocated_bytes:usize}
pub enum PagedListReservationFailure{Allocation{error:PagedListAllocationError,copied_bytes:usize},Work(ValueError)}
// @EXTRACT@
impl<T:Copy,const N:usize> PagedList<T,N>{
 fn next_reserve_copy_byte_demand(&self)->Result<usize,PagedListError>{Ok(32)}fn next_allocation_bytes(&self)->Result<usize,PagedListError>{Ok(4096)}fn next_reserve_depth_demand(&self)->Result<usize,PagedListError>{Ok(4)}fn reserve_one_work_demand(&self)->Result<u64,PagedListError>{Ok(1)}
 fn reserve_one_funded(&mut self,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<PagedListReservationOutcome<RetainedCloneProgress>,PagedListReservationFailure>{
  if !e.funds(RetirementDemand{copy_bytes:32,capacity_bytes:4096,depth:4,..Default::default()},1).unwrap(){return RetainedWorkOutcome{result:Ok(PagedListReservationOutcome::Denied),work:0}} e.performed(1).unwrap();
  let page=self.capacity/1024;let leaf=Page::Leaf{items:Vec::with_capacity(1024),slots:1024};
  if page==0{self.root.push(leaf)}else if page==1{let old=self.root.pop().unwrap();let mut children:[Vec<Page<T>>;16]=std::array::from_fn(|_|Vec::new());children[0].push(old);children[1].push(leaf);self.root.push(Page::Branch{height:1,children})}else{match self.root.first_mut().unwrap(){Page::Branch{children,..}=>children[page].push(leaf),_=>panic!("stub page tree")}}
  self.capacity+=1024;self.allocated+=4096;if FAIL_RESERVE.swap(false,std::sync::atomic::Ordering::SeqCst){return RetainedWorkOutcome{result:Err(PagedListReservationFailure::Allocation{error:PagedListAllocationError{allocated_bytes:4096},copied_bytes:32}),work:1}}RetainedWorkOutcome{result:Ok(PagedListReservationOutcome::Ready(RetainedCloneProgress{copied_items:1,copied_bytes:32,retained_capacity_bytes:4096,..Default::default()})),work:1}
 }
 fn len(&self)->usize{self.length}
 fn get(&self,index:usize)->Option<&T>{let page=index/1024;let at=index%1024;let leaf=match self.root.first()?{Page::Leaf{items,..}=>items,Page::Branch{children,..}=>match children[page].first()?{Page::Leaf{items,..}=>items,_=>return None}};leaf.get(at)}
 fn next_get_depth_demand(&self,_:usize)->Result<usize,PagedListError>{Ok(self.height()+3)}
}
impl<T,const N:usize> Default for PagedList<T,N>{fn default()->Self{Self{root:Vec::new(),length:0,capacity:0,allocated:0,payload_page_bytes:4096,reservation_epoch:0}}}
#[derive(Default)]pub struct RasterImage{pub width:u32,pub height:u32,pub pixels:Vec<u8>}
#[derive(Default)]pub struct PagedRaster{pub width:u32,pub height:u32,pub samples:PagedList<[u8;4],{usize::MAX}>}
pub mod png_encoding{use crate::ValueError;pub trait PagedPngRasterSource:crate::retirement::RetireOwned{fn width(&self)->u32;fn height(&self)->u32;fn byte_len(&self)->usize;fn byte_at(&self,index:usize)->Option<u8>;fn byte_depth(&self,index:usize)->Result<usize,ValueError>;}}
pub mod retirement{
 pub trait RetireOwned:Sized{type RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor;fn retirement_birth_bytes(&self)->Option<usize>;fn controlled_retirement_supported()->bool;}
 impl RetireOwned for crate::PagedRaster{type RetirementCursor=();fn retirement_seed(self){}fn retirement_birth_bytes(&self)->Option<usize>{Some(0)}fn controlled_retirement_supported()->bool{true}}
 pub mod controlled{use crate::{ValueError,RetirementDemand,RetainedAllocationEffect};pub struct ControlledRetirement<T>{value:Option<T>,empty:bool}impl<T> ControlledRetirement<T>{pub fn new(v:T)->Result<Self,(ValueError,T)>{Ok(Self{value:Some(v),empty:false})}pub fn original(&self)->Option<&T>{self.value.as_ref()}pub fn original_mut(&mut self)->Option<&mut T>{self.value.as_mut()}pub fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}pub fn terminal_is_empty(&self)->bool{self.empty}pub fn step(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>)->(){self.value.take();self.empty=true;}}}
}
pub mod __job{
 use crate::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
 #[derive(Debug)]pub struct OriginalTurnFailure;impl From<ValueError> for OriginalTurnFailure{fn from(_:ValueError)->Self{Self}}
 pub enum InteractiveJobCloseStep{Complete{progress:RetainedCloneProgress},Pending{progress:RetainedCloneProgress}}
 pub struct StepContext<'a>{pub grant:RetainedCloneGrant,pub marker:std::marker::PhantomData<&'a ()>}impl StepContext<'_>{pub fn retained_grant(&self)->RetainedCloneGrant{self.grant}}
 pub fn close_original_effect_step(cx:&mut StepContext<'_>,_:RetirementDemand,f:impl FnOnce(&mut RetainedAllocationEffect<'_>))->Result<InteractiveJobCloseStep,OriginalTurnFailure>{let mut e=crate::effect(cx.grant,100);f(&mut e);Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
 pub fn close_original_quoted_retained_step<E>(_:&mut StepContext<'_>,_:RetirementDemand,_:u64,f:impl FnOnce(RetainedCloneGrant)->RetainedWorkOutcome<RetainedCloneStep,E>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{f(crate::full());Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
}
fn full()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1024*1024,maximum_capacity_bytes:1024*1024,maximum_release_bytes:1024*1024,maximum_depth:32}}
fn effect(g:RetainedCloneGrant,work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant:g,maximum:work,start:0,shared:std::rc::Rc::new(std::cell::Cell::new(0)),_marker:Default::default()}}
mod producer{
 // @PRODUCER@
}
mod batch { // @BATCH@
}
use producer::{PagedColorFinish,OwnedPagedRgba};use png_encoding::PagedPngRasterSource;
#[test]fn source_binding_cancel_and_handoff_across_page_boundary(){
 let input=vec![[0.8,0.5,0.0];1025];let revision=[7;32];let mut owner=None;let mut e=effect(full(),1);assert!(PagedColorFinish::birth(&mut owner,&input,revision,1025,1,None,1.0,false,&mut e).unwrap().is_some());let mut owner=owner.unwrap();
 let other=input.clone();assert!(owner.quote(&other,revision).is_err());assert!(owner.quote(&input,[9;32]).is_err());let mut e=effect(full(),1);assert!(owner.advance(&input,revision,true,&mut e).result.is_err());
 let mut advances=0;while !owner.is_complete(){let quote=owner.quote(&input,revision).unwrap().unwrap();assert!(quote.retained.capacity_bytes<=1024*1024);let mut short=full();short.maximum_items=0;let mut e=effect(short,quote.work);let turn=owner.advance(&input,revision,false,&mut e);assert!(matches!(turn.result,Ok(RetainedCloneStep::Progress(p)) if p.copied_items==0));assert_eq!(turn.work,0);
 let mut e=effect(full(),quote.work);let turn=owner.advance(&input,revision,false,&mut e);assert!(turn.result.is_ok());advances+=1;assert!(advances<5000);}
 let mut output=None;let q=PagedColorFinish::handoff_quote();let mut short=full();short.maximum_copy_bytes=q.retained.copy_bytes-1;let mut e=effect(short,1);assert!(owner.handoff(&mut output,&input,revision,false,&mut e).unwrap().is_none());assert!(output.is_none());
 let mut e=effect(full(),1);assert!(owner.handoff(&mut output,&input,revision,false,&mut e).unwrap().is_some());let image=output.unwrap();assert_eq!(image.byte_len(),4100);for i in [0,1,1023,1024]{assert_eq!((0..4).map(|k|image.byte_at(i*4+k).unwrap()).collect::<Vec<_>>(),[204,128,0,255]);}let mut e=effect(full(),1);assert!(owner.handoff(&mut None,&input,revision,false,&mut e).is_err());
 owner.begin_close();let mut cx=__job::StepContext{grant:full(),marker:Default::default()};while !owner.terminal_is_empty(){owner.close_step(&mut cx).unwrap();}
}

fn deny_every_axis(owner:&mut PagedColorFinish,input:&[[f64;3]],revision:[u8;32]){
 let q=owner.quote(input,revision).unwrap().unwrap();let mut cases=vec![(RetainedCloneGrant{maximum_items:0,..full()},q.work),(full(),q.work-1)];
 if q.retained.copy_bytes>0{cases.push((RetainedCloneGrant{maximum_copy_bytes:q.retained.copy_bytes-1,..full()},q.work))}
 if q.retained.capacity_bytes>0{cases.push((RetainedCloneGrant{maximum_capacity_bytes:q.retained.capacity_bytes-1,..full()},q.work))}
 if q.retained.depth>0{cases.push((RetainedCloneGrant{maximum_depth:q.retained.depth-1,..full()},q.work))}
 for (g,w) in cases{let mut e=effect(g,w);let result=owner.advance(input,revision,false,&mut e);assert!(matches!(result.result,Ok(RetainedCloneStep::Progress(p)) if p.copied_items==0));assert_eq!(result.work,0);let after=owner.quote(input,revision).unwrap().unwrap();assert_eq!((after.work,after.retained.copy_bytes,after.retained.capacity_bytes,after.retained.depth),(q.work,q.retained.copy_bytes,q.retained.capacity_bytes,q.retained.depth));}
}
#[test]fn per_phase_short_grants_and_cancel_pending_pixel(){
 let input=vec![[0.1,0.2,0.3];2];let revision=[3;32];let mut slot=None;let mut e=effect(full(),1);PagedColorFinish::birth(&mut slot,&input,revision,2,1,None,1.0,false,&mut e).unwrap();let mut owner=slot.unwrap();
 for _ in 0..3{deny_every_axis(&mut owner,&input,revision);let q=owner.quote(&input,revision).unwrap().unwrap();let mut e=effect(full(),q.work);assert!(owner.advance(&input,revision,false,&mut e).result.is_ok());}
 deny_every_axis(&mut owner,&input,revision);let q=owner.quote(&input,revision).unwrap().unwrap();let mut e=effect(full(),q.work);assert!(owner.advance(&input,revision,false,&mut e).result.is_ok());
 let mut e=effect(full(),1);assert!(owner.advance(&input,revision,true,&mut e).result.is_err());owner.begin_close();let mut cx=__job::StepContext{grant:full(),marker:Default::default()};while !owner.terminal_is_empty(){owner.close_step(&mut cx).unwrap();}
}
#[test]fn reservation_partial_failure_reports_recorded_effects(){
 let input=vec![[0.1,0.2,0.3];1];let revision=[4;32];let mut slot=None;let mut e=effect(full(),1);PagedColorFinish::birth(&mut slot,&input,revision,1,1,None,1.0,false,&mut e).unwrap();let mut owner=slot.unwrap();FAIL_RESERVE.store(true,std::sync::atomic::Ordering::SeqCst);
 let q=owner.quote(&input,revision).unwrap().unwrap();let mut e=effect(full(),q.work);let turn=owner.advance(&input,revision,false,&mut e);let Err(failure)=turn.result else{panic!("expected synthetic partial refusal")};assert_eq!((failure.effects.copied_items,failure.effects.copied_bytes,failure.effects.retained_capacity_bytes),(1,32,4096));assert_eq!(turn.work,1);
 owner.begin_close();let mut cx=__job::StepContext{grant:full(),marker:Default::default()};while !owner.terminal_is_empty(){owner.close_step(&mut cx).unwrap();}
}

fn born(input:&[[f64;3]])->PagedColorFinish{let mut slot=None;let mut e=effect(full(),1);PagedColorFinish::birth(&mut slot,input,[1;32],input.len() as u32,1,None,1.0,false,&mut e).unwrap();slot.unwrap()}
fn close(mut owner:PagedColorFinish){owner.begin_close();let mut cx=__job::StepContext{grant:full(),marker:Default::default()};while !owner.terminal_is_empty(){owner.close_step(&mut cx).unwrap();}}
#[test]fn batch_obeys_remaining_grants_and_cancellation(){
 let input=vec![[0.8,0.5,0.0];1025];let mut owner=born(&input);let mut calls=0usize;let mut turns=0;let mut max_work=0;
 let mut e=effect(RetainedCloneGrant{maximum_items:0,..full()},100);let t=batch::advance_batch(&mut owner,&input,[1;32],&mut e,64,||false);assert!(matches!(t.result,Ok(RetainedCloneStep::Progress(p)) if p==Default::default()));assert_eq!(t.work,0);
 let mut e=effect(RetainedCloneGrant{maximum_items:64,..full()},100);let t=batch::advance_batch(&mut owner,&input,[1;32],&mut e,64,||{calls+=1;calls>3});assert!(matches!(t.result,Ok(RetainedCloneStep::Progress(p)) if p.copied_items==3));assert_eq!(calls,4);assert_eq!(t.work,8);
 while !owner.is_complete(){let grant=RetainedCloneGrant{maximum_items:7,maximum_copy_bytes:5000,maximum_capacity_bytes:4096,maximum_release_bytes:0,maximum_depth:8};let mut e=effect(grant,21);let t=batch::advance_batch(&mut owner,&input,[1;32],&mut e,64,||false);let p=match t.result{Ok(RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p))=>p,_=>panic!("batch failed")};assert!(p.fits(grant));assert!(t.work<=21);assert!(p.copied_items>0);max_work=max_work.max(t.work);turns+=1;assert!(turns<1000)}
 assert!(turns<400);assert!(max_work>4);let mut out=None;let mut e=effect(full(),1);owner.handoff(&mut out,&input,[1;32],false,&mut e).unwrap();let out=out.unwrap();for i in [0,1023,1024]{assert_eq!((0..4).map(|k|out.byte_at(4*i+k).unwrap()).collect::<Vec<_>>(),[204,128,0,255]);}close(owner);
}
#[test]fn batch_partial_reservation_failure_preserves_prior_receipts(){
 let input=vec![[0.1,0.2,0.3];1025];let mut owner=born(&input);let grant=RetainedCloneGrant{maximum_items:5000,..full()};let mut e=effect(grant,10000);let t=batch::advance_batch(&mut owner,&input,[1;32],&mut e,2047,||false);assert!(matches!(t.result,Ok(RetainedCloneStep::Progress(_))));FAIL_RESERVE.store(true,std::sync::atomic::Ordering::SeqCst);let mut e=effect(grant,100);let t=batch::advance_batch(&mut owner,&input,[1;32],&mut e,3,||false);let Err(f)=t.result else{panic!("expected partial failure")};assert_eq!(f.effects.copied_items,3);assert_eq!(f.effects.retained_capacity_bytes,4096);assert!(f.effects.copied_bytes>32);assert!(t.work>5);close(owner);
}
#[test]fn scaled_batch_profile_reports_calls(){
 let input=vec![[0.8,0.5,0.0];8192];let mut owner=born(&input);let grant=RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:65536,maximum_capacity_bytes:8192,maximum_release_bytes:0,maximum_depth:16};let start=std::time::Instant::now();let mut turns=0;let mut work=0u128;while !owner.is_complete(){let mut e=effect(grant,512);let t=batch::advance_batch(&mut owner,&input,[1;32],&mut e,128,||false);assert!(t.result.is_ok());work+=t.work;turns+=1;assert!(turns<300);}println!("8192 pixels: {turns} grouped calls, {work} work units, {:?}",start.elapsed());assert!(turns<150);close(owner);
}
