//! 🖼️ A candidate raster source stays bound to its captured visual identity and asset position.
use crate::{identity::SceneIdentity,raster::RasterSceneAsset};
use semio_framework_pixels::{PagedRaster,png_encoding::{PagedPngDataUri,PagedRasterUriWork},retirement::PagedRasterLease};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};

fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}

/// 🔐️ The output is useful only with the same retained visual identity and asset position.
pub struct PreparedRasterUri{identity:SceneIdentity,index:usize,source:PagedRasterLease,uri:PagedPngDataUri}
impl PreparedRasterUri{
 pub fn bytes(&self,identity:SceneIdentity,index:usize)->Option<&semio_framework_value::paged::PagedBytes<{usize::MAX}>>{(self.identity.matches(identity)&&self.index==index).then(||self.uri.bytes())}
 /// 🔐️ Confirms the raster held by this URI is the exact asset in the captured scene.
 pub fn matches_asset(&self,identity:SceneIdentity,index:usize,asset:&RasterSceneAsset)->bool{self.identity.matches(identity)&&self.index==index&&std::sync::Arc::ptr_eq(&self.source.0,&asset.image)}
 /// 🔁️ Moves the identity only while both exact source assets remain borrowed.
 pub fn rebind(&mut self,old:SceneIdentity,old_index:usize,old_asset:&RasterSceneAsset,next:SceneIdentity,next_index:usize,next_asset:&RasterSceneAsset,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
  let bytes=std::mem::size_of::<SceneIdentity>()+std::mem::size_of::<usize>();
  if !self.identity.matches(old)||self.index!=old_index||old.instance!=next.instance||old.base!=next.base||old_asset.id!=next_asset.id||!std::sync::Arc::ptr_eq(&old_asset.image,&self.source.0)||!std::sync::Arc::ptr_eq(&old_asset.image,&next_asset.image){return RetainedWorkOutcome{result:Err(fault("drawing.raster-source-rebind-mismatch")),work:0}}
  if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return RetainedWorkOutcome{result:Ok(None),work:0}}
  self.identity=next;self.index=next_index;
  RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})),work:1}
 }
}
impl RetireOwned for PreparedRasterUri{
 type RetirementCursor=<(PagedPngDataUri,PagedRasterLease) as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{(self.uri,self.source).retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}

/// 🧵️ A private candidate retains the original raster lease until funded close.
pub struct PreparedRasterSourceWork{identity:SceneIdentity,index:usize,source:Option<ControlledRetirement<PagedRasterLease>>,worker:Option<PagedRasterUriWork<PagedRasterLease>>,rejected:Option<ControlledRetirement<PagedRasterLease>>,failure:Option<ValueError>,closing:bool}
impl PreparedRasterSourceWork{
 pub fn admission_copy_bytes()->usize{2*std::mem::size_of::<PagedRasterLease>()+std::mem::size_of::<Self>()}
 pub fn output_copy_bytes()->usize{std::mem::size_of::<semio_framework_value::paged::PagedBytes<{usize::MAX}>>()+std::mem::size_of::<PreparedRasterUri>()}
 pub fn admit(identity:SceneIdentity,index:usize,asset:&RasterSceneAsset,maximum_png_bytes:usize,maximum_uri_bytes:usize,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(Self,RetainedCloneProgress)>>{
  if identity.instance==0{return RetainedWorkOutcome{result:Err(fault("drawing.raster-source-identity-required")),work:0}}
  if grant.maximum_items<3||grant.maximum_copy_bytes<Self::admission_copy_bytes()||grant.maximum_depth==0{return RetainedWorkOutcome{result:Ok(None),work:0}}
  let lease=PagedRasterLease(std::sync::Arc::clone(&asset.image));
  let (worker,rejected,failure)=match PagedRasterUriWork::new(lease,maximum_png_bytes,maximum_uri_bytes){Ok(worker)=>(Some(worker),None,None),Err((error,lease))=>(None,Some(ControlledRetirement::retain(lease)),Some(error))};
  let source=ControlledRetirement::retain(PagedRasterLease(std::sync::Arc::clone(&asset.image)));let progress=RetainedCloneProgress{copied_items:3,copied_bytes:Self::admission_copy_bytes(),..Default::default()};RetainedWorkOutcome{result:Ok(Some((Self{identity,index,source:Some(source),worker,rejected,failure,closing:false},progress))),work:3}
 }
 pub fn failure(&self)->Option<&ValueError>{self.failure.as_ref()}
 pub fn source(&self)->Option<&PagedRaster>{self.worker.as_ref().map(|worker|worker.source_owner().0.as_ref())}
 pub fn output_ready(&self)->bool{!self.closing&&self.failure.is_none()&&self.worker.as_ref().is_some_and(PagedRasterUriWork::output_ready)}
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.closing||self.failure.is_some(){return Err(fault("drawing.raster-source-inactive"))}self.worker.as_ref().ok_or_else(||fault("drawing.raster-source-missing"))?.demands(body)}
 pub fn advance(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{if self.closing||self.failure.is_some(){return Err(fault("drawing.raster-source-inactive"))}let worker=self.worker.as_mut().ok_or_else(||fault("drawing.raster-source-missing"))?;let step=worker.advance(body,effect)?;Ok(if worker.output_ready(){step}else{RetainedCloneStep::Progress(step.progress())})}
 pub fn take_output(&mut self,identity:SceneIdentity,index:usize,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(PreparedRasterUri,RetainedCloneProgress)>>{
  if self.closing||self.failure.is_some()||!self.identity.matches(identity)||self.index!=index{return RetainedWorkOutcome{result:Err(fault("drawing.raster-source-identity-mismatch")),work:0}}
  if grant.maximum_items<2||grant.maximum_copy_bytes<Self::output_copy_bytes()||grant.maximum_depth==0{return RetainedWorkOutcome{result:Ok(None),work:0}}
  if !self.source.as_ref().is_some_and(ControlledRetirement::original_is_untouched){return RetainedWorkOutcome{result:Err(fault("drawing.raster-source-missing")),work:0}}let Some(worker)=&mut self.worker else{return RetainedWorkOutcome{result:Err(fault("drawing.raster-source-missing")),work:0}};let result=worker.take_output(grant);let work=result.work;match result.result{Err(error)=>RetainedWorkOutcome{result:Err(error),work},Ok(None)=>RetainedWorkOutcome{result:Ok(None),work},Ok(Some((uri,mut progress)))=>{let source=self.source.as_mut().unwrap().take_original().unwrap();self.source=None;progress.copied_items+=1;progress.copied_bytes+=std::mem::size_of::<PreparedRasterUri>();RetainedWorkOutcome{result:Ok(Some((PreparedRasterUri{identity:self.identity,index:self.index,source,uri},progress))),work:work+1}}}
 }
 pub fn cancel(&mut self){self.closing=true;if let Some(worker)=&mut self.worker{worker.cancel();}}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(worker)=&self.worker{if !worker.terminal_is_empty(){return worker.close_demands(body)}}if let Some(rejected)=&self.rejected{if !rejected.terminal_is_empty(){return rejected.next_demand(body)}}if let Some(source)=&self.source{if !source.terminal_is_empty(){return source.next_demand(body)}}Ok(RetirementDemand::default())}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if !self.closing{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault("drawing.raster-source-close-intent-required").into()),work:0})}
  if let Some(worker)=&mut self.worker{if !worker.terminal_is_empty(){return worker.close_step(body,effect)}self.worker=None;}
  if let Some(rejected)=&mut self.rejected{if !rejected.terminal_is_empty(){return rejected.step(body,effect)}self.rejected=None;}
  if let Some(source)=&mut self.source{if !source.terminal_is_empty(){return source.step(body,effect)}self.source=None;}
  RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0})
 }
 pub fn terminal_is_empty(&self)->bool{self.source.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)&&self.worker.as_ref().is_none_or(PagedRasterUriWork::terminal_is_empty)&&self.rejected.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
