"""🧪 Share one vector retirement implementation in a state-owned worker."""
from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent;base=p/'🗑️generated/draw-mounted-vector-worker-dec12.rs'
assert hashlib.sha256(base.read_bytes()).hexdigest()=='3f77a1160f7b229b10718c8120713199c225fa27485803be9933ab0884de0011'
s=base.read_text();i=s.index(' /// 💰️ Quotes the small in-place retirement adapter');j=s.index(' /// 🧹️ Retain actual source authority',i);s=s[:i]+s[j:]
i=s.index(' pub fn into_retirement(mut self)->(DocumentVectorRetirement');j=s.index(' pub fn cancel(&mut self)',i)
method=""" pub fn into_retirement(mut self)->(DocumentVectorRetirement<'a>,Option<DocumentScenePlan>){assert!(self.suspended_snapshot.is_none(),"hydration must return its original snapshot before job retirement");let output=if self.progress.done&&!self.cancelled&&self.failure.is_none(){self.output.take()}else{None};self.cancelled=true;self.retirement_started=true;let children=Some(std::mem::take(&mut self.retired_children));let plans=Some(std::mem::take(&mut self.retired_plans));(DocumentVectorWorker{job:self,state:Some(VectorRetirementState{children,plans,close:semio_framework_value::retained_clone::RetainedCloneClose::default()})},output)}
"""
s=s[:i]+method+s[j:]
i=s.index('/// 🔐️ Actual private byte ownership closes');j=s.index('struct VectorRetirementState',i);s=s[:i]+"pub type DocumentVectorRetirement<'a>=DocumentVectorWorker<'a>;\n"+s[j:]
i=s.index("impl DocumentVectorRetirementView<'_, '_, '_>{");j=s.index(' pub fn terminal_is_empty(&self)',i);empty=s[s.index(' pub fn private_is_empty(&self)',i):j].replace('self.state.','state.')
i2=s.index(' pub fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{',i);j2=s.index(' pub fn next_copy_byte_demand',i2);demand=s[i2:j2].replace('self.state.','state.')
old=' pub fn private_is_empty(&mut self)->bool{self.view().is_some_and(|v|v.private_is_empty())}';new=empty.replace('{self.state','{state').replace('{state.close','{let Some(state)=&self.state else{return false};state.close').strip()
assert s.count(old)==1;s=s.replace(old,' '+new)
s=s.replace(' pub fn terminal_is_empty(&mut self)->bool{self.view().is_some_and(|v|v.terminal_is_empty())}',' pub fn terminal_is_empty(&self)->bool{self.private_is_empty()&&self.job.source.is_none()}')
old=' pub fn next_demand(&mut self,body:usize)->Result<RetirementDemand,ValueError>{self.view().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"Vector worker retirement not started"))?.next_demand(body)}'
new=demand.replace('{\n  if !state.close','{\n  let state=self.state.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"Vector worker retirement not started"))?;\n  if !state.close').strip();assert s.count(old)==1;s=s.replace(old,' '+new)
needle=" pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{match self.view()"
extra=""" pub fn source_pending(&self)->bool{matches!(self.job.source,Some(DocumentVectorSource::SnapshotRead(_)))}
 pub fn release_snapshot_read(&mut self)->Option<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>{match self.job.source.take(){Some(DocumentVectorSource::SnapshotRead(read))=>Some(read),other=>{self.job.source=other;None}}}
 pub fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.next_demand(0)?.copy_bytes)}
 pub fn next_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.next_demand(body)?.capacity_bytes)}
 pub fn next_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.next_demand(0)?.release_bytes)}
 pub fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(self.next_demand(0)?.depth)}
"""
assert s.count(needle)==1;s=s.replace(needle,extra+needle)
out=p/'🗑️generated/draw-mounted-single-vector-dec12.rs';out.write_text(s);print('candidate',hashlib.sha256(out.read_bytes()).hexdigest())
