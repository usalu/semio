//! 🎥️ Media export job and factories of the layout play app: the media export job with its interactive job and reserved job implementations, the media export job factory and the owned tool job factory implementations of both export factories. See [`super`].

use super::*;
use super::export_tool_job::{OriginalExportDrawingRead,OriginalExportDrawingContext,ParentSource};
use semio_framework_value::{
    RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,retained_clone::RetainedCloneClose,
    RetirementPollExit,ValueError,retirement::controlled::ControlledRetirement,
};
#[derive(semio_framework_value::RetireOwned)]
struct MediaSources{original:Option<store::os_store::snapshot_read::SnapshotRead<LayoutSnapshot>>,sealing:store::os_store::snapshot_read::SnapshotReadSourceStaging<LayoutSnapshot>,parent:Option<ParentSource>,children:semio_plugin::app::ChildContentView,operation:semio_plugin::AppOperationContext,drawings:[OriginalExportDrawingRead;2]}


pub struct LayoutMediaExportJob {
 pub(super) inner:Option<LayoutExportJob>,pub(super) completion:Option<ArtifactMediaExportCompletion>,active:RetainedCloneClose,
 metadata:std::mem::ManuallyDrop<Option<([Vec<u8>;2],Option<(String,String)>)>>,metadata_retirement:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<([Vec<u8>;2],Option<(String,String)>)>>>,
 pending_result:std::mem::ManuallyDrop<Option<Result<ArtifactMediaExportResult,semio_framework::MediaError>>>,result_published:bool,
 sources:Option<ControlledRetirement<MediaSources>>,
 pub(super) slot:LayoutPublicationSlot,pub(super) completed:bool,
}

impl LayoutMediaExportJob{
 pub fn admit_original(request:&mut Option<semio_plugin::ArtifactMediaExportJobRequest<EditorApp<LayoutPlayApp>>>,body:&mut Option<Box<dyn ArtifactReservedJob+Send>>,construction:&mut semio_plugin::MediaConstruction,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneProgress};
  let _=cx.original_source_parent()?;if cx.should_yield()||cx.is_cancelled(){return Ok(false)}let grant=cx.retained_grant();
  if body.is_none(){let input=request.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"layout producer lost original request"))?;let page=input.snapshot.pages.first().ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"layout media requires one actual page"))?;
   if !std::ptr::eq(input.snapshot_read.get(),input.snapshot.as_ref())||input.operation_context.parent_document_id!=input.parent_document_id||input.operation_context.canonical_base_revision!=input.canonical_base_revision{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"layout media source custody differs from its original request").into())}
   if !bounded_id(&page.id)||!bounded_id(&input.parent_document_id){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"layout media requires its exact bounded original authority").into())}let bytes=size_of::<Self>();return construction.built(cx,body,semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:bytes,capacity_bytes:bytes,release_bytes:0,depth:1},||{
   let pointer=std::ptr::NonNull::new(unsafe{std::alloc::alloc(std::alloc::Layout::new::<Self>())}.cast::<Self>()).ok_or_else(||ValueError::literal(ValueRefusalKind::AllocationFailed,"layout media original body allocation refused"))?;
   let owner=Self{inner:None,completion:None,active:Default::default(),metadata:std::mem::ManuallyDrop::new(Some((std::array::from_fn(|_|Vec::new()),None))),metadata_retirement:std::mem::ManuallyDrop::new(None),pending_result:std::mem::ManuallyDrop::new(None),result_published:false,sources:None,slot:LayoutPublicationSlot::default(),completed:false};let boxed:Box<dyn ArtifactReservedJob+Send>=unsafe{pointer.as_ptr().write(owner);Box::from_raw(pointer.as_ptr())};Ok((boxed,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:bytes,..Default::default()}))}).map(|_|false)
  }
  if construction.settling(){let bytes=size_of::<Self>();return construction.built(cx,body,semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:bytes,capacity_bytes:bytes,release_bytes:0,depth:1},||Err(ValueError::invariant("layout media body is already born"))).map(|_|false)}
  let owner=(&mut**body.as_mut().ok_or_else(||ValueError::invariant("layout media body absent"))?as &mut dyn std::any::Any).downcast_mut::<Self>().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"layout media requires its exact concrete body"))?;
  if owner.inner.is_some()&&request.is_none(){return Ok(true)}if owner.inner.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"layout original request cannot overwrite its prepared body").into())}
  let input=request.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"layout media lost original source before admission"))?;let page=input.snapshot.pages.first().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"layout captured page changed"))?;let fields=&mut owner.metadata.as_mut().unwrap().0;
  for index in 0..2{let bytes=if index==0{page.id.len()}else{64};let output=&mut fields[index];if output.capacity()<bytes{if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_capacity_bytes<bytes{return Ok(false)}output.try_reserve_exact(bytes).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"layout original authority allocation refused"))?;cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:output.capacity(),..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
   if output.len()<bytes{let count=(bytes-output.len()).min(grant.maximum_copy_bytes);if grant.maximum_items==0||grant.maximum_depth==0||count==0{return Ok(false)}let start=output.len();if index==0{output.extend_from_slice(&page.id.as_bytes()[start..start+count])}else{const HEX:&[u8;16]=b"0123456789abcdef";for offset in start..start+count{let value=input.canonical_base_revision[offset/2];output.push(HEX[usize::from(if offset%2==0{value>>4}else{value&15})])}}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
  }
  let bytes=size_of::<LayoutExportJob>()+size_of::<semio_plugin::ArtifactMediaExportJobRequest<EditorApp<LayoutPlayApp>>>()+2*size_of::<MediaSources>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}
  let input=request.take().ok_or_else(||ValueError::invariant("request absent"))?;owner.sources=Some(ControlledRetirement::retain(MediaSources{original:Some(input.snapshot_read),sealing:Default::default(),parent:None,children:input.children,operation:input.operation_context,drawings:std::array::from_fn(|_|OriginalExportDrawingRead::new())}));let fields=&mut owner.metadata.as_mut().ok_or_else(||ValueError::invariant("metadata absent"))?.0;let page_id=String::from_utf8(std::mem::take(&mut fields[0])).map_err(|_|ValueError::invariant("layout retained page bytes are not UTF-8"))?;let revision=String::from_utf8(std::mem::take(&mut fields[1])).map_err(|_|ValueError::invariant("layout original revision is not UTF-8"))?;
  let export=LayoutExportRequest{kind:LayoutExportKind::Svg,page_id:Some(page_id),snapshot:input.snapshot,preflight_json:None,parent_document_id:input.parent_document_id,canonical_base_revision_hex:revision};
  owner.inner=Some(LayoutExportJob::from_admitted(input.operation,input.source_identity,export,input.output_chunks).with_snapshot_close_lease(input.snapshot_close).with_media_output_credit(input.output_credit));owner.completion=Some(input.completion);owner.metadata.as_mut().ok_or_else(||ValueError::invariant("metadata absent"))?.1=Some((input.tool_id,input.port));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(false)
 }
 pub(super) fn close_demand(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
  let one=semio_framework_value::RetirementDemand{depth:1,..Default::default()};
  if let Some(inner)=self.inner.as_ref(){return if inner.terminal_is_empty(){Ok(one)}else{Ok(semio_framework_value::RetirementDemand{copy_bytes:inner.next_close_copy_byte_demand()?,capacity_bytes:inner.next_close_capacity_byte_demand(body)?,release_bytes:inner.next_close_release_byte_demand()?,depth:inner.next_close_depth_demand()?.max(1)})}}
  if let Some(sources)=self.sources.as_ref(){return if sources.terminal_is_empty(){Ok(one)}else{sources.next_demand(body)}}
  if !self.active.is_empty()||self.pending_result.is_some(){return self.active.next_owner_demands::<Result<ArtifactMediaExportResult,semio_framework::MediaError>>(self.pending_result.is_some(),&None,body)}
  if self.completion.is_some(){return self.active.next_owner_demands::<ArtifactMediaExportCompletion>(true,&None,body)}
  if !self.slot.terminal_is_empty(){return self.slot.retirement_demands()}
  if let Some(owner)=self.metadata_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(one)}else{owner.selected_demand(body)}}
  Ok(if self.metadata.is_some(){one}else{Default::default()})
 }
 fn close_turn(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{
  let demand=self.close_demand(body)?;
  let item=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
  if self.inner.as_ref().is_some_and(InteractiveJob::terminal_is_empty){
   if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
   self.inner.take();return Ok(RetainedCloneStep::Progress(item))
  }
  if let Some(sources)=self.sources.as_mut(){
   if !sources.terminal_is_empty(){return RetirementPollExit::resume(sources.step(body,effect))}
   if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
   self.sources=None;return Ok(RetainedCloneStep::Progress(item))
  }
  if !self.active.is_empty(){return RetirementPollExit::resume(self.active.step_granted(body,effect))}
  if self.pending_result.is_some(){return Ok(self.active.begin_granted(&mut self.pending_result,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}
  if self.completion.is_some(){return Ok(self.active.begin_granted(&mut self.completion,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}
  if !self.slot.terminal_is_empty(){return Ok(self.slot.close_step(effect).result?)}
  if let Some(owner)=self.metadata_retirement.as_mut(){
   if !owner.terminal_is_empty(){return RetirementPollExit::resume(owner.step(body,effect))}
   if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
   self.metadata_retirement.take();return Ok(RetainedCloneStep::Progress(item))
  }
  if self.metadata.is_some(){
   if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
   let metadata=self.metadata.take().ok_or_else(||ValueError::invariant("Layout media metadata is absent"))?;
   match ControlledRetirement::new(metadata){Ok(owner)=>*self.metadata_retirement=Some(owner),Err((error,metadata))=>{*self.metadata=Some(metadata);return Err(error.into())}}
   return Ok(RetainedCloneStep::Progress(item))
  }
  Ok(RetainedCloneStep::Complete(Default::default()))
 }

 fn step_turn<'a>(&'a mut self,cx:&mut StepContext<'_>)->LayoutExportTurn<'a>{
  if !self.slot.settle(cx)?{return Ok(None)}if self.slot.publication.is_some(){return self.slot.advance(cx)}
  if !self.completed&&(self.pending_result.is_some()||self.result_published){self.completed=self.completion.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"layout media lost its original completion receiver"))?.complete_original(&mut self.pending_result,&mut self.result_published,cx)?;return Ok(None)}
  let inner=self.inner.as_mut().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"layout media cannot drive an unadmitted body"))?;
  if inner.commit_ready()&&!self.completed{
   use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneProgress};
   let grant=cx.retained_grant();let fields=&mut self.metadata.as_mut().ok_or_else(||ValueError::invariant("layout media metadata absent"))?.0;
   for index in 0..2{let text=if index==0{LAYOUT_MEDIA_EXPORT_SCHEMA}else{"application/json"};let output=&mut fields[index];if output.capacity()<text.len(){if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_capacity_bytes<text.len(){return Ok(None)}output.try_reserve_exact(text.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"layout media result metadata birth refused"))?;cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:output.capacity(),..Default::default()})?;cx.consume_fuel(1);return Ok(None)}if output.len()<text.len(){let count=(text.len()-output.len()).min(grant.maximum_copy_bytes);if grant.maximum_items==0||grant.maximum_depth==0||count==0{return Ok(None)}let start=output.len();output.extend_from_slice(&text.as_bytes()[start..start+count]);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})?;cx.consume_fuel(1);return Ok(None)}}
   let bytes=2*size_of::<ArtifactMediaExportResult>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(None)}
   if let Some(credit)=inner.media_output_credit.as_ref(){credit.credit(LAYOUT_MEDIA_EXPORT_SCHEMA.len())?;}
   let chunks=inner.output_chunks.take().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"layout media lost supplied output roots"))?;
   let schema=String::from_utf8(std::mem::take(&mut fields[0])).map_err(|_|ValueError::invariant("original schema is not UTF-8"))?;let mime_type=String::from_utf8(std::mem::take(&mut fields[1])).map_err(|_|ValueError::invariant("original MIME is not UTF-8"))?;
   *self.pending_result=Some(Ok(ArtifactMediaExportResult{media_type:MediaType{class:MediaClass::TwoD,form:MediaForm::Vector},schema,mime_type,chunks}));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(None);
  }
  if let Some(address)=inner.required_drawing_source(){
   let sources=self.sources.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"layout media lost original child custody"))?;
   if sources.parent.is_none()||!sources.sealing.terminal_is_empty(){
    if cx.should_yield()||cx.retained_grant().maximum_items==0{return Ok(None)}
    if !sources.sealing.is_staged(){
     let demand=semio_framework_value::RetirementDemand{copy_bytes:2*size_of::<store::os_store::snapshot_read::SnapshotRead<LayoutSnapshot>>(),depth:1,..Default::default()};
     if !cx.retained_work_can_enter(demand){return Ok(None)}
     let original=sources.original.take().ok_or_else(||ValueError::invariant("layout media lost original snapshot read"))?;
     if let Err((error,original))=sources.sealing.begin(original){sources.original=Some(original);return Err(error.into())}
     cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;
     cx.consume_fuel(1);
     return Ok(None)
    }
    if !cx.retained_work_can_enter(sources.sealing.next_demand()?){return Ok(None)}
    let grant=cx.retained_grant();
    if let Some((turn,work))=cx.with_original_source_effect(grant,|_,effect|sources.sealing.step(&mut sources.parent,effect))?{
     cx.consume_work(work);
     let progress=turn.result.as_ref().map_or_else(ValueError::retained_progress,|step|step.progress());
     cx.consume_retained(progress)?;turn.result?;
    }
    return Ok(None)
   }
   let index=match address{semio_s_artifact_layout_layout_model::DrawingSourceAddress::Document=>0,semio_s_artifact_layout_layout_model::DrawingSourceAddress::Page(0)=>1,_=>return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"layout media source differs from its captured first page").into())};
   let parent=sources.parent.as_ref().ok_or_else(||ValueError::invariant("layout media parent absent"))?;let read=&mut sources.drawings[index];if !read.advance(parent,address,OriginalExportDrawingContext{snapshot:parent.try_borrow()?.get(),children:&sources.children,operation:&sources.operation},cx)?{return Ok(None)}return read.step_core(parent,address,inner,cx)
  }
  inner.step_with_drawing_read(cx, None)
 }
}

impl InteractiveJob for LayoutMediaExportJob {
 fn step<'a>(
  &'a mut self, cx: &mut StepContext<'_>, _: &mut semio_framework_job::OriginalJobReturnClaim<'_>,
 ) -> semio_framework_job::InteractiveJobStep<'a> {
  semio_framework_job::InteractiveJobStep::from_callback(self.step_turn(cx))
 }
 fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,semio_framework_value::ValueError>{match descriptor.kind(){JobOutcomeKind::Yield=>descriptor.yielded(),JobOutcomeKind::Cancelled=>descriptor.cancelled(),_ if self.slot.delivered=>self.slot.borrow_outcome(descriptor),_=>self.inner.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"layout outcome lost its original body"))?.borrow_outcome(descriptor)}}
 fn begin_close(&mut self){if let Some(inner)=self.inner.as_mut(){inner.begin_close()}}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
  self.begin_close();if let Some(inner)=self.inner.as_mut(){if !inner.terminal_is_empty(){return inner.close_step(cx).map(|step|InteractiveJobCloseStep::Pending{progress:step.progress()})}}
  let body=cx.retained_grant().maximum_copy_bytes;let demand=self.close_demand(body)?;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|{let result=self.close_turn(body,effect);RetirementPollExit::settle(effect,result)})?;Ok(if self.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress:step.progress()}}else{step})
 }
 fn next_close_copy_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demand(0)?.copy_bytes)}
 fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demand(body)?.capacity_bytes)}
 fn next_close_release_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demand(0)?.release_bytes)}
 fn next_close_depth_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demand(0)?.depth)}
 fn terminal_is_empty(&self)->bool{self.inner.is_none()&&self.sources.is_none()&&self.completion.is_none()&&self.active.is_empty()&&self.slot.terminal_is_empty()&&self.metadata.is_none()&&self.metadata_retirement.is_none()&&self.pending_result.is_none()}
}

impl ArtifactReservedJob for LayoutMediaExportJob {}

pub struct LayoutMediaExportJobFactory {
    pub(super) keys: [ToolFactoryKey; 1],
}

impl LayoutMediaExportJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: [ToolFactoryKey::new(controller_id, LAYOUT_MEDIA_EXPORT_TOOL_ID)] }
    }
}

impl ToolJobFactory for LayoutMediaExportJobFactory {
    type Payload = ArtifactReservedToolJob;
    type Job = ArtifactReservedToolJob;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        LAYOUT_MEDIA_EXPORT_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::resumable(MAX_LAYOUT_EXPORT_RAW_BYTES, MAX_LAYOUT_EXPORT_DECODED_ITEMS, 1, MAX_LAYOUT_EXPORT_OUTPUT_BYTES, 2_000, 64, 1)
    }

    semio_plugin::retained_command::reserved_tool_job_factory_admission!();
}

impl semio_plugin::ArtifactOwnedToolJobFactory for LayoutMediaExportJobFactory {
    type Owner = EditorApp<LayoutPlayApp>;
    const TOOL_IDS: &'static [&'static str] = &[LAYOUT_MEDIA_EXPORT_TOOL_ID];
    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: LAYOUT_MEDIA_EXPORT_TOOL_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}

impl LayoutExportJobFactory {
    pub(super) fn layout_export_contract() -> ToolExecutionContract {
        ToolExecutionContract::resumable(MAX_LAYOUT_EXPORT_COMMAND_RAW_BYTES, MAX_LAYOUT_EXPORT_DECODED_ITEMS, 64, MAX_LAYOUT_EXPORT_OUTPUT_BYTES, 2_000, 64, 1)
    }

    pub fn new(controller_id: &str) -> Self {
        Self { keys: LAYOUT_EXPORT_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for LayoutExportJobFactory {
    type Payload = LayoutExportToolPayload;
    type Job = LayoutExportToolJob;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        LAYOUT_EXPORT_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        Self::layout_export_contract()
    }

    semio_plugin::retained_command::typed_tool_job_factory_admission!(|operation, payload| Ok::<_, String>(LayoutExportToolJob::from_payload(operation, payload)));
}

impl semio_plugin::ArtifactOwnedToolJobFactory for LayoutExportJobFactory {
    type Owner = EditorApp<LayoutPlayApp>;
    const TOOL_IDS: &'static [&'static str] = LAYOUT_EXPORT_TOOL_IDS;
    const DOCUMENT_ORIGINAL_READ_TOOLS: &'static [&'static str] = LAYOUT_EXPORT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "exportPng", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "exportSvg", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "exportPdf", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "exportPackage", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "exportStep", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "exportIdml", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "exportDxf", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "exportDwg", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "exportJson", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ];
}
