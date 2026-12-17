//! 🪙️ Retains the Cold relay's actual issuer History through guest and native handback.
use super::*;
use crate::{attest_actor_failure_if_needed,attest_bootstrap_header_return,attest_header_return,with_bootstrap_history_parts,with_frozen_history_parts,NativeInstanceHome};
use semio_framework_job::{OriginalNativeRecipientIdentity,OriginalNativeRetiredWitness};
use semio_plugin_host_wake::{GuestIssuedHistoryHome,GuestRelayAdmissionCall};

#[derive(Default,PartialEq,Eq)]
enum Capture{#[default] Select,BootstrapAccept,Journal,JournalAccept}
#[derive(Debug,PartialEq,Eq)]
enum FailureRoute{Signal,Fetch,Unexpected}
fn failure_route(signal:bool,active:bool,planned:bool)->FailureRoute{if signal{FailureRoute::Signal}else if active&&planned{FailureRoute::Fetch}else{FailureRoute::Unexpected}}

#[cfg(test)]
mod failure_routing_tests{
 use super::*;
 #[test]
 fn close_jobs_signal_is_independent_of_completed_fetch(){
  assert_eq!(failure_route(true,true,false),FailureRoute::Signal);
  assert_eq!(failure_route(true,true,true),FailureRoute::Signal);
  assert_eq!(failure_route(false,true,true),FailureRoute::Fetch);
  assert_eq!(failure_route(false,true,false),FailureRoute::Unexpected);
  assert_eq!(failure_route(false,false,false),FailureRoute::Unexpected);
 }
}

pub(super) struct ColdEscrow{
 producer:OriginalNativeRecipientIdentity,
 history:Option<OriginalNativeLease<GuestIssuedHistoryHome>>,
 history_id:Option<OriginalNativeRecipientIdentity>,
 witness:Option<OriginalNativeRetiredWitness>,
 capture:Capture,
 journal:GuestFrozenHistoryCapture,
 reserved:bool,
 issued:bool,
 return_witnessed:bool,
 failure_header:bool,
 producer_closed:bool,
 reconciled:bool,
}

impl ColdEscrow{
 pub(super) fn new(producer:OriginalNativeRecipientIdentity)->Self{
  Self{producer,history:None,history_id:None,witness:None,capture:Capture::default(),journal:GuestFrozenHistoryCapture::default(),reserved:false,issued:false,return_witnessed:false,failure_header:false,producer_closed:false,reconciled:false}
 }
 fn history(&mut self)->Result<&mut OriginalNativeLease<GuestIssuedHistoryHome>,ValueError>{self.history.as_mut().ok_or_else(||refused("cold job lost its admitted issuer history"))}
 pub(super) fn loan_step(&mut self,driver:&GuestRelayWakeDriver,producer:&mut OriginalNativeLease<GuestRelayNativeHome>,purpose:GuestRelayGuestPurpose,header:usize,cleanup:bool)->Result<Option<GuestRelayGuestSubloan>,GuestRelayAdmissionFailure>{
  if self.history.is_none(){
   if cleanup{return Err(refused("cleanup cannot create its missing cold job issuer history").into())}
   driver.dispatch_admission_step(false,|_,cx|{
    let result=cx.admit_original_native(&mut Some(GuestIssuedHistoryHome::empty()),&mut self.history).map(|_|());
    GuestRelayAdmissionCall{result,execution:None}
   })?;
   self.history_id=self.history.as_ref().map(OriginalNativeLease::recipient_identity);
   return Ok(None)
  }
  if !self.reserved{
   let history=self.history()?;
   let mut ready=false;
   driver.dispatch_operation_step(false,cleanup,|cx|{history.with_native_borrow(cx,|history,cx|{ready=GuestIssuedHistoryHome::reserve_step(history,cx)?;Ok(())})?;Ok(())})?;
   self.reserved=ready;
   return Ok(None)
  }
  let loan=match driver.pending_guest_subloan(producer)?{
   Some(loan)=>Some(loan),
   None if cleanup=>driver.admit_cleanup_guest_subloan(producer,header)?,
   None=>driver.admit_guest_subloan(producer,purpose,header)?,
  };
  let Some(loan)=loan else{return Ok(None)};
  if loan.purpose()!=purpose{return Err(refused("cold job changed the purpose of its reserved issuer loan").into())}
  if !self.issued{
   let mut ready=false;
   let history=self.history()?;
   driver.dispatch_operation_step(false,cleanup,|cx|{history.with_native_pair_borrow(producer,cx,|history,producer,cx|{ready=GuestIssuedHistoryHome::commit_issued_step(history,&producer,loan,cx)?;Ok(())})?;Ok(())})?;
   self.issued=ready;
   return Ok(None)
  }
  Ok(Some(loan))
 }
 pub(super) fn began_loan(&mut self){self.reserved=false;self.issued=false;}

 pub(super) fn capture_step(&mut self,driver:&GuestRelayWakeDriver,producer:&mut OriginalNativeLease<GuestRelayNativeHome>,frontier:FrozenReceiptFrontier,loan:GuestRelayGuestSubloan,cleanup:bool)->Result<(),GuestRelayAdmissionFailure>{
  let mut ready=false;
  match self.capture{
   Capture::Select if matches!(frontier,FrozenReceiptFrontier::Scalar)=>{
    let mut selected=None;
    let history=self.history()?;
    driver.dispatch_escrow_reconciliation_step(cleanup,|cx,mut issuer|{
     selected=with_bootstrap_history_parts(history,producer,cx,|history,frozen,_,cx|{ready=issuer.apply_bootstrap(history,&frozen,loan,cx)?;Ok(())})?;
     Ok(())
    })?;
    if selected==Some(false){self.capture=Capture::Journal}else if ready{self.capture=Capture::BootstrapAccept}
   },
   Capture::Select=>self.capture=Capture::Journal,
   Capture::BootstrapAccept=>{
    let history=self.history()?;
    driver.dispatch_operation_step(false,cleanup,|cx|{
     with_bootstrap_history_parts(history,producer,cx,|history,frozen,state,cx|{
      let controller=state.controller.as_mut().ok_or_else(||refused("bootstrap lost its cold job controller"))?;
      GuestIssuedHistoryHome::with_bootstrap_call_step(history,&frozen,cx,|call,identity,cx|{ready=controller.accept_bootstrap_step(call,identity,cx)?;Ok(())})?;
      Ok(())
     })?;
     Ok(())
    })?;
    if ready{self.capture=Capture::Select}
   },
   Capture::Journal=>{
    let history=self.history.as_mut().ok_or_else(||refused("cold job lost its admitted issuer history"))?;
    if self.journal.advance(driver,history,producer,frontier,loan,cleanup)?{self.capture=Capture::JournalAccept}
   },
   Capture::JournalAccept=>{
    let mut attest=false;
    let mut capture_ack=false;
    let mut failure_header=false;
    let history=self.history()?;
    driver.dispatch_operation_step(false,cleanup,|cx|{
     with_frozen_history_parts(history,producer,frontier,cx,|history,frozen,state,cx|{
      let controller=state.controller.as_mut().ok_or_else(||refused("journal lost its cold job controller"))?;
      GuestIssuedHistoryHome::with_journaled_receipt_step(history,&frozen,cx,|view,cx|{
       if view.is_actor_failure(){
        let call=view.actor_failure_call()?;
        let signal=matches!(call.status,semio_plugin_guest_contract::original_actor_context::ActorFailureStatus::Signal);
        let route=failure_route(signal,controller.failure_route(),controller.failure_call_planned());
        if route==FailureRoute::Signal&&!controller.has_signal_reference(){attest=true;return Ok(())}
        if route==FailureRoute::Signal&&controller.failure_route(){return controller.reject_secondary_signal(&call,cx)}
        if route==FailureRoute::Unexpected{return Err(refused("actor failure response has no matching active fetch plan").into())}
        if route==FailureRoute::Fetch{
        cx.with_original_retirement(|cx|{
         if !controller.failure_fetch.capture_frozen_step(&frozen,cx)?||!controller.failure_fetch.settle_journaled_step(&view,cx)?{return Ok(())}
         if controller.failure_fetch.terminal_ack_ready()&&controller.failure_ack_frame.is_none(){capture_ack=true;return Ok(())}
         ready=controller.accept_journaled_step(&view,frozen.header_len(),cx)?;
         if ready{failure_header=true;}
         Ok(())
        })?;
        return Ok(())
        }
       }
       ready=controller.accept_journaled_step(&view,frozen.header_len(),cx)?;
       Ok(())
      })?;
      Ok(())
     })?;
     Ok(())
    })?;
    if attest{
     driver.dispatch_operation_step(false,cleanup,|cx|{
      producer.with_native_borrow(cx,|producer,cx|{
       attest_actor_failure_if_needed(producer,matches!(frontier,FrozenReceiptFrontier::Scalar),cx,|state|state.controller.as_ref().is_some_and(|controller|!controller.has_signal_reference()),|state|state.controller.as_mut().expect("attested cold controller").failure_reference_slot())?;
       Ok(())
      })?;
      Ok(())
     })?;
    }
    if capture_ack{
     driver.dispatch_operation_step(false,cleanup,|cx|cx.with_original_retirement(|cx|{
      producer.with_native_borrow(cx,|producer,cx|{
       NativeInstanceHome::with_frozen_origin(producer,cx,|runtime,mut producer,cx|{
        let(instance,state)=producer.value_mut().frozen_parts()?;
        let controller=state.controller.as_mut().ok_or_else(||refused("failure acknowledgment lost its cold controller"))?;
        runtime.capture_original_actor_failure_ack(instance,&mut controller.failure_ack_frame,cx)?;
        Ok(())
       })?;
       Ok(())
      })?;
      Ok(())
     }))?;
    }
    if ready{self.failure_header=failure_header;self.capture=Capture::Select;self.journal=GuestFrozenHistoryCapture::default();}
   },
  }
  Ok(())
 }

 pub(super) fn handback_step(&mut self,driver:&GuestRelayWakeDriver,producer:&mut OriginalNativeLease<GuestRelayNativeHome>,header:ColdHeader,scalar:bool,cleanup:bool)->Result<bool,GuestRelayAdmissionFailure>{
  let mut witnessed=self.return_witnessed;
  if !witnessed{driver.dispatch_operation_step(false,cleanup,|cx|{
   producer.with_native_borrow(cx,|mut producer,cx|{
    producer.value_mut().with_native(cx,|_,_,_,state,_|{
     let controller=state.controller.as_ref().ok_or_else(||refused("handback lost its cold job controller"))?;
     witnessed=controller.header_returned.is_some()||controller.bootstrap_returned.is_some();
     Ok(())
    })?;
    if !witnessed{
     witnessed=match header{
      ColdHeader::Bootstrap(identity)=>attest_bootstrap_header_return(producer,identity,cx,|state|&mut state.controller.as_mut().unwrap().bootstrap_returned)?,
      ColdHeader::Journal(identity)=>attest_header_return(producer,scalar,identity,cx,|state|&mut state.controller.as_mut().unwrap().header_returned)?,
     };
    }
    Ok(())
   })?;
   Ok(())
  })?;}
  if !witnessed{return Ok(false)}
  self.return_witnessed=true;
  if !self.apply_failure_return(driver,producer,header,cleanup)?{return Ok(true)}
  let history=self.history()?;
  let mut finished=false;
  driver.dispatch_operation_step(false,cleanup,|cx|{
   history.with_native_pair_borrow(producer,cx,|history,mut producer,cx|{
    producer.value_mut().with_native(cx,|_,_,_,state,cx|{
     let controller=state.controller.as_mut().ok_or_else(||refused("handback lost its cold job controller"))?;
     let ready=match header{
      ColdHeader::Bootstrap(_)=>GuestIssuedHistoryHome::receive_bootstrap_header_return_step(history,&mut controller.bootstrap_returned,cx)?,
      ColdHeader::Journal(_)=>GuestIssuedHistoryHome::receive_header_return_step(history,&mut controller.header_returned,cx)?,
     };
     if ready{finished=controller.finish_header_return_step(cx)?;}
     Ok(())
    })?;
    Ok(())
   })?;
   Ok(())
  })?;
  if finished{self.return_witnessed=false;self.failure_header=false;}
  Ok(true)
 }

 fn apply_failure_return(&mut self,driver:&GuestRelayWakeDriver,producer:&mut OriginalNativeLease<GuestRelayNativeHome>,header:ColdHeader,cleanup:bool)->Result<bool,GuestRelayAdmissionFailure>{
  let mut ready=false;
  driver.dispatch_operation_step(false,cleanup,|cx|cx.with_original_retirement(|cx|{
   producer.with_native_borrow(cx,|producer,cx|{
    NativeInstanceHome::with_frozen_origin(producer,cx,|runtime,mut producer,cx|{
     let(instance,state)=producer.value_mut().frozen_parts()?;
     let controller=state.controller.as_mut().ok_or_else(||refused("failure handback lost its cold controller"))?;
     if !self.failure_header||!matches!(header,ColdHeader::Journal(_))||controller.failure_applied{ready=true;return Ok(())}
     if controller.failure_fetch.terminal_ack_ready()&&controller.failure_ack_host.is_none(){
      if controller.failure_ack_lower.is_none(){
       runtime.finish_original_actor_failure_ack(instance,&mut controller.failure_ack_frame,&mut controller.failure_ack_lower,cx)?;
      }else{
       runtime.seal_original_actor_failure_ack(producer,|home|{
        let(instance,state)=home.frozen_parts()?;
        let controller=state.controller.as_mut().ok_or_else(||refused("failure acknowledgment lost its cold controller"))?;
        let reference=controller.failure_fetch.original_reference().ok_or_else(||refused("failure acknowledgment lost its reference"))?;
        let returned=controller.header_returned.as_ref().ok_or_else(||refused("failure acknowledgment lost its header return"))?;
        Ok((instance,reference,returned,&mut controller.failure_ack_lower,&mut controller.failure_ack_host))
       },cx)?;
      }
      return Ok(())
     }
     if !pay(cx,size_of::<bool>(),true)?{return Ok(())}
     let returned=controller.header_returned.as_ref().ok_or_else(||refused("failure response lost its header return"))?;
     if controller.failure_fetch.header_returned_step(returned,&mut controller.failure_ack_host,cx)?{controller.failure_applied=true;ready=true;}
     Ok(())
    })?;
    Ok(())
   })?;
   Ok(())
  }))?;
  Ok(ready)
 }

 pub(super) fn retire_step(&mut self,driver:&GuestRelayWakeDriver)->Result<bool,GuestRelayAdmissionFailure>{
  let Some(history)=self.history_id else{return Ok(true)};
  if self.history.is_some(){
   driver.dispatch_operation_step(false,true,|cx|{OriginalNativeLease::return_slot_step(&mut self.history,cx)?;Ok(())})?;
   return Ok(false)
  }
  if !self.producer_closed{
   let producer=self.producer;
   let mut closed=false;
   driver.dispatch_operation_step(true,true,|cx|{closed=cx.close_original_native_recipient_step(producer)?;Ok(())})?;
   self.producer_closed=closed;
   return Ok(false)
  }
  if self.witness.is_none(){
   let producer=self.producer;
   driver.dispatch_return_birth_close_step(|cx|{
    if let Some(witness)=cx.original_native_retired_witness(producer)?{
     if pay(cx,size_of::<Option<OriginalNativeRetiredWitness>>(),true)?{self.witness=Some(witness)}
    }
    Ok(())
   })?;
   return Ok(false)
  }
  if !self.reconciled{
   let mut reconciled=false;
   driver.dispatch_escrow_reconciliation_step(true,|cx,mut issuer|{
   cx.with_original_native_root_step::<GuestIssuedHistoryHome>(history,|home,cx|{
    reconciled=issuer.retire_closed_history_step(home,self.producer,self.witness.as_ref().unwrap(),cx)?;
    Ok(())
   })?;
   Ok(())
   })?;
   self.reconciled=reconciled;
   return Ok(false)
  }
  let mut closed=false;
  driver.dispatch_operation_step(false,true,|cx|{closed=cx.close_original_native_recipient_step(history)?;Ok(())})?;
  if closed{self.history_id=None;self.witness=None;}
  Ok(closed)
 }
}
