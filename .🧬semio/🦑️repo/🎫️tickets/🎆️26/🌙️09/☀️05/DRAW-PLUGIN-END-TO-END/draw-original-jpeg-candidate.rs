//! 📸 Draft: transfers a paged Original JPEG to the existing owned decoder in bounded turns.
use semio_framework_pixels::{RasterImage,jpeg_decoding::{JpegDecodeInput,JpegDecodeJob}};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,retained_clone_grant_admits},retirement::controlled::ControlledRetirement,work::RetainedWorkLedger};
use semio_plugin::{__job::{OriginalSourceBinding,OriginalTurnFailure,StepContext,InteractiveJobCloseStep,close_original_effect_step},original_media::{OriginalGuestMediaInput,OriginalMediaLoan,RawMediaTarget,RAW_MEDIA_BYTES}};
use semio_s_artifact_draw_drawing_io::image::DrawingImageAdmissionJob;
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
#[derive(semio_framework_value::RetireOwned)]
struct Workspace{bytes:Vec<u8>,reserved:bool,offset:usize,decoder:Option<JpegDecodeJob>,samples:Option<DrawingImageAdmissionJob>,refused:Option<RasterImage>}
pub struct DrawOriginalJpegWork{owner:Option<ControlledRetirement<Workspace>>,source:Option<OriginalSourceBinding>,done:bool,closing:bool}
impl DrawOriginalJpegWork{
 pub fn new()->Self{Self{owner:None,source:None,done:false,closing:false}}
 fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Selected JPEG could not be admitted")}
 fn current(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if self.source.is_some_and(|source|!source.matches(cx)){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"Selected JPEG changed its original source").into());}Ok(())}
 pub fn advance(&mut self,input:&mut OriginalGuestMediaInput<RawMediaTarget,RAW_MEDIA_BYTES>,live:OriginalMediaLoan<'_>,output:&mut Option<DrawingImageAsset>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.current(cx)?;if self.closing||self.done{return Err(ValueError::invariant("JPEG sample worker is terminal").into());}if cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_items==0{return Ok(false);}
  let Some(received)=input.current_input(live,cx)? else{return Ok(false);};
  if self.owner.is_none(){let demand=RetirementDemand{copy_bytes:size_of::<Workspace>(),depth:1,..Default::default()};if !retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(false);}let owner=ControlledRetirement::new(Workspace{bytes:Vec::new(),reserved:false,offset:0,decoder:None,samples:None,refused:None}).map_err(|(error,_)|error)?;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);self.source=Some(OriginalSourceBinding::borrow(cx));self.owner=Some(owner);return Ok(false);}
  let workspace=self.owner.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(Self::invalid)?;
  let original=received.bytes.original().ok_or_else(Self::invalid)?;
  if !workspace.reserved {
   let extent = original.len();
   let grant = cx.retained_grant();
   let demand = RetirementDemand { capacity_bytes: extent, depth: 1, ..Default::default() };
   if !retained_clone_grant_admits(grant, demand) { return Ok(false); }
   let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
    let mut ledger = RetainedWorkLedger::new(grant);
    let ready = if workspace.bytes.capacity() >= extent {
     Ok(true)
    } else if effect.performed(1)? {
     ledger.contiguous(&mut workspace.bytes, extent, effect.actual()).map_err(ValueError::invariant)
    } else {
     Ok(false)
    };
    Ok::<_, ValueError>((ready, ledger.receipt()))
   })? else { return Ok(false); };
   cx.consume_fuel(work as u64);
   let (ready, progress) = result?;
   cx.consume_retained(progress)?;
   workspace.reserved = ready?;
   return Ok(false);
  }
  if workspace.offset<original.len(){let Some(page)=original.retained_bytes().contiguous_at(workspace.offset)else{return Err(Self::invalid().into());};let count=page.len().min(cx.retained_grant().maximum_copy_bytes).min(cx.fuel_remaining() as usize).min(4096);if count==0||cx.retained_grant().maximum_depth==0{return Ok(false);}let grant=cx.retained_grant();let Some((copied,work))=cx.with_original_source_effect(grant,|_,effect| -> Result<bool, ValueError> {if !effect.performed(count as u64)?{return Ok(false);}workspace.bytes.extend_from_slice(&page[..count]);workspace.offset+=count;Ok(true)})? else{return Ok(false);};cx.consume_fuel(work as u64);if copied?{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})?;}return Ok(false);}
  if workspace.decoder.is_none(){let demand=RetirementDemand{copy_bytes:size_of::<JpegDecodeJob>()+size_of::<JpegDecodeInput>(),depth:1,..Default::default()};if !retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(false);}let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|{if !effect.performed(1)?{return Ok(false);}let original=JpegDecodeInput{data:std::mem::take(&mut workspace.bytes),max_pixels:16_777_216,max_bytes:RAW_MEDIA_BYTES,max_segments:65_536,max_working_bytes:536_870_912};match JpegDecodeJob::new(original){Ok(decoder)=>workspace.decoder=Some(decoder),Err((_,original))=>{workspace.bytes=original.data;return Err(Self::invalid());}}Ok(true)})?else{return Ok(false);};cx.consume_fuel(work as u64);if result?{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;}return Ok(false);}
  if workspace.samples.is_none(){let decoder=workspace.decoder.as_mut().ok_or_else(Self::invalid)?;if !decoder.progress().done{let grant=RetainedCloneGrant{maximum_items:1,..cx.retained_grant()};let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|decoder.advance(effect))? else{return Ok(false);};cx.consume_fuel(work as u64);let(_,receipt)=result.map_err(|_|Self::invalid())?;cx.consume_retained(receipt)?;return Ok(false);}
   let demand=RetirementDemand{copy_bytes:size_of::<RasterImage>()+size_of::<DrawingImageAdmissionJob>(),depth:1,..Default::default()};if !retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(false);}let grant=RetainedCloneGrant{maximum_copy_bytes:cx.retained_grant().maximum_copy_bytes-size_of::<DrawingImageAdmissionJob>(),..cx.retained_grant()};let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|decoder.take_result(effect))? else{return Ok(false);};cx.consume_fuel(work as u64);let Some((image,mut receipt))=result.map_err(|_|Self::invalid())?else{return Ok(false);};receipt.copied_bytes+=size_of::<DrawingImageAdmissionJob>();match DrawingImageAdmissionJob::from_raster(image){Ok(samples)=>workspace.samples=Some(samples),Err((_,image))=>{workspace.refused=Some(image);cx.consume_retained(receipt)?;return Err(Self::invalid().into());}}cx.consume_retained(receipt)?;return Ok(false);}
  let samples=workspace.samples.as_mut().ok_or_else(Self::invalid)?;if !samples.progress().done{let batch=samples.reserved_sample_count().min(cx.retained_grant().maximum_items).min(cx.fuel_remaining() as usize).min(64);let grant=RetainedCloneGrant{maximum_items:batch.max(1),..cx.retained_grant()};let Some(((result,receipt),work))=cx.with_original_source_effect(grant,|_,effect|samples.advance("",effect))?else{return Ok(false);};cx.consume_fuel((work as u64).max(receipt.copied_items as u64).max(1));cx.consume_retained(receipt)?;result.map_err(|_|Self::invalid())?;return Ok(false);}
  if output.is_some(){return Err(ValueError::invariant("JPEG asset output is occupied").into());}let Some((asset,receipt))=samples.take_result(cx.retained_grant()).map_err(|_|Self::invalid())?else{return Ok(false);};cx.consume_retained(receipt)?;cx.consume_fuel(1);*output=Some(asset);self.done=true;Ok(true)
 }
 pub fn begin_close(&mut self){self.closing=true;}
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.owner.as_ref().map_or(Ok(Default::default()),|owner|owner.next_demand(body))}
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{self.current(cx)?;if !self.closing{return Ok(InteractiveJobCloseStep::Blocked);}let Some(owner)=self.owner.as_mut().filter(|owner|!owner.terminal_is_empty())else{return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()});};let body=cx.retained_grant().maximum_copy_bytes;let demand=owner.next_demand(body)?;close_original_effect_step(cx,demand,|effect|owner.step(body,effect))}
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.owner.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)}
}
