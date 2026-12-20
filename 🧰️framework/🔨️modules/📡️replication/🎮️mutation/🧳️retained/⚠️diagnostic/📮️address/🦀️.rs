//! 📮 Bounded custody transfer into diagnostic row addresses.
use super::{RetainedDiagnosticPart,RetainedDiagnosticSpec};
use semio_framework_replication_retained_field::retained_mutation_demand_fits;
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress}};
use std::mem::{ManuallyDrop,size_of};
fn invalid()->ValueError{ValueError::invariant("diagnostic address custody changed")}
fn named(spec:&RetainedDiagnosticSpec,index:usize)->Result<bool,ValueError>{Ok(spec.parts().ok_or_else(invalid)?.iter().any(|part|matches!(part,RetainedDiagnosticPart::Target(i) if *i==index)))}
fn named_count(spec:&RetainedDiagnosticSpec)->Result<usize,ValueError>{let parts=spec.parts().ok_or_else(invalid)?;Ok(parts.iter().enumerate().filter(|(at,part)|match part{RetainedDiagnosticPart::Target(i)=>!parts[..*at].iter().any(|earlier|matches!(earlier,RetainedDiagnosticPart::Target(j) if j==i)),_=>false}).count())}

/// 📬 Transfers the existing staged list and then named target slots.
#[derive(Default)]
pub(super) struct DiagnosticAddress{stage:u8,at:usize}
impl DiagnosticAddress{
 pub(super) fn is_done(&self)->bool{self.stage==3}
 pub(super) fn demand<const N:usize>(&self,spec:&RetainedDiagnosticSpec,address:&Option<Vec<String>>)->Result<RetirementDemand,ValueError>{
  if self.is_done(){return Err(invalid())}let mut capacity=0;let mut release=0;
  if self.stage==1{let rows=address.as_ref().ok_or_else(invalid)?;let required=rows.len().checked_add(named_count(spec)?).ok_or_else(invalid)?;if required>rows.capacity(){capacity=required.checked_mul(size_of::<String>()).ok_or_else(invalid)?;release=rows.capacity().checked_mul(size_of::<String>()).ok_or_else(invalid)?}}
  Ok(RetirementDemand{copy_bytes:size_of::<Self>()+size_of::<Vec<String>>()+2*size_of::<String>(),capacity_bytes:capacity,release_bytes:release,depth:1,..Default::default()})
 }
 pub(super) fn step<const N:usize>(&mut self,spec:&RetainedDiagnosticSpec,slots:&mut [ManuallyDrop<Option<String>>;N],list:&mut Option<Vec<String>>,address:&mut Option<Vec<String>>,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{
  let demand=self.demand::<N>(spec,address)?;if !retained_mutation_demand_fits(demand,grant){return Ok(Default::default())}let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
  match self.stage{
   0=>{if address.is_some(){return Err(invalid())}*address=Some(list.take().unwrap_or_default());self.stage=1},
   1=>{let rows=address.as_mut().ok_or_else(invalid)?;let old=rows.capacity();let additional=named_count(spec)?;if rows.len().checked_add(additional).ok_or_else(invalid)?>old{rows.try_reserve_exact(additional).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic address allocation refused"))?;progress.retained_capacity_bytes=rows.capacity()*size_of::<String>();progress.released_bytes=old*size_of::<String>();}self.stage=2;self.at=0},
   2=>{if self.at<N{if named(spec,self.at)?{let row=slots[self.at].take().ok_or_else(invalid)?;address.as_mut().ok_or_else(invalid)?.push(row)}self.at+=1}else{self.stage=3}},
   _=>return Err(invalid()),
  }
  if !progress.fits(grant){return Err(invalid().with_retained_progress(progress))}Ok(progress)
 }
}
