"""🧪 Try one owned vector worker with a borrowed transient retirement view."""
from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent;base=p/'🗑️generated/draw-mounted-in-place-retirement-dec12.rs'
assert hashlib.sha256(base.read_bytes()).hexdigest()=='c64eef470ce3d1ca0604236a85c43189782df0e1103678bdce08c7a73d0ee9bd'
s=base.read_text();i=s.index("impl DocumentVectorInPlaceRetirement<'_, '_>{");j=s.index("impl Drop for DocumentVectorInPlaceRetirement",i);body=s[i:j].replace("impl DocumentVectorInPlaceRetirement<'_, '_>","impl DocumentVectorRetirementView<'_, '_, '_>").replace('self.children','self.state.children').replace('self.plans','self.state.plans').replace('self.close.','self.state.close.').replace('&mut self.close','&mut self.state.close')
code="""
struct VectorRetirementState{children:Option<Vec<VectorChildRetirement>>,plans:Option<Vec<ScenePlanCloseJob>>,close:semio_framework_value::retained_clone::RetainedCloneClose}
struct DocumentVectorRetirementView<'job,'state,'a>{job:&'job mut DocumentVectorJob<'a>,state:&'state mut VectorRetirementState}
"""+body+"""
/// 🧱️ Keeps active and retiring state in one owner without a self-borrow.
pub struct DocumentVectorWorker<'a>{job:DocumentVectorJob<'a>,state:Option<VectorRetirementState>}
impl<'a> DocumentVectorWorker<'a>{
 pub fn new(document:&'a DrawingSnapshot,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits)->Result<Self,DocumentSceneError>{Ok(Self{job:DocumentVectorJob::new(document,limits,algorithms)?,state:None})}
 pub fn from_snapshot_read(read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits)->DocumentVectorWorker<'static>{DocumentVectorWorker{job:DocumentVectorJob::from_snapshot_read(read,limits,algorithms),state:None}}
 pub fn snapshot_authority_matches(&self,generation:u64,revision:[u8;32])->bool{self.job.snapshot_authority_matches(generation,revision)}
 pub fn private_is_empty(&mut self)->bool{self.view().is_some_and(|v|v.private_is_empty())}
 pub fn take_snapshot_read(&mut self)->Option<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>{self.view()?.take_snapshot_read()}
 pub fn advance(&mut self,budget:usize,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<DocumentVectorProgress,DocumentSceneError>{self.job.advance(budget,work,effect)}
 pub fn cancel(&mut self){self.job.cancel()}
 pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<VectorRetirementState>()+std::mem::size_of::<Vec<VectorChildRetirement>>()+std::mem::size_of::<Vec<ScenePlanCloseJob>>()+std::mem::size_of::<Option<DocumentScenePlan>>(),depth:1,..Default::default()}}
 pub fn begin_retirement(&mut self,output:&mut Option<DocumentScenePlan>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<semio_framework_value::RetainedCloneProgress>,ValueError>{let before=effect.performed_work();let grant=effect.grant();let result=(||{if self.state.is_some()||self.job.retirement_started||output.is_some()||self.job.suspended_snapshot.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Vector worker retirement is not ready"));}let demand=Self::retirement_demand();if grant.maximum_items==0||grant.maximum_depth<demand.depth||grant.maximum_copy_bytes<demand.copy_bytes||effect.remaining_work_units()?<1{return Ok(None)}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"Vector worker retirement exceeded Work"));}*output=if self.job.progress.done&&!self.job.cancelled&&self.job.failure.is_none(){self.job.output.take()}else{None};self.job.cancelled=true;self.job.retirement_started=true;let children=Some(std::mem::take(&mut self.job.retired_children));let plans=Some(std::mem::take(&mut self.job.retired_plans));self.state=Some(VectorRetirementState{children,plans,close:semio_framework_value::retained_clone::RetainedCloneClose::default()});Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 fn view(&mut self)->Option<DocumentVectorRetirementView<'_, '_, 'a>>{Some(DocumentVectorRetirementView{job:&mut self.job,state:self.state.as_mut()?})}
 pub fn terminal_is_empty(&mut self)->bool{self.view().is_some_and(|v|v.terminal_is_empty())}
 pub fn next_demand(&mut self,body:usize)->Result<RetirementDemand,ValueError>{self.view().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"Vector worker retirement not started"))?.next_demand(body)}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{match self.view(){Some(mut v)=>v.close_step(body,effect),None=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Vector worker retirement not started").into()),work:0})}}
}
impl Drop for DocumentVectorWorker<'_>{fn drop(&mut self){assert!(std::thread::panicking()||self.state.is_none()||self.terminal_is_empty(),"vector worker requires funded closure");}}
"""
k=s.index('#[derive(semio_framework_value::RetireOwned)]\n#[value(send_only)]\n#[doc(hidden)]\npub struct BorrowedVectorOwners',j);s=s[:k]+code+s[k:]
out=p/'🗑️generated/draw-mounted-vector-worker-dec12.rs';out.write_text(s);print('candidate',hashlib.sha256(out.read_bytes()).hexdigest())
