//! 🌐️ Actor-local funded submission of a retained blob page through the host registry.
use semio_framework::{Fault,MediaType};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress};
use semio_plugin_actor_host::{Host,requests::SharedRequestReceiver};
use super::exchange::{PageExchange,PageRequest};
use super::guard::VerifiedDispatch;
pub fn submit(host:&Host,exchange:&PageExchange<SharedRequestReceiver>,instance:u32,activation:u64,media_type:MediaType,wake:&mut Option<std::task::Waker>,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,Option<RetainedCloneProgress>),Fault>{
 if !dispatch.permits_source(exchange.source_identity(),effect){return Err(Fault::from("blob page actor source changed"))}
 enum Refusal{Deferred,Fault(Fault)}
 let mut progress=None;let submitted=exchange.actor_submit(|request|{
  let PageRequest{scope,bytes}=request;
  if scope.instance!=instance||scope.activation!=activation{return Err((Refusal::Fault(Fault::from("blob page actor scope changed")),PageRequest{scope,bytes}))}
  let Some(waker)=wake.take()else{return Err((Refusal::Fault(Fault::from("blob page actor wake is absent")),PageRequest{scope,bytes}))};
  match host.blob_write_retained_funded(media_type,bytes,waker,effect){Ok((receiver,receipt))=>{progress=Some(receipt);Ok(receiver)},Err(semio_plugin_actor_host::requests::OwnedRequestRefusal::Deferred(waker,bytes))=>{*wake=Some(waker);Err((Refusal::Deferred,PageRequest{scope,bytes}))},Err(semio_plugin_actor_host::requests::OwnedRequestRefusal::Fault(fault,waker,bytes))=>{*wake=Some(waker);Err((Refusal::Fault(fault),PageRequest{scope,bytes}))}}
 });match submitted{Ok(submitted)=>Ok((submitted,progress)),Err(Refusal::Deferred)=>Ok((false,None)),Err(Refusal::Fault(fault))=>Err(fault)}
}
