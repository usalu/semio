//! 🖼️ Original encoded sources and physical image children publish under independent grants.
use semio_framework_pixels_raster::{RasterImage,Orientation,encoded_orientation,apply_orientation};
use semio_framework_pixels_png::png_decoding::{PngDecodeError,PngDecodeInput,PngDecodeJob};
use semio_framework_pixels_jpeg::{JpegDecodeError,JpegDecodeInput,JpegDecodeJob,MAXIMUM_JPEG_WORKING_BYTES};
use semio_framework_io_binary_source::{BinarySourceInput,BinarySourceJob,BinarySourceProgress};
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress};
use semio_framework_value::RetainedAllocationEffect;
use semio_framework_2d_retire::{BlockingTurns,EffectTurns};
#[path="📄️paged.rs"]mod paged_decode;
pub use paged_decode::{PagedImageDecodeJob,PagedImageLimits,PagedRasterFormat};
#[derive(Clone,Copy,Debug)]
pub struct ImageDecodeInput<'a>{pub mime:&'a str,pub data:&'a str,pub max_source_bytes:usize,pub max_bytes:usize,pub max_pixels:usize,pub max_chunks:usize}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ImageDecodeProgress{pub phase:&'static str,pub source_completed:usize,pub source_total:usize,pub bytes:usize,pub total_bytes:usize,pub pixels:usize,pub total_pixels:usize,pub work:u64,pub done:bool}
#[derive(Clone,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub enum ImageDecodeError{Invalid(&'static str),UnsupportedMime,Incomplete,Cancelled,WorkLimit,AllocationFailed}
impl std::fmt::Display for ImageDecodeError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Invalid(value)=>f.write_str(value),Self::UnsupportedMime=>f.write_str("Unsupported image media type"),Self::Incomplete=>f.write_str("Image preparation is incomplete"),Self::Cancelled=>f.write_str("Image preparation cancelled"),Self::WorkLimit=>f.write_str("Image preparation exceeds its original work authority"),Self::AllocationFailed=>f.write_str("Image preparation allocation refused")}}}
impl std::error::Error for ImageDecodeError{}
semio_framework_value::artifact_retire_leaf!(ImageDecodeProgress);
#[derive(semio_framework_value::RetireOwned)]
pub struct ImageDecodeJob{
 source_identity:usize,source_length:usize,jpeg_source:bool,#[doc(hidden)] pub max_bytes:usize,#[doc(hidden)] pub max_pixels:usize,max_chunks:usize,#[doc(hidden)] pub phase:&'static str,#[doc(hidden)] pub source:BinarySourceJob,source_progress:BinarySourceProgress,
 #[doc(hidden)] pub work:u64,last_progress:RetainedCloneProgress,#[doc(hidden)] pub pixels:usize,total_pixels:usize,#[doc(hidden)] pub bytes:Vec<u8>,png:Option<PngDecodeJob>,jpeg:Option<JpegDecodeJob>,#[doc(hidden)] pub output:RasterImage,cancelled:bool,#[doc(hidden)] pub failed:Option<ImageDecodeError>,
}
impl ImageDecodeJob{
 /// 🧪️ Lends the retained PNG child to companion custody laws.
 #[cfg(feature="testkit")]
 #[doc(hidden)]
 pub fn test_png(&self)->Option<&PngDecodeJob>{self.png.as_ref()}

 pub fn new(input:ImageDecodeInput<'_>)->Result<Self,ImageDecodeError>{
  if input.data.is_empty()||!(1..=268439552).contains(&input.max_source_bytes)||input.data.len()>input.max_source_bytes||input.mime.is_empty()||input.mime.len()>128||!(8..=67108864).contains(&input.max_bytes)||!(1..=16777216).contains(&input.max_pixels)||!(1..=65536).contains(&input.max_chunks){return Err(ImageDecodeError::Invalid("Invalid image source contract"));}
  let jpeg_source=input.mime.eq_ignore_ascii_case("image/jpeg");if !jpeg_source&&!input.mime.eq_ignore_ascii_case("image/png"){return Err(ImageDecodeError::UnsupportedMime);}
  let source=BinarySourceJob::new(BinarySourceInput{mime:input.mime,data:input.data,min_bytes:8,max_source_bytes:input.max_source_bytes,max_bytes:input.max_bytes,max_work:1000000000}).map_err(|_|ImageDecodeError::Invalid("Invalid encoded image source"))?;let source_progress=source.progress();
  Ok(Self{source_identity:input.data.as_ptr()as usize,source_length:input.data.len(),jpeg_source,max_bytes:input.max_bytes,max_pixels:input.max_pixels,max_chunks:input.max_chunks,phase:source_progress.phase,source,source_progress,work:0,last_progress:Default::default(),pixels:0,total_pixels:0,bytes:Vec::new(),png:None,jpeg:None,output:RasterImage::default(),cancelled:false,failed:None})
 }
 fn check(&self)->Result<(),ImageDecodeError>{if self.cancelled{return Err(ImageDecodeError::Cancelled);}if self.phase=="transferred"{return Err(ImageDecodeError::Incomplete);}if let Some(error)=&self.failed{return Err(error.clone());}Ok(())}
 pub fn progress(&self)->ImageDecodeProgress{let source=self.source_progress;ImageDecodeProgress{phase:self.phase,source_completed:source.source_completed,source_total:source.source_total,bytes:source.bytes,total_bytes:source.total_bytes,pixels:self.pixels,total_pixels:self.total_pixels,work:self.work,done:self.phase=="complete"}}
 /// 🧾️ Reports the physical effects of the most recent image turn, including a refused child.
 pub fn last_turn_progress(&self)->RetainedCloneProgress{self.last_progress}
 /// ⛽️ Quotes the next source, decoder, or handoff action before the original work loan.
 pub fn next_work_unit_demand(&self)->Result<u64,ImageDecodeError>{self.check()?;Ok(match self.phase{"complete"|"transferred"=>0,"png"=>self.png.as_ref().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.next_work_unit_demand().map_err(|_|ImageDecodeError::Invalid("PNG work demand refused"))?,"jpeg"=>self.jpeg.as_ref().ok_or(ImageDecodeError::Invalid("JPEG decoder is absent"))?.next_work_unit_demand(),_=>1})}
 pub fn next_copy_byte_demand(&self)->Result<usize,ImageDecodeError>{Ok(match self.phase{"complete"|"transferred"=>0,"source-handoff"=>size_of::<Vec<u8>>(),"decoder"=>if self.jpeg_source{size_of::<JpegDecodeJob>()+size_of::<JpegDecodeInput>()}else{size_of::<PngDecodeJob>()+size_of::<PngDecodeInput>()},"image-handoff"=>size_of::<RasterImage>(),"jpeg"=>self.jpeg.as_ref().ok_or(ImageDecodeError::Invalid("JPEG decoder is absent"))?.next_copy_byte_demand(),"png"=>self.png.as_ref().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.next_copy_byte_demand().map_err(|_|ImageDecodeError::Invalid("PNG work demand refused"))?,_=>self.source.next_copy_byte_demand()})}
 /// 🪜️ Quotes the nesting depth of the next transition from the child decoder that owns it.
 pub fn next_depth_demand(&self)->Result<usize,ImageDecodeError>{Ok(match self.phase{"complete"|"transferred"=>0,"jpeg"=>self.jpeg.as_ref().ok_or(ImageDecodeError::Invalid("JPEG decoder is absent"))?.next_depth_demand(),"png"=>self.png.as_ref().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.next_depth_demand().map_err(|_|ImageDecodeError::Invalid("PNG depth demand refused"))?,_=>1})}
 pub fn next_capacity_byte_demand(&self)->Result<usize,ImageDecodeError>{Ok(match self.phase{"jpeg"=>self.jpeg.as_ref().ok_or(ImageDecodeError::Invalid("JPEG decoder is absent"))?.next_capacity_byte_demand(),"png"=>self.png.as_ref().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.next_capacity_byte_demand().map_err(|_|ImageDecodeError::Invalid("PNG capacity demand refused"))?,"source-handoff"|"decoder"|"image-handoff"|"complete"|"transferred"=>0,_=>self.source.next_capacity_byte_demand()})}
 fn step(&mut self,source:&str,grant:RetainedCloneGrant,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ImageDecodeError>{
  match self.phase{
   "source-handoff"=>{record(effect,1)?;let Some((bytes,receipt))=self.source.take_result(grant).map_err(|_|ImageDecodeError::Invalid("Encoded image handoff refused"))?else{return Ok(Default::default());};self.bytes=bytes;self.phase="decoder";Ok(receipt)},
   "decoder"=>{record(effect,1)?;if self.jpeg_source{let input=JpegDecodeInput{data:std::mem::take(&mut self.bytes),max_pixels:self.max_pixels,max_bytes:self.max_bytes,max_segments:self.max_chunks,max_working_bytes:536870912};match JpegDecodeJob::new(input){Ok(job)=>self.jpeg=Some(job),Err((_,input))=>{self.bytes=input.data;return Err(ImageDecodeError::Invalid("JPEG input admission refused"));}}self.phase="jpeg";}else{let input=PngDecodeInput{data:std::mem::take(&mut self.bytes),max_pixels:self.max_pixels,max_bytes:self.max_bytes,max_chunks:self.max_chunks};match PngDecodeJob::new(input){Ok(job)=>self.png=Some(job),Err((_,input))=>{self.bytes=input.data;return Err(ImageDecodeError::Invalid("PNG input admission refused"));}}self.phase="png";}Ok(RetainedCloneProgress{copied_items:1,copied_bytes:grant.maximum_copy_bytes,..Default::default()})},
   "jpeg"=>{let(progress,receipt)=self.jpeg.as_mut().ok_or(ImageDecodeError::Invalid("JPEG decoder is absent"))?.advance(&mut effect.nested(grant)).map_err(|error|match error{JpegDecodeError::WorkLimit=>ImageDecodeError::WorkLimit,JpegDecodeError::Cancelled=>ImageDecodeError::Cancelled,_=>ImageDecodeError::Invalid("JPEG reconstruction refused")})?;self.pixels=progress.pixels;self.total_pixels=progress.total_pixels;if progress.done{self.phase="image-handoff";}Ok(receipt)},
   "png"=>{let(progress,receipt)=self.png.as_mut().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.advance(&mut effect.nested(grant)).map_err(|error|match error{PngDecodeError::WorkLimit=>ImageDecodeError::WorkLimit,PngDecodeError::AllocationFailed=>ImageDecodeError::AllocationFailed,PngDecodeError::Cancelled=>ImageDecodeError::Cancelled,_=>ImageDecodeError::Invalid("PNG reconstruction refused")})?;self.pixels=progress.pixels;self.total_pixels=progress.total_pixels;if progress.done{self.phase="image-handoff";}Ok(receipt)},
   "image-handoff"=>{let output=if self.jpeg_source{self.jpeg.as_mut().ok_or(ImageDecodeError::Invalid("JPEG decoder is absent"))?.take_result(&mut effect.nested(grant)).map_err(|error|match error{JpegDecodeError::WorkLimit=>ImageDecodeError::WorkLimit,_=>ImageDecodeError::Invalid("JPEG image handoff refused")})?}else{record(effect,1)?;self.png.as_mut().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.take_result(grant).map_err(|_|ImageDecodeError::Invalid("PNG image handoff refused"))?};let Some((image,receipt))=output else{return Ok(Default::default());};self.output=image;self.phase="complete";Ok(receipt)},
   _=>{let allocating=self.source.next_capacity_byte_demand()!=0;if allocating&&effect.actual().is_some(){return Ok(Default::default());}record(effect,1)?;if allocating{*effect.actual()=Some(0);}let advanced=self.source.advance(source,grant);let actual=self.source.last_turn_progress();if allocating{*effect.actual()=Some(actual.retained_capacity_bytes);}let(progress,receipt)=advanced.map_err(|_|ImageDecodeError::Invalid("Encoded image source refused"))?;if !receipt.fits(grant){return Err(ImageDecodeError::AllocationFailed);}self.source_progress=progress;self.phase=if progress.done{"source-handoff"}else{progress.phase};Ok(receipt)},
  }
 }
 pub fn advance(&mut self,source:&str,effect:&mut RetainedAllocationEffect<'_>)->Result<(ImageDecodeProgress,RetainedCloneProgress),ImageDecodeError>{
  let grant=effect.grant();self.last_progress=Default::default();self.check()?;if source.as_ptr()as usize!=self.source_identity||source.len()!=self.source_length{return Err(ImageDecodeError::Invalid("Original encoded image source changed"));}let mut receipt=RetainedCloneProgress::default();
  for _ in 0..grant.maximum_items{if self.phase=="complete"||effect.remaining_work_units().map_err(|_|ImageDecodeError::WorkLimit)?==0{break;}let copy=self.next_copy_byte_demand()?;let capacity=self.next_capacity_byte_demand()?;if self.next_depth_demand()?>grant.maximum_depth||copy>grant.maximum_copy_bytes.saturating_sub(receipt.copied_bytes)||capacity>grant.maximum_capacity_bytes.saturating_sub(receipt.retained_capacity_bytes){break;}let child=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(receipt.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(receipt.released_bytes),maximum_depth:grant.maximum_depth};let recorded=effect.performed_work();let phase=self.phase;let step=match self.step(source,child,effect){Ok(value)=>value,Err(error)=>{let partial=match phase{"png"=>self.png.as_ref().map_or(Default::default(),PngDecodeJob::last_turn_progress),"jpeg"=>self.jpeg.as_ref().map_or(Default::default(),JpegDecodeJob::last_turn_progress),"source-handoff"|"decoder"|"image-handoff"=>Default::default(),_=>if effect.performed_work()==recorded{Default::default()}else{self.source.last_turn_progress()}};receipt.copied_items=receipt.copied_items.saturating_add(partial.copied_items);receipt.copied_bytes=receipt.copied_bytes.saturating_add(partial.copied_bytes);receipt.retained_capacity_bytes=receipt.retained_capacity_bytes.saturating_add(partial.retained_capacity_bytes);receipt.released_bytes=receipt.released_bytes.saturating_add(partial.released_bytes);self.last_progress=receipt;self.work+=(effect.performed_work()-recorded)as u64;self.failed=Some(error.clone());return Err(error);}};if step.copied_items==0{break;}self.work+=(effect.performed_work()-recorded)as u64;receipt.copied_items+=step.copied_items;receipt.copied_bytes+=step.copied_bytes;receipt.retained_capacity_bytes+=step.retained_capacity_bytes;receipt.released_bytes+=step.released_bytes;self.last_progress=receipt;
  }
  Ok((self.progress(),receipt))
 }
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn result(&self)->Result<&RasterImage,ImageDecodeError>{self.check()?;if self.phase!="complete"{return Err(ImageDecodeError::Incomplete);}Ok(&self.output)}
 pub fn take_result(&mut self,grant:RetainedCloneGrant)->Result<Option<(RasterImage,RetainedCloneProgress)>,ImageDecodeError>{self.result()?;if grant.maximum_items==0||grant.maximum_copy_bytes<size_of::<RasterImage>()||grant.maximum_depth==0{return Ok(None);}self.phase="transferred";Ok(Some((std::mem::take(&mut self.output),RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<RasterImage>(),..Default::default()})))}
}
/// ⛽️ Records the honest work of one action on the caller's effect; an exhausted authority is its own typed refusal.
fn record(effect:&mut RetainedAllocationEffect<'_>,work:u64)->Result<(),ImageDecodeError>{if work==0{return Ok(());}match effect.performed(work){Ok(true)=>Ok(()),Ok(false)=>Err(ImageDecodeError::WorkLimit),Err(error)=>Err(if matches!(error.kind,semio_framework_value::ValueRefusalKind::WorkLimit){ImageDecodeError::WorkLimit}else{ImageDecodeError::Invalid("Image decode work could not be recorded")})}}
/// 🚰️ Admission limits of [`decode_encoded_blocking`]: the encoded source and the decoded pixel count are both refused above their cap.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EncodedDecodeLimits{pub max_source_bytes:usize,pub max_pixels:usize}
impl EncodedDecodeLimits{pub const MAXIMUM:Self=Self{max_source_bytes:67108864,max_pixels:16777216};}
/// 📬️ A blocking decode result: the pixels exactly as stored and the EXIF orientation the encoded source declares.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct DecodedEncodedImage{pub image:RasterImage,pub orientation:Orientation}
impl DecodedEncodedImage{
 /// 🔄️ The display-upright pixels.
 pub fn upright(self)->RasterImage{if self.orientation==Orientation::NoTransforms{self.image}else{apply_orientation(&self.image,self.orientation)}}
}
/// 🧱️ Drives the owned PNG or JPEG job (chosen by signature, never by media type) to completion on the calling worker or startup
/// lane under unbounded-for-this-call grants, polling `cancelled` between 4096-step turns, and returns the stored straight RGBA
/// pixels with the orientation the source declares; [`DecodedEncodedImage::upright`] applies it. The cooperative [`ImageDecodeJob`]
/// stays the owner for interactive lanes.
pub fn decode_encoded_blocking(bytes:Vec<u8>,limits:EncodedDecodeLimits,cancelled:&dyn Fn()->bool)->Result<DecodedEncodedImage,ImageDecodeError>{decode_encoded_with(bytes,limits,cancelled,&mut BlockingTurns::new(BLOCKING_TURN_WORK))}
/// ⏱️ Work ceiling of every turn the blocking edge opens.
const BLOCKING_TURN_WORK:u64=1<<32;
/// 🪙️ [`decode_encoded_blocking`] on turns the caller's host opens: every decode and close turn runs inside one host-opened original effect.
pub fn decode_encoded_with(bytes:Vec<u8>,limits:EncodedDecodeLimits,cancelled:&dyn Fn()->bool,turns:&mut impl EffectTurns)->Result<DecodedEncodedImage,ImageDecodeError>{
 let orientation=encoded_orientation(&bytes);
 let image=if bytes.starts_with(&[137,80,78,71,13,10,26,10]){
  let mut job=PngDecodeJob::new(PngDecodeInput{data:bytes,max_pixels:limits.max_pixels,max_bytes:limits.max_source_bytes,max_chunks:65536}).map_err(|_|ImageDecodeError::Invalid("PNG input admission refused"))?;
  let image=drive_png(&mut job,cancelled,turns);retire_funded(job,|grant|grant,turns)?;image?
 }else if bytes.starts_with(&[255,216,255]){
  let mut job=JpegDecodeJob::new(JpegDecodeInput{data:bytes,max_pixels:limits.max_pixels,max_bytes:limits.max_source_bytes,max_segments:65536,max_working_bytes:MAXIMUM_JPEG_WORKING_BYTES}).map_err(|_|ImageDecodeError::Invalid("JPEG input admission refused"))?;
  let image=drive_jpeg(&mut job,cancelled,turns);retire_funded(job,|grant|grant,turns)?;image?
 }else{return Err(ImageDecodeError::UnsupportedMime);};
 Ok(DecodedEncodedImage{image,orientation})
}
/// 🧱️ Runs the PNG job to completion under grants that quote each turn's own demand and hands the pixels over.
fn drive_png(job:&mut PngDecodeJob,cancelled:&dyn Fn()->bool,turns:&mut impl EffectTurns)->Result<RasterImage,ImageDecodeError>{
 let mut work=0;loop{if cancelled(){job.cancel();return Err(ImageDecodeError::Cancelled);}let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:job.next_copy_byte_demand().map_err(|_|ImageDecodeError::Invalid("PNG work demand refused"))?.max(32)*4096,maximum_capacity_bytes:job.next_capacity_byte_demand().map_err(|_|ImageDecodeError::Invalid("PNG capacity demand refused"))?,maximum_release_bytes:0,maximum_depth:job.next_depth_demand().map_err(|_|ImageDecodeError::Invalid("PNG depth demand refused"))?};let(progress,receipt)=turns.turn(grant,|effect|job.advance(effect)).map_err(|_|ImageDecodeError::Invalid("PNG turn refused"))?.map_err(|_|ImageDecodeError::Invalid("PNG reconstruction refused"))?;if !receipt.fits(grant){return Err(ImageDecodeError::Invalid("PNG reconstruction exceeded its grant"));}if progress.done{break;}if progress.work==work{return Err(ImageDecodeError::Invalid("PNG reconstruction stalled"));}work=progress.work;}
 job.take_result(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<RasterImage>(),maximum_depth:1,..Default::default()}).map_err(|_|ImageDecodeError::Invalid("PNG image handoff refused"))?.ok_or(ImageDecodeError::Incomplete).map(|(image,_)|image)
}
/// 🧱️ Runs the JPEG job to completion under grants that quote each turn's own demand and hands the pixels over; every turn's honest work is charged to the wallet.
fn drive_jpeg(job:&mut JpegDecodeJob,cancelled:&dyn Fn()->bool,turns:&mut impl EffectTurns)->Result<RasterImage,ImageDecodeError>{
 let mut work=0;loop{if cancelled(){job.cancel();return Err(ImageDecodeError::Cancelled);}let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:job.next_copy_byte_demand().max(32)*4096,maximum_capacity_bytes:job.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:job.next_depth_demand()};let(progress,receipt)=turns.turn(grant,|effect|job.advance(effect)).map_err(|_|ImageDecodeError::Invalid("JPEG turn refused"))?.map_err(|error|match error{JpegDecodeError::WorkLimit=>ImageDecodeError::WorkLimit,JpegDecodeError::Cancelled=>ImageDecodeError::Cancelled,_=>ImageDecodeError::Invalid("JPEG reconstruction refused")})?;if !receipt.fits(grant){return Err(ImageDecodeError::Invalid("JPEG reconstruction exceeded its grant"));}if progress.done{break;}if progress.work==work{return Err(ImageDecodeError::Invalid("JPEG reconstruction stalled"));}work=progress.work;}
 let handoff=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<RasterImage>(),maximum_depth:1,..Default::default()};
 turns.turn(handoff,|effect|job.take_result(effect)).map_err(|_|ImageDecodeError::Invalid("JPEG handoff turn refused"))?.map_err(|_|ImageDecodeError::Invalid("JPEG image handoff refused"))?.ok_or(ImageDecodeError::Incomplete).map(|(image,_)|image)
}
/// 🧹️ A stalled funded close still drives every remaining owner, deferred children included, to terminal through paid closes at their own quoted grants.
fn close_unfunded<T:semio_framework_value::retirement::RetireOwned>(mut owner:semio_framework_value::retirement::controlled::ControlledRetirement<T>,turns:&mut impl EffectTurns)->Result<(),ImageDecodeError>{
 while !owner.terminal_is_empty(){
  let body=usize::MAX;let demand=owner.next_demand(body).map_err(|_|ImageDecodeError::Invalid("Decode job close stalled"))?;
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
  match turns.turn(grant,|effect|owner.step(body,effect)){Ok(semio_framework_value::RetainedWorkPoll::Complete(turn))if turn.result.is_ok()=>{},_=>return Err(ImageDecodeError::Invalid("Decode job close stalled"))}
 }
 Ok(())
}
/// ♻️ A close that cannot progress releases its memory and answers a typed refusal; it never leaks the owner. `fund` maps the grant a step's own demand quotes to the grant actually lent.
#[doc(hidden)] pub fn retire_funded<T:semio_framework_value::retirement::RetireOwned>(job:T,fund:impl Fn(RetainedCloneGrant)->RetainedCloneGrant,turns:&mut impl EffectTurns)->Result<(),ImageDecodeError>{
 let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::retain(job);
 while !owner.terminal_is_empty(){
  let progressed=(||{let demand=owner.next_demand(usize::MAX).ok()?;let grant=fund(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth});match turns.turn(grant,|effect|owner.step(usize::MAX,effect)){Ok(semio_framework_value::RetainedWorkPoll::Complete(turn))=>turn.result.ok().map(|step|step.progress()!=RetainedCloneProgress::default()),_=>None}})();
  if progressed!=Some(true)&&!owner.terminal_is_empty(){return close_unfunded(owner,turns).and(Err(ImageDecodeError::Invalid("Decode job close stalled")));}
 }
 Ok(())
}
