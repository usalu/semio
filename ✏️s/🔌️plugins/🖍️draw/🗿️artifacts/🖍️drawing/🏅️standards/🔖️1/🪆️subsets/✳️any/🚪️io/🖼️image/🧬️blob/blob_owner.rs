//! 🖼️ Owns the decoded raster and page pipeline for an injected image publication port.
use std::sync::Arc;
use semio_framework_pixels::PagedRaster;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::retained_clone_grant_admits};
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
use super::{guard::VerifiedDispatch,chain::OwnedChain,cursor::OwnedPageCursor,buffer::HostPageCopy};

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"image blob owner refused")}

pub struct DrawReservedBlobOwner<P>{
 pub port:Option<P>,
 pub raster:Option<Arc<PagedRaster>>,
 pub chain:Option<OwnedChain>,
 pub cursor:Option<OwnedPageCursor>,
 pub page:PagedBytes<{usize::MAX}>,
 pub copy:Option<HostPageCopy>,
 pub host_page:Option<Vec<u8>>,
 pub returned:Option<Arc<PagedRaster>>,
 pub closing:bool,
}
impl<P> DrawReservedBlobOwner<P>{
 pub fn new(port:P)->Self{Self{port:Some(port),raster:None,chain:None,cursor:None,page:PagedBytes::default(),copy:None,host_page:None,returned:None,closing:false}}
 pub fn take_decoded(&mut self,asset:&mut Option<DrawingImageAsset>,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  let before=effect.performed_work();let result=(||{
   if self.closing||self.raster.is_some()||!dispatch.permits(effect){return Err(invalid())}
   let Some(source)=asset.as_ref() else{return Err(invalid())};if source.blob.is_some(){return Err(invalid())}
   let count=(source.width as usize).checked_mul(source.height as usize).ok_or_else(invalid)?;
   if count==0||count!=source.samples.len()||count>268435456/4{return Err(invalid())}
   let capacity=semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<PagedRaster>();
   let demand=RetirementDemand{copy_bytes:std::mem::size_of::<DrawingImageAsset>()+std::mem::size_of::<Arc<PagedRaster>>(),capacity_bytes:capacity,depth:1,..Default::default()};
   if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(Default::default())}
   if effect.actual().is_some()||!effect.performed(1)?{return Err(invalid())}
   *effect.actual()=Some(0);
   let source=asset.take().ok_or_else(invalid)?;
   self.raster=Some(Arc::new(PagedRaster{width:source.width,height:source.height,samples:source.samples}));
   *effect.actual()=Some(capacity);
   Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:capacity,..Default::default()})
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 pub fn begin_close(&mut self){self.closing=true;if let Some(cursor)=self.cursor.as_mut(){cursor.cancel()}if let Some(chain)=self.chain.as_mut(){chain.cancel()}if let Some(copy)=self.copy.as_mut(){copy.cancel()}}
 pub fn return_cursor_source(&mut self,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  match self.cursor.as_mut(){Some(cursor)=>cursor.return_source(&mut self.returned,dispatch,effect),None=>RetainedWorkOutcome{work:0,result:Err(invalid())}}
 }
 pub fn return_chain_source(&mut self,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  match self.chain.as_mut(){Some(chain)=>chain.return_source(&mut self.returned,dispatch,effect),None=>RetainedWorkOutcome{work:0,result:Err(invalid())}}
 }
 pub fn acknowledge(&mut self,receipt:&[u8],dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  if self.closing||self.copy.as_ref().is_none_or(|copy|!copy.complete())||self.host_page.is_some(){return RetainedWorkOutcome{work:0,result:Err(invalid())}}
  match self.cursor.as_mut(){Some(cursor)=>cursor.acknowledge(receipt,dispatch,effect),None=>RetainedWorkOutcome{work:0,result:Err(invalid())}}
 }
 pub fn record_page(&mut self,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  match (self.chain.as_mut(),self.returned.as_ref()){(Some(chain),Some(returned))=>chain.record(&mut self.cursor,returned,&self.page,dispatch,effect),_=>RetainedWorkOutcome{work:0,result:Err(invalid())}}
 }
 pub fn advance_producer(&mut self,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  if self.closing{return RetainedWorkOutcome{work:0,result:Err(invalid())}}
  let Some(raster)=self.raster.as_ref() else{return RetainedWorkOutcome{work:0,result:Err(invalid())}};
  if self.chain.is_none(){return OwnedChain::admit(raster,&mut self.chain,dispatch,effect)}
  let chain=self.chain.as_ref().unwrap();
  if self.cursor.is_none(){
   let Some((index,next))=chain.next() else{return RetainedWorkOutcome{work:0,result:Ok(Default::default())}};
   return OwnedPageCursor::admit(raster,&self.page,index,next,&mut self.cursor,dispatch,effect)
  }
  self.cursor.as_mut().unwrap().step(&mut self.page,dispatch,effect)
 }
 pub fn advance_copy(&mut self,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  if self.closing||self.cursor.as_ref().and_then(OwnedPageCursor::digest).is_none(){return RetainedWorkOutcome{work:0,result:Err(invalid())}}
  if self.host_page.is_none(){
   let before=effect.performed_work();let result=(||{if !dispatch.permits(effect){return Err(invalid())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<Option<Vec<u8>>>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}self.host_page=Some(Vec::new());Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})();return RetainedWorkOutcome{work:effect.performed_work()-before,result}
  }
  if self.copy.is_none(){return HostPageCopy::admit(&self.page,self.host_page.as_ref().unwrap(),&mut self.copy,dispatch,effect)}
  self.copy.as_mut().unwrap().step(&self.page,self.host_page.as_mut().unwrap(),dispatch,effect)
 }
}
