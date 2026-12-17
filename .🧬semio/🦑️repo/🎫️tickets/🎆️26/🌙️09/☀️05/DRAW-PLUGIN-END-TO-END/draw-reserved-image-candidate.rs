//! 📨 Root image picker that turns an exact PNG or JPEG loan into one funded publication.
use crate::DrawingPlayApp;
use semio_plugin::{app::{ArtifactMutationOutcome,ArtifactReservedToolInput,ArtifactReservedToolJobRequest,ArtifactReservedWork},original_media::OriginalMediaLoan,EditorApp,Emit,EphemeralEmit,NoConfigMutation,__job::{InteractiveJobCloseStep,InteractiveJobStep,JobOutcomeBorrow,JobOutcomeDescriptor,JobOutcomeView,OriginalJobReturnClaim,OriginalTurnFailure,StepContext,close_original_effect_step},__value::{OriginalRetirementFailure,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,retained_clone::RetainedCloneClose,retirement::controlled::ControlledRetirement}};
use semio_s_artifact_draw_drawing_editor_commands::import_image::publication::{DrawingImagePublicationJob,ImagePublicationInput,ImagePublicationOperation};
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use super::{draw_original_png::DrawOriginalPngWork,draw_original_jpeg::DrawOriginalJpegWork};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PickerRasterFormat { Png, Jpeg }

/// 🖼️ Authenticates PNG or JPEG with the first file bytes and a compatible picker media type.
fn picker_raster_format(prefix: &[u8], media_type: &str) -> Option<PickerRasterFormat> {
    let unspecified = media_type == "application/octet-stream";
    if (unspecified || media_type == "image/png") && prefix.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(PickerRasterFormat::Png)
    } else if (unspecified || matches!(media_type, "image/jpeg" | "image/jpg")) && prefix.starts_with(b"\xff\xd8\xff") {
        Some(PickerRasterFormat::Jpeg)
    } else {
        None
    }
}

type App=EditorApp<DrawingPlayApp>;
type Emission=(ArtifactMutationOutcome<DrawingMutation>,EphemeralEmit<App>);
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Stage{asset:Option<DrawingImageAsset>,publication:Option<DrawingImagePublicationJob>}
pub struct DrawReservedImage{format:Option<PickerRasterFormat>,decoder:DrawOriginalPngWork,jpeg:DrawOriginalJpegWork,stage:Option<ControlledRetirement<Stage>>,emit:Option<Emission>,retirement:RetainedCloneClose,published:bool,closing:bool,prepared:bool}
impl Default for DrawReservedImage{fn default()->Self{Self{format:None,decoder:DrawOriginalPngWork::new(),jpeg:DrawOriginalJpegWork::new(),stage:None,emit:None,retirement:Default::default(),published:false,closing:false,prepared:false}}}
impl DrawReservedImage{
 fn advance(&mut self,request:&mut ArtifactReservedToolJobRequest<App>,cx:&mut StepContext<'_>)->Result<Option<JobOutcomeBorrow<'_>>,OriginalTurnFailure>{
  if self.published{return Ok(JobOutcomeBorrow::admit_complete(cx,None,None)?);}
  if self.closing{return Err(ValueError::invariant("image picker already closing").into());}
  let Some(ArtifactReservedToolInput::OriginalPicker{input})=request.input.as_mut()else{return Err(ValueError::invariant("image picker lost Original input").into());};
  let identity=input.loan();let live=OriginalMediaLoan{operation_id:identity.operation_id,generation:identity.generation,instance_id:request.app_instance_id,document_id:&request.parent_document_id,base_revision:&request.canonical_base_revision};
  if identity!=live{return Err(ValueError::invariant("image picker changed document identity").into());}
  let operation=ImagePublicationOperation{canonical_base_revision:&request.canonical_base_revision,app_instance_id:request.app_instance_id,operation_id:identity.operation_id,generation:identity.generation,authoring_seed:&request.authoring_seed};
  if self.prepared{
   self.decoder.begin_close();self.jpeg.begin_close();if !self.decoder.terminal_is_empty(){cx.with_original_retirement(|cx|self.decoder.close(cx))?;return Ok(None);}if !self.jpeg.terminal_is_empty(){cx.with_original_retirement(|cx|self.jpeg.close(cx))?;return Ok(None);}
   if let Some(stage)=self.stage.as_mut().filter(|stage|!stage.terminal_is_empty()){let body=cx.retained_grant().maximum_copy_bytes;let demand=stage.next_demand(body)?;close_original_effect_step(cx,demand,|effect|stage.step(body,effect))?;return Ok(None);}
   if request.completion.complete_emit_original(&mut self.emit,&mut self.published,cx)?{return Ok(JobOutcomeBorrow::admit_complete(cx,None,None)?);}return Ok(None);
  }
  if self.emit.is_none(){let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<Emission>>(),..Default::default()};if cx.should_yield()||cx.is_cancelled()||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(None);}cx.consume_retained(progress)?;cx.consume_fuel(1);self.emit=Some((Ok(Emit::default()),EphemeralEmit::default()));return Ok(None);}
  if self.stage.is_none(){let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Stage>(),..Default::default()};if cx.should_yield()||cx.is_cancelled()||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(None);}let stage=ControlledRetirement::new(Stage{asset:None,publication:None}).map_err(|(error,_)|error)?;cx.consume_retained(progress)?;cx.consume_fuel(1);self.stage=Some(stage);return Ok(None);}
  let stage=self.stage.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(||ValueError::invariant("image publication is retiring"))?;
  if stage.asset.is_none() && stage.publication.is_none() {
   let Some(format) = self.format else {
    let grant = cx.retained_grant();
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<PickerRasterFormat>>(), ..Default::default() };
    if cx.should_yield() || cx.fuel_remaining() < 8 || grant.maximum_depth == 0 || !progress.fits(grant) {
     return Ok(None);
    }
    let media_type = input.media_type();
    let media_class = match media_type {
     "image/png" => "image/png",
     "image/jpeg" => "image/jpeg",
     "image/jpg" => "image/jpg",
     "application/octet-stream" => "application/octet-stream",
     _ => return Err(ValueError::invariant("selected image media type is unsupported").into()),
    };
    let Some(received) = input.current_input(live, cx)? else { return Ok(None); };
    let prefix = received.bytes.original().and_then(|bytes| bytes.retained_bytes().contiguous_at(0)).ok_or_else(|| ValueError::invariant("selected image bytes are absent"))?;
    let format = picker_raster_format(prefix, media_class);
    cx.consume_retained(progress)?;
    cx.consume_fuel(8);
    self.format = Some(format.ok_or_else(|| ValueError::invariant("selected image signature does not match PNG or JPEG"))?);
    return Ok(None);
   };
   match format {
    PickerRasterFormat::Png => { self.decoder.advance(input, live, &mut stage.asset, cx)?; }
    PickerRasterFormat::Jpeg => { self.jpeg.advance(input, live, &mut stage.asset, cx)?; }
   }
   return Ok(None);
  }
  if input.current_input(live,cx)?.is_none(){return Ok(None);}
  let meta=ImagePublicationInput{name:Some(input.name()),parent_id:None,insert_index:None};
  if stage.publication.is_none(){let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<DrawingImageAsset>()+size_of::<DrawingImagePublicationJob>(),..Default::default()};if cx.should_yield()||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(None);}stage.publication=Some(DrawingImagePublicationJob::new_original(stage.asset.take().expect("decoded image"),operation));cx.consume_retained(progress)?;cx.consume_fuel(1);return Ok(None);}
  let publication=stage.publication.as_mut().expect("image publication");
  let emit=self.emit.as_mut().unwrap().0.as_mut().expect("picker emission is successful");
  if emit.artifact_mutations.is_empty(){
   if !publication.ready(){let receipt=publication.advance_original(request.snapshot_read.get(),&meta,&operation,cx.retained_grant())?;cx.consume_retained(receipt)?;if receipt.copied_items>0{cx.consume_fuel(1);}return Ok(None);}
   let Some((output,receipt))=publication.take_result_original(&meta,&operation,cx.retained_grant())? else{return Ok(None);};emit.artifact_mutations=output.mutations;emit.interaction_writes=output.selection;cx.consume_retained(receipt)?;cx.consume_fuel(1);self.prepared=true;return Ok(None);
  }
  Err(ValueError::invariant("image publication output was already set").into())
 }
}
impl ArtifactReservedWork<App> for DrawReservedImage{
 fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<App>,cx:&mut StepContext<'_>,_:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{InteractiveJobStep::from_callback(self.advance(request,cx))}
 fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{descriptor.complete(None,None)}
 fn begin_close(&mut self){self.closing=true;self.decoder.begin_close();self.jpeg.begin_close();}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.decoder.terminal_is_empty(){return self.decoder.close_demand(body);}if !self.jpeg.terminal_is_empty(){return self.jpeg.close_demand(body);}if let Some(stage)=self.stage.as_ref().filter(|stage|!stage.terminal_is_empty()){return stage.next_demand(body);}self.retirement.next_owner_demands::<Emission>(self.emit.is_some(),&None,body)}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{if !self.decoder.terminal_is_empty(){return self.decoder.close(cx);}if !self.jpeg.terminal_is_empty(){return self.jpeg.close(cx);}if let Some(stage)=self.stage.as_mut().filter(|stage|!stage.terminal_is_empty()){let body=cx.retained_grant().maximum_copy_bytes;let demand=stage.next_demand(body)?;return close_original_effect_step(cx,demand,|effect|stage.step(body,effect));}let body=cx.retained_grant().maximum_copy_bytes;let demand=self.close_demands(body)?;close_original_effect_step(cx,demand,|effect|if self.retirement.is_empty(){let turn=self.retirement.begin_granted(&mut self.emit,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{work:turn.work,result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(OriginalRetirementFailure::from)})}else{self.retirement.step_granted(body,effect)})}
 fn terminal_is_empty(&self)->bool{self.closing&&self.decoder.terminal_is_empty()&&self.jpeg.terminal_is_empty()&&self.stage.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)&&self.emit.is_none()&&self.retirement.is_empty()}
}
