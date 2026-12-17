//! 🧯️ Actor failures use the original guest, issuer journal and caller-owned fault recipient.
use super::*;
use semio_plugin_host_actor_failure::{ActorFailureFetch,ActorFailureFetchStatus as Status,ActorFailureRecipient};

impl PluginInstanceHandle {
 pub(super) fn service_failure(&mut self,driver:&GuestRelayWakeDriver)->Result<(),GuestRelayAdmissionFailure>{
  let producer=self.home.as_mut().ok_or_else(||refused("actor failure lost the producer"))?;
  let fault=&mut self.actor_failure;
  let mut pair=None;
  driver.dispatch_operation_step(false,true,|cx|cx.with_original_retirement(|cx|{
   producer.with_native_borrow(cx,|mut producer,cx|{
    let (_,state)=producer.value_mut().frozen_parts()?;
    let owner=state.controller.as_mut().ok_or_else(||refused("actor failure lost its controller"))?;
    let status=owner.failure_fetch.status(cx)?;
    match status{
     Status::Empty=>{
      ActorFailureFetch::bind_step(producer,|home|{
       let (_,state)=home.frozen_parts()?;
       let owner=state.controller.as_mut().ok_or_else(||refused("failure binding lost its controller"))?;
       Ok(owner.failure_binding())
      },fault,cx)?;
     }
     Status::Action if owner.failure_page().is_some()=>owner.finish_failure_page(cx)?,
     Status::Action=>owner.select_failure_step(cx)?,
     Status::Page if owner.failure_page().is_none()=>owner.select_failure_step(cx)?,
     Status::Page|Status::PrepareFault|Status::SealFault=>pair=Some(status),
     Status::FinishSeal=>{owner.failure_fetch.finish_seal_step(cx)?;}
     Status::Deliver=>{owner.failure_fetch.deliver_step(&mut owner.failure_recipient,cx)?;}
     Status::Recipient if owner.failure_accepted.is_some()=>{owner.failure_fetch.accept_recipient_step(&mut owner.failure_accepted,cx)?;}
     Status::Recipient=>{
      ActorFailureRecipient::accept_into_step(producer,|home|{
       let (_,state)=home.frozen_parts()?;
       let owner=state.controller.as_mut().ok_or_else(||refused("recipient lost its controller"))?;
       Ok((&mut owner.failure_recipient,owner.failure_fetch.recipient_permit().ok_or_else(||refused("failure lost its permit"))?,&mut owner.failure_accepted))
      },cx)?;
     }
     _=>return Err(refused("actor failure has no service action").into()),
    }
    Ok(())
   })?;
   Ok(())
  }))?;
  if let Some(status)=pair{
   driver.dispatch_operation_step(false,true,|cx|cx.with_original_retirement(|cx|{
    producer.with_native_pair_slot(fault,cx,|producer,home,fault,cx|{
     GuestRelayNativeHome::with_frozen_origin(producer,cx,|runtime,mut producer,cx|{
      let(instance,state)=producer.value_mut().frozen_parts()?;
      let owner=state.controller.as_mut().ok_or_else(||refused("failure service lost its controller"))?;
      match status{
       Status::PrepareFault=>{owner.failure_fetch.prepare_fault_step(home,cx)?;}
       Status::Page=>{
        let(pointer,length)=owner.failure_page().ok_or_else(||refused("failure page has no extent"))?;
        if owner.failure_fetch.copy_page_step(runtime,instance,pointer,length,home,cx)?{owner.finish_failure_page(cx)?;}
       }
       Status::SealFault=>{owner.failure_fetch.seal_fault_step(home,fault,cx)?;}
       _=>return Err(refused("actor failure has no paired action").into()),
      }
      Ok(())
     })?;
     Ok(())
    })?;
    Ok(())
   }))?;
  }
  Ok(())
 }
}
