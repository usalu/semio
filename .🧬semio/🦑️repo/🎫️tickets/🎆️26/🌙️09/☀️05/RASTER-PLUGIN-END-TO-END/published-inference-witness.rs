//! 🧪️ Source-imported fixed-slot API with bounded authority doubles.
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
use std::{any::Any, sync::{Arc, Mutex}};
#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🗃️published/🦀️.rs"]
mod published;
pub mod retirement { pub trait RetireOwned: Send + 'static {} impl RetireOwned for u64 {} impl RetireOwned for u32 {} }
#[derive(Clone, Copy)] pub enum ValueRefusalKind { InvariantViolated }
#[derive(Debug)] pub struct ValueError;
impl ValueError { pub fn literal(_: ValueRefusalKind, _: &'static str) -> Self { Self } }
#[derive(Debug)] pub struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure { fn from(_: ValueError) -> Self { Self } }
#[derive(Clone, Copy, Default)] pub struct RetainedCloneGrant { pub maximum_items: usize, pub maximum_copy_bytes: usize, pub maximum_depth: usize }
#[derive(Default)] pub struct RetainedCloneProgress { pub copied_items: usize, pub copied_bytes: usize }
#[derive(Clone, Copy)] pub struct Identity(pub u64);
pub struct StepContext<'a> { grant: RetainedCloneGrant, fuel: u64, cancelled: bool, retiring: bool, operation: u64, generation: u64, phantom: std::marker::PhantomData<&'a ()> }
impl StepContext<'_> {
 fn original_source_parent(&mut self) -> Result<(), OriginalTurnFailure> { Ok(()) }
 fn operation(&self)->Identity {Identity(self.operation)} fn generation(&self)->Identity {Identity(self.generation)}
 fn is_cancelled(&self)->bool { self.cancelled } fn should_yield(&self)->bool { false }
 fn retirement_should_yield(&self)->bool { self.fuel == 0 }
 fn fuel_remaining(&self)->u64 { self.fuel } fn consume_fuel(&mut self,n:u64){ self.fuel-=n; }
 fn original_work_units_spent(&self)->u64 { 1000-self.fuel }
 fn retained_grant(&self)->RetainedCloneGrant {self.grant}
 fn consume_retained(&mut self,p:RetainedCloneProgress)->Result<(),OriginalTurnFailure>{self.grant.maximum_items-=p.copied_items;self.grant.maximum_copy_bytes-=p.copied_bytes;Ok(())}
 fn with_original_retirement<R>(&mut self,f:impl FnOnce(&mut Self)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure>{let old=self.retiring;self.retiring=true;let result=f(self);self.retiring=old;result}
 fn with_retained_loan<R: Copy>(&mut self,_:RetainedCloneGrant,f:impl FnOnce(&mut Self)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure>{f(self)}
}
trait Owner: Send {fn original_mut(&mut self)->Option<&mut dyn Any>;}
impl Owner for u64 {fn original_mut(&mut self)->Option<&mut dyn Any>{Some(self)}}
struct List(Vec<(&'static str,Box<dyn Owner>)>);
impl List {fn next_get_depth_demand(&self,_:usize)->Result<usize,ValueError>{Ok(1)} fn get_mut(&mut self,i:usize)->Option<&mut (&'static str,Box<dyn Owner>)>{self.0.get_mut(i)}}
struct Sessions { sessions:List, published:published::PublishedDirectory, closed:bool, closing:bool }
struct ArtifactInstanceOperationOwnerHandle { inner:Arc<Mutex<Sessions>> }
impl ArtifactInstanceOperationOwnerHandle {fn inference(&self)->&Arc<Mutex<Sessions>>{&self.inner}}
struct ArtifactInferenceSessionAccess<T:retirement::RetireOwned> { phase:u8,source:usize,operation:u64,generation:u64,name_pointer:usize,name_length:usize,index:usize, _kind:std::marker::PhantomData<T> }
fn original_inference_metadata(cx:&mut StepContext<'_>,copy:usize,depth:usize)->Result<bool,OriginalTurnFailure>{let g=cx.retained_grant();if cx.is_cancelled()||g.maximum_items==0||g.maximum_copy_bytes<copy||g.maximum_depth<depth{return Ok(false)}cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy})?;Ok(true)}
#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🗃️published/📬️access/🦀️.rs"] mod api;
use api::PublishedAccess;
const NAME:&str="raster.thumbnail";
fn context()->StepContext<'static>{StepContext{grant:RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:256,maximum_depth:4},fuel:1000,cancelled:false,retiring:false,operation:7,generation:4,phantom:std::marker::PhantomData}}
#[test] fn paid_and_cancelled_access_preserve_slot_and_loan() {
 let owner=ArtifactInstanceOperationOwnerHandle{inner:Arc::new(Mutex::new(Sessions{sessions:List(vec![(NAME,Box::new(1u64))]),published:Default::default(),closed:false,closing:false}))};
 let other=ArtifactInstanceOperationOwnerHandle{inner:Arc::new(Mutex::new(Sessions{sessions:List(vec![(NAME,Box::new(2u64))]),published:Default::default(),closed:false,closing:false}))};
 let access=ArtifactInferenceSessionAccess::<u64>{phase:5,source:Arc::as_ptr(&owner.inner) as usize,operation:7,generation:4,name_pointer:NAME.as_ptr() as usize,name_length:NAME.len(),index:0,_kind:std::marker::PhantomData};
 let mut short=context();short.grant.maximum_copy_bytes=0;assert!(!owner.publish_inference_slot(0,NAME,&access,&mut short).unwrap());
 let mut cx=context();assert!(owner.publish_inference_slot(0,NAME,&access,&mut cx).unwrap());
 let mut foreign=context();assert!(other.publish_inference_slot(0,NAME,&access,&mut foreign).is_err());
 let mut cx=context();assert!(matches!(other.with_published_inference::<u64,_>(0,NAME,false,&mut cx,|_,_|Ok(())).unwrap(),PublishedAccess::Missing));
 let mut cx=context();assert!(owner.with_published_inference::<u32,_>(0,NAME,false,&mut cx,|_,_|Ok(())).is_err());
 let mut cx=context();assert!(owner.with_published_inference::<u64,_>(0,"other.name",false,&mut cx,|_,_|Ok(())).is_err());
 let guard=owner.inner.lock().unwrap();let mut cx=context();assert!(matches!(owner.with_published_inference::<u64,_>(0,NAME,false,&mut cx,|_,_|Ok(())).unwrap(),PublishedAccess::Busy));drop(guard);
 let mut cx=context();cx.grant.maximum_items=0;assert!(matches!(owner.with_published_inference::<u64,_>(0,NAME,true,&mut cx,|v,_|{*v=9;Ok(())}).unwrap(),PublishedAccess::Busy));
 let mut cx=context();cx.grant.maximum_depth=1;assert!(matches!(owner.with_published_inference::<u64,_>(0,NAME,false,&mut cx,|v,_|{*v=9;Ok(())}).unwrap(),PublishedAccess::Busy));
 let mut cancelled=context();cancelled.cancelled=true;
 assert!(matches!(owner.with_published_inference::<u64,_>(0,NAME,false,&mut cancelled,|v,_|{*v=9;Ok(())}).unwrap(),PublishedAccess::Busy));
 assert!(matches!(owner.with_published_inference::<u64,_>(0,NAME,true,&mut cancelled,|v,_|{*v=5;Ok(())}).unwrap(),PublishedAccess::Applied(())));
 let mut cx=context();assert!(matches!(owner.with_published_inference::<u64,_>(0,NAME,false,&mut cx,|v,_|Ok(*v)).unwrap(),PublishedAccess::Applied(5)));
 owner.inner.lock().unwrap().closing=true;
 let mut cx=context();assert!(matches!(owner.with_published_inference::<u64,_>(0,NAME,true,&mut cx,|_,_|Ok(())).unwrap(),PublishedAccess::Closing));
}

#[test] fn exact_static_capability_refuses_equal_bytes_at_a_different_address() {
 static A:[u8;4]=*b"same"; static B:[u8;4]=*b"same";
 let a=std::str::from_utf8(&A).unwrap(); let b=std::str::from_utf8(&B).unwrap();
 assert_eq!(a,b); assert_ne!(a.as_ptr(),b.as_ptr());
 let owner=ArtifactInstanceOperationOwnerHandle{inner:Arc::new(Mutex::new(Sessions{sessions:List(vec![(a,Box::new(1u64))]),published:Default::default(),closed:false,closing:false}))};
 let access=ArtifactInferenceSessionAccess::<u64>{phase:5,source:Arc::as_ptr(&owner.inner) as usize,operation:7,generation:4,name_pointer:b.as_ptr() as usize,name_length:b.len(),index:0,_kind:std::marker::PhantomData};
 let mut cx=context(); assert!(owner.publish_exact_inference_slot(0,b,&access,&mut cx).is_err());
 let mut cx=context(); assert!(matches!(owner.with_published_slot::<u64,_>(0,b,false,&mut cx,|_,_|Ok(())).unwrap(),PublishedAccess::Missing));
 let mut cx=context(); assert!(owner.publish_inference_slot(0,b,&access,&mut cx).unwrap());
 let mut cx=context(); assert!(owner.with_published_slot::<u64,_>(0,b,false,&mut cx,|_,_|Ok(())).is_err());
 let mut cx=context(); assert!(matches!(owner.with_published_inference::<u64,_>(0,b,false,&mut cx,|v,_|Ok(*v)).unwrap(),PublishedAccess::Applied(1)));
}

#[test] fn exact_slot_loan_progresses_with_one_work_unit_and_closing_refuses_it() {
 let owner=ArtifactInstanceOperationOwnerHandle{inner:Arc::new(Mutex::new(Sessions{sessions:List(vec![(NAME,Box::new(7u64))]),published:Default::default(),closed:false,closing:false}))};
 let access=ArtifactInferenceSessionAccess::<u64>{phase:5,source:Arc::as_ptr(&owner.inner) as usize,operation:7,generation:4,name_pointer:NAME.as_ptr() as usize,name_length:NAME.len(),index:0,_kind:std::marker::PhantomData};
 let mut cx=context();assert!(owner.publish_exact_inference_slot(0,NAME,&access,&mut cx).unwrap());
 let mut cx=context();cx.fuel=1;assert!(matches!(owner.with_published_slot::<u64,_>(0,NAME,false,&mut cx,|v,_|Ok(*v)).unwrap(),PublishedAccess::Applied(7)));assert_eq!(cx.fuel,0);
 owner.inner.lock().unwrap().closing=true;let mut cx=context();cx.fuel=1;assert!(matches!(owner.with_published_slot::<u64,_>(0,NAME,false,&mut cx,|_,_|Ok(())).unwrap(),PublishedAccess::Closing));assert_eq!(cx.fuel,0);
}

