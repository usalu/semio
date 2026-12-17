#![allow(dead_code)]
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_native_owned;
extern crate self as semio_s_artifact_stdio_xlsx_base_native_packet;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetirementDemand;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetainedCloneGrant(u8);
#[derive(Debug, PartialEq, Eq)]
pub struct ValueError(&'static str);
impl ValueError { pub fn invariant(message:&'static str)->Self{Self(message)} }
pub type OriginalTurnFailure=ValueError;
pub type OriginalRetirementFailure=ValueError;
pub struct RetainedCloneStep;
pub struct RetainedAllocationEffect<'a>(Option<u64>,std::marker::PhantomData<&'a ()>);
impl RetainedAllocationEffect<'_> { pub fn work_source_turn(&self)->Option<u64>{self.0} }
pub mod retained_clone {
 use super::*;
 pub type OriginalSourceTurnIdentity=u64;
 pub trait OriginalEffectProducer { fn validate_context(&self,c:&crate::close_producer::ClipboardCloseContext<'_>)->Result<(),ValueError>; }
 pub struct OriginalEffectAuthority<T>{producer:T,pending:bool}
 impl OriginalEffectAuthority<crate::close_producer::ClipboardCloseProducer>{
  pub fn new(producer:crate::close_producer::ClipboardCloseProducer)->Self{Self{producer,pending:false}}
  pub fn producer(&self)->&crate::close_producer::ClipboardCloseProducer{&self.producer}
  pub fn has_pending_action(&self)->bool{self.pending}
  pub fn into_producer(self)->Result<crate::close_producer::ClipboardCloseProducer,Self>{if self.pending{Err(self)}else{Ok(self.producer)}}
  pub fn drive(&mut self,c:&mut crate::close_producer::ClipboardCloseContext<'_>,_:&mut RetainedAllocationEffect<'_>,action:&mut Option<bool>)->Result<bool,ValueError>{
   self.producer.validate_context(c)?;
   let crate::close_producer::ClipboardCloseTarget::Arguments(source)=&mut c.target;
   source.turns+=1;
   let ready=action.is_some();
   self.pending=!ready;
   *action=(!ready).then_some(true);
   Ok(ready)
  }
 }
}
pub mod close_producer {
 use super::*;
 use crate::retained_clone::OriginalEffectProducer;
 pub enum ClipboardCloseTarget<'a>{ Arguments(&'a mut crate::action_source::OwnedArgumentSource) }
 pub struct ClipboardCloseContext<'a>{ pub target:ClipboardCloseTarget<'a>,pub body:usize,pub turn:u64 }
 pub struct ClipboardCloseProducer{ptr:usize,body:usize,turn:u64}
 impl ClipboardCloseProducer {
  pub fn select(c:&ClipboardCloseContext<'_>)->Result<Self,ValueError>{
   let ClipboardCloseTarget::Arguments(a)=&c.target;
   Ok(Self{ptr:std::ptr::from_ref(&**a) as usize,body:c.body,turn:c.turn})
  }
 }
 impl OriginalEffectProducer for ClipboardCloseProducer {
  fn validate_context(&self,c:&ClipboardCloseContext<'_>)->Result<(),ValueError>{
   let chosen=Self::select(c)?;
   if (self.ptr,self.body,self.turn)!=(chosen.ptr,chosen.body,chosen.turn){return Err(ValueError::invariant("wrong close target"))}Ok(())
  }
 }
}
pub mod action_source {
 use super::*;
 #[derive(Default)]
 pub struct OwnedArgumentSource{pub turns:u8}
 impl OwnedArgumentSource {pub fn close_quote(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{assert_eq!(body,16);Ok((RetirementDemand,2))}}
}
pub mod native_decoding {
 use super::*;
 use crate::{close_producer::ClipboardCloseProducer,retained_clone::OriginalEffectAuthority};
 pub struct NativeReceivingEffect<T>{action:Option<bool>,marker:std::marker::PhantomData<T>}
 impl<T> Default for NativeReceivingEffect<T>{fn default()->Self{Self{action:None,marker:std::marker::PhantomData}}}
 impl<T> NativeReceivingEffect<T>{pub fn has_no_retained_custody(&self)->bool{self.action.is_none()}}
 #[derive(Debug,PartialEq,Eq)]
 pub enum NativeReceivingFailure{RetirementEffect(ValueError)}
 pub struct Outcome{pub result:Result<RetainedCloneStep,ValueError>}
 pub enum NativeReceivingEffectPoll{Pending{work:u128},Complete(Outcome)}
 pub struct Native{pub turn:u64}
 impl Native {
  pub fn receive_original_effect(&mut self,_:RetirementDemand,_:u64, frame:&mut NativeReceivingEffect<ValueError>, authority:&mut OriginalEffectAuthority<ClipboardCloseProducer>,run:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<ClipboardCloseProducer>,&mut Option<bool>)->Result<bool,ValueError>)->Result<NativeReceivingEffectPoll,ValueError>{
   let mut effect=RetainedAllocationEffect(Some(self.turn),std::marker::PhantomData);
   if run(self,&mut effect,authority,&mut frame.action)?{return Ok(NativeReceivingEffectPoll::Complete(Outcome{result:Err(ValueError::invariant("retained child refusal"))}))}
   Ok(NativeReceivingEffectPoll::Pending{work:1})
  }
 }
}
pub mod decoder_scope {pub type NativePasteDecoderReceipt=Result<(),super::native_decoding::NativeReceivingFailure>;}
pub struct StepContext<'a>{pub native:&'a mut native_decoding::Native,pub offered:RetainedCloneGrant}
impl StepContext<'_>{
 pub fn native_retirement_quote(_:RetirementDemand,w:u64)->(RetainedCloneGrant,u64){(RetainedCloneGrant(1),w)}
 pub fn original_retirement_active(&self)->bool{true}
 pub fn original_source_turn_identity(&self)->Option<u64>{Some(self.native.turn)}
 pub fn native_receiving_identity(&self)->Option<u64>{Some(7)}
 pub fn with_native_retirement_receiving_exact_value(&mut self,out:&mut Option<decoder_scope::NativePasteDecoderReceipt>,quote:(RetainedCloneGrant,u64),run:impl FnOnce(&mut native_decoding::Native,RetainedCloneGrant,u64)->Result<decoder_scope::NativePasteDecoderReceipt,ValueError>)->Result<bool,ValueError>{
  *out=Some(run(self.native,self.offered,quote.1)?);Ok(true)
 }
}
#[path="argument-retirement.rs"] mod argument_retirement;
#[test]
fn retry_keeps_the_same_owner_and_returns_original_failure() {
 let mut retirement=argument_retirement::ArgumentRetirement::default();
 let mut original=action_source::OwnedArgumentSource::default();
 let mut foreign=action_source::OwnedArgumentSource::default();
 argument_retirement::ArgumentRetirement::select(&mut original,16,5).unwrap()(&mut retirement);
 let mut native=native_decoding::Native{turn:5};
 let mut cx=StepContext{native:&mut native,offered:RetainedCloneGrant(0)};
 let mut out=None;
 assert!(retirement.receive(&mut original,&mut out,&mut cx).is_err());
 assert_eq!(original.turns,0);
 cx.offered=RetainedCloneGrant(1);
 assert!(retirement.receive(&mut original,&mut out,&mut cx).unwrap());
 assert_eq!(out.take(),Some(Ok(())));
 assert!(!retirement.can_retire());
 assert!(retirement.receive(&mut foreign,&mut out,&mut cx).is_err());
 assert_eq!(foreign.turns,0);
 assert!(retirement.receive(&mut original,&mut out,&mut cx).unwrap());
 assert!(matches!(out.take(),Some(Err(native_decoding::NativeReceivingFailure::RetirementEffect(ValueError("retained child refusal"))))));
 assert_eq!(original.turns,2);
 assert!(retirement.can_retire());
 retirement.retire();
 assert!(retirement.terminal_is_empty());
}
