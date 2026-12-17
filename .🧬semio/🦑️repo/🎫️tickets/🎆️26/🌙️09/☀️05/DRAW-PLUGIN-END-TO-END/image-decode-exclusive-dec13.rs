//! 🖼️ Original encoded sources and physical image children publish under independent grants.
use super::{RasterImage,png_decoding::{PngDecodeInput,PngDecodeJob},jpeg_decoding::{JpegDecodeError,JpegDecodeInput,JpegDecodeJob}};
use semio_framework_io_binary_source::{BinarySourceInput,BinarySourceJob,BinarySourceProgress};
pub use semio_framework_io_binary_source::{BinarySourceStorage, BinarySourceStorageRequest};
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress};
use semio_framework_value::RetainedAllocationEffect;
use semio_framework_2d_retire::{BlockingTurns,EffectTurns};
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
enum ImageDecoder { Png(PngDecodeJob), Jpeg(JpegDecodeJob) }
#[derive(semio_framework_value::RetireOwned)]
pub struct ImageDecodeJob{
 source_identity:usize,source_length:usize,jpeg_source:bool,#[doc(hidden)] pub max_bytes:usize,#[doc(hidden)] pub max_pixels:usize,max_chunks:usize,#[doc(hidden)] pub phase:&'static str,#[doc(hidden)] pub source:BinarySourceJob,source_progress:BinarySourceProgress,
 #[doc(hidden)] pub work:u64,#[doc(hidden)] pub pixels:usize,total_pixels:usize,#[doc(hidden)] pub bytes:Vec<u8>,decoder:Option<ImageDecoder>,#[doc(hidden)] pub output:RasterImage,cancelled:bool,#[doc(hidden)] pub failed:Option<ImageDecodeError>,
}
impl ImageDecodeJob{
 fn jpeg(&self)->Option<&JpegDecodeJob>{match self.decoder.as_ref(){Some(ImageDecoder::Jpeg(job))=>Some(job),_=>None}}
 fn jpeg_mut(&mut self)->Option<&mut JpegDecodeJob>{match self.decoder.as_mut(){Some(ImageDecoder::Jpeg(job))=>Some(job),_=>None}}
 fn png(&self)->Option<&PngDecodeJob>{match self.decoder.as_ref(){Some(ImageDecoder::Png(job))=>Some(job),_=>None}}
 fn png_mut(&mut self)->Option<&mut PngDecodeJob>{match self.decoder.as_mut(){Some(ImageDecoder::Png(job))=>Some(job),_=>None}}
 pub fn new(input:ImageDecodeInput<'_>)->Result<Self,ImageDecodeError>{
  if input.data.is_empty()||!(1..=268439552).contains(&input.max_source_bytes)||input.data.len()>input.max_source_bytes||input.mime.is_empty()||input.mime.len()>128||!(8..=67108864).contains(&input.max_bytes)||!(1..=16777216).contains(&input.max_pixels)||!(1..=65536).contains(&input.max_chunks){return Err(ImageDecodeError::Invalid("Invalid image source contract"));}
  let jpeg_source=input.mime.eq_ignore_ascii_case("image/jpeg");if !jpeg_source&&!input.mime.eq_ignore_ascii_case("image/png"){return Err(ImageDecodeError::UnsupportedMime);}
  let source=BinarySourceJob::new(BinarySourceInput{mime:input.mime,data:input.data,min_bytes:8,max_source_bytes:input.max_source_bytes,max_bytes:input.max_bytes,max_work:1000000000}).map_err(|_|ImageDecodeError::Invalid("Invalid encoded image source"))?;let source_progress=source.progress();
  Ok(Self{source_identity:input.data.as_ptr()as usize,source_length:input.data.len(),jpeg_source,max_bytes:input.max_bytes,max_pixels:input.max_pixels,max_chunks:input.max_chunks,phase:source_progress.phase,source,source_progress,work:0,pixels:0,total_pixels:0,bytes:Vec::new(),decoder:None,output:RasterImage::default(),cancelled:false,failed:None})
 }
 fn check(&self)->Result<(),ImageDecodeError>{if self.cancelled{return Err(ImageDecodeError::Cancelled);}if self.phase=="transferred"{return Err(ImageDecodeError::Incomplete);}if let Some(error)=&self.failed{return Err(error.clone());}Ok(())}
 pub fn progress(&self)->ImageDecodeProgress{let source=self.source_progress;ImageDecodeProgress{phase:self.phase,source_completed:source.source_completed,source_total:source.source_total,bytes:source.bytes,total_bytes:source.total_bytes,pixels:self.pixels,total_pixels:self.total_pixels,work:self.work,done:self.phase=="complete"}}
 pub fn next_copy_byte_demand(&self)->Result<usize,ImageDecodeError>{Ok(match self.phase{"complete"|"transferred"=>0,"source-handoff"=>size_of::<Vec<u8>>(),"decoder"=>if self.jpeg_source{size_of::<JpegDecodeJob>()+size_of::<JpegDecodeInput>()}else{size_of::<PngDecodeJob>()+size_of::<PngDecodeInput>()},"image-handoff"=>size_of::<RasterImage>(),"jpeg"=>self.jpeg().ok_or(ImageDecodeError::Invalid("JPEG decoder is absent"))?.next_copy_byte_demand(),"png"=>self.png().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.next_copy_byte_demand().map_err(|_|ImageDecodeError::Invalid("PNG work demand refused"))?,_=>self.source.next_copy_byte_demand()})}
 /// 🪜️ Quotes the nesting depth of the next transition from the child decoder that owns it.
 pub fn next_depth_demand(&self)->Result<usize,ImageDecodeError>{Ok(match self.phase{"complete"|"transferred"=>0,"jpeg"=>self.jpeg().ok_or(ImageDecodeError::Invalid("JPEG decoder is absent"))?.next_depth_demand(),"png"=>self.png().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.next_depth_demand().map_err(|_|ImageDecodeError::Invalid("PNG depth demand refused"))?,_=>1})}
 pub fn next_capacity_byte_demand(&self)->Result<usize,ImageDecodeError>{Ok(match self.phase{"jpeg"=>self.jpeg().ok_or(ImageDecodeError::Invalid("JPEG decoder is absent"))?.next_capacity_byte_demand(),"png"=>self.png().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.next_capacity_byte_demand().map_err(|_|ImageDecodeError::Invalid("PNG capacity demand refused"))?,"source-handoff"|"decoder"|"image-handoff"|"complete"|"transferred"=>0,_=>self.source.next_capacity_byte_demand()})}
 fn step(&mut self,source:&str,grant:RetainedCloneGrant,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ImageDecodeError>{
  match self.phase{
   "source-handoff"=>{let Some((bytes,receipt))=self.source.take_result(grant).map_err(|_|ImageDecodeError::Invalid("Encoded image handoff refused"))?else{return Ok(Default::default());};record(effect,1)?;self.bytes=bytes;self.phase="decoder";Ok(receipt)},
   "decoder"=>{if self.jpeg_source{let input=JpegDecodeInput{data:std::mem::take(&mut self.bytes),max_pixels:self.max_pixels,max_bytes:self.max_bytes,max_segments:self.max_chunks,max_working_bytes:536870912};match JpegDecodeJob::new(input){Ok(job)=>self.decoder=Some(ImageDecoder::Jpeg(job)),Err((_,input))=>{self.bytes=input.data;return Err(ImageDecodeError::Invalid("JPEG input admission refused"));}}self.phase="jpeg";}else{let input=PngDecodeInput{data:std::mem::take(&mut self.bytes),max_pixels:self.max_pixels,max_bytes:self.max_bytes,max_chunks:self.max_chunks};match PngDecodeJob::new(input){Ok(job)=>self.decoder=Some(ImageDecoder::Png(job)),Err((_,input))=>{self.bytes=input.data;return Err(ImageDecodeError::Invalid("PNG input admission refused"));}}self.phase="png";}record(effect,1)?;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:grant.maximum_copy_bytes,..Default::default()})},
   "jpeg"=>{let(progress,receipt)=self.jpeg_mut().ok_or(ImageDecodeError::Invalid("JPEG decoder is absent"))?.advance(&mut effect.nested(grant)).map_err(|error|match error{JpegDecodeError::WorkLimit=>ImageDecodeError::WorkLimit,JpegDecodeError::Cancelled=>ImageDecodeError::Cancelled,_=>ImageDecodeError::Invalid("JPEG reconstruction refused")})?;self.pixels=progress.pixels;self.total_pixels=progress.total_pixels;if progress.done{self.phase="image-handoff";}Ok(receipt)},
   "png"=>{let(progress,receipt)=self.png_mut().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.advance(&mut effect.nested(grant)).map_err(|error|match error{super::png_decoding::PngDecodeError::WorkLimit=>ImageDecodeError::WorkLimit,super::png_decoding::PngDecodeError::AllocationFailed=>ImageDecodeError::AllocationFailed,super::png_decoding::PngDecodeError::Cancelled=>ImageDecodeError::Cancelled,_=>ImageDecodeError::Invalid("PNG reconstruction refused")})?;self.pixels=progress.pixels;self.total_pixels=progress.total_pixels;if progress.done{self.phase="image-handoff";}Ok(receipt)},
   "image-handoff"=>{let output=if self.jpeg_source{self.jpeg_mut().ok_or(ImageDecodeError::Invalid("JPEG decoder is absent"))?.take_result(&mut effect.nested(grant)).map_err(|error|match error{JpegDecodeError::WorkLimit=>ImageDecodeError::WorkLimit,_=>ImageDecodeError::Invalid("JPEG image handoff refused")})?}else{let output=self.png_mut().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.take_result(grant).map_err(|_|ImageDecodeError::Invalid("PNG image handoff refused"))?;if output.is_some(){record(effect,1)?;}output};let Some((image,receipt))=output else{return Ok(Default::default());};self.output=image;self.phase="complete";Ok(receipt)},
   _=>{let (advanced,receipt)=self.source.advance_one_effect(source,&mut effect.nested(grant));let progress=advanced.map_err(|_|ImageDecodeError::Invalid("Encoded image source refused"))?;self.source_progress=progress;self.phase=if progress.done{"source-handoff"}else{progress.phase};Ok(receipt)},
  }
 }
 pub fn advance(&mut self,source:&str,effect:&mut RetainedAllocationEffect<'_>)->Result<(ImageDecodeProgress,RetainedCloneProgress),ImageDecodeError>{
  let grant=effect.grant();self.check()?;if source.as_ptr()as usize!=self.source_identity||source.len()!=self.source_length{return Err(ImageDecodeError::Invalid("Original encoded image source changed"));}let mut receipt=RetainedCloneProgress::default();
  for _ in 0..grant.maximum_items{if self.phase=="complete"{break;}let copy=self.next_copy_byte_demand()?;let capacity=self.next_capacity_byte_demand()?;if self.next_depth_demand()?>grant.maximum_depth||copy>grant.maximum_copy_bytes.saturating_sub(receipt.copied_bytes)||capacity>grant.maximum_capacity_bytes.saturating_sub(receipt.retained_capacity_bytes){break;}let child=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(receipt.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(receipt.released_bytes),maximum_depth:grant.maximum_depth};let recorded=effect.performed_work();let step=match self.step(source,child,effect){Ok(value)=>value,Err(error)=>{self.failed=Some(error.clone());return Err(error);}};if step.copied_items==0{break;}self.work+=(effect.performed_work()-recorded)as u64;receipt.copied_items+=step.copied_items;receipt.copied_bytes+=step.copied_bytes;receipt.retained_capacity_bytes+=step.retained_capacity_bytes;receipt.released_bytes+=step.released_bytes;if step.retained_capacity_bytes!=0{break;}
  }
  Ok((self.progress(),receipt))
 }
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn result(&self)->Result<&RasterImage,ImageDecodeError>{self.check()?;if self.phase!="complete"{return Err(ImageDecodeError::Incomplete);}Ok(&self.output)}
 pub fn take_result(&mut self,grant:RetainedCloneGrant)->Result<Option<(RasterImage,RetainedCloneProgress)>,ImageDecodeError>{self.result()?;if grant.maximum_items==0||grant.maximum_copy_bytes<size_of::<RasterImage>()||grant.maximum_depth==0{return Ok(None);}self.phase="transferred";Ok(Some((std::mem::take(&mut self.output),RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<RasterImage>(),..Default::default()})))}
}
/// 🧾 Keeps the actual retained receipt and work when one image decode action fails.
#[derive(Debug)]
pub struct ImageDecodeTurn {
    pub result: Result<ImageDecodeProgress, ImageDecodeError>,
    pub progress: RetainedCloneProgress,
    pub work: u128,
    pub reconciled: bool,
}

impl ImageDecodeJob {
    pub fn needs_preallocated_source(&self) -> bool {
        self.check().is_ok() && matches!(self.phase, "header" | "validate" | "decode") && self.source.needs_preallocated_source()
    }

    /// 🧺 Quotes the stable binary source backing that can arrive from an off-frame producer.
    pub fn preallocated_source_demand(&self, frame_generation: u64, effect: &RetainedAllocationEffect<'_>) -> Option<(semio_framework_io_binary_source::BinarySourceStorageRequest, semio_framework_value::RetirementDemand)> {
        if self.check().is_err() || !matches!(self.phase, "header" | "validate" | "decode") { return None }
        self.source.preallocated_source_demand(frame_generation, effect)
    }

    /// 📥 Transfers the original paid binary backing without creating another allocation.
    pub fn install_preallocated_source(&mut self, frame_generation: u64, buffer: &mut Option<semio_framework_io_binary_source::BinarySourceStorage>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ImageDecodeError> {
        if self.check().is_err() || !matches!(self.phase, "header" | "validate" | "decode") { return Ok(None) }
        self.source.install_preallocated_source(frame_generation, buffer, effect).map_err(|_| ImageDecodeError::Invalid("Encoded image source backing handoff refused"))
    }

    /// ⏱️ Quotes one source or PNG action without activating the unaccounted JPEG route.
    pub fn next_canvas_work_demand(&self) -> Result<u64, ImageDecodeError> {
        self.check()?;
        match self.phase {
            "complete" | "transferred" => Ok(0),
            "jpeg" => Err(ImageDecodeError::Invalid("JPEG work is not accounted")),
            "png" => self.png().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.next_nonpaged_work_demand().map_err(|_| ImageDecodeError::Invalid("PNG work demand refused")),
            _ if self.jpeg_source => Err(ImageDecodeError::Invalid("JPEG work is not accounted")),
            _ => Ok(1),
        }
    }

    /// 🪜 Advances at most one admitted child transition and retains its failure receipt.
    pub fn advance_one(&mut self, source: &str, effect: &mut RetainedAllocationEffect<'_>) -> ImageDecodeTurn {
        let empty = |result| ImageDecodeTurn { result, progress: Default::default(), work: 0, reconciled: true };
        if let Err(error) = self.check() { return empty(Err(error)) }
        if source.as_ptr() as usize != self.source_identity || source.len() != self.source_length { return empty(Err(ImageDecodeError::Invalid("Original encoded image source changed"))) }
        let grant = effect.grant();
        if grant.maximum_items == 0 || self.phase == "complete" { return empty(Ok(self.progress())) }
        let copy = match self.next_copy_byte_demand() { Ok(value) => value, Err(error) => return empty(Err(error)) };
        let capacity = match self.next_capacity_byte_demand() { Ok(value) => value, Err(error) => return empty(Err(error)) };
        let depth = match self.next_depth_demand() { Ok(value) => value, Err(error) => return empty(Err(error)) };
        if copy > grant.maximum_copy_bytes || capacity > grant.maximum_capacity_bytes || depth > grant.maximum_depth { return empty(Ok(self.progress())) }
        let remaining = match effect.remaining_work_units() { Ok(value) => value, Err(_) => return empty(Err(ImageDecodeError::WorkLimit)) };
        let work = if self.jpeg_source { 1 } else { match self.next_canvas_work_demand() { Ok(value) => value, Err(error) => return empty(Err(error)) } };
        if remaining < work { return empty(Ok(self.progress())) }
        let phase = self.phase;
        let child = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: grant.maximum_capacity_bytes, maximum_release_bytes: grant.maximum_release_bytes, maximum_depth: grant.maximum_depth };
        let before = effect.performed_work();
        let marker_before = *effect.actual();
        let result = self.step(source, child, effect);
        let work = effect.performed_work().saturating_sub(before);
        self.work = self.work.saturating_add(u64::try_from(work).unwrap_or(u64::MAX));
        let marker_after = *effect.actual();
        let physical_matches = |progress: RetainedCloneProgress| progress.fits(grant) && if marker_before == marker_after { progress.retained_capacity_bytes == 0 } else { marker_before.is_none() && marker_after == Some(progress.retained_capacity_bytes) };
        match result {
            Ok(progress) => ImageDecodeTurn { result: Ok(self.progress()), progress, work, reconciled: physical_matches(progress) },
            Err(error) => {
                self.failed = Some(error.clone());
                let (progress, reconciled) = match phase {
                    "header" | "validate" | "decode" => (self.source.last_turn_progress(), true),
                    "png" if !matches!(&error, ImageDecodeError::WorkLimit) => self.png().map_or((Default::default(), false), |child| (child.last_turn_progress(), true)),
                    _ => (Default::default(), false),
                };
                ImageDecodeTurn { result: Err(error), progress, work, reconciled: reconciled && physical_matches(progress) }
            }
        }
    }
}

/// ⛽️ Records the honest work of one action on the caller's effect; an exhausted authority is its own typed refusal.
fn record(effect:&mut RetainedAllocationEffect<'_>,work:u64)->Result<(),ImageDecodeError>{if work==0{return Ok(());}match effect.performed(work){Ok(true)=>Ok(()),Ok(false)=>Err(ImageDecodeError::WorkLimit),Err(error)=>Err(if matches!(error.kind,semio_framework_value::ValueRefusalKind::WorkLimit){ImageDecodeError::WorkLimit}else{ImageDecodeError::Invalid("Image decode work could not be recorded")})}}
/// 🚰️ Admission limits of [`decode_encoded_blocking`]: the encoded source and the decoded pixel count are both refused above their cap.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EncodedDecodeLimits{pub max_source_bytes:usize,pub max_pixels:usize}
impl EncodedDecodeLimits{pub const MAXIMUM:Self=Self{max_source_bytes:67108864,max_pixels:16777216};}
/// 📬️ A blocking decode result: the pixels exactly as stored and the EXIF orientation the encoded source declares.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct DecodedEncodedImage{pub image:RasterImage,pub orientation:crate::Orientation}
impl DecodedEncodedImage{
 /// 🔄️ The display-upright pixels.
 pub fn upright(self)->RasterImage{if self.orientation==crate::Orientation::NoTransforms{self.image}else{crate::apply_orientation(&self.image,self.orientation)}}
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
 let orientation=crate::encoded_orientation(&bytes);
 let image=if bytes.starts_with(&[137,80,78,71,13,10,26,10]){
  let mut job=PngDecodeJob::new(PngDecodeInput{data:bytes,max_pixels:limits.max_pixels,max_bytes:limits.max_source_bytes,max_chunks:65536}).map_err(|_|ImageDecodeError::Invalid("PNG input admission refused"))?;
  let image=drive_png(&mut job,cancelled,turns);retire_funded(job,|grant|grant,turns)?;image?
 }else if bytes.starts_with(&[255,216,255]){
  let mut job=JpegDecodeJob::new(JpegDecodeInput{data:bytes,max_pixels:limits.max_pixels,max_bytes:limits.max_source_bytes,max_segments:65536,max_working_bytes:536870912}).map_err(|_|ImageDecodeError::Invalid("JPEG input admission refused"))?;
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
