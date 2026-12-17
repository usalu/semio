//! 🖼️ Draft: converts one authenticated paged PNG loan into private Draw samples.
use semio_framework_pixels::{RasterImage,png_decoding::{PngDecodeJob,PngDecodeLimits}};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::{RetainedCloneGrant,retained_clone_grant_admits},retirement::controlled::ControlledRetirement};
use semio_plugin::{__job::{OriginalSourceBinding,OriginalTurnFailure,StepContext,InteractiveJobCloseStep,close_original_effect_step},original_media::{OriginalGuestMediaInput,OriginalMediaLoan,RawMediaTarget,RAW_MEDIA_BYTES}};
use semio_s_artifact_draw_drawing_io::image::DrawingImageAdmissionJob;
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;

type Decoder=PngDecodeJob<PagedBytes<RAW_MEDIA_BYTES>>;
#[derive(semio_framework_value::RetireOwned)]
struct Workspace { decoder:Option<Decoder>, samples:Option<DrawingImageAdmissionJob>, refused:Option<RasterImage> }

pub struct DrawOriginalPngWork { owner:Option<ControlledRetirement<Workspace>>,source:Option<OriginalSourceBinding>,done:bool,closing:bool }
impl DrawOriginalPngWork {
 pub fn new()->Self{Self{owner:None,source:None,done:false,closing:false}}
 fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Selected PNG could not be admitted")}
 fn current(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if self.source.is_some_and(|source|!source.matches(cx)){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"Selected PNG changed its original source").into());}Ok(())}
 pub fn work_demands(&self)->Result<RetirementDemand,ValueError>{
  let Some(workspace)=self.owner.as_ref().and_then(ControlledRetirement::original)else{return Ok(RetirementDemand{copy_bytes:size_of::<Workspace>(),depth:1,..Default::default()});};
  if let Some(samples)=&workspace.samples{
   if samples.progress().done{return Ok(RetirementDemand{copy_bytes:size_of::<DrawingImageAsset>(),depth:1,..Default::default()});}
   return Ok(RetirementDemand{copy_bytes:samples.next_copy_byte_demand().map_err(|_|Self::invalid())?,capacity_bytes:samples.next_capacity_byte_demand().map_err(|_|Self::invalid())?,depth:samples.next_depth_demand().map_err(|_|Self::invalid())?,..Default::default()});
  }
  let Some(decoder)=&workspace.decoder else{return Ok(Decoder::paged_birth_demand());};
  if decoder.progress().done{return Ok(RetirementDemand{copy_bytes:size_of::<RasterImage>()+size_of::<DrawingImageAdmissionJob>(),depth:1,..Default::default()});}
  Ok(RetirementDemand{copy_bytes:decoder.next_copy_byte_demand().map_err(|_|Self::invalid())?,capacity_bytes:decoder.next_capacity_byte_demand().map_err(|_|Self::invalid())?,depth:decoder.next_depth_demand().map_err(|_|Self::invalid())?,..Default::default()})
 }
 pub fn advance(&mut self,input:&mut OriginalGuestMediaInput<RawMediaTarget,RAW_MEDIA_BYTES>,live:OriginalMediaLoan<'_>,output:&mut Option<DrawingImageAsset>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.current(cx)?;
  if self.closing||self.done{return Err(ValueError::invariant("PNG sample worker is terminal").into());}
  if cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_items==0{return Ok(false);}
  let Some(received)=input.current_input(live,cx)? else{return Ok(false);};
  if self.owner.is_none(){
   let demand=RetirementDemand{copy_bytes:size_of::<Workspace>(),depth:1,..Default::default()};
   if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0||!retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(false);}
   let owner=ControlledRetirement::new(Workspace{decoder:None,samples:None,refused:None}).map_err(|(error,_)|error)?;
   cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);
   self.source=Some(OriginalSourceBinding::borrow(cx));self.owner=Some(owner);return Ok(false);
  }
  let workspace=self.owner.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(Self::invalid)?;
  if workspace.decoder.is_none(){
   let grant=cx.retained_grant();
   let limits=PngDecodeLimits{max_pixels:16_777_216,max_bytes:RAW_MEDIA_BYTES,max_chunks:65_536};
   let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|Decoder::admit_paged(&mut received.bytes,limits,effect))? else{return Ok(false);};
   cx.consume_fuel(u64::try_from(performed).map_err(|_|ValueError::invariant("PNG admission exceeded its funded turn"))?);
   let Some((decoder,receipt))=result.map_err(|_|Self::invalid())? else{return Ok(false);};
   cx.consume_retained(receipt)?;workspace.decoder=Some(decoder);return Ok(false);
  }
  if workspace.samples.is_none(){
   let decoder=workspace.decoder.as_mut().ok_or_else(Self::invalid)?;
   if !decoder.progress().done{
    let grant=RetainedCloneGrant{maximum_items:1,..cx.retained_grant()};
    let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|decoder.advance(effect))? else{return Ok(false);};
    cx.consume_fuel(u64::try_from(performed).map_err(|_|ValueError::invariant("PNG decode exceeded its funded turn"))?);
    cx.consume_retained(decoder.last_turn_progress())?;result.map_err(|_|Self::invalid())?;return Ok(false);
   }
   let needed=size_of::<RasterImage>()+size_of::<DrawingImageAdmissionJob>();
   let grant=cx.retained_grant();if cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<needed{return Ok(false);}
   let Some((image,mut receipt))=decoder.take_result(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<DrawingImageAdmissionJob>(),..grant}).map_err(|_|Self::invalid())? else{return Ok(false);};
   receipt.copied_bytes+=size_of::<DrawingImageAdmissionJob>();
   match DrawingImageAdmissionJob::from_raster(image){Ok(samples)=>workspace.samples=Some(samples),Err((_,image))=>{workspace.refused=Some(image);cx.consume_retained(receipt)?;cx.consume_fuel(1);return Err(Self::invalid().into());}}
   cx.consume_retained(receipt)?;cx.consume_fuel(1);return Ok(false);
  }
  let samples=workspace.samples.as_mut().ok_or_else(Self::invalid)?;
  if !samples.progress().done{
   let batch=samples.reserved_sample_count().min(cx.retained_grant().maximum_items).min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX)).min(64);
   let grant=RetainedCloneGrant{maximum_items:batch.max(1),..cx.retained_grant()};
   let Some(((result,receipt),performed))=cx.with_original_source_effect(grant,|_,effect|samples.advance("",effect))? else{return Ok(false);};
   cx.consume_fuel(u64::try_from(performed).map_err(|_|ValueError::invariant("PNG samples exceeded their funded turn"))?.max(u64::try_from(receipt.copied_items).unwrap_or(u64::MAX)).max(1));
   cx.consume_retained(receipt)?;result.map_err(|_|Self::invalid())?;return Ok(false);
  }
  if output.is_some(){return Err(ValueError::invariant("PNG asset output is already occupied").into());}
  let Some((asset,receipt))=samples.take_result(cx.retained_grant()).map_err(|_|Self::invalid())? else{return Ok(false);};
  cx.consume_retained(receipt)?;cx.consume_fuel(1);*output=Some(asset);self.done=true;Ok(true)
 }
 pub fn begin_close(&mut self){self.closing=true;}
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.owner.as_ref().map_or(Ok(Default::default()),|owner|owner.next_demand(body))}
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  self.current(cx)?;if !self.closing{return Ok(InteractiveJobCloseStep::Blocked);}
  let Some(owner)=self.owner.as_mut().filter(|owner|!owner.terminal_is_empty())else{return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()});};
  let body=cx.retained_grant().maximum_copy_bytes;let demand=owner.next_demand(body)?;
  close_original_effect_step(cx,demand,|effect|owner.step(body,effect))
 }
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.owner.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)}
}
