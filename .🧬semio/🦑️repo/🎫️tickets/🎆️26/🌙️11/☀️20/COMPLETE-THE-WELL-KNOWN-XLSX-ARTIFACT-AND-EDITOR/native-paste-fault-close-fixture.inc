#![allow(dead_code)]
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_native_owned;
extern crate self as semio_plugin;
extern crate self as semio_s_artifact_stdio_xlsx_base_native_packet;
#[derive(Debug,PartialEq,Eq)]
pub struct ValueError(&'static str);
impl ValueError{pub fn invariant(value:&'static str)->Self{Self(value)}}
pub type OriginalTurnFailure=ValueError;
pub struct OriginalNativeReceivingOutcome(pub u8,pub u8);
pub struct StepContext<'a>{pub funded:bool, pub retiring:bool, pub slot:&'a mut usize}
impl StepContext<'_>{pub fn original_retirement_active(&self)->bool{self.retiring}}
pub trait ArtifactApp{}
pub struct ArtifactReservedToolJobRequest<A>(std::marker::PhantomData<A>);
pub mod retained_clone {
 #[derive(Default)]
 pub struct RetainedCloneClose{pub active:bool}
 impl RetainedCloneClose{pub fn is_empty(&self)->bool{!self.active}}
}
pub mod native_decoding{pub struct NativeReceivingEffectOutcome<E>(pub E);}
pub mod action_packet{pub struct ActionPacketFailure(pub u8);}
pub mod decoder_scope {pub struct NativePasteDecoderReceipt(pub u8,pub u8);}
pub mod ingress_owner{
 use super::*;
 use crate::{action_packet::ActionPacketFailure,decoder_scope::NativePasteDecoderReceipt,
             native_decoding::NativeReceivingEffectOutcome,retained_clone::RetainedCloneClose};
 use std::pin::Pin;

 pub enum NativeIngressClose{Pending,FaultsResident,ReceivingDrained}
 pub enum NativePayloadClose{Pending,FaultResident,PacketResident,Complete}
 pub struct NativePasteIngress<A>{pub stage: u8,pub payload:bool,pub decoder:Option<NativePasteDecoderReceipt>,
  pub settlement:Option<OriginalNativeReceivingOutcome>, pub app:std::marker::PhantomData<A>}
 impl<A> NativePasteIngress<A>{
  pub fn close_receiving(mut self:Pin<&mut Self>,_:&mut ArtifactReservedToolJobRequest<A>,_:usize,
   native:&mut Option<NativeReceivingEffectOutcome<ValueError>>,packet:&mut Option<ActionPacketFailure>,
   _: &mut StepContext<'_>)->Result<NativeIngressClose,OriginalTurnFailure>{
   let this=unsafe{self.as_mut().get_unchecked_mut()};
   if this.decoder.is_some()||this.settlement.is_some(){return Ok(NativeIngressClose::FaultsResident)}
   let step=match this.stage{
    0=>{*native=Some(NativeReceivingEffectOutcome(ValueError::invariant("native")));NativeIngressClose::Pending},
    1=>{*packet=Some(ActionPacketFailure(9));NativeIngressClose::Pending},
    _=>NativeIngressClose::ReceivingDrained,
   };
   this.stage+=1;Ok(step)
  }
  pub fn close_payload(self:Pin<&mut Self>,_:&ArtifactReservedToolJobRequest<A>,_:&mut StepContext<'_>)->Result<NativePayloadClose,OriginalTurnFailure>{
   Ok(if self.payload{NativePayloadClose::FaultResident}else{NativePayloadClose::Complete})
  }
  pub fn settlement_receipt(self:Pin<&Self>)->Option<&OriginalNativeReceivingOutcome>{self.get_ref().settlement.as_ref()}
  pub fn decoder_receipt(self:Pin<&Self>)->Option<&NativePasteDecoderReceipt>{self.get_ref().decoder.as_ref()}
  pub fn take_settlement_failure(self:Pin<&mut Self>,out:&mut Option<OriginalNativeReceivingOutcome>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
   let this=unsafe{self.get_unchecked_mut()};
   replace_slot(cx,1,||*out=this.settlement.take())
  }
  pub fn take_decoder_failure(self:Pin<&mut Self>,out:&mut Option<NativePasteDecoderReceipt>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
   let this=unsafe{self.get_unchecked_mut()};
   replace_slot(cx,1,||*out=this.decoder.take())
  }
  pub fn take_payload_failure(self:Pin<&mut Self>,out:&mut Option<NativePasteDecoderReceipt>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
   let this=unsafe{self.get_unchecked_mut()};
   replace_slot(cx,1,||{assert!(this.payload);this.payload=false;*out=Some(NativePasteDecoderReceipt(40,41));})
  }
 }
 pub fn replace_slot(cx:&mut StepContext<'_>,_:usize,run:impl FnOnce())->Result<bool,OriginalTurnFailure>{
  if !cx.funded{return Ok(false)}
  *cx.slot+=1;run();Ok(true)
 }
 pub fn retire_outcome<T>(slot:&mut Option<T>,close:&mut RetainedCloneClose,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if !cx.funded{return Ok(())}
  if close.active{assert!(slot.is_none());close.active=false;}
  else{assert!(slot.take().is_some());close.active=true;}
  Ok(())
 }
}
#[path="fault-close.rs"] mod fault_close;
use fault_close::{NativePasteCloseFaults,NativePasteCloseStep,NativePasteFault};
use std::pin::Pin;
struct App;
impl ArtifactApp for App{}
#[test]
fn independent_refusals_return_one_at_a_time_before_close() {
 let mut ingress=ingress_owner::NativePasteIngress{stage:0,payload:true,
   decoder:Some(decoder_scope::NativePasteDecoderReceipt(2,3)),
   settlement:Some(OriginalNativeReceivingOutcome(5,7)),app:std::marker::PhantomData::<App>};
 let mut owner=Pin::new(&mut ingress);
 let mut request=ArtifactReservedToolJobRequest(std::marker::PhantomData);
 let mut faults=NativePasteCloseFaults::default();
 let mut count=0;
 let mut cx=StepContext{funded:false,retiring:true,slot:&mut count};
 assert_eq!(owner.as_mut().close(&mut request,2,&mut faults,&mut cx).unwrap(),NativePasteCloseStep::Pending);
 assert!(faults.fault().is_none());
 cx.funded=true;
 for expected in [0,1,2,3,4] {
  assert_eq!(owner.as_mut().close(&mut request,2,&mut faults,&mut cx).unwrap(),NativePasteCloseStep::Fault);
  let current=match faults.fault().unwrap() {
   NativePasteFault::Settlement(v)=>{assert_eq!((v.0,v.1),(5,7));0},
   NativePasteFault::Decoder(v)=>{assert_eq!((v.0,v.1),(2,3));1},
   NativePasteFault::Native(v)=>{assert_eq!(v.0.0,"native");2},
   NativePasteFault::Packet(v)=>{assert_eq!(v.0,9);3},
   NativePasteFault::Payload(v)=>{assert_eq!((v.0,v.1),(40,41));4},
  };
  assert_eq!(current,expected);
  assert!(!faults.retire_observed(&mut cx).unwrap());
  assert_eq!(owner.as_mut().close(&mut request,2,&mut faults,&mut cx).unwrap(),NativePasteCloseStep::Pending);
  for _ in 0..4{if faults.retire_observed(&mut cx).unwrap(){break}}
  assert!(faults.terminal_is_empty());
 }
 assert_eq!(owner.close(&mut request,2,&mut faults,&mut cx).unwrap(),NativePasteCloseStep::Complete);
}
