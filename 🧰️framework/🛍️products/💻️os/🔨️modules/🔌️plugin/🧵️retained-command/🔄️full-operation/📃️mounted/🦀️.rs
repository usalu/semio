//! 📃️ Mounted result custody preserves an accepted plan, framing owner and every refusal until paid handoff or close.
use super::*;
#[path="🖼️ui/🦀️.rs"]
mod ui_copy;
pub use ui_copy::MountedUiCopy;
use super::pending_result_page::{PendingPublicationPage,PublicationPagePlan,PublicationPageIntent,PublicationPageSource,PublicationRawReason,PublicationPageWriteFailure};
use semio_framework_value::RetainedWorkOutcome;
/// 🧾️ Selects only a final result without a committed group for the subscribed fallback.
fn needs_unavailable_witness(requested:bool,abandoned:bool,group:bool,committed:bool,owner:bool,terminal:bool,aborted:bool)->bool{requested&&!abandoned&&(!group||aborted)&&!committed&&!owner&&terminal}
/// 🪪️ An authenticated ACK request held until the original operation Source consumes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MountedWitnessAckRequest { pub token: TypedOperationResultToken, pub birth: u64, pub request_id: u64, pub release_requested: bool }
/// 🪪️ A selection ACK stays with the exact original operation until its recipient releases it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MountedSelectionAckRequest { pub token:TypedOperationResultToken, pub birth:u64, pub origin:semio_framework::kernel::MountedUiActionOrigin, pub request_id:u64, pub settled:bool, pub release_requested:bool }
/// 🧷️ Page framing may pause without replaying its accepted Store or outbox action.
pub struct MountedPagePublication{
 pub ui_copy:MountedUiCopy,pub interaction_close:Option<ControlledRetirement<Vec<semio_plugin_decl_emission::InteractionWrite>>>,pub ephemeral_close:Option<ControlledRetirement<Vec<semio_plugin_decl_emission::EphemeralWrite>>>,
 pub plan:Option<PublicationPagePlan>,pub deferred_terminal:Option<PublicationPagePlan>,pub unavailable_witness:Option<TypedOperationResultToken>,pub owner:Option<PendingPublicationPage>,pub effect_handed_off:bool,pub witness_requested:bool,pub witness_abandoned:bool,pub witness_abandon_requested:bool,pub witness_abandon_receipt_pending:bool,
 pub witness_ack_request:Option<MountedWitnessAckRequest>,pub child_receipt_acknowledged:bool,pub child_wake_acknowledged:bool,
 pub selection_requested:bool,pub selection_scheduled:bool,pub selection_ack_request:Option<MountedSelectionAckRequest>,
 failure:Option<PublicationPageWriteFailure>,failure_close:Option<ControlledRetirement<PublicationPageWriteFailure>>,
}
impl MountedPagePublication{
 pub const fn with_commit_witness(commit_witness:bool)->Self{Self::with_receipts(commit_witness,false)}
 pub const fn with_receipts(commit_witness:bool,window_selection:bool)->Self{Self{interaction_close:None,ephemeral_close:None,ui_copy:MountedUiCopy::new(),plan:None,deferred_terminal:None,unavailable_witness:None,owner:None,effect_handed_off:false,witness_requested:commit_witness,witness_abandoned:false,witness_abandon_requested:false,witness_abandon_receipt_pending:false,witness_ack_request:None,child_receipt_acknowledged:false,child_wake_acknowledged:false,selection_requested:window_selection,selection_scheduled:false,selection_ack_request:None,failure:None,failure_close:None}}
 pub const fn new()->Self{Self::with_commit_witness(false)}
 /// 🩺️ Every custody the page ladder owns, folded into one comparable word that changes whenever one ladder step moves anything (see [`PendingPublicationPage::phase_witness`]).
 pub fn phase_witness(&self)->u64{u64::from(self.interaction_close.is_some())|u64::from(self.ephemeral_close.is_some())<<7|u64::from(self.plan.is_some())<<1|u64::from(self.failure.is_some())<<2|u64::from(self.failure_close.is_some())<<3|u64::from(!self.ui_copy.terminal_is_empty())<<4|u64::from(self.unavailable_witness.is_some())<<5|self.owner.as_ref().map_or(0,|owner|owner.phase_witness().rotate_left(6)|1<<63)}
 /// 🛑️ Identifies only an unfinished witness page, preserving other retained publication owners.
 pub fn witness_framing_pending(&self)->bool{let intent=self.plan.or_else(||self.owner.as_ref().and_then(|owner|owner.plan()));intent.is_some_and(|plan|matches!(plan.intent,PublicationPageIntent::WitnessFragment{..}|PublicationPageIntent::WitnessTerminal{..}))}
 /// 📏️ Quotes the exact abandoned witness framing frontier.
 pub fn abandoned_witness_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.witness_framing_pending(){return Ok(Default::default())}if let Some(owner)=self.owner.as_ref(){let extra=size_of::<Option<PendingPublicationPage>>();let mut demand=owner.close_demands(body.saturating_sub(extra))?;demand.copy_bytes+=extra;return Ok(demand)}Ok(RetirementDemand{copy_bytes:size_of::<Option<PublicationPagePlan>>(),depth:1,..Default::default()})}
 /// ♻️ Closes only the abandoned witness framing owner, never the deferred normal terminal.
 pub fn close_abandoned_witness(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
  use semio_framework_value::RetirementPollExit as Exit;
  let result=(||->Result<RetainedCloneStep,Exit>{let grant=effect.grant();let demand=self.abandoned_witness_demands(grant.maximum_copy_bytes)?;if !self.witness_framing_pending(){return Ok(RetainedCloneStep::Complete(Default::default()))}if !plugin_grant_funds(demand,grant)||grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()))}if let Some(owner)=self.owner.as_mut(){let extra=size_of::<Option<PendingPublicationPage>>();let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(extra),..grant};let mut progress=owner.close_step(&mut effect.nested(child)).result?.progress();if owner.terminal_is_empty(){self.owner=None;progress.copied_bytes+=extra;}return Ok(RetainedCloneStep::Progress(progress))}self.plan=None;Exit::pay(effect,1)?;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();Exit::settle(effect,result)
 }
 pub fn terminal_is_empty(&self)->bool{self.interaction_close.is_none()&&self.ephemeral_close.is_none()&&self.ui_copy.terminal_is_empty()&&self.plan.is_none()&&self.deferred_terminal.is_none()&&self.unavailable_witness.is_none()&&!self.witness_abandon_requested&&self.witness_ack_request.is_none()&&self.selection_ack_request.is_none()&&self.owner.is_none()&&self.failure.is_none()&&self.failure_close.is_none()}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if let Some(owner)=self.interaction_close.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of_val(&self.interaction_close),depth:1,..Default::default()})}else{owner.next_demand(body)}}
  if let Some(owner)=self.ephemeral_close.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of_val(&self.ephemeral_close),depth:1,..Default::default()})}else{owner.next_demand(body)}}
  if !self.ui_copy.terminal_is_empty(){return self.ui_copy.close_demands(body)}
  if let Some(owner)=self.failure_close.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<PublicationPageWriteFailure>>>(),depth:1,..Default::default()})}else{owner.next_demand(body)}}
  if self.failure.is_some(){return Ok(RetirementDemand{copy_bytes:2*size_of::<Option<PublicationPageWriteFailure>>()+size_of::<Option<ControlledRetirement<PublicationPageWriteFailure>>>(),depth:1,..Default::default()})}
  if let Some(owner)=self.owner.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<PendingPublicationPage>>(),depth:1,..Default::default()})}else{owner.close_demands(body)}}
  let copy_bytes=if self.plan.is_some()||self.deferred_terminal.is_some(){size_of::<Option<PublicationPagePlan>>()}else if self.unavailable_witness.is_some(){size_of::<Option<TypedOperationResultToken>>()}else if self.witness_abandon_requested{size_of::<bool>()}else if self.selection_ack_request.is_some(){size_of::<Option<MountedSelectionAckRequest>>()}else{0};Ok(RetirementDemand{copy_bytes,depth:1,..Default::default()})
 }
 pub fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
  use semio_framework_value::RetirementPollExit as Exit;
  let result=(||->Result<RetainedCloneStep,Exit>{
   let grant=effect.grant();let body=grant.maximum_copy_bytes;
   if let Some(owner)=self.interaction_close.as_mut(){if !owner.terminal_is_empty(){return Exit::resume(owner.step(body,effect))}let copy=size_of_val(&self.interaction_close);if !plugin_grant_funds(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()},grant)||grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()))}self.interaction_close=None;Exit::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))}
   if let Some(owner)=self.ephemeral_close.as_mut(){if !owner.terminal_is_empty(){return Exit::resume(owner.step(body,effect))}let copy=size_of_val(&self.ephemeral_close);if !plugin_grant_funds(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()},grant)||grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()))}self.ephemeral_close=None;Exit::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))}
   if !self.ui_copy.terminal_is_empty(){return Ok(self.ui_copy.close_step(effect).result?)}
   let d=self.close_demands(body)?;
   if !plugin_grant_funds(d,grant)||grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
   if let Some(owner)=self.failure_close.as_mut(){if !owner.terminal_is_empty(){return Exit::resume(owner.step(body,effect))}self.failure_close=None;}
   else if self.failure.is_some(){self.failure_close=Some(ControlledRetirement::retain(self.failure.take().unwrap()));}
   else if let Some(owner)=self.owner.as_mut(){if !owner.terminal_is_empty(){return Ok(owner.close_step(effect).result?)}self.owner=None;}
   else if self.plan.is_some(){self.plan=None;}
   else if self.deferred_terminal.is_some(){self.deferred_terminal=None;}
   else if self.unavailable_witness.is_some(){self.unavailable_witness=None;}
   else if self.witness_abandon_requested{self.witness_abandon_requested=false;}
   else if self.selection_ack_request.is_some(){self.selection_ack_request=None;}
   else if self.witness_ack_request.is_some(){return Ok(RetainedCloneStep::Progress(Default::default()))}
   else{return Ok(RetainedCloneStep::Complete(Default::default()))}
   Exit::pay(effect,1)?;
   Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
  })();
  Exit::settle(effect,result)
 }
}
impl<A:ArtifactApp> MountedTypedCommandFullOperation<A>{
 /// 📥️ Holds only an ACK for this mounted origin, operation birth and represented page.
 pub fn enqueue_selection_ack_request(&mut self,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
  if let Some(request)=self.page_publication.selection_ack_request{return Ok((request.token==token&&request.birth==birth&&request.origin==origin&&request.request_id==request_id).then_some(true))}
  if request_id==0||self.result_sequence==u32::MAX||self.admission_generation!=birth||self.mounted_origin!=Some(origin)||token.receiver!=self.meta.instance_id||token.operation!=self.operation.operation.0||self.stage!=MountedTypedCommandFullOperationStage::AwaitingAck||!self.page_publication.selection_requested||!self.page_publication.selection_scheduled||self.mounted_window_committed_read().is_none()||!self.result_page.as_ref().is_some_and(|page|page.token==token&&page.lane==TypedOperationResultLane::WindowSelection){return Ok(None)}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<MountedSelectionAckRequest>>(),depth:1,..Default::default()};let mut admitted=false;cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{self.page_publication.selection_ack_request=Some(MountedSelectionAckRequest{token,birth,origin,request_id,settled:false,release_requested:false});admitted=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;Ok(Some(admitted))
 }
 /// 🪜️ Applies the queued ACK only on this operation source, then retains its exact receipt.
 pub fn pump_selection_ack_request(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  let Some(request)=self.page_publication.selection_ack_request else{return Ok(false)};
  if !self.source_identity.matches(cx){return Ok(false)}
  if request.release_requested{let demand=RetirementDemand{copy_bytes:size_of::<Option<MountedSelectionAckRequest>>(),depth:1,..Default::default()};let mut done=false;cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{self.page_publication.selection_ack_request=None;done=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;return Ok(done)}
  if request.settled{return Ok(false)}
  if self.admission_generation!=request.birth||self.mounted_origin!=Some(request.origin)||!self.result_page.as_ref().is_some_and(|page|page.token==request.token&&page.lane==TypedOperationResultLane::WindowSelection){return Err(ValueError::invariant("selection ACK lost its exact original page").into())}
  let demand=RetirementDemand{copy_bytes:size_of::<u32>()+size_of::<MountedTypedCommandFullOperationStage>()+size_of::<bool>(),depth:1,..Default::default()};let mut applied=false;cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{let result=self.acknowledge_result_page_inner(request.token).map_err(|_|ValueError::invariant("selection ACK could not settle its page")).and_then(|accepted|if accepted{self.page_publication.selection_ack_request.as_mut().unwrap().settled=true;applied=true;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}else{Err(ValueError::invariant("selection ACK was refused"))});RetainedWorkOutcome{work:1,result}})?;Ok(())})?;Ok(applied)
 }
 pub fn selection_ack_needs_admission(&self)->bool{self.page_publication.selection_ack_request.is_some_and(|request|!request.settled||request.release_requested)}
 pub fn selection_ack_waits_for_release(&self)->bool{self.result_page.is_none()&&self.page_publication.selection_ack_request.is_some_and(|request|request.settled&&!request.release_requested)}
 /// 🔎️ Observes only the exact settled receipt after its original page has retired.
 pub fn selection_ack_receipt_settled(&self,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64)->Option<bool>{let request=self.page_publication.selection_ack_request?;if request.token!=token||request.birth!=birth||request.origin!=origin||request.request_id!=request_id{return None}Some(request.settled&&self.result_page.is_none())}
 /// ✅️ The receiver may release only the exact settled ACK after its original page retires.
 pub fn release_selection_ack(&mut self,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if self.result_page.is_some(){return Ok(false)}let Some(request)=self.page_publication.selection_ack_request.as_mut() else{return Ok(false)};
  if request.token!=token||request.birth!=birth||request.origin!=origin||request.request_id!=request_id||!request.settled{return Ok(false)}if request.release_requested{return Ok(true)}let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};let mut admitted=false;cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{request.release_requested=true;admitted=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;Ok(admitted)
 }
 /// 📥️ Holds one exact authenticated request for the original operation Source.
 pub fn enqueue_witness_ack_request(&mut self,token:TypedOperationResultToken,birth:u64,request_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
  let request=MountedWitnessAckRequest{token,birth,request_id,release_requested:false};
  if let Some(existing)=self.page_publication.witness_ack_request{return Ok((existing.token==token&&existing.birth==birth&&existing.request_id==request_id).then_some(true))}
  if request_id==0||self.result_sequence==u32::MAX||self.admission_generation!=birth||self.stage!=MountedTypedCommandFullOperationStage::AwaitingAck||!self.result_page.as_ref().is_some_and(|page|page.token==token&&page.lane==TypedOperationResultLane::CommitWitness)||self.committed_witness.as_ref().and_then(|owner|owner.committed_preflight()).is_none(){return Ok(None)}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<MountedWitnessAckRequest>>(),depth:1,..Default::default()};let mut admitted=false;
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{self.page_publication.witness_ack_request=Some(request);admitted=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;Ok(Some(admitted))
 }
 /// 🪜️ Applies one held request on the original operation Source and keeps it until release.
 pub fn pump_witness_ack_request(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  let Some(request)=self.page_publication.witness_ack_request else{return Ok(false)};
  if self.page_publication.witness_abandoned{let demand=RetirementDemand{copy_bytes:size_of::<Option<MountedWitnessAckRequest>>(),depth:1,..Default::default()};cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{self.page_publication.witness_ack_request=None;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;return Ok(true)}
  if request.release_requested{return self.retire_witness_ack_receipt(request.token,request.birth,request.request_id,cx).map(|_|true)}
  if self.witness_ack_receipt_settled(request.token,request.birth,request.request_id).is_some(){return Ok(false)}
  self.request_witness_ack_receipt(request.token,request.birth,request.request_id,cx)?;Ok(true)
 }
 /// ⏳️ A settled receipt parks its operation until the exact receiver releases it.
 pub fn witness_ack_waits_for_release(&self)->bool{!self.page_publication.witness_abandoned&&self.page_publication.witness_ack_request.is_some_and(|request|!request.release_requested&&self.witness_ack_receipt_settled(request.token,request.birth,request.request_id)==Some(true))}
 /// 📥️ A held request wakes an operation still awaiting its exact page ACK.
 pub fn witness_ack_needs_admission(&self)->bool{self.page_publication.witness_ack_request.is_some_and(|request|self.page_publication.witness_abandoned||request.release_requested||self.witness_ack_receipt_settled(request.token,request.birth,request.request_id).is_none())}
 pub fn page_publication_pending(&self)->bool{self.page_publication.interaction_close.is_some()||self.page_publication.ephemeral_close.is_some()||self.page_publication.plan.is_some()||self.page_publication.owner.is_some()||self.page_publication.failure.is_some()||self.page_publication.failure_close.is_some()}
 /// 🪪️ A denied scalar acceptance leaves its immutable producer untouched.
 pub fn reserve_result_intent(&mut self,intent:PublicationPageIntent,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if self.page_publication_pending()||self.result_page.is_some(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"mounted result intent requires empty custody").into())}
  let d=RetirementDemand{copy_bytes:size_of::<Option<PublicationPagePlan>>(),depth:1,..Default::default()};let mut captured=false;
  semio_framework_job::close_original_retained_step(cx,d,|_|{self.page_publication.plan=Some(PublicationPagePlan{token:self.next_token(),intent});captured=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}})?;Ok(captured)
 }
 /// 🏪️ The retained Store receipt, rather than a replayed commit, defines the delivered generation.
 /// 📏️ Quotes the fixed source frame before copying any committed selection scalar.
 pub fn window_selection_page_source_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<super::result_page_wire::selection::WindowSelectionPageSource<'static>>(),depth:1,..Default::default()}}
 /// 📃️ Borrows the exact accepted result as a funded page source; transport admission is separate.
 pub fn window_selection_page_source(&self,grant:RetainedCloneGrant)->Option<(super::result_page_wire::selection::WindowSelectionPageSource<'_>,RetainedCloneProgress)>{
  let demand=Self::window_selection_page_source_demand();if grant.maximum_items==0||!plugin_grant_funds(demand,grant){return None}
  let (origin,read)=self.mounted_window_committed_read()?;
  let receipt=read.receipt();
  if origin.activation_generation==0||origin.action_sequence==0||receipt.generation_before.checked_add(1)!=Some(receipt.generation_after){return None}
  if read.window_id().is_empty()||read.window_kind_id().is_empty()||read.window_id().len()>1024||read.window_kind_id().len()>1024{return None}
  let bound=read.window_id().len().checked_add(read.window_kind_id().len())?.checked_mul(6)?.checked_add(768)?;
  if bound>semio_framework_actor::typed_operation_page::TYPED_OPERATION_RESULT_PAGE_BYTES{return None}
  let PendingArtifactStorePublication::WindowTransient(publication)=self.pending_artifact_publication.as_ref()? else{return None};
  let selection=publication.committed_text_selection()?;
  let page=super::result_page_wire::selection::WindowSelectionPageSource::new(read,origin,self.admission_generation,self.meta.instance_id,selection);
  Some((page,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
 /// 🪪️ Borrows the accepted window snapshot only with this mounted operation and its retained host action origin.
 pub fn mounted_window_committed_read(&self)->Option<(semio_framework::kernel::MountedUiActionOrigin,semio_plugin_window_transient::window_transient::WindowTransientCommittedRead<'_>)>{
  let origin=self.mounted_origin?;
  let PendingArtifactStorePublication::WindowTransient(publication)=self.pending_artifact_publication.as_ref()? else{return None};
  let read=publication.committed_read()?;
  let authority=self.window_transient_authority.as_ref()?;
  if read.operation()!=self.operation.operation || read.window_id()!=authority.window_id || read.window_kind_id()!=authority.window_kind_id || read.document_generation()!=authority.snapshot.document_generation {return None}
  Some((origin,read))
 }
 pub fn reserve_store_result(&mut self,lane:TypedOperationResultLane,receipt:store::os_store::presence::LaneItemReceipt,revision:Option<[u8;32]>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  let d=RetirementDemand{copy_bytes:size_of::<Option<PublicationPagePlan>>()+8*size_of::<u64>()+2*size_of::<[u8;32]>()+3*size_of::<bool>()+size_of::<Option<store::os_store::presence::LaneItemReceipt>>(),depth:1,..Default::default()};
  let mut captured=false;cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,d,|_|{
   match lane{TypedOperationResultLane::Artifact=>{self.published_artifact=true;self.artifact_generation=receipt.generation_after;self.operation.generation=semio_framework_job::Generation(receipt.generation_after);if let Some(revision)=revision{self.canonical_revision=revision;self.operation.base_revision=semio_framework_job::RevisionId(u64::from_be_bytes(revision[..8].try_into().unwrap()));}},TypedOperationResultLane::Config=>{self.published_config=true;self.config_generation=receipt.generation_after;},TypedOperationResultLane::Draft=>self.draft_generation=receipt.generation_after,TypedOperationResultLane::Presence=>self.presence_generation=receipt.generation_after,TypedOperationResultLane::Transient=>self.transient_generation=receipt.generation_after,TypedOperationResultLane::WindowConfig=>{self.published_window_config=true;self.pending_window_config_receipt=None;},TypedOperationResultLane::WindowTransient=>{if let Some(authority)=self.window_transient_authority.as_mut(){authority.generation=receipt.generation_after;}},_=>unreachable!("accepted Store lane")};
   assert!(!self.page_publication_pending());self.page_publication.plan=Some(PublicationPagePlan{token:self.next_token(),intent:PublicationPageIntent::LaneReceipt{lane,generation_before:receipt.generation_before,generation_after:receipt.generation_after}});captured=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
  })?;Ok(())})?;Ok(captured)
 }
 /// 📃️ Reserves the selection page before the ordinary accepted store receipt can retire its pin.
 pub fn reserve_window_selection_result(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.page_publication.selection_requested||self.page_publication.selection_scheduled{return Ok(false)}
  if self.page_publication_pending()||self.result_page.is_some(){return Err(ValueError::invariant("selection result requires empty page custody").into())}
  if cx.retained_grant().maximum_items==0||!plugin_grant_funds(Self::window_selection_page_source_demand(),cx.retained_grant()){return Ok(false)}
  if self.window_selection_page_source(cx.retained_grant()).is_none(){return Err(ValueError::invariant("accepted window selection cannot be represented").into())}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<PublicationPagePlan>>()+size_of::<bool>()+Self::window_selection_page_source_demand().copy_bytes,depth:1,..Default::default()};let mut captured=false;
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{self.page_publication.plan=Some(PublicationPagePlan{token:self.next_token(),intent:PublicationPageIntent::WindowSelection});self.page_publication.selection_scheduled=true;captured=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;Ok(captured)
 }
 /// 🎟️ Records an exact source-owned witness demand before group admission.
 pub fn request_committed_witness(&mut self,operation:u64,generation:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.source_identity.matches(cx)||self.operation.operation.0!=operation||self.admission_generation!=generation||self.owned_child_group.is_some()||self.owned_child_committed||self.page_publication.witness_abandoned{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"witness demand requires its exact original uncommitted operation").into())}
  if self.page_publication.witness_requested{return Ok(true)}let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};let mut admitted=false;cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{self.page_publication.witness_requested=true;admitted=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;Ok(admitted)
 }
 /// 🎟️ Reserves and applies one exact witness ACK within the same mounted owner turn.
 pub fn request_witness_ack_receipt(&mut self,token:TypedOperationResultToken,birth:u64,request_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
  if !self.source_identity.matches(cx)||self.admission_generation!=birth||request_id==0||self.result_sequence==u32::MAX||self.stage!=MountedTypedCommandFullOperationStage::AwaitingAck||!self.result_page.as_ref().is_some_and(|page|page.token==token&&page.lane==TypedOperationResultLane::CommitWitness){return Ok(None)}
  let Some(owner)=self.committed_witness.as_mut().and_then(|owner|owner.committed_preflight_mut())else{return Ok(None)};
  let demand=owner.delivery_receipt_admission_demands();let mut reserved=false;
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|grant|{let wire=semio_plugin_publication_mounted::WitnessPageToken{receiver:token.receiver,operation:token.operation,generation:token.generation,sequence:token.sequence,attempt:token.attempt};let result=owner.request_delivery_receipt(wire,birth,request_id,grant).map(|step|{if let RetainedCloneStep::Complete(progress)=step{reserved=true;RetainedCloneStep::Progress(progress)}else{step}});RetainedWorkOutcome{work:u128::from(u8::from(reserved)),result}})?;Ok(())})?;
  if !reserved{return Ok(Some(false))}
  self.acknowledge_result_page_inner(token).map(Some).map_err(Into::into)
 }
 /// 🔎️ Observes only this mounted owner's exact original receipt.
 pub fn witness_ack_receipt_settled(&self,token:TypedOperationResultToken,birth:u64,request_id:u64)->Option<bool>{
  if self.admission_generation!=birth{return None}
  let wire=semio_plugin_publication_mounted::WitnessPageToken{receiver:token.receiver,operation:token.operation,generation:token.generation,sequence:token.sequence,attempt:token.attempt};
  self.committed_witness.as_ref()?.committed_preflight()?.delivery_receipt_settled(wire,birth,request_id)
 }
 /// 📥️ Holds exact release until the original operation Source can retire it.
 pub fn enqueue_witness_ack_release(&mut self,token:TypedOperationResultToken,birth:u64,request_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if self.witness_ack_receipt_settled(token,birth,request_id)!=Some(true){return Ok(false)}
  let Some(request)=self.page_publication.witness_ack_request.as_mut()else{return Ok(false)};
  if request.token!=token||request.birth!=birth||request.request_id!=request_id{return Ok(false)}
  if request.release_requested{return Ok(true)}let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};let mut admitted=false;
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{request.release_requested=true;admitted=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;Ok(admitted)
 }
 /// ♻️ Retires the exact settled receipt through the same mounted Source.
 pub fn retire_witness_ack_receipt(&mut self,token:TypedOperationResultToken,birth:u64,request_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.source_identity.matches(cx)||self.witness_ack_receipt_settled(token,birth,request_id)!=Some(true)||!self.page_publication.witness_ack_request.is_some_and(|request|request.token==token&&request.birth==birth&&request.request_id==request_id&&request.release_requested){return Ok(false)}
  let Some(owner)=self.committed_witness.as_mut().and_then(|owner|owner.committed_preflight_mut())else{return Ok(false)};let parent=size_of::<Option<MountedWitnessAckRequest>>();let mut demand=owner.delivery_receipt_retirement_demands();demand.copy_bytes=demand.copy_bytes.checked_add(parent).ok_or_else(||ValueError::invariant("witness receipt release quote overflow"))?;let mut retired=false;let queue=&mut self.page_publication.witness_ack_request;
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|grant|{let wire=semio_plugin_publication_mounted::WitnessPageToken{receiver:token.receiver,operation:token.operation,generation:token.generation,sequence:token.sequence,attempt:token.attempt};let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(parent),..grant};let step=owner.retire_delivery_receipt(wire,birth,request_id,child);let result=match step{RetainedCloneStep::Complete(mut progress)=>{*queue=None;progress.copied_bytes+=parent;retired=true;RetainedCloneStep::Progress(progress)},other=>other};RetainedWorkOutcome{work:u128::from(u8::from(retired)),result:Ok(result)}})?;Ok(())})?;Ok(retired)
 }
 /// ♻️ Settles the exact acknowledged delivery only after its result page has retired.
 pub fn advance_witness_ack_settlement(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if self.result_page.is_some(){return Ok(false)}
  let Some(owner)=self.committed_witness.as_mut().and_then(|owner|owner.committed_preflight_mut())else{return Ok(false)};
  if !owner.delivery_ack_pending(){return Ok(false)}
  let demand=owner.delivery_settlement_demands();
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|grant|{let mut done=false;let result=owner.settle_delivery(grant).map(|step|match step{RetainedCloneStep::Complete(progress)=>{done=true;RetainedCloneStep::Progress(progress)},other=>other});RetainedWorkOutcome{work:u128::from(u8::from(done)),result}})?;Ok(())})?;
  Ok(true)
 }
 /// 🎟️ Admits a caller-authorized live witness receiver after the group decision.
 pub fn begin_committed_witness_delivery(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.page_publication.witness_requested||self.page_publication.witness_abandoned{return Ok(false)}let receiver=self.meta.instance_id;let Some(owner)=self.committed_witness.as_mut().and_then(|owner|owner.committed_preflight_mut()) else{return Ok(false)};
  if owner.delivery_started(){return Ok(true)}let demand=owner.delivery_admission_demands();let work=owner.delivery_admission_work();if cx.fuel_remaining()<work{return Ok(false)}let mut admitted=false;
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|grant|{let done=owner.begin_delivery(receiver,grant);admitted=done;RetainedWorkOutcome{work:if done{u128::from(work)}else{0},result:Ok(RetainedCloneStep::Progress(if done{RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}}else{Default::default()}))}})?;Ok(())})?;Ok(admitted)
 }
 /// 📃️ Reserves one exact planned witness page and its immutable ACK token.
 pub fn reserve_next_committed_witness_page(&mut self,terminal:Option<super::pending_result_page::PublicationWitnessOutcome>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
  if self.page_publication_pending()||self.result_page.is_some(){return Ok(None)}
  let token=self.next_token();Self::reserve_witness_page_parts(token,&mut self.committed_witness,&mut self.page_publication,terminal,cx)
 }
 /// 📃️ Reserves a terminal decision through the same mounted page owner.
 pub fn reserve_witness_page_parts(token:TypedOperationResultToken,witness:&mut Option<Box<semio_plugin_publication_mounted::provisional_witness::ProvisionalCommitWitness>>,page:&mut MountedPagePublication,terminal:Option<super::pending_result_page::PublicationWitnessOutcome>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
  let Some(owner)=witness.as_mut().and_then(|owner|owner.committed_preflight_mut())else{return Ok(None)};
  let Some(next)=owner.next_delivery()? else{return Ok(None)};
  let intent=match next{semio_plugin_publication_mounted::WitnessNextPage::Fragment{index,offset,length}=>PublicationPageIntent::WitnessFragment{index,offset,length:usize::from(length)},semio_plugin_publication_mounted::WitnessNextPage::Terminal=>match terminal{Some(outcome)=>PublicationPageIntent::WitnessTerminal{outcome},None=>return Ok(None)}};
  let coordination=size_of::<Option<PublicationPagePlan>>();let mut demand=owner.delivery_reservation_demands();demand.copy_bytes+=coordination;let mut admitted=false;
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|grant|{let wire=semio_plugin_publication_mounted::WitnessPageToken{receiver:token.receiver,operation:token.operation,generation:token.generation,sequence:token.sequence,attempt:token.attempt};let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(coordination),..grant};let outcome=terminal.map(|outcome|match outcome{super::pending_result_page::PublicationWitnessOutcome::Complete=>semio_plugin_publication_mounted::WitnessTerminalOutcome::Complete,super::pending_result_page::PublicationWitnessOutcome::Cancelled=>semio_plugin_publication_mounted::WitnessTerminalOutcome::Cancelled,super::pending_result_page::PublicationWitnessOutcome::Fault=>semio_plugin_publication_mounted::WitnessTerminalOutcome::Fault});let result=owner.reserve_delivery(wire,outcome,child).map(|step|{if let RetainedCloneStep::Complete(mut progress)=step{page.plan=Some(PublicationPagePlan{token,intent});progress.copied_bytes+=coordination;admitted=true;RetainedCloneStep::Progress(progress)}else{step}});RetainedWorkOutcome{work:u128::from(u8::from(admitted)),result}})?;Ok(())})?;Ok(Some(admitted))
 }
 /// 🛑️ Accepts exact source-owned abandonment; page retirement continues in later paid turns.
 pub fn abandon_committed_witness_delivery(&mut self,receiver:u32,operation:u64,generation:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.source_identity.matches(cx)||self.meta.instance_id!=receiver||self.operation.operation.0!=operation||self.admission_generation!=generation{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"witness abandonment requires its exact original operation and receiver").into())}
  if self.page_publication.witness_abandoned{return Ok(true)}
  let framing=self.page_publication.witness_framing_pending();let awaiting=self.stage==MountedTypedCommandFullOperationStage::AwaitingAck&&self.result_page.as_ref().is_some_and(|page|page.lane==TypedOperationResultLane::CommitWitness);
  let reserved=framing||awaiting;let sequence=if reserved{self.result_sequence.checked_add(1).ok_or_else(||ValueError::invariant("abandoned witness page exhausts its original sequence"))?}else{self.result_sequence};
  let completed=self.page_publication.deferred_terminal.is_some();let cancel_request=self.owned_child_group.is_none()&&!self.owned_child_committed;
  let cursor_demand=self.committed_witness.as_mut().and_then(|owner|owner.committed_preflight_mut()).filter(|owner|owner.delivery_started()).map_or(Default::default(),|owner|owner.delivery_abandon_demands());
  let extra=4*size_of::<bool>()+size_of::<u32>()+size_of::<MountedTypedCommandFullOperationStage>()+size_of::<Option<PublicationPagePlan>>();let mut demand=cursor_demand;demand.copy_bytes+=extra;demand.depth=demand.depth.max(1);
  let witness=&mut self.committed_witness;let page=&mut self.page_publication;let stage=&mut self.stage;let result_sequence=&mut self.result_sequence;let mut admitted=false;
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|grant|{let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(extra),..grant};let step=witness.as_mut().and_then(|owner|owner.committed_preflight_mut()).filter(|owner|owner.delivery_started()).map_or(RetainedCloneStep::Complete(Default::default()),|owner|owner.abandon_delivery(completed,child));if let RetainedCloneStep::Complete(mut progress)=step{page.witness_abandoned=true;page.witness_abandon_requested=false;page.witness_abandon_receipt_pending=true;if cancel_request{page.witness_requested=false;}*result_sequence=sequence;if awaiting{*stage=MountedTypedCommandFullOperationStage::Publishing;}if let Some(plan)=page.deferred_terminal.as_mut(){plan.token.sequence=sequence;}progress.copied_items=1;progress.copied_bytes+=extra;admitted=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(progress))}}else{RetainedWorkOutcome{work:0,result:Ok(step)}}})?;Ok(())})?;Ok(admitted)
 }
 /// 🏁️ Reports physical witness closure while retaining its one-shot host receipt.
 pub fn witness_abandon_ready(&self)->bool{self.page_publication.witness_abandon_receipt_pending&&self.page_publication.witness_abandoned&&!self.page_publication.witness_abandon_requested&&self.owned_child_group.is_none()&&self.committed_witness.is_none()&&!self.page_publication.witness_framing_pending()&&!self.result_page.as_ref().is_some_and(|page|page.lane==TypedOperationResultLane::CommitWitness)}
 /// 🛑️ Holds one exact source-owned abandonment request until its paid pump runs.
 pub fn enqueue_witness_abandon(&mut self,receiver:u32,operation:u64,generation:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.source_identity.matches(cx)||self.meta.instance_id!=receiver||self.operation.operation.0!=operation||self.admission_generation!=generation{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"witness abandonment requires its exact original operation and receiver").into())}
  if self.page_publication.witness_abandoned||self.page_publication.witness_abandon_requested{return Ok(true)}
  let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};let mut admitted=false;
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{self.page_publication.witness_abandon_requested=true;admitted=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;Ok(admitted)
 }
 /// 🪜️ Applies the held abandonment request on the original operation Source.
 pub fn pump_witness_abandon(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.page_publication.witness_abandon_requested{return Ok(false)}
  let(receiver,operation,generation)=(self.meta.instance_id,self.operation.operation.0,self.admission_generation);
  self.abandon_committed_witness_delivery(receiver,operation,generation,cx)
 }
 /// ✅️ Releases the one-shot abandonment receipt once the witness is physically closed.
 pub fn acknowledge_witness_abandon(&mut self,receiver:u32,operation:u64,generation:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.source_identity.matches(cx)||self.meta.instance_id!=receiver||self.operation.operation.0!=operation||self.admission_generation!=generation{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"witness abandonment receipt requires its exact original operation and receiver").into())}
  if !self.witness_abandon_ready(){return Ok(false)}
  let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{self.page_publication.witness_abandon_receipt_pending=false;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;Ok(true)
 }
 /// 🏁️ Lends the witness terminal decision that already won its paid reservation.
 pub fn committed_witness_terminal_decision(&mut self)->Option<semio_plugin_publication_mounted::WitnessTerminalOutcome>{self.committed_witness.as_mut()?.committed_preflight_mut()?.delivery_terminal_decision()}
 /// 🛑️ Cancellation changes the result selector only after custody from accepted actions has drained.
 pub fn reserve_cancelled_result(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
  let d=RetirementDemand{copy_bytes:size_of::<Option<PublicationPagePlan>>()+size_of::<bool>(),depth:1,..Default::default()};
  cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,d,|_|{
   let lane=if self.terminal_fault.is_some(){TypedOperationResultLane::Fault}else{semio_plugin_decl_app::cancellation_result_lane(self.user_cancel_requested,false)};
   let reason=if self.terminal_fault.is_some(){PublicationRawReason::Fault}else if lane==TypedOperationResultLane::Terminal{PublicationRawReason::Empty}else{PublicationRawReason::Cancelled};
   self.page_publication.plan=Some(PublicationPagePlan{token:self.next_token(),intent:PublicationPageIntent::Raw{lane,reason}});self.ui_pending=false;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
  })?;Ok(())})
 }
 /// 🪙️ Accepted page custody runs before freshness, cancellation or new semantic actions.
 pub fn advance_pending_result_page(&mut self,cx:&mut semio_framework_job::StepContext<'_>,claimed:Option<(&str,&str,Option<&str>,usize)>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.page_publication_pending(){return Ok(false)}
  if self.page_publication.interaction_close.is_some()||self.page_publication.ephemeral_close.is_some(){let d=self.page_publication.close_demands(cx.retained_grant().maximum_copy_bytes)?;cx.with_original_retirement(|cx|{semio_framework_job::close_original_effect_step(cx,d,|effect|self.page_publication.close_step(effect))?;Ok(())})?;return Ok(true)}
  if self.page_publication.failure.is_some()||self.page_publication.failure_close.is_some(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"mounted accepted page retains its original framing refusal for paid closure").into())}
  if self.page_publication.owner.is_none(){
   let plan=self.page_publication.plan.ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"mounted accepted page lost its frozen plan"))?;
   let outcome=match plan.intent{PublicationPageIntent::Raw{lane:TypedOperationResultLane::Fault,..}=>Some(super::pending_result_page::PublicationWitnessOutcome::Fault),PublicationPageIntent::Raw{lane:TypedOperationResultLane::Terminal,reason:PublicationRawReason::Cancelled|PublicationRawReason::Empty|PublicationRawReason::AdmissionCancelled}=>Some(super::pending_result_page::PublicationWitnessOutcome::Cancelled),PublicationPageIntent::Raw{lane:TypedOperationResultLane::Terminal,..}|PublicationPageIntent::Download|PublicationPageIntent::RetainedRange=>Some(super::pending_result_page::PublicationWitnessOutcome::Complete),_=>None};
   let aborted=matches!(outcome,Some(super::pending_result_page::PublicationWitnessOutcome::Cancelled|super::pending_result_page::PublicationWitnessOutcome::Fault));
   if self.page_publication.unavailable_witness.is_none()&&needs_unavailable_witness(self.page_publication.witness_requested,self.page_publication.witness_abandoned,self.owned_child_group.is_some(),self.owned_child_committed,self.committed_witness.is_some(),outcome.is_some(),aborted){
    if !self.source_identity.matches(cx)||plan.token!=self.next_token(){return Err(ValueError::invariant("unavailable witness requires its exact original operation and result token").into())}
    if self.page_publication.deferred_terminal.is_some(){return Err(ValueError::invariant("unavailable witness requires an empty deferred terminal").into())}
    let mut deferred=plan;deferred.token.sequence=deferred.token.sequence.checked_add(1).ok_or_else(||ValueError::invariant("unavailable witness exhausts its original result sequence"))?;
    let d=RetirementDemand{copy_bytes:2*size_of::<Option<PublicationPagePlan>>()+size_of::<Option<TypedOperationResultToken>>(),depth:1,..Default::default()};
    cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,d,|_|{self.page_publication.unavailable_witness=Some(plan.token);self.page_publication.deferred_terminal=Some(deferred);self.page_publication.plan=Some(PublicationPagePlan{token:plan.token,intent:PublicationPageIntent::WitnessTerminal{outcome:outcome.unwrap()}});RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}})?;Ok(())})?;return Ok(true)
   }
   let mut d=PendingPublicationPage::capture_demands();d.copy_bytes+=size_of::<Option<PublicationPagePlan>>();
   let page=&mut self.page_publication;
   cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,d,|g|{let child=RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes-size_of::<Option<PublicationPagePlan>>(),..g};let turn=PendingPublicationPage::capture(plan,child);let result=turn.result.map(|captured|match captured{Some((owner,mut p))=>{page.owner=Some(owner);page.plan=None;p.copied_bytes+=size_of::<Option<PublicationPagePlan>>();RetainedCloneStep::Progress(p)},None=>RetainedCloneStep::Progress(Default::default())});RetainedWorkOutcome{work:turn.work,result}})?;Ok(())})?;return Ok(true)
  }
  let owner=self.page_publication.owner.as_ref().unwrap();
  if !owner.backing_ready(){
   let d=owner.backing_demands(cx.retained_grant().maximum_copy_bytes)?;
   cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,d,|g|self.page_publication.owner.as_mut().unwrap().advance_backing(g))?;Ok(())})?;return Ok(true)
  }
  if owner.is_framed(){
   if !owner.ready_to_handoff(){let d=owner.traversal_close_demands(cx.retained_grant().maximum_copy_bytes)?;cx.with_original_retirement(|cx|{semio_framework_job::close_original_effect_step(cx,d,|effect|self.page_publication.owner.as_mut().unwrap().close_traversal(effect))?;Ok(())})?;return Ok(true)}
   let coordination=size_of::<Option<PendingPublicationPage>>()+size_of::<Option<TypedOperationResultPage>>()+size_of::<bool>()+size_of::<MountedTypedCommandFullOperationStage>();
   let mut d=owner.handoff_demands()?;d.copy_bytes+=coordination;
   cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,d,|g|{
    let turn=self.page_publication.owner.as_mut().unwrap().take_page(RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes-coordination,..g});
    let result=turn.result.map(|page|match page{Some((page,mut p))=>{self.page_publication.owner=None;assert!(self.result_page.is_none());self.result_page=Some(page);self.result_page_presented=false;self.stage=MountedTypedCommandFullOperationStage::AwaitingAck;p.copied_bytes+=coordination;RetainedCloneStep::Progress(p)},None=>RetainedCloneStep::Progress(Default::default())});
    RetainedWorkOutcome{work:turn.work,result}
   })?;Ok(())})?;return Ok(true)
  }
  let plan=owner.plan().unwrap();let error_copy=2*size_of::<Option<PublicationPageWriteFailure>>()+size_of::<MountedTypedCommandFullOperationStage>();

  let replacement_ui=semio_framework::kernel::UiDirtyScope::Full;
  let canonical_cancel=match plan.intent{PublicationPageIntent::Raw{reason:PublicationRawReason::Cancelled,..}=>Some(cancelled_publication_fault("typed-operation cancelled before its next publication unit")),PublicationPageIntent::Raw{reason:PublicationRawReason::AdmissionCancelled,..}=>Some(cancelled_publication_fault("latest-wins command admission cancelled or rejected before worker publication")),_=>None};
  let projection_copy=if matches!(plan.intent,PublicationPageIntent::WindowSelection){Self::window_selection_page_source_demand().copy_bytes}else{0};
  if projection_copy>0 && (cx.retained_grant().maximum_items==0 || cx.fuel_remaining()==0 || !plugin_grant_funds(Self::window_selection_page_source_demand(),cx.retained_grant())){return Ok(true)}
  let selection_source=if projection_copy>0{
   let origin=self.mounted_origin.ok_or_else(||ValueError::invariant("selection page lost its mounted origin"))?;
   let PendingArtifactStorePublication::WindowTransient(publication)=self.pending_artifact_publication.as_ref().ok_or_else(||ValueError::invariant("selection page lost its publication"))? else{return Err(ValueError::invariant("selection page lost its window publication").into())};
   let read=publication.committed_read().ok_or_else(||ValueError::invariant("selection page lost its accepted pin"))?;
   let authority=self.window_transient_authority.as_ref().ok_or_else(||ValueError::invariant("selection page lost its window authority"))?;
   let receipt=read.receipt();
   if read.operation()!=self.operation.operation || read.window_id()!=authority.window_id || read.window_kind_id()!=authority.window_kind_id || read.document_generation()!=authority.snapshot.document_generation || origin.activation_generation==0 || origin.action_sequence==0 || receipt.generation_before.checked_add(1)!=Some(receipt.generation_after) || read.window_id().is_empty() || read.window_kind_id().is_empty() || read.window_id().len()>1024 || read.window_kind_id().len()>1024 {return Err(ValueError::invariant("selection page changed its accepted authority").into())}
   let bound=read.window_id().len().checked_add(read.window_kind_id().len()).and_then(|n|n.checked_mul(6)).and_then(|n|n.checked_add(768)).ok_or_else(||ValueError::invariant("selection page bound overflow"))?;
   if bound>semio_framework_actor::typed_operation_page::TYPED_OPERATION_RESULT_PAGE_BYTES{return Err(ValueError::invariant("selection page exceeds its backing").into())}
   let selection=publication.committed_text_selection().ok_or_else(||ValueError::invariant("selection page is not representable"))?;
   Some(super::result_page_wire::selection::WindowSelectionPageSource::new(read,origin,self.admission_generation,self.meta.instance_id,selection))
  }else{None};
  let source=match plan.intent{
   PublicationPageIntent::WindowSelection=>PublicationPageSource::WindowSelection(selection_source.as_ref().ok_or_else(||ValueError::invariant("selection source missing"))?),
   PublicationPageIntent::Ui=>match self.publication.as_ref(){Some(ArtifactToolCompletionValue::Emit(Ok(emit),_))=>PublicationPageSource::Ui(&emit.ui_scope),Some(ArtifactToolCompletionValue::Genesis(None,None)|ArtifactToolCompletionValue::ArchiveMedia(..))if self.published_artifact=>PublicationPageSource::Ui(&replacement_ui),_=>return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"mounted UI page lost its immutable source").into())},
   PublicationPageIntent::Download=>{let(filename,mime,encoding,bytes)=match (claimed,self.publication.as_ref()){(Some(source),None)=>source,(None,Some(ArtifactToolCompletionValue::Download(Ok(download),_)))=>(&*download.filename,&*download.mime_type,download.encoding.as_deref(),download.chunks.bytes()),_=>return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"mounted download page requires one immutable source").into())};PublicationPageSource::Download{filename,mime,encoding,bytes:u64::try_from(bytes).map_err(|_|ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"download byte count exceeds result wire u64"))?}},
   PublicationPageIntent::RetainedRange=>{let Some(ArtifactToolCompletionValue::Emit(Ok(emit),_))=self.publication.as_ref()else{return Err(ValueError::invariant("retained range page lost its emission").into())};let Some(semio_framework::kernel::Effect::DownloadMediaExport{filename,mime_type,data,encoding:Some(encoding)})=emit.effects.last()else{return Err(ValueError::invariant("retained range page lost its source").into())};if encoding!="retained-byte-range-v1"{return Err(ValueError::invariant("retained range source changed its encoding").into())}PublicationPageSource::RetainedRange{filename,mime:mime_type,plan:data}},
   PublicationPageIntent::WitnessFragment{..}=>{let owner=self.committed_witness.as_ref().and_then(|owner|owner.committed_bytes()).ok_or_else(||ValueError::invariant("witness fragment lost its committed source"))?;PublicationPageSource::WitnessFragment{operation:self.operation.operation.0,generation:self.admission_generation,bytes:owner}},
   PublicationPageIntent::WitnessTerminal{outcome}=>{if self.page_publication.unavailable_witness==Some(plan.token)&&self.committed_witness.is_none(){PublicationPageSource::WitnessTerminal{operation:self.operation.operation.0,generation:self.admission_generation,fragments:0,total_bytes:0,committed_count:0,outcome:outcome.text(),coverage:"unavailable",sha256:"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"}}else{let owner=self.committed_witness.as_ref().ok_or_else(||ValueError::invariant("witness terminal lost its committed owner"))?;let unavailable=owner.unavailable();let pages=owner.committed_pages().unwrap_or(&[]);let digest=owner.committed_digest_hex().unwrap_or("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");let(bytes,count)=owner.extent();PublicationPageSource::WitnessTerminal{operation:self.operation.operation.0,generation:self.admission_generation,fragments:pages.len() as u16,total_bytes:if unavailable{0}else{bytes},committed_count:count,outcome:outcome.text(),coverage:if unavailable{"unavailable"}else{"complete"},sha256:digest}}},
   PublicationPageIntent::Raw{reason,..}=>{let bytes:&[u8]=match reason{PublicationRawReason::Empty=>b"",PublicationRawReason::AdmissionCancelled|PublicationRawReason::Cancelled=>canonical_cancel.as_ref().ok_or_else(||ValueError::invariant("cancelled result page lost its canonical fault"))?.as_bytes(),PublicationRawReason::Complete=>b"typed-operation-complete",PublicationRawReason::Fault=>{if let Some(fault)=self.terminal_fault.as_ref(){fault.as_bytes()}else{match self.publication.as_ref(){Some(ArtifactToolCompletionValue::Emit(Err(fault),_)|ArtifactToolCompletionValue::Download(Err(fault),_))=>fault.bounded.as_bytes(),_=>return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"mounted fault page lost its bounded reason").into())}}}};PublicationPageSource::Raw{reason,bytes}},
   _=>PublicationPageSource::None,
  };
  let grant = cx.retained_grant();
  let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(error_copy+projection_copy), ..grant };
  let mut d = owner.write_admission_demands(&source, child, cx.fuel_remaining())?;
  d.copy_bytes += error_copy+projection_copy;
  if !plugin_grant_funds(d, grant) || grant.maximum_items == 0 || cx.fuel_remaining() == 0 { return Ok(true); }
  let raw=matches!(plan.intent,PublicationPageIntent::Raw{..});let page=&mut self.page_publication;let stage=&mut self.stage;
  if raw{
   cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,d,|g|{
    let overhead=error_copy;
    let turn=page.owner.as_mut().unwrap().write_raw_step(&source,RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes-overhead,..g});
    let mut p=turn.progress;
    if let Err(failure)=turn.result{page.failure=Some(failure);*stage=MountedTypedCommandFullOperationStage::Retiring;p.copied_bytes+=error_copy;}
    RetainedWorkOutcome{work:u128::from(turn.work),result:Ok(RetainedCloneStep::Progress(p))}
   })?;Ok(())})?;
  }else{
   let grant=cx.retained_grant();let maximum_work=cx.fuel_remaining();let mut actual=None;
   let mut receiving=None;cx.with_original_retirement(|cx|{receiving=Some(cx.with_native_retirement(|decode|{actual=Some(page.owner.as_mut().unwrap().write_retirement_step(&source,RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-error_copy-projection_copy,..grant},maximum_work,decode));Ok::<(),ValueError>(())}));Ok(())})?;let receiving=receiving.expect("original retirement receiver returns its complete refusal");
   let mut p=RetainedCloneProgress::default();let mut work=0;
   if let Some(turn)=actual{p=turn.progress;p.copied_bytes+=projection_copy;work=turn.work;if projection_copy>0{p.copied_items=p.copied_items.max(1);work=work.max(1);}if let Err(failure)=turn.result{page.failure=Some(failure);}}
   if let Err(error)=receiving{match page.failure.as_mut(){Some(failure)=>failure.context=Some(error),None=>page.failure=Some(PublicationPageWriteFailure{primary:None,forwarding:None,context:Some(error)})}}
   if page.failure.is_some(){*stage=MountedTypedCommandFullOperationStage::Retiring;p.copied_items=1;p.copied_bytes+=error_copy;if work==0{work=1;}}
   cx.consume_fuel(work);if let Some(issued)=cx.receiving_issued_grant(){cx.consume_receiving_retained(issued,p)?;}else{cx.consume_retained(p)?;}

  }
  if self.page_publication.failure.is_some(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"mounted accepted page framing refused; original diagnostics retained for paid closure").into())}
  Ok(true)
 }
}

/// 🚫️ A cancelled result page is a canonical bounded `interactive-job.cancelled` Fault, never prose: the shell decodes every Fault-lane page as canonical Fault JSON.
fn cancelled_publication_fault(message:&'static str)->ArtifactBoundedToolFault{ArtifactBoundedToolFault::from_fault(&Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.cancelled"),message))}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod cancelled_page_tests;
