//! 🧱 Reconstructs Draw RGBA sample pages from an authenticated raster reference under original funding.
use semio_framework_value::{PagedList,PagedListReservationOutcome,RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity,OriginalSourceTurnIssuerIdentity};
use super::reference::{AuthenticatedRasterPages,RasterReference};
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Draw raster blob rebuild refused")}
pub struct RasterRebuild { output:Option<PagedList<[u8;4],{usize::MAX}>>, source:OriginalSourceTurnIssuerIdentity, reference:RasterReference, at:usize, cancelled:bool }
impl RasterRebuild {
 pub fn new(source:OriginalSourceTurnIdentity,reference:RasterReference)->Result<Self,ValueError>{reference.validate().map_err(|_|invalid())?;Ok(Self{output:Some(PagedList::default()),source:source.issuer(),reference,at:0,cancelled:false})}
 pub fn next_page(&self)->u32{((self.at as u64*4)/super::reference::BLOB_PAYLOAD_BYTES) as u32}
 pub fn reference(&self)->RasterReference{self.reference}
 pub fn source(&self)->OriginalSourceTurnIssuerIdentity{self.source}
 pub fn samples(&self)->Option<&PagedList<[u8;4],{usize::MAX}>>{self.output.as_ref()}
 pub(crate) fn take_samples(&mut self)->Option<PagedList<[u8;4],{usize::MAX}>>{if self.completed(){self.output.take()}else{None}}
 pub fn cancel(&mut self){self.cancelled=true}
 pub fn completed(&self)->bool{!self.cancelled&&self.at as u64==self.reference.blob.size/4}
 pub(crate) fn step<P:AuthenticatedRasterPages>(&mut self,pages:&P,turn:OriginalSourceTurnIdentity,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  let before=effect.performed_work();let result=(||{
   if self.cancelled||effect.work_source_turn()!=Some(turn)||turn.issuer()!=self.source||self.output.as_ref().is_none_or(|o|o.len()!=self.at){return Err(invalid())}
   let out=self.output.as_mut().unwrap();
   if self.at as u64==self.reference.blob.size/4{return Ok(Default::default())}
   if !out.has_reserved_slot(){return match out.reserve_one_funded(effect).result.map_err(|_|invalid())?{PagedListReservationOutcome::Denied=>Ok(Default::default()),PagedListReservationOutcome::Ready(progress)=>Ok(progress)}}
   let d=RetirementDemand{copy_bytes:4+2*std::mem::size_of::<usize>(),depth:1,..Default::default()};
   if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}
   if !effect.performed(1)?{return Err(invalid())}
   let x=(self.at%self.reference.width as usize) as u32;let y=(self.at/self.reference.width as usize) as u32;
   let pixel=self.reference.pixel(pages,x,y).map_err(|_|invalid())?;
   out.push_reserved(pixel).map_err(|_|invalid())?;self.at+=1;
   Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}

impl semio_framework_value::retirement::RetireOwned for RasterRebuild{
 type RetirementCursor=semio_framework_value::retirement::PagedListRetirement<[u8;4],{usize::MAX}>;
 fn retirement_seed(mut self)->Self::RetirementCursor{semio_framework_value::retirement::PagedListRetirement::from_plain_pages(self.output.take().unwrap_or_default()).ok().expect("raster samples are plain")}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{true}
}
