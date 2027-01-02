//! 📸️ Original snapshot leases produce canonical native Pack through the existing media actor protocol.
use semio_os_kernel as store;
use crate::{ArtifactApp,ArtifactMediaExportJobRequest,ArtifactReservedJob,ArtifactReservedToolJob,ArtifactOwnedToolJobFactory,ArtifactToolPublicationContract,ArtifactToolPublicationLane};
use crate::app::{ArtifactMediaExportCompletion,ArtifactMediaExportCredit,ArtifactMediaExportResult,ArtifactOutputChunks,ArtifactSnapshotCloseLease};
use semio_framework::{Fault,MediaClass,MediaForm,MediaType,ToolExecutionContract,ToolFactoryKey,ToolJobFactory,InteractiveJobClassification};
use semio_framework_job::{InteractiveJobStep,OriginalJobReturnClaim,InteractiveJob,InteractiveJobCloseStep,JobOutcomeBorrow,JobOutcomeDescriptor,JobOutcomeView,JobOutcomeKind,StepContext,OriginalTurnFailure,OriginalSourceBinding,OriginalConstructionDemand,admit_original_construction,close_original_retained_effect_step};
use semio_framework_job_publication::RetainedJobPublication;
use semio_plugin_decl_app::media_contract::MediaConstruction;
use semio_framework_dsl_record::{BorrowedDslRecord,native_encoding::FieldProjectionSource};
use semio_framework_value::{ValueError,ValueRefusalKind,RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedAllocationEffect,RetainedWorkOutcome};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_plugin_ownership::bounded_ownership::{plugin_typed_owner_demand,plugin_typed_owner_original,plugin_grant_funds};
use semio_os_kernel::os_store::snapshot_read::settle_close_poll;
use pack::record::BorrowedPackDocumentCursor;
use std::{sync::Arc,mem::ManuallyDrop};
pub const SNAPSHOT_PACK_PORT:&str="semio.snapshot.pack";
pub const SNAPSHOT_PACK_TOOL:&str="export-media:semio.snapshot.pack";
pub const SNAPSHOT_PACK_MIME:&str="application/vnd.semio.pack";
pub const SNAPSHOT_PACK_SCHEMA:&str="semio.snapshot.pack.v1";
/// 🔌️ Declares the existing checked current-snapshot producer as an app output.
pub fn snapshot_pack_output_port() -> semio_framework::MediaPortSpec {
 semio_framework::MediaPortSpec { id: SNAPSHOT_PACK_PORT.into(), label: crate::LocalizedLabel::native("Snapshot", "Momentaufnahme"), direction: semio_framework::MediaPortDirection::Out, media_type: MediaType { class: MediaClass::Data, form: MediaForm::Document }, kind_id: None, required: false, multiplicity: semio_framework::PortMultiplicity::Many }
}

/// 📦️ Declares the shell command that exports the current snapshot through the Pack output port.
pub fn snapshot_pack_export_command(filename: &str) -> crate::CommandDefinition {
    crate::plugin_app_close_prelude::media_file_export_command_definition(
        semio_framework::EXPORT_SNAPSHOT_FILE_ACTION_ID,
        crate::LocalizedLabel::native("Export Snapshot", "Momentaufnahme exportieren"),
        SNAPSHOT_PACK_PORT,
        filename,
        SNAPSHOT_PACK_MIME,
        SNAPSHOT_PACK_SCHEMA,
    ).with_in_palette(true)
}

pub const SNAPSHOT_PACK_CONTRACT:ToolExecutionContract=ToolExecutionContract::resumable(4096,4096,262_144,ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES,4000,64,1);
const BATCH_EVENTS:usize=4096;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
fn demand(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn construction(d:RetirementDemand)->OriginalConstructionDemand{OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth}}
type Outputs=(ArtifactMediaExportCredit,Option<ArtifactOutputChunks>,ArtifactMediaExportCompletion);
type Metadata=(String,String,String);
type Stash=(usize,usize,RetainedCloneProgress,bool,Option<ValueError>);
#[derive(Clone,Copy,PartialEq,Eq)]
enum ConstructionTarget{Cursor,Page,Pending,Unit(RetirementDemand)}
pub struct NativeSnapshotPackExportJob<A:ArtifactApp> where A::Snapshot:BorrowedDslRecord+FieldProjectionSource{
 snapshot:Option<Arc<A::Snapshot>>,lease:Option<ArtifactSnapshotCloseLease<A::Snapshot>>,cursor:Option<Box<BorrowedPackDocumentCursor>>,
 metadata:ManuallyDrop<Option<Metadata>>,metadata_close:ManuallyDrop<Option<ControlledRetirement<Metadata>>>,outputs:ManuallyDrop<Option<Outputs>>,outputs_close:ManuallyDrop<Option<ControlledRetirement<Outputs>>>,
 page:Option<Vec<u8>>,pending:ManuallyDrop<Option<Result<ArtifactMediaExportResult,semio_framework::MediaError>>>,pending_close:ManuallyDrop<Option<ControlledRetirement<Result<ArtifactMediaExportResult,semio_framework::MediaError>>>>,
 binding:Option<OriginalSourceBinding>,source_identity:(semio_framework_job::OperationId,semio_framework_job::Generation),prefix:usize,encoded:bool,published:bool,completed:bool,closing:bool,units:u64,
 publication:RetainedJobPublication,delivered:bool,publish_progress:bool,
 construction:MediaConstruction,target:Option<ConstructionTarget>,unit:Option<()>,stash:ManuallyDrop<Option<Stash>>,stash_close:ManuallyDrop<Option<ControlledRetirement<Stash>>>,
}
impl<A:ArtifactApp> NativeSnapshotPackExportJob<A> where A::Snapshot:BorrowedDslRecord+FieldProjectionSource{
 pub fn admit_original(request:&mut Option<ArtifactMediaExportJobRequest<A>>,body:&mut Option<Box<dyn ArtifactReservedJob+Send>>,admission:&mut MediaConstruction,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;if cx.should_yield()||cx.is_cancelled(){return Ok(false)}
  if body.is_none()||admission.settling(){let source=request.as_ref().ok_or_else(||invalid("native Pack factory requires its original request"))?;if source.port!=SNAPSHOT_PACK_PORT||source.tool_id!=SNAPSHOT_PACK_TOOL{return Err(invalid("native Pack factory received a foreign port").into())}let source_identity=source.source_identity;let bytes=size_of::<Self>();return admission.built(cx,body,construction(RetirementDemand{capacity_bytes:bytes,..demand(bytes)}),||{let pointer=std::ptr::NonNull::new(unsafe{std::alloc::alloc(std::alloc::Layout::new::<Self>())}.cast::<Self>()).ok_or_else(||ValueError::literal(ValueRefusalKind::AllocationFailed,"native Pack body allocation refused"))?;let owner=Self{snapshot:None,lease:None,cursor:None,metadata:ManuallyDrop::new(None),metadata_close:ManuallyDrop::new(None),outputs:ManuallyDrop::new(None),outputs_close:ManuallyDrop::new(None),page:None,pending:ManuallyDrop::new(None),pending_close:ManuallyDrop::new(None),binding:None,source_identity,prefix:0,encoded:false,published:false,completed:false,closing:false,units:0,publication:RetainedJobPublication::new(),delivered:false,publish_progress:false,construction:Default::default(),target:None,unit:None,stash:ManuallyDrop::new(None),stash_close:ManuallyDrop::new(None)};let boxed:Box<dyn ArtifactReservedJob+Send>=unsafe{pointer.as_ptr().write(owner);Box::from_raw(pointer.as_ptr())};Ok((boxed,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:bytes,..Default::default()}))}).map(|_|false)}
  let owner=(&mut**body.as_mut().unwrap()as &mut dyn std::any::Any).downcast_mut::<Self>().ok_or_else(||invalid("native Pack factory requires its exact body"))?;
  if owner.snapshot.is_some(){return if request.is_none(){Ok(true)}else{Err(invalid("native Pack source cannot be overwritten").into())}}
  let bytes=size_of::<ArtifactMediaExportJobRequest<A>>();let grant=cx.retained_grant();if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(demand(bytes),grant){return Ok(false)}let source=request.take().ok_or_else(||invalid("native Pack source request is absent"))?;owner.snapshot=Some(source.snapshot);owner.lease=Some(source.snapshot_close);*owner.metadata=Some((source.tool_id,source.parent_document_id,source.port));*owner.outputs=Some((source.output_credit,Some(source.output_chunks),source.completion));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(false)
 }
 fn select_target(&mut self,cx:&mut StepContext<'_>,target:ConstructionTarget)->Result<bool,OriginalTurnFailure>{
  if self.target.is_some(){return Ok(self.target==Some(target))}
  let d=demand(size_of::<Option<ConstructionTarget>>());if cx.fuel_remaining()==0||cx.retained_grant().maximum_items==0||!plugin_grant_funds(d,cx.retained_grant()){return Ok(false)}
  self.target=Some(target);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)
 }
 fn finish_target(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let d=demand(size_of::<Option<ConstructionTarget>>());if cx.fuel_remaining()==0||cx.retained_grant().maximum_items==0||!plugin_grant_funds(d,cx.retained_grant()){return Ok(false)}
  self.target=None;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)
 }
 fn advance(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if self.binding.is_none(){self.binding=Some(OriginalSourceBinding::borrow(cx));}if !self.binding.unwrap().matches(cx)||self.source_identity!=(cx.operation(),cx.generation()){return Err(invalid("native Pack writer lost its original operation source").into())}
  if self.target.is_none()&&self.unit.is_some(){let d=demand(size_of::<Option<()>>()+size_of::<u64>()+size_of::<bool>());let grant=cx.retained_grant();if grant.maximum_items==0||!plugin_grant_funds(d,grant){return Ok(())}self.unit=None;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())}
  if self.target.is_none()&&(self.pending.is_some()||self.published){self.completed=self.outputs.as_ref().unwrap().2.complete_original(&mut self.pending,&mut self.published,cx)?;return Ok(())}
  if self.cursor.is_none()||self.target==Some(ConstructionTarget::Cursor){if self.target.is_none(){self.select_target(cx,ConstructionTarget::Cursor)?;return Ok(())}let prefix=store::os_store::semio_format::declared_envelope_prefix_len(store::os_store::serialization::ArtifactStoreSnapshot::native_pack_source(self.snapshot.as_deref().ok_or_else(||invalid("native Pack writer lost its original snapshot"))?).ok_or_else(||invalid("native Pack writer snapshot declares no Pack source"))?.envelope,store::os_store::semio_format::Component::Pack,1)?;let maximum=ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES.checked_sub(SNAPSHOT_PACK_SCHEMA.len()).and_then(|maximum|maximum.checked_sub(prefix)).ok_or_else(||invalid("native snapshot prefix exceeds output authority"))?;let bytes=size_of::<BorrowedPackDocumentCursor>();let ready=self.construction.built(cx,&mut self.cursor,construction(RetirementDemand{capacity_bytes:bytes,..demand(bytes)}),||Ok((Box::new(BorrowedPackDocumentCursor::with_maximum_file_len(maximum)),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:bytes,..Default::default()})))?;if ready{self.finish_target(cx)?;}return Ok(())}
  if self.target.is_none()&&self.page.as_ref().is_some_and(|page|page.len()==ArtifactOutputChunks::CHUNK_BYTES||(self.encoded&&!page.is_empty())){let outputs=self.outputs.as_ref().unwrap();outputs.1.as_ref().unwrap().push_original(&mut self.page,Some(&outputs.0),cx)?;return Ok(())}
  if self.target==Some(ConstructionTarget::Pending)||(self.target.is_none()&&self.encoded){
   if self.target.is_none(){self.select_target(cx,ConstructionTarget::Pending)?;return Ok(())}
   let schema=SNAPSHOT_PACK_SCHEMA;let mime=SNAPSHOT_PACK_MIME;let capacity=schema.len()+mime.len();let bytes=size_of::<ArtifactMediaExportResult>()+capacity;
   let outputs=&mut self.outputs;let ready=self.construction.built(cx,&mut self.pending,construction(RetirementDemand{capacity_bytes:capacity,..demand(bytes)}),||{let original=outputs.as_mut().unwrap();original.1.as_ref().ok_or_else(||invalid("native Pack completion lost original chunks"))?.seal().map_err(|_|invalid("native Pack output seal refused"))?;original.0.credit_original(schema.len())?;let chunks=original.1.take().unwrap();let result=ArtifactMediaExportResult{media_type:MediaType{class:MediaClass::Data,form:MediaForm::Document},schema:schema.into(),mime_type:mime.into(),chunks};Ok((Ok(result),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:capacity,..Default::default()}))})?;if ready{self.finish_target(cx)?;}return Ok(())
  }
  if self.page.is_none()||self.target==Some(ConstructionTarget::Page){if self.target.is_none(){self.select_target(cx,ConstructionTarget::Page)?;return Ok(())}let bytes=ArtifactOutputChunks::CHUNK_BYTES;let ready=self.construction.built(cx,&mut self.page,construction(RetirementDemand{capacity_bytes:bytes,..demand(size_of::<Vec<u8>>())}),||{let mut page=Vec::new();page.try_reserve_exact(bytes).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"native Pack output page allocation refused"))?;let capacity=page.capacity();Ok((page,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Vec<u8>>(),retained_capacity_bytes:capacity,..Default::default()}))})?;if ready{self.finish_target(cx)?;}return Ok(())}
  let envelope=store::os_store::serialization::ArtifactStoreSnapshot::native_pack_source(self.snapshot.as_deref().ok_or_else(||invalid("native Pack writer lost its original snapshot"))?).ok_or_else(||invalid("native Pack writer snapshot declares no Pack source"))?.envelope;
  if self.target.is_none(){if let Some(byte)=store::os_store::semio_format::declared_binary_prefix_byte(envelope,store::os_store::semio_format::Component::Pack,1,self.prefix)?{let d=demand(1+size_of::<usize>());if plugin_grant_funds(d,cx.retained_grant())&&cx.retained_grant().maximum_items>0{self.page.as_mut().unwrap().push(byte);self.prefix+=1;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);}return Ok(())}}
  let cursor=self.cursor.as_ref().unwrap();let d=match self.target{Some(ConstructionTarget::Unit(d))=>d,None=>RetirementDemand{copy_bytes:cursor.next_copy_byte_demand()?.checked_add(1).ok_or_else(||invalid("native Pack copy quote overflow"))?,capacity_bytes:cursor.next_capacity_byte_demand()?,depth:cursor.next_depth_demand()?+1,..Default::default()},_=>return Err(invalid("native Pack construction target changed").into())};if self.target.is_none(){self.select_target(cx,ConstructionTarget::Unit(d))?;return Ok(())}let grant=cx.retained_grant();
  if self.stash.is_none()&&self.unit.is_none(){
   if grant.maximum_items==0||grant.maximum_copy_bytes==0||grant.maximum_depth==0{return Ok(())}
   let page=self.page.as_mut().ok_or_else(||invalid("native Pack writer lost its original page"))?;let from=page.len();
   let room=(grant.maximum_copy_bytes+1).saturating_sub(d.copy_bytes).min(grant.maximum_copy_bytes/2).min(ArtifactOutputChunks::CHUNK_BYTES-from).max(1);
   let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(room),maximum_depth:grant.maximum_depth-1,..grant};page.resize(from+room,0);
   let snapshot=self.snapshot.as_deref().ok_or_else(||invalid("native Pack writer lost its original snapshot"))?;let cursor=self.cursor.as_mut().ok_or_else(||invalid("native Pack writer lost its original cursor"))?;
   let advanced=cx.with_original_effect(child,|_,effect|cursor.advance_batch(snapshot,<A::Snapshot as BorrowedDslRecord>::RECORD,&mut page[from..],effect,BATCH_EVENTS,||false));
   let written=match &advanced{Ok(Some((Ok(step),_)))=>step.written_bytes,Ok(Some((Err(failure),_)))=>failure.written_bytes,_=>0};page.truncate(from+written.min(room));
   let events=usize::try_from(cursor.last_turn_work()).unwrap_or(usize::MAX);
   match advanced?{
    Some((result,performed))=>{cx.consume_work(performed);*self.stash=Some(match result{Ok(step)=>(step.written_bytes,events,step.progress,step.complete,None),Err(failure)=>(failure.written_bytes,events,failure.reason.retained_progress(),false,Some(failure.reason))});},
    None=>return Ok(()),
   }
  }
  let d=match self.stash.as_ref(){Some((written,_,progress,_,_))=>RetirementDemand{copy_bytes:progress.copied_bytes.saturating_add(*written),capacity_bytes:progress.retained_capacity_bytes,release_bytes:progress.released_bytes,depth:d.depth},None=>d};
  let mut stashed=self.stash.take();
  let ready=self.construction.built(cx,&mut self.unit,construction(d),||{
   let(written,events,mut progress,complete,error)=stashed.take().ok_or_else(||invalid("native Pack writer lost its cursor step"))?;
   progress.copied_bytes+=written;let units=self.units;self.units=units.saturating_add(events as u64);self.publish_progress=units/65_536!=self.units/65_536;
   if let Some(error)=error{return Err(error.with_retained_progress(progress))}
   self.encoded=complete;Ok(((),progress))
  });
  if stashed.is_some(){*self.stash=stashed;}
  if ready?{self.finish_target(cx)?;}
  Ok(())
 }
 fn step_turn<'a>(&'a mut self,cx:&mut StepContext<'_>)->Result<Option<JobOutcomeBorrow<'a>>,OriginalTurnFailure>{
  if self.delivered{let _step=close_original_retained_effect_step(cx,self.publication.retirement_demands()?,|effect|self.publication.close_step(effect).result)?;if self.publication.terminal_is_empty(){self.delivered=false;self.publish_progress=false;}return Ok(None)}
  if self.closing||cx.is_cancelled(){return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into)}if self.completed{return JobOutcomeBorrow::admit_complete(cx,None,None).map_err(Into::into)}if cx.should_yield(){return Ok(None)}
  if self.publish_progress{let result=self.publication.advance_from_source(semio_framework_job_publication::JobPublicationKind::Checkpoint{applied_progress:self.units},b"{\"stage\":\"snapshot-pack\"}",cx)?;if result.is_some(){self.delivered=true;}return Ok(result)}
  cx.set_stage("snapshot-pack");while !cx.should_yield(){let fuel=cx.fuel_remaining();self.advance(cx)?;if self.completed||self.publish_progress||cx.fuel_remaining()==fuel{break}}Ok(None)
 }
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.construction.terminal_is_empty(){return self.construction.close_demand(body)}
  if self.target.is_some(){return Ok(demand(size_of::<Option<ConstructionTarget>>()))}
  if self.stash.is_some()||self.stash_close.is_some(){return plugin_typed_owner_demand(&self.stash,&self.stash_close,body)}
  if self.unit.is_some(){return Ok(demand(size_of::<Option<()>>()))}
  if !self.publication.terminal_is_empty(){return self.publication.retirement_demands()}
  if self.delivered{return Ok(demand(1))}
  if let Some(cursor)=self.cursor.as_ref(){if !cursor.terminal_is_empty(){return cursor.retirement_demands()}return Ok(RetirementDemand{release_bytes:size_of::<BorrowedPackDocumentCursor>(),..demand(size_of::<Option<Box<BorrowedPackDocumentCursor>>>())})}
  if let Some(page)=self.page.as_ref(){return Ok(RetirementDemand{release_bytes:page.capacity(),..demand(size_of::<Option<Vec<u8>>>())})}
  if self.pending.is_some()||self.pending_close.is_some(){return plugin_typed_owner_demand(&self.pending,&self.pending_close,body)}
  if self.outputs.is_some()||self.outputs_close.is_some(){return plugin_typed_owner_demand(&self.outputs,&self.outputs_close,body)}
  if self.snapshot.is_some(){return Ok(demand(size_of::<Arc<A::Snapshot>>()))}
  if let Some(lease)=self.lease.as_ref(){return Ok(if lease.terminal_is_empty(){demand(1)}else{lease.retirement_demands()})}
  if self.metadata.is_some()||self.metadata_close.is_some(){return plugin_typed_owner_demand(&self.metadata,&self.metadata_close,body)}self.construction.close_demand(body)
 }
 fn close_unit(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  let grant=effect.grant();let d=self.close_demand(grant.maximum_copy_bytes)?;if grant.maximum_items==0||!plugin_grant_funds(d,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}let item=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};
  if self.target.is_some(){if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.target=None;return Ok(RetainedCloneStep::Progress(item))}
  if self.stash.is_some()||self.stash_close.is_some(){return settle_close_poll(plugin_typed_owner_original(&mut self.stash,&mut self.stash_close,effect))}
  if self.unit.is_some(){if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.unit=None;return Ok(RetainedCloneStep::Progress(item))}
  if !self.publication.terminal_is_empty(){return self.publication.close_step(effect).result}if self.delivered{self.delivered=false;return Ok(RetainedCloneStep::Progress(item))}
  if let Some(cursor)=self.cursor.as_mut(){if !cursor.terminal_is_empty(){return cursor.close(effect).map(|step|RetainedCloneStep::Progress(step.progress)).map_err(|failure|failure.reason)}self.cursor.take();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{released_bytes:d.release_bytes,..item}))}
  if self.page.is_some(){self.page.take();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{released_bytes:d.release_bytes,..item}))}
  if self.pending.is_some()||self.pending_close.is_some(){return settle_close_poll(plugin_typed_owner_original(&mut self.pending,&mut self.pending_close,effect))}if self.outputs.is_some()||self.outputs_close.is_some(){return settle_close_poll(plugin_typed_owner_original(&mut self.outputs,&mut self.outputs_close,effect))}
  if let Some(snapshot)=self.snapshot.as_ref(){if !self.lease.as_ref().is_some_and(|lease|lease.can_release(snapshot)){return Err(invalid("native Pack writer lost its original snapshot close supplier"))}self.snapshot.take();return Ok(RetainedCloneStep::Progress(item))}
  if let Some(lease)=self.lease.as_mut(){if lease.terminal_is_empty(){self.lease.take();return Ok(RetainedCloneStep::Progress(item))}return lease.close_step(grant)}
  if self.metadata.is_some()||self.metadata_close.is_some(){return settle_close_poll(plugin_typed_owner_original(&mut self.metadata,&mut self.metadata_close,effect))}Ok(RetainedCloneStep::Complete(Default::default()))
 }
 fn custody_is_empty(&self)->bool{self.target.is_none()&&self.cursor.is_none()&&self.page.is_none()&&self.snapshot.is_none()&&self.lease.is_none()&&self.outputs.is_none()&&self.outputs_close.is_none()&&self.metadata.is_none()&&self.metadata_close.is_none()&&self.pending.is_none()&&self.pending_close.is_none()&&self.publication.terminal_is_empty()&&!self.delivered}
}
impl<A:ArtifactApp> InteractiveJob for NativeSnapshotPackExportJob<A> where A::Snapshot:BorrowedDslRecord+FieldProjectionSource{
 fn step<'a>(&'a mut self,cx:&mut StepContext<'_>,_return_claim:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{InteractiveJobStep::from_callback(self.step_turn(cx))}
 fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{match descriptor.kind(){JobOutcomeKind::Cancelled=>descriptor.cancelled(),JobOutcomeKind::Complete if self.completed=>descriptor.complete(None,None),JobOutcomeKind::Yield=>descriptor.yielded(),_=>self.publication.borrow_outcome(descriptor)}}
 fn begin_close(&mut self){self.closing=true;}
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.copy_bytes)}
 fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_demand(body)?.capacity_bytes)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.release_bytes)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.depth)}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  self.closing=true;
  if let Some(progress)=self.construction.close_step(cx)?{return Ok(if self.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress}}else{InteractiveJobCloseStep::Pending{progress}})}
  let d=self.close_demand(cx.retained_grant().maximum_copy_bytes)?;let step=close_original_retained_effect_step(cx,d,|effect|self.close_unit(effect))?;Ok(if self.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress:step.progress()}}else{step})
 }
 fn terminal_is_empty(&self)->bool{self.target.is_none()&&self.cursor.is_none()&&self.page.is_none()&&self.snapshot.is_none()&&self.lease.is_none()&&self.outputs.is_none()&&self.outputs_close.is_none()&&self.metadata.is_none()&&self.metadata_close.is_none()&&self.pending.is_none()&&self.pending_close.is_none()&&self.publication.terminal_is_empty()&&!self.delivered&&self.construction.terminal_is_empty()&&self.unit.is_none()&&self.stash.is_none()&&self.stash_close.is_none()}
}
impl<A:ArtifactApp> ArtifactReservedJob for NativeSnapshotPackExportJob<A> where A::Snapshot:BorrowedDslRecord+FieldProjectionSource{}
impl<A:ArtifactApp> Drop for NativeSnapshotPackExportJob<A> where A::Snapshot:BorrowedDslRecord+FieldProjectionSource{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"native Pack export requires original paid close");}}
pub struct NativeSnapshotPackExportFactory<A:ArtifactApp> where A::Snapshot:BorrowedDslRecord+FieldProjectionSource{keys:[ToolFactoryKey;1],owner:std::marker::PhantomData<fn()->A>}
impl<A:ArtifactApp> NativeSnapshotPackExportFactory<A> where A::Snapshot:BorrowedDslRecord+FieldProjectionSource{pub fn new(controller:&str)->Self{Self{keys:[ToolFactoryKey::new(controller,SNAPSHOT_PACK_TOOL)],owner:std::marker::PhantomData}}}
impl<A:ArtifactApp> ToolJobFactory for NativeSnapshotPackExportFactory<A> where A::Snapshot:BorrowedDslRecord+FieldProjectionSource{type Payload=ArtifactReservedToolJob;type Job=ArtifactReservedToolJob;fn keys(&self)->&[ToolFactoryKey]{&self.keys}fn payload_schema_id(&self)->&str{SNAPSHOT_PACK_SCHEMA}fn classification(&self)->InteractiveJobClassification{InteractiveJobClassification::Migrated}fn execution_contract(&self)->ToolExecutionContract{SNAPSHOT_PACK_CONTRACT}fn admission_demands(&self,_operation:&semio_framework_job::Operation,_payload:&Self::Payload,input:Option<&semio_framework::action_bus::RetainedToolWireInput>,checkpoint:Option<&semio_framework::action_bus::RetainedToolWireInput>)->Result<semio_framework::action_bus::ToolJobAdmissionDemand,ValueError>{if input.is_some()||checkpoint.is_some(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original snapshot Pack export does not accept wire or checkpoint replacement"))}Ok(semio_framework::action_bus::ToolJobAdmissionDemand::reused_job())}
 fn admit_job(&mut self,context:&mut StepContext<'_>,admission:&mut semio_framework_job::OriginalConstructionAdmission,operation:&semio_framework_job::Operation,payload:&mut Option<Box<Self::Payload>>,input:&mut Option<semio_framework::action_bus::RetainedToolWireInput>,checkpoint:&mut Option<semio_framework::action_bus::RetainedToolWireInput>,output:&mut Option<Box<Self::Job>>)->Result<semio_framework_job::OriginalConstructionStatus,OriginalTurnFailure>{let demand=self.admission_demands(operation,payload.as_deref().ok_or_else(||invalid("original snapshot Pack export payload is absent"))?,input.as_ref(),checkpoint.as_ref())?;semio_framework::action_bus::admit_original_tool_job_controlled(context,admission,operation,payload,input,checkpoint,output,demand,|_,payload,_,_|{payload.as_mut().expect("retained original job").bind_operation(*operation)?;let job=payload.take().expect("admitted same original job");Ok((job,RetainedCloneProgress{copied_items:1,..Default::default()}))})}}
impl<A:ArtifactApp> ArtifactOwnedToolJobFactory for NativeSnapshotPackExportFactory<A> where A::Snapshot:BorrowedDslRecord+FieldProjectionSource{type Owner=A;const TOOL_IDS:&'static[&'static str]=&[SNAPSHOT_PACK_TOOL];const DOCUMENT_SCHEMA:&'static str=A::DOCUMENT_SCHEMA;const PUBLICATION_CONTRACTS:&'static[ArtifactToolPublicationContract]=&[ArtifactToolPublicationContract{tool_id:SNAPSHOT_PACK_TOOL,lanes:&[ArtifactToolPublicationLane::HostOnly]}];}
