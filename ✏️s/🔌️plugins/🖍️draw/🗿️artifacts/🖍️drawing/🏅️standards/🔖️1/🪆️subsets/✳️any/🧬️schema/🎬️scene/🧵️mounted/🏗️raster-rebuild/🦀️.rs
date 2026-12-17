//! 🧱 Reconstructs Draw RGBA sample pages from an authenticated raster reference under original funding.
use semio_framework_value::{PagedList,PagedListReservationOutcome,RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity,OriginalSourceTurnIssuerIdentity};
use super::reference::{BLOB_PAYLOAD_BYTES,RasterReference};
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
 pub(crate) fn step(&mut self, turn: OriginalSourceTurnIdentity, effect: &mut RetainedAllocationEffect<'_>, read: impl FnOnce(u32, usize, &mut [[u8; 4]]) -> bool) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
  let before=effect.performed_work();let result=(||{
   if self.cancelled||effect.work_source_turn()!=Some(turn)||turn.issuer()!=self.source||self.output.as_ref().is_none_or(|o|o.len()!=self.at){return Err(invalid())}
   let out=self.output.as_mut().unwrap();
   if self.at as u64==self.reference.blob.size/4{return Ok(Default::default())}
   if !out.has_reserved_slot(){return match out.reserve_one_funded(effect).result.map_err(|_|invalid())?{PagedListReservationOutcome::Denied=>Ok(Default::default()),PagedListReservationOutcome::Ready(progress)=>Ok(progress)}}
   const WINDOW_SAMPLES: usize = 1024;
   const SAMPLE_COPY_BYTES: usize = 4 + 2 * std::mem::size_of::<usize>();
   let grant = effect.grant();
   let byte_at = self.at as u64 * 4;
   let index = (byte_at / BLOB_PAYLOAD_BYTES) as u32;
   let offset = byte_at % BLOB_PAYLOAD_BYTES;
   let page_samples = ((BLOB_PAYLOAD_BYTES - offset).min(self.reference.blob.size - byte_at) / 4) as usize;
   let count = page_samples
    .min(WINDOW_SAMPLES)
    .min(out.capacity() - self.at)
    .min(grant.maximum_items)
    .min(grant.maximum_copy_bytes / SAMPLE_COPY_BYTES)
    .min(effect.remaining_work_units()?.min(WINDOW_SAMPLES as u64) as usize);
   if count == 0 || grant.maximum_depth == 0 || !effect.performed(count as u64)? {
    return Ok(Default::default());
   }
   let mut buffer = [[0; 4]; WINDOW_SAMPLES];
   if !read(index, offset as usize, &mut buffer[..count]) {
    return Err(invalid());
   }
   if out.extend_reserved_from_slice(&buffer[..count]) != count {
    return Err(invalid());
   }
   self.at += count;
   Ok(RetainedCloneProgress { copied_items: count, copied_bytes: count * SAMPLE_COPY_BYTES, ..Default::default() })
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}

impl semio_framework_value::retirement::RetireOwned for RasterRebuild{
 type RetirementCursor=semio_framework_value::retirement::PagedListRetirement<[u8;4],{usize::MAX}>;
 fn retirement_seed(mut self)->Self::RetirementCursor{semio_framework_value::retirement::PagedListRetirement::from_plain_pages(self.output.take().unwrap_or_default()).ok().expect("raster samples are plain")}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{true}
}
