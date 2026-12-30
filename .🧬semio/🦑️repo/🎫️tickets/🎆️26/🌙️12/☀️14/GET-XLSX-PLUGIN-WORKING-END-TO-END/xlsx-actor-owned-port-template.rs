//! 🧪 Compile source-extracted actor owner with simulated framework API ports.
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
use std::{marker::PhantomData,sync::Arc};
#[derive(Debug)] pub struct ValueError; impl ValueError {pub fn invariant(_: &str)->Self{Self}}
#[derive(Debug)] pub struct OriginalTurnFailure; impl From<ValueError> for OriginalTurnFailure{fn from(_:ValueError)->Self{Self}}
#[derive(Clone,Copy)] pub struct OriginalSourceBinding(u64); impl OriginalSourceBinding{fn matches(self,cx:&StepContext<'_>)->bool{self.0==cx.source}}
#[derive(Clone,Copy,Default)] pub struct RetirementDemand{pub copy_bytes:usize,pub depth:usize}
#[derive(Clone,Copy)] pub struct Grant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize}
#[derive(Default)] pub struct Progress{pub copied_items:usize,pub copied_bytes:usize}
pub type RetainedCloneProgress=Progress;
pub enum RetainedCloneStep{Complete(Progress),Progress(Progress)}
pub struct RetainedWorkOutcome<T>{pub result:Result<T,ValueError>,pub work:u128}
pub struct Effect{work:u128}
impl Effect{fn performed(&mut self,units:u128)->Result<bool,ValueError>{self.work+=units;Ok(true)}}
pub struct SharedUtf8(Arc<str>);
impl SharedUtf8{fn as_str(&self)->&str{&self.0}fn same_allocation(&self,other:&Self)->bool{Arc::ptr_eq(&self.0,&other.0)}fn admit_clone(&self,effect:&mut Effect)->RetainedWorkOutcome<(Self,Progress)>{effect.work+=1;RetainedWorkOutcome{result:Ok((Self(Arc::clone(&self.0)),Progress{copied_items:1,copied_bytes:0})),work:1}}}
pub struct ControlledRetirement<T>(T);impl<T> ControlledRetirement<T>{fn original(&self)->Option<&T>{Some(&self.0)}}
pub struct StepContext<'a>{source:u64,cancelled:bool,settlement_fail:bool,grant:Grant,phantom:PhantomData<&'a ()>}
impl StepContext<'_>{fn is_cancelled(&self)->bool{self.cancelled}fn should_yield(&self)->bool{false}fn fuel_remaining(&self)->u64{1}fn retained_grant(&self)->Grant{self.grant}fn with_original_source_effect<R>(&mut self,_:Grant,f:impl FnOnce(&mut Self,&mut Effect)->R)->Result<Option<(R,u128)>,OriginalTurnFailure>{let mut e=Effect{work:0};let r=f(self,&mut e);Ok(Some((r,e.work)))}}
fn plugin_grant_funds(d:RetirementDemand,g:Grant)->bool{d.copy_bytes<=g.maximum_copy_bytes&&d.depth<=g.maximum_depth}
pub fn receive_original_retained_work(cx: &mut StepContext<'_>,work:RetainedWorkOutcome<RetainedCloneStep>)->Result<RetainedCloneStep,OriginalTurnFailure>{if cx.settlement_fail{Err(OriginalTurnFailure)}else{work.result.map_err(Into::into)}}

/* SOURCE-EXTRACTION */

fn main(){
 let case=std::env::args().nth(1).expect("case");let src=OriginalSourceBinding(7);let actor=SharedUtf8(Arc::from("actor-original"));let foreign=SharedUtf8(Arc::from("actor-original"));let conflict=ControlledRetirement(SharedUtf8(Arc::from("actor-other")));let mut cx=StepContext{source:7,cancelled:false,settlement_fail:false,grant:Grant{maximum_items:1,maximum_copy_bytes:4096,maximum_depth:4},phantom:PhantomData};
 let loan=MountedOriginalActorLoan{actor:&actor,source:&src,publication:None};let mut output=None;
 let result=match case.as_str(){
  "admit"=>{assert!(loan.admit(&mut output,&mut cx).unwrap());assert_eq!(output.as_ref().unwrap().actor(&loan,&cx).unwrap(),"actor-original");"accept"},
  "denied"=>{cx.grant.maximum_items=0;assert!(!loan.admit(&mut output,&mut cx).unwrap());assert!(output.is_none());"wait"},
  "foreign-source"=>{cx.source=8;assert!(loan.admit(&mut output,&mut cx).is_err());assert!(output.is_none());"refuse"},
  "foreign-actor"=>{assert!(loan.admit(&mut output,&mut cx).unwrap());let wrong=MountedOriginalActorLoan{actor:&foreign,source:&src,publication:None};assert!(output.as_ref().unwrap().actor(&wrong,&cx).is_err());"refuse"},
  "conflicting-publication"=>{let wrong=MountedOriginalActorLoan{actor:&actor,source:&src,publication:Some(&conflict)};assert!(wrong.admit(&mut output,&mut cx).is_err());assert!(output.is_none());"refuse"},
  "cancelled"=>{cx.cancelled=true;assert!(loan.admit(&mut output,&mut cx).is_err());"refuse"},
  "occupied"=>{assert!(loan.admit(&mut output,&mut cx).unwrap());assert!(loan.admit(&mut output,&mut cx).is_err());"refuse"},
  "settlement-refusal"=>{cx.settlement_fail=true;assert!(loan.admit(&mut output,&mut cx).is_err());assert!(output.is_some());"refuse"},
  "transfer-admit"=>{assert!(loan.admit(&mut output,&mut cx).unwrap());let mut dst=None;assert!(MountedOriginalActorOwner::transfer(&mut output,&mut dst,&loan,&mut cx).unwrap());assert!(output.is_none()&&dst.is_some());"accept"},
  "transfer-denied"=>{assert!(loan.admit(&mut output,&mut cx).unwrap());let mut dst=None;cx.grant.maximum_items=0;assert!(!MountedOriginalActorOwner::transfer(&mut output,&mut dst,&loan,&mut cx).unwrap());assert!(output.is_some()&&dst.is_none());"wait"},
  "transfer-foreign-actor"=>{assert!(loan.admit(&mut output,&mut cx).unwrap());let mut dst=None;let wrong=MountedOriginalActorLoan{actor:&foreign,source:&src,publication:None};assert!(MountedOriginalActorOwner::transfer(&mut output,&mut dst,&wrong,&mut cx).is_err());assert!(output.is_some()&&dst.is_none());"refuse"},
  "transfer-foreign-source"=>{assert!(loan.admit(&mut output,&mut cx).unwrap());let mut dst=None;cx.source=8;assert!(MountedOriginalActorOwner::transfer(&mut output,&mut dst,&loan,&mut cx).is_err());assert!(output.is_some()&&dst.is_none());"refuse"},
  "transfer-occupied"=>{assert!(loan.admit(&mut output,&mut cx).unwrap());let mut dst=None;assert!(loan.admit(&mut dst,&mut cx).unwrap());assert!(MountedOriginalActorOwner::transfer(&mut output,&mut dst,&loan,&mut cx).is_err());assert!(output.is_some()&&dst.is_some());"refuse"},
  "transfer-settlement-refusal"=>{assert!(loan.admit(&mut output,&mut cx).unwrap());let mut dst=None;cx.settlement_fail=true;assert!(MountedOriginalActorOwner::transfer(&mut output,&mut dst,&loan,&mut cx).is_err());assert!(output.is_none()&&dst.is_some());"refuse"},
  _=>panic!("unknown case"),
 };println!("{result}");
}
