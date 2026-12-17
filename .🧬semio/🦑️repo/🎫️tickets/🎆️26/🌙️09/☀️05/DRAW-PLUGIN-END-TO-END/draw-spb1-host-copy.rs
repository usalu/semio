//! 📦️ Reborrows job-owned SPB1 and host buffer for each funded copy turn.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::retained_clone_grant_admits};
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
use super::guard::VerifiedDispatch;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"host blob page copy refused")}
pub struct HostPageCopy{source:OriginalSourceTurnIdentity,length:usize,at:usize,cancelled:bool}
impl HostPageCopy{
 pub fn admit(page:&PagedBytes<{usize::MAX}>,output:&Vec<u8>,cursor:&mut Option<Self>,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=(||{if cursor.is_some()||page.len()<56||page.len()>65536||!output.is_empty()||output.capacity()!=0||!dispatch.permits(effect){return Err(invalid())}let source=effect.work_source_turn().ok_or_else(invalid)?;let d=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}*cursor=Some(Self{source,length:page.len(),at:0,cancelled:false});Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 pub fn cancel(&mut self){self.cancelled=true}pub fn complete(&self)->bool{!self.cancelled&&self.at==self.length}
 pub fn step(&mut self,page:&PagedBytes<{usize::MAX}>,output:&mut Vec<u8>,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  let before=effect.performed_work();
  let result=(||{
   if self.cancelled||!dispatch.permits_source(self.source,effect)||page.len()!=self.length||output.len()!=self.at{return Err(invalid())}
   if self.complete(){return Ok(Default::default())}
   let grant=effect.grant();
   if output.capacity()==0{
    let demand=RetirementDemand{capacity_bytes:self.length,depth:1,..Default::default()};
    if !retained_clone_grant_admits(grant,demand)||effect.remaining_work_units()?<1{return Ok(Default::default())}
    if effect.actual().is_some()||!effect.performed(1)?{return Err(invalid())}
    *effect.actual()=Some(0);
    let result=output.try_reserve_exact(self.length);
    *effect.actual()=Some(output.capacity());
    result.map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"host blob page allocation refused"))?;
    let progress=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:output.capacity(),..Default::default()};
    if output.capacity()>grant.maximum_capacity_bytes{return Err(invalid().with_retained_progress(progress))}
    return Ok(progress)
   }
   let available=effect.remaining_work_units()?;
   let bytes=page.retained_bytes();
   let lookup=bytes.get_source_work_demand(self.at).map_err(ValueError::from)?;
   let limit=(self.length-self.at).min(4096).min(grant.maximum_copy_bytes).min(usize::try_from(available.saturating_sub(lookup)).unwrap_or(usize::MAX));
   if limit==0||!retained_clone_grant_admits(grant,RetirementDemand{copy_bytes:1,depth:1,..Default::default()}){return Ok(Default::default())}
   if !effect.performed(lookup)?{return Err(invalid())}
   let leaf=bytes.contiguous_at(self.at).ok_or_else(invalid)?;
   let count=limit.min(leaf.len());
   if count==0||output.capacity()-output.len()<count||!effect.performed(count as u64)?{return Err(invalid())}
   output.extend_from_slice(&leaf[..count]);
   self.at+=count;
   Ok(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})
  })();
  RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}
