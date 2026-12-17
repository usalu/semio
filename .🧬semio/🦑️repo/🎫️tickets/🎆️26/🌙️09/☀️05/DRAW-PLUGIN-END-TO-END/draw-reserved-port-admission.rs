//! 🚪️ Admits a source-bound page port before the reserved worker is mounted.
use std::sync::Arc;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};
use super::{exchange::PageExchange,guard::SourceGuard,lease};

pub struct DrawReservedPortAdmission<R>{guard:Option<SourceGuard>,port:Option<Arc<PageExchange<R>>>}
impl<R> Default for DrawReservedPortAdmission<R>{fn default()->Self{Self{guard:None,port:None}}}
impl<R> DrawReservedPortAdmission<R>{
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}
  let grant=cx.retained_grant();
  if self.guard.is_none(){
   let candidate=SourceGuard::capture_parent(cx)?;
   let demand=RetirementDemand{copy_bytes:std::mem::size_of::<SourceGuard>(),depth:1,..Default::default()};
   if !retained_clone_grant_admits(grant,demand){return Ok(false)}
   let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{
    if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok::<_,ValueError>(RetainedCloneProgress::default())}
    self.guard=Some(candidate);Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
   })? else{return Ok(false)};
   cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
   let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;
   return Ok(false)
  }
  let witness=self.guard.as_ref().unwrap().verify_parent(cx)?;
  if self.port.is_some(){return Ok(true)}
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|lease::birth(&mut self.port,&witness,effect).result)? else{return Ok(false)};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
  let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;
  Ok(self.port.is_some())
 }
 pub fn port(&self)->Option<&Arc<PageExchange<R>>>{self.port.as_ref()}
 pub fn take(self)->Option<(SourceGuard,Arc<PageExchange<R>>)>{Some((self.guard?,self.port?))}
}
