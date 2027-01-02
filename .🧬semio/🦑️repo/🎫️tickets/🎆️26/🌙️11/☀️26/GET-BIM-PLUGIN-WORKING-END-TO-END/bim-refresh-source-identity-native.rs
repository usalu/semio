use std::{marker::PhantomData,sync::{Arc,Weak}};
type ViewModel = u32;
#[derive(Debug)] struct OriginalTurnFailure;
struct StepContext<'a>{funded:bool,cancelled:bool,_l:PhantomData<&'a ()>}
impl StepContext<'_>{
 fn is_cancelled(&self)->bool{self.cancelled}
 fn with_original_native_weak_parent<R:Copy>(&mut self,_:&Arc<ViewModel>,f:impl FnOnce(&mut Self)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure>{f(self)}
 fn return_original_native_weak(&mut self,weak:&mut Option<Weak<ViewModel>>)->Result<Option<()>,OriginalTurnFailure>{if !self.funded{return Ok(None)}drop(weak.take());Ok(Some(()))}
}
fn demand<T>(){}
fn paid(cx:&mut StepContext<'_>,_:())->Result<bool,OriginalTurnFailure>{Ok(cx.funded)}
fn invalid()->OriginalTurnFailure{OriginalTurnFailure}
mod source { include!("🗑️generated/bim-refresh-source-identity-stage/identity-test-enabled.rs"); }
#[test] fn identity_is_exact_and_return_requires_funding(){
 let original=Arc::new(7);let equal=Arc::new(7);let mut cx=StepContext{funded:false,cancelled:false,_l:PhantomData};let mut slot=None;
 assert!(!source::OriginalRefreshSourceIdentity::admit(&original,&mut slot,&mut cx).unwrap());assert!(slot.is_none());
 cx.funded=true;assert!(source::OriginalRefreshSourceIdentity::admit(&original,&mut slot,&mut cx).unwrap());let mut record=slot.take().unwrap();
 assert_eq!(record.matches(&original,&mut cx).unwrap(),Some(true));assert_eq!(record.matches(&equal,&mut cx).unwrap(),Some(false));
 cx.cancelled=true;assert_eq!(record.matches(&original,&mut cx).unwrap(),None);cx.cancelled=false;
 assert!(record.close_step(&equal,&mut cx).is_err());cx.funded=false;assert!(!record.close_step(&original,&mut cx).unwrap());assert!(!record.terminal_is_empty());cx.funded=true;assert!(record.close_step(&original,&mut cx).unwrap());assert!(record.terminal_is_empty());assert_eq!(Arc::weak_count(&original),0);
}

#[test] fn retained_parent_survives_partial_and_funded_weak_return(){
 let original=Arc::new(9);let mut parent=Some(Arc::clone(&original));let observer=Arc::downgrade(&original);let mut cx=StepContext{funded:true,cancelled:false,_l:PhantomData};let mut identity=None;
 assert!(source::OriginalRefreshSourceIdentity::admit(parent.as_ref().unwrap(),&mut identity,&mut cx).unwrap());drop(original);assert!(observer.upgrade().is_some());
 cx.cancelled=true;cx.funded=false;assert!(!identity.as_mut().unwrap().close_step(parent.as_ref().unwrap(),&mut cx).unwrap());assert!(observer.upgrade().is_some());
 cx.funded=true;assert!(identity.as_mut().unwrap().close_step(parent.as_ref().unwrap(),&mut cx).unwrap());drop(identity.take());drop(parent.take());assert!(observer.upgrade().is_none());
}
