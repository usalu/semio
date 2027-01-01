use semio_framework_value::RetirementDemand;
use semio_framework_value::{ValueError,RetainedAllocationEffect,RetainedWorkPoll,OriginalRetirementPoll};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::retained_clone::RetainedCloneStep;
use crate::ArtifactApp;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactSnapshotCloseLease;
use semio_plugin_decl_media::ArtifactMediaExportCompletion;
use semio_plugin_decl_media::ArtifactMediaExportCredit;
use semio_plugin_decl_media::ArtifactOutputChunks;
use semio_plugin_interaction::retirement;

#[path="📖️read/🦀️.rs"]mod original_read;
pub use original_read::{media_original_read_capture_demand,media_original_read_matches};
pub use semio_plugin_window_config::{WindowConfigAuthorityIdentity, WindowConfigBorrow, WindowConfigSnapshot};

/// 🎞️ Exact live-instance and operation authority for one resumable media export.
pub struct ArtifactMediaExportJobRequest<A: ArtifactApp> {
    pub source_identity:(semio_framework_job::OperationId,semio_framework_job::Generation),
    pub retained:RetainedCloneGrant,
    pub operation: semio_framework_job::Operation,
    pub tool_id: String,
    pub parent_document_id: String,
    pub canonical_base_revision: [u8; 32],
    pub snapshot: std::sync::Arc<A::Snapshot>,
    pub snapshot_close: ArtifactSnapshotCloseLease<A::Snapshot>,
    pub snapshot_read: store::os_store::snapshot_read::SnapshotRead<A::Snapshot>,
    pub children: semio_plugin_decl_views::ChildContentView,
    pub operation_context: semio_plugin_decl_views::AppOperationContext,
    pub window_config: Option<semio_plugin_window_config::WindowConfigSnapshot>,
    /// 📦️ Pack bytes owned by this request after the initiating actor receipt retired.
    pub linked_input_pack: Option<Vec<u8>>,
    pub port: String,
    pub variant: u32,
    pub output_credit: ArtifactMediaExportCredit,
    pub output_chunks: ArtifactOutputChunks,
    pub completion: ArtifactMediaExportCompletion,
}

/// 📤️ The retained owners a media producer uses directly after request admission.
pub struct ArtifactMediaExportProducerParts<S: Send + Sync + 'static> {
    pub source_identity: (semio_framework_job::OperationId, semio_framework_job::Generation),
    pub operation: semio_framework_job::Operation,
    pub snapshot: std::sync::Arc<S>,
    pub snapshot_close: ArtifactSnapshotCloseLease<S>,
    pub output_credit: ArtifactMediaExportCredit,
    pub output_chunks: ArtifactOutputChunks,
    pub completion: ArtifactMediaExportCompletion,
}

impl<A: ArtifactApp> ArtifactMediaExportJobRequest<A> {
    /// 🔀️ Transfers media owners and retains every other request field for paid retirement.
    pub fn into_producer_parts(self) -> (ArtifactMediaExportProducerParts<A::Snapshot>, ArtifactMediaExportRequestRetirement<A>) {
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        use std::mem::ManuallyDrop;
        let parts = ArtifactMediaExportProducerParts {
            source_identity: self.source_identity, operation: self.operation, snapshot: self.snapshot,
            snapshot_close: self.snapshot_close, output_credit: self.output_credit,
            output_chunks: self.output_chunks, completion: self.completion,
        };
        let retiring = ArtifactMediaExportRequestRetirement {
            original: ManuallyDrop::new(Some(ControlledRetirement::retain((self.snapshot_read, self.children, (self.operation_context, self.window_config, self.linked_input_pack))))),
            snapshot: ManuallyDrop::new(None), lease: ManuallyDrop::new(None),
            outputs: ManuallyDrop::new(None), outputs_close: ManuallyDrop::new(None),
            metadata: ManuallyDrop::new(Some((self.tool_id, self.parent_document_id, self.port))),
            metadata_close: ManuallyDrop::new(None),
        };
        (parts, retiring)
    }
}

pub struct ArtifactMediaExportRequestRetirement<A:ArtifactApp>{
 original:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<(store::os_store::snapshot_read::SnapshotRead<A::Snapshot>,semio_plugin_decl_views::ChildContentView,(semio_plugin_decl_views::AppOperationContext,Option<semio_plugin_window_config::WindowConfigSnapshot>,Option<Vec<u8>>))>>>,
 snapshot:std::mem::ManuallyDrop<Option<std::sync::Arc<A::Snapshot>>>,lease:std::mem::ManuallyDrop<Option<ArtifactSnapshotCloseLease<A::Snapshot>>>,
 outputs:std::mem::ManuallyDrop<Option<(ArtifactMediaExportCredit,ArtifactOutputChunks,ArtifactMediaExportCompletion)>>,outputs_close:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<(ArtifactMediaExportCredit,ArtifactOutputChunks,ArtifactMediaExportCompletion)>>>,
 metadata:std::mem::ManuallyDrop<Option<(String,String,String)>>,metadata_close:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<(String,String,String)>>>,
}

impl<A:ArtifactApp> ArtifactMediaExportRequestRetirement<A>{
 pub fn new(source:ArtifactMediaExportJobRequest<A>)->Self{
  let (parts, mut retiring) = source.into_producer_parts();
  *retiring.snapshot = Some(parts.snapshot);
  *retiring.lease = Some(parts.snapshot_close);
  *retiring.outputs = Some((parts.output_credit, parts.output_chunks, parts.completion));
  retiring
 }
 pub fn terminal_is_empty(&self)->bool{self.original.is_none()&&self.snapshot.is_none()&&self.lease.is_none()&&self.outputs.is_none()&&self.outputs_close.is_none()&&self.metadata.is_none()&&self.metadata_close.is_none()}
 pub fn retirement_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
  let one=semio_framework_value::RetirementDemand{depth:1,..Default::default()};if let Some(original)=self.original.as_ref(){return if original.terminal_is_empty(){Ok(one)}else{original.next_demand(body)}}if self.snapshot.is_some(){return Ok(semio_framework_value::RetirementDemand{copy_bytes:size_of::<std::sync::Arc<A::Snapshot>>(),..one})}if let Some(lease)=self.lease.as_ref(){return Ok(if lease.terminal_is_empty(){one}else{lease.retirement_demands()})}
  if self.outputs.is_some()||self.outputs_close.is_some(){return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.outputs,&self.outputs_close,body)}if self.metadata.is_some()||self.metadata_close.is_some(){return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.metadata,&self.metadata_close,body)}Ok(one)
 }
 pub fn close_work_demand(&self,body:usize)->Result<u64,semio_framework_value::ValueError>{
  if let Some(original)=self.original.as_ref(){return if original.terminal_is_empty(){Ok(1)}else{original.next_computational_work(body)}}
  if self.snapshot.is_some()||self.lease.is_some(){return Ok(1)}
  if self.outputs.is_some()||self.outputs_close.is_some(){return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_work_demand(&self.outputs,&self.outputs_close,body)}
  if self.metadata.is_some()||self.metadata_close.is_some(){return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_work_demand(&self.metadata,&self.metadata_close,body)}Ok(0)
 }
 pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  let grant=effect.grant();let body=grant.maximum_copy_bytes;
  let demand=match self.retirement_demands(body){Ok(demand)=>demand,Err(error)=>return settle(effect,Err(error.into()))};
  if grant.maximum_items==0||!semio_plugin_ownership::bounded_ownership::plugin_grant_funds(demand,grant){return settle(effect,Ok(RetainedCloneStep::Progress(Default::default())))}
  let item=RetainedCloneProgress{copied_items:1,..Default::default()};
  if let Some(original)=self.original.as_mut(){
   if !original.terminal_is_empty(){return original.step(body,effect)}
   if let Err(error)=semio_plugin_ownership::bounded_ownership::plugin_pay_unit(effect){return settle(effect,Err(error.into()))}
   self.original.take();return settle(effect,Ok(RetainedCloneStep::Progress(item)))
  }
  if let Some(snapshot)=self.snapshot.as_ref(){
   if !self.lease.as_ref().is_some_and(|lease|lease.can_release(snapshot)){return settle(effect,Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"retained media request lost its paired original snapshot supplier").into()))}
   if let Err(error)=semio_plugin_ownership::bounded_ownership::plugin_pay_unit(effect){return settle(effect,Err(error.into()))}
   self.snapshot.take();return settle(effect,Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_bytes:demand.copy_bytes,..item})))
  }
  if let Some(lease)=self.lease.as_mut(){
   if let Err(error)=semio_plugin_ownership::bounded_ownership::plugin_pay_unit(effect){return settle(effect,Err(error.into()))}
   if lease.terminal_is_empty(){self.lease.take();return settle(effect,Ok(RetainedCloneStep::Progress(item)))}
   let step=lease.close_step(grant);return settle(effect,step.map_err(Into::into))
  }
  if self.outputs.is_some()||self.outputs_close.is_some(){return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.outputs,&mut self.outputs_close,effect)}
  if self.metadata.is_some()||self.metadata_close.is_some(){return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.metadata,&mut self.metadata_close,effect)}
  settle(effect,Ok(RetainedCloneStep::Complete(Default::default())))
 }
}
fn settle(effect:&mut RetainedAllocationEffect<'_>,result:Result<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>)->OriginalRetirementPoll{RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result,work:effect.performed_work()})}

impl<A:ArtifactApp> Drop for ArtifactMediaExportRequestRetirement<A>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"retained media request requires its original paid close")}}

/// 🏛️ One caller-resident construction frame, its retained failure and that failure's retirement: the single birth protocol of every media-export job and its preparation.
#[derive(Default)]
pub struct MediaConstruction{admission:semio_framework_job::OriginalConstructionAdmission,failure:std::mem::ManuallyDrop<Option<semio_framework_job::OriginalConstructionFailure>>,failure_close:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_job::OriginalConstructionFailure>>>}
impl MediaConstruction{
 pub fn terminal_is_empty(&self)->bool{self.admission.terminal_is_empty()&&self.failure.is_none()&&self.failure_close.is_none()}
 pub fn settling(&self)->bool{!self.admission.terminal_is_empty()}
 /// 🏗️ Runs one construction over the frame and reports its raw status; the caller settles it.
 pub fn admit<O>(&mut self,cx:&mut semio_framework_job::StepContext<'_>,output:&mut Option<O>,demand:semio_framework_job::OriginalConstructionDemand,construct:impl FnOnce()->Result<(O,RetainedCloneProgress),ValueError>)->Result<semio_framework_job::OriginalConstructionStatus,semio_framework_job::OriginalTurnFailure>{
  semio_framework_job::admit_original_construction_resumable_step(cx,output,&mut self.admission,demand,1,|_,reported|{let result=construct();if let Ok((_,progress))=&result{if progress.retained_capacity_bytes!=0&&reported.is_none(){*reported=Some(progress.retained_capacity_bytes)}}semio_framework_value::RetainedWorkOutcome{result,work:1}})
 }
 /// 🏗️ Births one candidate into its empty slot; `true` once settled, a refusal keeps its complete causes in the frame.
 pub fn built<O>(&mut self,cx:&mut semio_framework_job::StepContext<'_>,output:&mut Option<O>,demand:semio_framework_job::OriginalConstructionDemand,construct:impl FnOnce()->Result<(O,RetainedCloneProgress),ValueError>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if let Some(failure)=self.failure.as_ref(){return Err(failure.refusal().into())}
  if output.is_some()&&!self.admission.settling()&&self.admission.pending_recovery().is_none()&&!self.admission.is_failed(){
   return self.admission.close_step(cx)
  }
  match self.admit(cx,output,demand,construct)?{
   semio_framework_job::OriginalConstructionStatus::Ready=>self.admission.close_step(cx),
   semio_framework_job::OriginalConstructionStatus::Pending=>Ok(false),
   semio_framework_job::OriginalConstructionStatus::Failed=>{
    if !self.admission.take_failure_into_step(&mut self.failure,cx)?{return Ok(false)}
    Err(self.failure.as_ref().ok_or_else(||ValueError::invariant("media construction lost its transferred failure"))?.refusal().into())
   }
  }
 }
 /// 🧾️ Settles a ready frame left over after its candidate was already published.
 pub fn settle(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{if self.admission.terminal_is_empty(){Ok(true)}else{self.admission.reset_step(cx)}}
 /// 📏️ Quotes the next close move of the frame, its failure or that failure's retirement.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.failure.is_some()||self.failure_close.is_some(){return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.failure,&self.failure_close,body)}
  let close=self.admission.interrupted_retirement_demand();if !self.admission.failure_untaken(){return Ok(close)}
  let take=self.admission.take_failure_demand().physical();
  Ok(RetirementDemand{copy_bytes:take.copy_bytes.max(close.copy_bytes),capacity_bytes:take.capacity_bytes.max(close.capacity_bytes),release_bytes:take.release_bytes.max(close.release_bytes),depth:take.depth.max(close.depth)})
 }
 /// ♻️ Takes the failure, retires it, then retires the frame, one funded move per call; `None` once terminal.
 pub fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<RetainedCloneProgress>,semio_framework_job::OriginalTurnFailure>{
  if self.terminal_is_empty(){return Ok(None)}
  if self.failure.is_none()&&self.failure_close.is_none(){
   let before=cx.retained_progress();
   if !(self.admission.failure_untaken()&&self.admission.take_failure_into_step(&mut self.failure,cx)?){self.admission.retire_interrupted_step(cx)?;}
   let after=cx.retained_progress();
   return Ok(Some(RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes}))
  }
  let demand=self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
  let step=semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|store::os_store::snapshot_read::settle_close_poll(semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.failure,&mut self.failure_close,effect)))?;
  Ok(Some(step.progress()))
 }
}
impl Drop for MediaConstruction{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"media export construction requires its original paid close")}}
