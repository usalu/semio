//! 🖼️ One exact candidate raster owns its funded PNG and URI work until retirement.
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep},retirement::controlled::ControlledRetirement};
use semio_plugin::{PluginLifecycleFailure,app::{plugin_pay_unit,plugin_settle_poll}};
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;
use semio_framework_pixels::{png_encoding::{PagedPngDataUri,PagedRasterUriWork},retirement::PagedRasterLease};
use semio_s_artifact_draw_drawing_scene::raster::RasterSceneAsset;

pub struct CandidateRaster{
 identity:SceneIdentity,job:u64,index:usize,address:usize,work:Option<PagedRasterUriWork<PagedRasterLease>>,rejected:Option<ControlledRetirement<PagedRasterLease>>,output:Option<PagedPngDataUri>,retirement:Option<ControlledRetirement<PagedPngDataUri>>,failed:bool,closing:bool,
}
impl CandidateRaster{
 pub fn admit(identity:SceneIdentity,job:u64,index:usize,asset:&RasterSceneAsset,png:usize,uri:usize,grant:RetainedCloneGrant)->Option<(Self,RetainedCloneProgress)>{
  let bytes=std::mem::size_of::<Self>()+std::mem::size_of::<PagedRasterLease>();
  if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return None}
  let lease=PagedRasterLease(std::sync::Arc::clone(&asset.image));
  let(work,rejected,failed)=match PagedRasterUriWork::new(lease,png,uri){Ok(work)=>(Some(work),None,false),Err((_,lease))=>(None,Some(ControlledRetirement::retain(lease)),true)};
  Some((Self{identity,job,index,address:std::ptr::from_ref(asset.image.as_ref()) as usize,work,rejected,output:None,retirement:None,failed,closing:false},RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))
 }
 fn matches(&self,identity:SceneIdentity,job:u64,index:usize,asset:&RasterSceneAsset)->bool{self.identity.matches(identity)&&self.job==job&&self.index==index&&self.address==std::ptr::from_ref(asset.image.as_ref()) as usize&&(self.output.is_some()||self.work.as_ref().is_none_or(|work|work.terminal_is_empty()||std::ptr::eq(work.source_owner().0.as_ref(),asset.image.as_ref())))}
 pub fn ready(&self,identity:SceneIdentity,job:u64,index:usize,asset:&RasterSceneAsset)->bool{self.matches(identity,job,index,asset)&&!self.closing&&self.output.is_some()&&self.work.is_none()}
 pub fn advance(&mut self,identity:SceneIdentity,job:u64,index:usize,asset:&RasterSceneAsset,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if !self.matches(identity,job,index,asset)||self.closing{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"drawing.candidate-raster-stale").into())}
  if self.failed{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"drawing.candidate-raster-refused").into())}
  if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining() == 0{return Ok(())}
  let body=usize::try_from(cx.fuel_remaining().min(4096)).unwrap_or(4096).max(1);
  let Some(work)=self.work.as_mut()else{return Ok(())};
  if self.output.is_none(){
   if !work.output_ready() {
    for _ in 0..64 {
     if work.output_ready() || cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 {
      break;
     }
     if !cx.admit_work_step(work.demands(body)?)? {
      break;
     }
     let grant = cx.retained_grant();
     let Some((result, work_units)) =
      cx.with_original_source_effect(grant, |_, effect| work.advance(body, effect))?
     else {
      break;
     };
     let step = semio_framework_job::receive_original_retained_work(
      cx, semio_framework_value::RetainedWorkOutcome { result, work: work_units },
     )?;
     if step.progress() == RetainedCloneProgress::default() {
      break;
     }
    }
    return Ok(());
   }
   let grant=cx.retained_grant();let extra=std::mem::size_of::<Option<PagedPngDataUri>>();if cx.fuel_remaining()<2||grant.maximum_items<2||grant.maximum_copy_bytes<extra||grant.maximum_depth==0{return Ok(())}
   let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant};let turn=work.take_output(child);let units=turn.work;
   let result=turn.result.map(|value|match value{Some((uri,mut progress))=>{self.output=Some(uri);progress.copied_items+=1;progress.copied_bytes+=extra;RetainedCloneStep::Progress(progress)},None=>RetainedCloneStep::Progress(Default::default())});
   let handoff=if self.output.is_some(){1}else{0};semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome{result,work:units+handoff})?;
   if self.output.is_some(){work.cancel();}return Ok(())
  }
  if !work.terminal_is_empty() {
   for _ in 0..64 {
    if work.terminal_is_empty() || cx.is_cancelled() || cx.should_yield() {
     break;
    }
    let demand = work.close_demands(body)?;
    let settled = semio_framework_job::close_original_source_effect_step(
     cx, demand, |effect| work.close_step(body, effect),
    )?;
    if settled.progress() == RetainedCloneProgress::default() {
     break;
    }
   }
   return Ok(());
  }
  let grant=cx.retained_grant();let bytes=std::mem::size_of::<Option<PagedRasterUriWork<PagedRasterLease>>>();if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(())}self.work=None;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(())
 }
 pub fn take(&mut self,identity:SceneIdentity,job:u64,index:usize,asset:&RasterSceneAsset,grant:RetainedCloneGrant)->Option<(PagedPngDataUri,RetainedCloneProgress)>{
  let bytes=std::mem::size_of::<PagedPngDataUri>();if !self.ready(identity,job,index,asset)||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return None}
  Some((self.output.take()?,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
 }
 pub fn cancel(&mut self){self.closing=true;if let Some(work)=&mut self.work{work.cancel()}}
 pub fn terminal_is_empty(&self)->bool{self.work.as_ref().is_none_or(PagedRasterUriWork::terminal_is_empty)&&self.rejected.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)&&self.output.is_none()&&self.retirement.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)}
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(work)=&self.work{if !work.terminal_is_empty(){return work.close_demands(body)}}if let Some(owner)=&self.rejected{if !owner.terminal_is_empty(){return owner.next_demand(body)}}if let Some(owner)=&self.retirement{if !owner.terminal_is_empty(){return owner.next_demand(body)}}Ok(RetirementDemand{depth:1,..Default::default()})}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PluginLifecycleFailure>{
  if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"drawing.candidate-raster-close-intent").into())}
  if let Some(work)=&mut self.work{if !work.terminal_is_empty(){return plugin_settle_poll(work.close_step(body,effect))}plugin_pay_unit(effect)?;self.work=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  if let Some(owner)=&mut self.rejected{if !owner.terminal_is_empty(){return plugin_settle_poll(owner.step(body,effect))}plugin_pay_unit(effect)?;self.rejected=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  if let Some(owner)=&mut self.retirement{if !owner.terminal_is_empty(){return plugin_settle_poll(owner.step(body,effect))}plugin_pay_unit(effect)?;self.retirement=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  if self.output.is_some(){plugin_pay_unit(effect)?;self.retirement=Some(ControlledRetirement::retain(self.output.take().unwrap()));return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  Ok(RetainedCloneStep::Complete(Default::default()))
 }
}
