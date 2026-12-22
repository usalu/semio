//! 🔐️ Acquires one trusted query lease in the operation's real Source before startup.
use super::{GuestRelayOperation, GuestRelayOperationStatus, OriginalQueryLeaseAcquirer};
use semio_framework_value::{ValueError,ValueRefusalKind};
use semio_plugin_host_wake::{GuestRelayAdmissionFailure,GuestRelayWakeDriver};
use semio_framework_job::{OriginalTurnFailure,StepContext};

impl GuestRelayOperation {
 /// 🎟️ One Source turn invokes the trusted callback only while the real Home is unopened.
 fn acquire_original_query_lease_step(&mut self,acquire:&mut OriginalQueryLeaseAcquirer<'_>)->Result<bool,GuestRelayAdmissionFailure>{
  if self.driver.operation_abandoned(){return Err(refused().into())}
  let mut acquired=false;
  self.driver.dispatch_operation_step(false,false,|cx|{acquired=self.admission.acquire_original_query_lease_from(acquire,cx)?;Ok(())})?;
  Ok(acquired)
 }
 /// ⏳️ Keeps the operation alive through yielded Source turns until its trusted owner is admitted.
 pub async fn acquire_original_query_lease_from(&mut self,acquire:&mut OriginalQueryLeaseAcquirer<'_>)->GuestRelayOperationStatus{
  if self.failure.is_some()||self.cleanup_failure.is_some(){return GuestRelayOperationStatus::Failed}
  match self.acquire_original_query_lease_inner(acquire).await{Ok(())=>GuestRelayOperationStatus::Complete,Err(error)=>{*self.failure=Some(error);GuestRelayOperationStatus::Failed}}
 }
 async fn acquire_original_query_lease_inner(&mut self,acquire:&mut OriginalQueryLeaseAcquirer<'_>)->Result<(),GuestRelayAdmissionFailure>{
  if self.driver.operation_abandoned(){return Err(refused().into())}
  let driver=&self.driver;let admission=&mut self.admission;let mut guard=Guard{driver,armed:true};let mut idle=0u32;let mut last=None;
  loop{
   let mut acquired=false;driver.dispatch_operation_step(false,false,|cx|{acquired=admission.acquire_original_query_lease_from(acquire,cx)?;Ok(())})?;
   if acquired{guard.armed=false;return Ok(())}
   let now=driver.original_remaining().ok();if now.is_some()&&now==last{idle+=1}else{idle=0;last=now}
   if idle>=65536{driver.abandon_operation();return Err(refused().into())}
   semio_framework_async::yield_once().await;
  }
 }
}
struct Guard<'a>{driver:&'a GuestRelayWakeDriver,armed:bool}
impl Drop for Guard<'_>{fn drop(&mut self){if self.armed{self.driver.abandon_operation()}}}
fn refused()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"original query lease admission cannot progress on its actual Source")}

/// 🧯️ Retires an external registration failure on its issuing operation Source.
pub async fn retire_query_registration_failure(driver:&GuestRelayWakeDriver,slot:&mut Option<GuestRelayAdmissionFailure>,read:&mut dyn FnMut(&GuestRelayAdmissionFailure,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<(),GuestRelayAdmissionFailure>{
 crate::operation_admission::retire_failure(driver,slot,read).await
}
