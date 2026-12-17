"""🧪 Try a separately funded vector retirement handoff."""
from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent;base=p/'🗑️generated/draw-mounted-scene-direct-child-dec12.rs'
assert hashlib.sha256(base.read_bytes()).hexdigest()=='5a83ee28245a2f4770f4dd596683930685f76f948524198d7fda6b0a2d94b4d3'
s=base.read_text();marker=' /// 🧹️ Retain actual source authority while all child and intermediate plan owners drain.'
new=""" /// 💰️ Quotes the two owner slots and optional completed plan for a funded handoff.
 pub fn retirement_transfer_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<Self>>()+std::mem::size_of::<Option<DocumentVectorRetirement<'a>>>()+std::mem::size_of::<Option<DocumentScenePlan>>(),depth:1,..Default::default()}}
 /// 🤝️ Keeps the original in its slot until the whole transfer is admitted.
 #[inline(never)]
 pub fn transfer_retirement(value:&mut Option<Self>,retirement:&mut Option<DocumentVectorRetirement<'a>>,output:&mut Option<DocumentScenePlan>,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  let before=effect.performed_work();let grant=effect.grant();let result=(||{if value.is_none(){return Ok(RetainedCloneStep::Complete(Default::default()));}if retirement.is_some()||output.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Vector transfer destination occupied"));}if value.as_ref().is_some_and(|job|job.suspended_snapshot.is_some()){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Vector transfer requires its original snapshot"));}let demand=Self::retirement_transfer_demand();if grant.maximum_items==0||grant.maximum_depth<demand.depth||grant.maximum_copy_bytes<demand.copy_bytes||effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()));}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"Vector transfer exceeded Work"));}let (closed,plan)=value.take().expect("vector transfer source selected").into_retirement();*retirement=Some(closed);*output=plan;Ok(RetainedCloneStep::Complete(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_work()-before})
 }
"""
assert s.count(marker)==1;s=s.replace(marker,new+marker)
out=p/'🗑️generated/draw-mounted-funded-handoff-dec12.rs';out.write_text(s);print('candidate',hashlib.sha256(out.read_bytes()).hexdigest())
