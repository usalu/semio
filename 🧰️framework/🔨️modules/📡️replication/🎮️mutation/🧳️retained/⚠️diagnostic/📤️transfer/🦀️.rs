//! 📤️ Moves one admitted diagnostic into already-reserved caller storage.
use super::*;
use semio_framework_value::RetainedWorkOutcome;

impl<const N:usize> RetainedDiagnosticPreparation<N>{
 /// 📐️ Quotes the row move and the released one-row vector spine.
 pub fn take_into_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Vec<MutationMessage>>()+size_of::<MutationMessage>(),release_bytes:size_of::<MutationMessage>(),depth:1,..Default::default()}}
 /// 📤️ Transfers the original row only when the destination has an existing free slot.
 pub fn take_into(&mut self,destination:&mut Vec<MutationMessage>,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<RetainedCloneProgress>,OriginalRetirementFailure>{
  let mut work=0;let result=(||{
   self.take_work_demand()?;
   if destination.len()==destination.capacity(){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic destination has no reserved row").into())}
   if self.ledger.as_ref().is_none_or(|ledger|ledger.retained_messages().len()!=1){return Err(ValueError::invariant("one original diagnostic row required").into())}
   let demand=Self::take_into_demand();if !retained_mutation_demand_fits(demand,grant){return Ok(None)}
   let turn=self.take(grant);work=turn.work;let Some((mut rows,_))=turn.result? else{return Ok(None)};
   let row=rows.pop().expect("one original diagnostic row");destination.push(row);drop(rows);
   Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))
  })();RetainedWorkOutcome{result,work}
 }
}
