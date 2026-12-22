//! 📄️ Bounded original-page PNG and JPEG decoding.
use super::{ImageDecodeError,ImageDecodeProgress};
use semio_framework_pixels_raster::PagedRaster;
use semio_framework_pixels_png::png_decoding::{PngDecodeJob,PngDecodeLimits};
use semio_framework_pixels_jpeg::{JpegDecodeJob,JpegPagedLimits};
use semio_framework_pixels_gif::paged::GifDecodeJob as PagedGifDecodeJob;
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,paged::PagedBytes,retirement::controlled::ControlledRetirement,retained_clone::{RetainedCloneProgress,retained_clone_grant_admits}};
use std::mem::size_of;

type Pages=PagedBytes<{64*1024*1024}>;
/// 🖼️ The encoded image formats supported by the paged decoder.
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub enum PagedRasterFormat{Png,Jpeg,Gif}
impl PagedRasterFormat{
 /// 🔎️ Identifies a format from its exact original signature bytes.
 pub fn from_signature(bytes:&[u8])->Option<Self>{if bytes.starts_with(&[137,80,78,71,13,10,26,10]){Some(Self::Png)}else if bytes.starts_with(&[255,216,255]){Some(Self::Jpeg)}else if bytes.starts_with(b"GIF87a")||bytes.starts_with(b"GIF89a"){Some(Self::Gif)}else{None}}
}
/// 📏️ Limits retained input and decoded output without copying either owner.
#[derive(Clone,Copy,Debug)]
pub struct PagedImageLimits{pub max_bytes:usize,pub max_pixels:usize,pub max_chunks:usize,pub max_working_bytes:usize}
/// 🧳️ Holds exactly one decoder and its original page donor until funded retirement.
#[derive(semio_framework_value::RetireOwned)]
pub enum PagedImageDecodeJob{Png(PngDecodeJob<Pages>),Jpeg(JpegDecodeJob),Gif(PagedGifDecodeJob<Pages>)}
impl PagedImageDecodeJob{
 /// 📏️ Quotes the selected decoder and its wrapper before moving the page donor.
 pub fn birth_demand(format:PagedRasterFormat)->RetirementDemand{let mut d=match format{PagedRasterFormat::Png=>PngDecodeJob::<Pages>::paged_birth_demand(),PagedRasterFormat::Jpeg=>JpegDecodeJob::paged_birth_demand(),PagedRasterFormat::Gif=>PagedGifDecodeJob::<Pages>::paged_birth_demand()};d.copy_bytes=d.copy_bytes.saturating_add(size_of::<Self>());d.depth=d.depth.saturating_add(1);d}
 /// 📐️ Quotes wrapper and original signature traversal against the actual retained pages.
 pub fn source_birth_demand(source:&PagedBytes<{64*1024*1024}>,format:PagedRasterFormat)->Result<RetirementDemand,ImageDecodeError>{let mut demand=Self::birth_demand(format);let depth=source.byte_read_depth(0).map_err(|_|ImageDecodeError::Invalid("Image original depth refused"))?;demand.depth=demand.depth.max(depth.saturating_add(1));Ok(demand)}
 /// 📥️ Admits only a funded decoder while preserving the original donor on refusal.
 pub fn admit(source:&mut ControlledRetirement<Pages>,format:PagedRasterFormat,limits:PagedImageLimits,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ImageDecodeError>{
  let demand=Self::source_birth_demand(source.original().ok_or(ImageDecodeError::Incomplete)?,format)?;let grant=effect.grant();if !retained_clone_grant_admits(grant,demand){return Ok(None)}
  let nested=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<Self>(),maximum_depth:grant.maximum_depth-1,..grant};
  let result=match format{PagedRasterFormat::Png=>PngDecodeJob::admit_paged_raster(source,PngDecodeLimits{max_pixels:limits.max_pixels,max_bytes:limits.max_bytes,max_chunks:limits.max_chunks},&mut effect.nested(nested)).map(|r|r.map(|(job,p)|(Self::Png(job),p))).map_err(|_|ImageDecodeError::Invalid("PNG paged admission refused"))?,PagedRasterFormat::Jpeg=>JpegDecodeJob::admit_paged(source,JpegPagedLimits{max_pixels:limits.max_pixels,max_bytes:limits.max_bytes,max_segments:limits.max_chunks,max_working_bytes:limits.max_working_bytes},&mut effect.nested(nested)).map(|r|r.map(|(job,p)|(Self::Jpeg(job),p))).map_err(|_|ImageDecodeError::Invalid("JPEG paged admission refused"))?,PagedRasterFormat::Gif=>PagedGifDecodeJob::admit_paged(source,limits.max_pixels,limits.max_bytes,limits.max_chunks,&mut effect.nested(nested)).map(|r|r.map(|(job,p)|(Self::Gif(job),p))).map_err(|_|ImageDecodeError::Invalid("GIF paged admission refused"))?};
  Ok(result.map(|(job,mut progress)|{progress.copied_bytes+=size_of::<Self>();(job,progress)}))
 }
 /// ✅️ Reports completion without transferring the raster.
 pub fn is_ready(&self)->bool{match self{Self::Png(j)=>j.progress().done,Self::Jpeg(j)=>j.progress().done,Self::Gif(j)=>j.progress().done}}
 /// 📐️ Quotes the next actual child transition.
 pub fn demand(&self)->Result<RetirementDemand,ImageDecodeError>{match self{Self::Png(j)=>Ok(RetirementDemand{copy_bytes:j.next_copy_byte_demand().map_err(|_|ImageDecodeError::Invalid("PNG copy demand refused"))?,capacity_bytes:j.next_capacity_byte_demand().map_err(|_|ImageDecodeError::Invalid("PNG capacity demand refused"))?,depth:j.next_depth_demand().map_err(|_|ImageDecodeError::Invalid("PNG depth demand refused"))?,..Default::default()}),Self::Jpeg(j)=>Ok(RetirementDemand{copy_bytes:j.next_copy_byte_demand(),capacity_bytes:j.next_capacity_byte_demand(),depth:j.next_depth_demand(),..Default::default()}),Self::Gif(j)=>Ok(RetirementDemand{copy_bytes:j.next_copy_byte_demand(),capacity_bytes:j.next_capacity_byte_demand(),depth:j.next_depth_demand(),..Default::default()})}}
 /// ⛽️ Quotes the child work budget.
 pub fn work_demand(&self)->Result<u64,ImageDecodeError>{match self{Self::Png(j)=>j.next_work_unit_demand().map_err(|_|ImageDecodeError::Invalid("PNG work demand refused")),Self::Jpeg(j)=>Ok(j.next_work_unit_demand()),Self::Gif(j)=>Ok(j.next_work_unit_demand())}}
 /// 🪜️ Advances only the selected decoder under the caller's original allocation effect.
 pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(ImageDecodeProgress,RetainedCloneProgress),ImageDecodeError>{match self{Self::Png(j)=>{let(p,r)=j.advance(effect).map_err(|_|ImageDecodeError::Invalid("PNG reconstruction refused"))?;Ok((ImageDecodeProgress{phase:p.phase,source_completed:p.bytes,source_total:p.total_bytes,bytes:p.bytes,total_bytes:p.total_bytes,pixels:p.pixels,total_pixels:p.total_pixels,work:p.work,done:p.done},r))},Self::Jpeg(j)=>{let(p,r)=j.advance(effect).map_err(|_|ImageDecodeError::Invalid("JPEG reconstruction refused"))?;Ok((ImageDecodeProgress{phase:p.phase,source_completed:p.bytes,source_total:p.total_bytes,bytes:p.bytes,total_bytes:p.total_bytes,pixels:p.pixels,total_pixels:p.total_pixels,work:p.work,done:p.done},r))},Self::Gif(j)=>{let(p,r)=j.advance(effect).map_err(|_|ImageDecodeError::Invalid("GIF reconstruction refused"))?;Ok((ImageDecodeProgress{phase:if p.done{"complete"}else{"gif"},source_completed:0,source_total:0,bytes:0,total_bytes:0,pixels:p.pixels,total_pixels:p.total_pixels,work:p.work,done:p.done},r))}}}
 /// 🧾️ Reports the physical receipt even when the last child turn was refused.
 pub fn last_turn_progress(&self)->RetainedCloneProgress{match self{Self::Png(j)=>j.last_turn_progress(),Self::Jpeg(j)=>j.last_turn_progress(),Self::Gif(j)=>j.last_turn_progress()}}
 /// 📤️ Donates the actual decoded raster after its final funded turn.
 pub fn take_paged_result(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(PagedRaster,RetainedCloneProgress)>,ImageDecodeError>{match self{Self::Png(j)=>{let g=effect.grant();if g.maximum_items==0||g.maximum_copy_bytes<size_of::<PagedRaster>()||g.maximum_depth==0{return Ok(None)}if !effect.performed(1).map_err(|_|ImageDecodeError::WorkLimit)?{return Ok(None)}j.take_paged_result(g).map_err(|_|ImageDecodeError::Invalid("PNG image handoff refused"))},Self::Jpeg(j)=>j.take_paged_result(effect).map_err(|_|ImageDecodeError::Invalid("JPEG image handoff refused")),Self::Gif(j)=>j.take_paged_result(effect).map_err(|_|ImageDecodeError::Invalid("GIF image handoff refused"))}}
}
