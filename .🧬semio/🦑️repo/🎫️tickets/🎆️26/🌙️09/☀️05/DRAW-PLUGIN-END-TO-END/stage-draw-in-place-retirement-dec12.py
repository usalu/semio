"""🧪 Try funded in-place vector retirement without moving the job."""
from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent;base=p/'🗑️generated/draw-mounted-scene-direct-child-dec12.rs'
assert hashlib.sha256(base.read_bytes()).hexdigest()=='5a83ee28245a2f4770f4dd596683930685f76f948524198d7fda6b0a2d94b4d3'
s=base.read_text();start=s.index("pub struct DocumentVectorJob<'a>");end=s.index('/// 🔐️ Actual private byte ownership closes',start);part=s[start:end].replace('step_semantic:bool,step_cpu:bool,','step_semantic:bool,step_cpu:bool,retirement_started:bool,').replace('step_semantic:false,step_cpu:false','step_semantic:false,step_cpu:false,retirement_started:false');s=s[:start]+part+s[end:];i=s.index('/// 🔐️ Actual private byte ownership closes');j=s.index('#[derive(semio_framework_value::RetireOwned)]\n#[value(send_only)]\n#[doc(hidden)]\npub struct BorrowedVectorOwners',i)
part=s[i:j].replace('DocumentVectorRetirement','DocumentVectorInPlaceRetirement').replace("pub struct DocumentVectorInPlaceRetirement<'a>{pub source:Option<DocumentVectorSource<'a>>,job:DocumentVectorJob<'a>","pub struct DocumentVectorInPlaceRetirement<'job,'a>{job:&'job mut DocumentVectorJob<'a>").replace("impl DocumentVectorInPlaceRetirement<'_>","impl DocumentVectorInPlaceRetirement<'_, '_>").replace("impl Drop for DocumentVectorInPlaceRetirement<'_>","impl Drop for DocumentVectorInPlaceRetirement<'_, '_>").replace('self.source','self.job.source')
assert "job:&'job mut DocumentVectorJob<'a>" in part
s=s[:j]+part+s[j:]
marker=' /// 🧹️ Retain actual source authority while all child and intermediate plan owners drain.'
new=""" /// 💰️ Quotes the small in-place retirement adapter and extracted slots.
 pub fn in_place_retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<DocumentVectorInPlaceRetirement<'_, 'a>>()+2*std::mem::size_of::<Vec<VectorChildRetirement>>()+std::mem::size_of::<Option<DocumentScenePlan>>(),depth:1,..Default::default()}}
 /// 🤝️ Keeps the job in its original storage while its private owners drain.
 pub fn begin_in_place<'job>(&'job mut self,output:&mut Option<DocumentScenePlan>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(DocumentVectorInPlaceRetirement<'job,'a>,semio_framework_value::RetainedCloneProgress)>,ValueError>{
  let before=effect.performed_work();let grant=effect.grant();let result=(||{if output.is_some()||self.suspended_snapshot.is_some()||self.retirement_started{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"In-place vector retirement is not ready"));}let demand=Self::in_place_retirement_demand();if grant.maximum_items==0||grant.maximum_depth<demand.depth||grant.maximum_copy_bytes<demand.copy_bytes||effect.remaining_work_units()?<1{return Ok(None);}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"In-place vector retirement exceeded Work"));}*output=if self.progress.done&&!self.cancelled&&self.failure.is_none(){self.output.take()}else{None};self.cancelled=true;self.retirement_started=true;let children=Some(std::mem::take(&mut self.retired_children));let plans=Some(std::mem::take(&mut self.retired_plans));Ok(Some((DocumentVectorInPlaceRetirement{job:self,children,plans,close:semio_framework_value::retained_clone::RetainedCloneClose::default()},semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
"""
new=new.replace("let result=(||{","let result=(|this:&'job mut Self,output:&mut Option<DocumentScenePlan>,effect:&mut RetainedAllocationEffect<'_>|{").replace("self.","this.").replace("job:self","job:this").replace("})()","})(self,output,effect)")
assert s.count(marker)==1;s=s.replace(marker,new+marker)
out=p/'🗑️generated/draw-mounted-in-place-retirement-dec12.rs';out.write_text(s);print('candidate',hashlib.sha256(out.read_bytes()).hexdigest())
