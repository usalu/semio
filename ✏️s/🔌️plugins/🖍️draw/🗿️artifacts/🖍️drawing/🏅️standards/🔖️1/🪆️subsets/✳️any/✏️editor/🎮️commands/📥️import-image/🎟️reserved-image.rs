//! 📨 Root image picker that turns an exact PNG or JPEG loan into one funded publication.
use crate::DrawingPlayApp;
use semio_plugin::{app::{ArtifactMutationOutcome,ArtifactReservedToolInput,ArtifactReservedToolJobRequest,ArtifactReservedWork},original_media::OriginalMediaLoan,EditorApp,Emit,EphemeralEmit,NoConfigMutation,__job::{InteractiveJobCloseStep,InteractiveJobStep,JobOutcomeBorrow,JobOutcomeDescriptor,JobOutcomeView,OriginalJobReturnClaim,OriginalTurnFailure,StepContext,close_original_effect_step},__value::{OriginalRetirementFailure,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,retained_clone::RetainedCloneClose,retirement::controlled::ControlledRetirement}};
use semio_s_artifact_draw_drawing_editor_commands::import_image::publication::{DrawingImagePublicationJob,ImagePublicationInput,ImagePublicationOperation};
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_io::blob::{self as draw_blob,draw_original_png::DrawOriginalPngWork,draw_original_jpeg::DrawOriginalJpegWork};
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
pub struct DrawReservedImage{host_port:Option<std::sync::Arc<semio_plugin::reserved_blob_pages::ReservedBlobPageExchange>>,flow:Option<draw_blob::DrawBlobFlow>,blobbed:bool,format:Option<PickerRasterFormat>,decoder:DrawOriginalPngWork,jpeg:DrawOriginalJpegWork,stage:Option<ControlledRetirement<Stage>>,emit:Option<Emission>,retirement:RetainedCloneClose,published:bool,closing:bool,prepared:bool}
impl Default for DrawReservedImage{fn default()->Self{Self{host_port:None,flow:None,blobbed:false,format:None,decoder:DrawOriginalPngWork::new(),jpeg:DrawOriginalJpegWork::new(),stage:None,emit:None,retirement:Default::default(),published:false,closing:false,prepared:false}}}
type MutationPages=store::os_store::one_item_publication::ArtifactMutationPages<DrawingMutation>;

fn page_original_emission(emission:&mut Emission,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 let emit=emission.0.as_mut().map_err(|_|ValueError::invariant("image publication emission failed"))?;
 let count=emit.artifact_mutations.len();
 let (action,demand)=if emit.artifact_mutation_pages.is_none(){
  if count!=2{return Err(ValueError::invariant("image publication requires its two original mutations").into())}
  let mut d=MutationPages::directory_demand(count);d.copy_bytes=size_of::<Option<MutationPages>>()+size_of::<MutationPages>();(0,d)
 }else if let Some(d)=emit.artifact_mutation_pages.as_ref().unwrap().next_page_demand(){(1,d)}
 else if count!=0{(2,RetirementDemand{copy_bytes:size_of::<DrawingMutation>().saturating_mul(count+1),depth:1,..Default::default()})}
 else if emit.artifact_mutations.capacity()!=0{(3,RetirementDemand{copy_bytes:size_of::<Vec<DrawingMutation>>(),release_bytes:emit.artifact_mutations.capacity()*size_of::<DrawingMutation>(),depth:1,..Default::default()})}
 else{return Ok(true)};
 let grant=cx.retained_grant();
 if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(false)}
 let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{
  if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneProgress::default())}
  let progress=match action{
   0=>{let pages=MutationPages::new(count)?;let bytes=pages.directory_bytes();*effect.actual()=Some(bytes);emit.artifact_mutation_pages=Some(pages);RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:bytes,..Default::default()}},
   1=>{let progress=emit.artifact_mutation_pages.as_mut().unwrap().admit_page(effect.grant())?;*effect.actual()=Some(progress.retained_capacity_bytes);progress},
   2=>{let item=emit.artifact_mutations.remove(0);if let Err(item)=emit.artifact_mutation_pages.as_mut().unwrap().push(item){emit.artifact_mutations.insert(0,item);return Err(ValueError::invariant("image mutation page refused its prepaid slot"))}RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}},
   3=>{drop(std::mem::take(&mut emit.artifact_mutations));RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}},
   _=>return Err(ValueError::invariant("unknown image mutation paging action")),
  };Ok(progress)
 })?else{return Ok(false)};
 cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
 let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;
 cx.consume_retained(progress)?;Ok(false)
}

impl DrawReservedImage{
 fn advance(&mut self,request:&mut ArtifactReservedToolJobRequest<App>,cx:&mut StepContext<'_>)->Result<Option<JobOutcomeBorrow<'_>>,OriginalTurnFailure>{
  if self.published{return Ok(JobOutcomeBorrow::admit_complete(cx,None,None)?);}
  if self.closing{return Err(ValueError::invariant("image picker already closing").into());}
  let Some(ArtifactReservedToolInput::OriginalPicker{input})=request.input.as_mut()else{return Err(ValueError::invariant("image picker lost Original input").into());};
  let identity=input.loan();let live=OriginalMediaLoan{operation_id:identity.operation_id,generation:identity.generation,instance_id:request.app_instance_id,document_id:&request.parent_document_id,base_revision:&request.canonical_base_revision};
  if identity!=live{return Err(ValueError::invariant("image picker changed document identity").into());}
  let operation=ImagePublicationOperation{canonical_base_revision:&request.canonical_base_revision,app_instance_id:request.app_instance_id,operation_id:identity.operation_id,generation:identity.generation,authoring_seed:&request.authoring_seed};
  if self.prepared{
   if !page_original_emission(self.emit.as_mut().ok_or_else(||ValueError::invariant("image publication emission missing"))?,cx)?{return Ok(None);}
   self.decoder.begin_close();self.jpeg.begin_close();
   while !cx.retirement_should_yield()&&(!self.decoder.terminal_is_empty()||!self.jpeg.terminal_is_empty()){
    let before=cx.retained_progress();let fuel=cx.fuel_remaining();
    if !self.decoder.terminal_is_empty(){cx.with_original_retirement(|cx|self.decoder.close(cx))?;}else{cx.with_original_retirement(|cx|self.jpeg.close(cx))?;}
    if before==cx.retained_progress()&&fuel==cx.fuel_remaining(){break}
   }
   if !self.decoder.terminal_is_empty()||!self.jpeg.terminal_is_empty(){return Ok(None);}
   if let Some(stage)=self.stage.as_mut().filter(|stage|!stage.terminal_is_empty()){let body=cx.retained_grant().maximum_copy_bytes;let demand=stage.next_demand(body)?;close_original_effect_step(cx,demand,|effect|stage.step(body,effect))?;return Ok(None);}
   if request.completion.complete_emit_original(&mut self.emit,&mut self.published,cx)?{return Ok(JobOutcomeBorrow::admit_complete(cx,None,None)?);}return Ok(None);
  }
  if self.emit.is_none(){let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<Emission>>(),..Default::default()};if cx.should_yield()||cx.is_cancelled()||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(None);}cx.consume_retained(progress)?;cx.consume_fuel(1);self.emit=Some((Ok(Emit::default()),EphemeralEmit::default()));return Ok(None);}
  if self.stage.is_none(){let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Stage>(),..Default::default()};if cx.should_yield()||cx.is_cancelled()||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(None);}let stage=ControlledRetirement::new(Stage{asset:None,publication:None}).map_err(|(error,_)|error)?;cx.consume_retained(progress)?;cx.consume_fuel(1);self.stage=Some(stage);return Ok(None);}
  let stage=self.stage.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(||ValueError::invariant("image publication is retiring"))?;
  if stage.asset.is_none() && stage.publication.is_none() && self.flow.is_none() && !self.blobbed {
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
  if !self.blobbed && stage.publication.is_none(){
   if self.flow.is_none(){
    let guard=semio_plugin::reserved_blob_pages::guard::SourceGuard::capture_parent(cx)?;
    let dispatch=guard.verify_parent(cx)?;let grant=cx.retained_grant();
    let demand=RetirementDemand{copy_bytes:size_of::<draw_blob::DrawBlobFlow>(),depth:1,..Default::default()};
    if cx.should_yield()||cx.fuel_remaining()==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(None)}
    let instance=request.app_instance_id;let Some(mounted)=self.host_port.as_ref().and_then(|port|port.mounted_operation())else{return Ok(None)};let operation=mounted.operation.0;let generation=mounted.generation.0;
    let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{
     let port=self.host_port.as_ref().ok_or_else(||ValueError::invariant("reserved image has no page port"))?;
     if !dispatch.permits_source(port.source_identity(),effect){return Err(ValueError::invariant("reserved image page port changed source"))}
     if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneProgress::default())}
     self.flow=Some(draw_blob::DrawBlobFlow::new(self.host_port.take().unwrap(),guard,instance,operation,generation));
     Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
    })?else{return Ok(None)};cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;return Ok(None)
   }
   let flow=self.flow.as_mut().unwrap();
   if !flow.is_ready(){flow.advance(&mut stage.asset,cx)?;return Ok(None)}
   if stage.asset.is_none(){flow.take_asset(&mut stage.asset,cx)?;return Ok(None)}
   flow.begin_close();
   if !flow.terminal_is_empty(){cx.with_original_retirement(|cx|flow.close(cx))?;return Ok(None)}
   let demand=RetirementDemand{copy_bytes:size_of::<Option<draw_blob::DrawBlobFlow>>()+1,depth:1,..Default::default()};
   close_original_effect_step(cx,demand,|effect|{let before=effect.performed_work();let result:Result<RetainedCloneStep,ValueError>=(||{if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.flow.take();self.blobbed=true;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkPoll::Complete(RetainedWorkOutcome{work:effect.performed_work()-before,result:result.map_err(OriginalRetirementFailure::from)})})?;return Ok(None)
  }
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
 fn reserved_host_port_birth_bytes(_: &ArtifactReservedToolJobRequest<App>)->usize{semio_plugin::reserved_blob_pages::ReservedBlobPageExchange::allocation_bytes()}
 fn initialize_reserved_work(_: &ArtifactReservedToolJobRequest<App>,turn:Option<semio_plugin::__job::OriginalSourceTurnIdentity>)->Self{let mut work=Self::default();work.host_port=Some(std::sync::Arc::new(semio_plugin::reserved_blob_pages::ReservedBlobPageExchange::new(turn.expect("reserved image source turn"))));work}
 fn share_reserved_host_port(&self)->Option<semio_plugin::reserved_blob_pages::ReservedHostPort>{self.host_port.as_ref().map(|port|port.clone() as semio_plugin::reserved_blob_pages::ReservedHostPort)}
 fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<App>,cx:&mut StepContext<'_>,_:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{InteractiveJobStep::from_callback(self.advance(request,cx))}
 fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{descriptor.complete(None,None)}
 fn begin_close(&mut self){self.closing=true;if let Some(flow)=self.flow.as_mut(){flow.begin_close()}self.decoder.begin_close();self.jpeg.begin_close();}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(flow)=self.flow.as_ref(){return if flow.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<draw_blob::DrawBlobFlow>>(),depth:1,..Default::default()})}else{flow.close_demand(body)}}if self.host_port.is_some(){return Ok(draw_blob::port_close::demand(&self.host_port))}if !self.decoder.terminal_is_empty(){return self.decoder.close_demand(body);}if !self.jpeg.terminal_is_empty(){return self.jpeg.close_demand(body);}if let Some(stage)=self.stage.as_ref().filter(|stage|!stage.terminal_is_empty()){return stage.next_demand(body);}self.retirement.next_owner_demands::<Emission>(self.emit.is_some(),&None,body)}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{if let Some(flow)=self.flow.as_mut(){if flow.terminal_is_empty(){let demand=RetirementDemand{copy_bytes:size_of::<Option<draw_blob::DrawBlobFlow>>(),depth:1,..Default::default()};return close_original_effect_step(cx,demand,|effect|{let before=effect.performed_work();let result:Result<RetainedCloneStep,ValueError>=(||{if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.flow.take();Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkPoll::Complete(RetainedWorkOutcome{work:effect.performed_work()-before,result:result.map_err(OriginalRetirementFailure::from)})})}flow.begin_close();let before=cx.retained_progress();cx.with_original_retirement(|cx|flow.close(cx))?;let after=cx.retained_progress();return Ok(InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress{copied_items:after.copied_items.saturating_sub(before.copied_items),copied_bytes:after.copied_bytes.saturating_sub(before.copied_bytes),retained_capacity_bytes:after.retained_capacity_bytes.saturating_sub(before.retained_capacity_bytes),released_bytes:after.released_bytes.saturating_sub(before.released_bytes)}})}if self.host_port.is_some(){return draw_blob::port_close::close(&mut self.host_port,cx)}if !self.decoder.terminal_is_empty(){return self.decoder.close(cx);}if !self.jpeg.terminal_is_empty(){return self.jpeg.close(cx);}if let Some(stage)=self.stage.as_mut().filter(|stage|!stage.terminal_is_empty()){let body=cx.retained_grant().maximum_copy_bytes;let demand=stage.next_demand(body)?;return close_original_effect_step(cx,demand,|effect|stage.step(body,effect));}let body=cx.retained_grant().maximum_copy_bytes;let demand=self.close_demands(body)?;close_original_effect_step(cx,demand,|effect|if self.retirement.is_empty(){let turn=self.retirement.begin_granted(&mut self.emit,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{work:turn.work,result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(OriginalRetirementFailure::from)})}else{self.retirement.step_granted(body,effect)})}
 fn terminal_is_empty(&self)->bool{self.closing&&self.flow.is_none()&&self.host_port.is_none()&&self.decoder.terminal_is_empty()&&self.jpeg.terminal_is_empty()&&self.stage.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)&&self.emit.is_none()&&self.retirement.is_empty()}
}

#[cfg(test)]
#[path="🧪️tests/🦀️page-original-emission.rs"]
mod page_original_emission_tests;
