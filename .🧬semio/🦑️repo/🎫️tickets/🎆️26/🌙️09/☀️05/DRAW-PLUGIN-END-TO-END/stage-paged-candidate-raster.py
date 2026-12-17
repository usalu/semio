from pathlib import Path
from difflib import unified_diff
ticket=Path(__file__).parent
p=ticket/"viewer-candidate-raster.rs"
base=p.read_text()
text=base.replace("asset::{PreparedRasterSourceWork,PreparedRasterUri}","asset::{PagedPreparedRasterSourceWork as PreparedRasterSourceWork,PagedPreparedRasterUri as PreparedRasterUri}")
old=""" pub fn advance(&mut self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,body:usize,grant:RetainedCloneGrant)->RetainedWorkOutcome{
  if !self.current(source,build,plan){return RetainedWorkOutcome{result:Err(fault()),work:0}}self.work.advance(body,grant)
 }"""
new=""" pub fn advance(&mut self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  if !self.current(source,build,plan){return Err(fault())}self.work.advance(body,effect)
 }"""
assert text.count(old)==1;text=text.replace(old,new)
old="""  if cx.should_yield()||cx.fuel_remaining()<43{return Ok(RetainedCloneStep::Progress(Default::default()))}
  let body=usize::try_from(cx.fuel_remaining().min(4096)).unwrap_or(4096);
  let turn=self.advance(source,build,plan,body,cx.retained_grant());
  semio_framework_job::receive_original_retained_work(cx,turn)"""
new="""  if cx.should_yield()||cx.fuel_remaining()==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
  let body=usize::try_from(cx.fuel_remaining().min(4096)).unwrap_or(4096);let grant=cx.retained_grant();
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|self.advance(source,build,plan,body,effect))?else{return Ok(RetainedCloneStep::Progress(Default::default()))};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
  let step=result.map_err(|error|semio_framework_job::OriginalTurnFailure::debit_original(error,cx))?;
  cx.consume_retained(step.progress())?;Ok(step)"""
assert text.count(old)==1;text=text.replace(old,new)
(ticket/"viewer-paged-candidate-raster.patch").write_text("".join(unified_diff(base.splitlines(True),text.splitlines(True),fromfile="a/viewer-candidate-raster.rs",tofile="b/viewer-candidate-raster.rs")))
(ticket/"🗑️generated"/"jpeg-paged"/"candidate-raster-paged.rs").write_text(text)
print("staged paged candidate raster")
