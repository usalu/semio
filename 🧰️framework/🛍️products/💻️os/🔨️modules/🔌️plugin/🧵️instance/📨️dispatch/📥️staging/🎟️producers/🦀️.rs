//! 🎾️ Staged `producers` members of the `instance-dispatch` use cases, as methods of the borrowed bundle (WP7 of the instance family).
//!
//! 🎟️ The reserved emit producers: lease admission, owner mounting and the producer admission fixtures.
use semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS;
use semio_plugin_decl_app::ArtifactApp;
use semio_framework_value::DslValue;
use semio_framework::Fault;
use semio_framework::FaultCode;
use semio_framework::FaultOrigin;
use std::mem::{ManuallyDrop,size_of};
use store::MemberFactory;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use store::ReferenceSpaceMember;
use semio_framework_value::ValueError;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_framework::FaultFrom;
use semio_plugin_decl_emission::ActionMeta;
use semio_plugin_decl_app::tool_contract::{ArtifactReservedToolJob, ArtifactToolCompletion};
use semio_plugin_operation::{ArtifactDocumentAuthority, ToolCancellationLease, ToolOperationKey};
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use crate::dispatch_bundle::DispatchCtx;
use semio_plugin_job::reserved_jobs::{FrameworkReservedCommitPermit, QualifiedToolView};
use std::future::Future;
use semio_plugin_instance_extension::InstanceExtension;
use semio_framework::kernel::{InvocationResult, UiDirtyScope};
use semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation;
use store::Mutation;
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_instance_jobs::jobs_components::ToolOperations;
use semio_ui_contract::*;
use semio_plugin_operation::OriginalToolLeaseAdmission;
use semio_plugin_decl_views::child_view::ChildContentRetainers;
use semio_os_kernel as store;

fn reserved_identity_limit(verb: &str, max_output_bytes: usize) -> usize {
    if matches!(verb, "undo" | "redo") {
        max_output_bytes.saturating_add(store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES)
    } else {
        max_output_bytes
    }
}

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> DispatchCtx<'ctx, A, M, X> {
    /// 🪞️ Mounts the retained projection producer and binds its exact original receipt.
    pub async fn advance_original_projection_capture(&mut self,meta:&ActionMeta,finished:&mut Option<semio_framework_job::Operation>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if finished.is_some(){return Ok(true)}
        if let Some(receipt)=self.media.reserved_receipt {
            if !self.ingest.bind_projection_receipt_operation(receipt,cx)? {return Ok(false)}
        }
        if self.original_reserved_prepares() {
            let mut render=self.as_render();
            if !render.prepare_reserved_media_cache(cx).await? || !render.prepare_reserved_header(semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_ID,meta,cx)? {return Ok(false)}
            let owner=render.pending.reserved_preparation.as_mut().ok_or_else(||semio_framework_value::ValueError::invariant("projection capture lost its reserved preparation"))?;
            if !render.ingest.take_projection_reserved(&mut owner.job,cx)? {return Ok(false)}
        }
        self.advance_original_reserved_mount(semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_ID,meta,finished,cx).await
    }
    /// 🎞️ Prepares the original media request, then mounts its producer through the stepped reserved mount until the receipt settles.
    pub async fn advance_original_reserved_media(&mut self,port:&str,media:&mut Option<semio_framework::Media>,meta:&ActionMeta,finished:&mut Option<semio_framework_job::Operation>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if finished.is_some(){return Ok(true)}
        if self.original_reserved_prepares() {
            let mut render = self.as_render();
            if !render.prepare_reserved_media_cache(cx).await? || !render.advance_reserved_media(port, media, meta, cx)? {
                return Ok(false);
            }
        }
        self.advance_original_reserved_mount("import-media",meta,finished,cx).await
    }
    /// 🪝️ Mounts the Original picker through the checked import route and retains its exact operation.
    pub async fn advance_original_reserved_picker(&mut self,input:&mut Option<Box<semio_plugin_decl_media::original_media::RawMediaInput>>,meta:&ActionMeta,finished:&mut Option<semio_framework_job::Operation>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if finished.is_some(){return Ok(true)}
        if self.original_reserved_prepares() {
            let mut render = self.as_render();
            if !render.prepare_reserved_media_cache(cx).await? { return Ok(false); }
            let revision = render.stores.store.content_revision();
            let request = if let Some(owner) = render.pending.reserved_preparation.as_mut() {
                owner.validate(revision, cx)?;
                owner.request.as_mut().filter(|request| request.original_host.is_none())
            } else {
                None
            };
            if let Some(request) = request {
                use semio_plugin_decl_app::tool_contract::ArtifactReservedToolInput;
                let Some(ArtifactReservedToolInput::OriginalPicker { input }) = request.input.as_ref() else {
                    return Err(ValueError::invariant("picker preparation lost its original input").into());
                };
                let loan = input.loan();
                if request.app_instance_id != meta.instance_id || loan.instance_id != meta.instance_id
                    || loan.document_id != request.parent_document_id || loan.base_revision != &revision
                    || request.canonical_base_revision != revision {
                    return Err(ValueError::invariant("picker host scope differs from its original destination").into());
                }
                let copy_bytes = std::mem::size_of_val(&request.original_host);
                let demand = semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
                if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) {
                    return Ok(false);
                }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })?;
                cx.consume_fuel(1);
                let host = semio_plugin_reactor_tasks::tasks_extension_continuation::host_for_instance(meta.instance_id);
                request.original_host = Some(host.retained_original_host());
                return Ok(false);
            }
            if !render.advance_reserved_picker(input,meta,cx)? { return Ok(false); }
        }
        self.advance_original_reserved_mount("import-media",meta,finished,cx).await
    }
    /// 🌐 Mounts the sealed natural file source through the reserved natural import route and retains its exact operation.
    pub async fn advance_original_reserved_natural_source(&mut self,source:&mut Option<semio_plugin_decl_media::original_media::natural_source::NaturalFilePagedSource>,action:&Option<(String,Vec<u8>)>,notice:&semio_plugin_decl_media::original_media::natural_source::NaturalFileNoticeSlot,meta:&ActionMeta,finished:&mut Option<semio_framework_job::Operation>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if finished.is_some(){return Ok(true)}
        if self.original_reserved_prepares() {
            if action.is_some() && self.measure_reserved_request(cx).await? { return Ok(false); }
            let mut render = self.as_render();
            if !render.prepare_reserved_media_cache(cx).await? || !render.advance_reserved_natural_source(source, action, notice, meta, cx)? {
                return Ok(false);
            }
        }
        self.advance_original_reserved_mount(semio_plugin_decl_app::tool_contract::NATURAL_SOURCE_TOOL_ID,meta,finished,cx).await
    }
    /// 📐️ Gives the assembled request of a file action the extent of the document, once; `true` while that takes this turn.
    async fn measure_reserved_request(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let owed = self.pending.reserved_preparation.as_ref().and_then(|owner| owner.request.as_ref()).is_some_and(|request| request.extent.is_none());
        if !owed { return Ok(false); }
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 { return Ok(true); }
        let extent = self.document_extent().await?;
        if let Some(request) = self.pending.reserved_preparation.as_mut().and_then(|owner| owner.request.as_mut()) { request.extent = Some(extent); }
        cx.consume_fuel(1);
        Ok(true)
    }
    /// 📐️ Measures the document archive with its own encoders and drops the bytes. An archive must also fit the one command that opens it, with room for the command's header.
    pub async fn document_extent(&self) -> Result<semio_plugin_decl_app::DocumentExtent, Fault> {
        const COMMAND_HEADER_BYTES: usize = 32;
        let envelope = self.stores.store.envelope();
        let history = store::os_store::text_format::print_document_spr(envelope).await.map_err(|error| error.into_fault())?.len();
        let members = protocol::DocumentArchivePack { members: self.child_composition.archive_member_entries().await?, ..Default::default() };
        let members = protocol::encode_document_archive_bytes(&members).map_err(|error| plugin_sdk_fault(error.to_string()))?.len();
        let maximum = protocol::DOCUMENT_ARCHIVE_MAXIMUM_BYTES.min(semio_framework::kernel::COMMAND_MAXIMUM_BYTES - COMMAND_HEADER_BYTES);
        Ok(semio_plugin_decl_app::DocumentExtent { model: semio_framework_value::ByteReadSource::byte_len(envelope.vcs.genesis.pack()), history, members, maximum })
    }
    /// 🧾️ Prepares the original clipboard action request, then mounts its producer through the stepped reserved mount until the receipt settles.
    pub async fn advance_original_reserved_action(&mut self,action:&str,args:&mut Option<DslValue>,meta:&ActionMeta,contract:semio_framework::ToolExecutionContract,finished:&mut Option<semio_framework_job::Operation>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if finished.is_some(){return Ok(true)}
        if self.original_reserved_prepares()&&!self.as_render().advance_reserved_action(action,args,meta,contract,cx)?{return Ok(false)}
        self.advance_original_reserved_mount(action,meta,finished,cx).await
    }
    /// 🪞️ The same started operation answers every settled reserved producer with its exact operation coordinates.
    pub async fn reserved_started_result(&self,verb:&str,meta:&ActionMeta,operation:semio_framework_job::Operation)->InvocationResult{
        let mut result=ToolOperations::<A>::empty_result(verb,meta,Vec::new(),Vec::new(),UiDirtyScope::None).await;
        result.output=DslValue::Object(vec![("operationId".into(),DslValue::String(operation.operation.0.to_string())),("generation".into(),DslValue::String(operation.generation.0.to_string()))]);
        result
    }
    fn original_reserved_prepares(&self)->bool{self.media.reserved_mount.is_none()&&self.media.reserved_receipt.is_none()}
    /// 🎞️ Retains the issued producer through mounted publication and paid source return.
    async fn advance_original_reserved_mount(&mut self,verb:&str,meta:&ActionMeta,finished:&mut Option<semio_framework_job::Operation>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_plugin_retained_command_operation::typed_operation::original_emission::{OriginalEmissionAdmission,OriginalEmissionPublicationFrontier};
        use semio_plugin_job::original_emission::OriginalEmissionReceipt;
        use semio_framework_job::{close_original_retained_turn,close_original_retained_step};
        use semio_framework_value::{RetirementDemand,RetainedCloneStep,RetainedWorkOutcome};
        if self.media.reserved_mount.is_none(){
            if let Some(receipt)=self.media.reserved_receipt{let operation=receipt.operation(cx)?;if self.pending.reserved_preparation.is_some()||self.pending.reserved_birth.is_some(){cx.with_original_retirement(|cx|semio_plugin_instance_reserved::ReservedPreparation::<A>::close_slot(&mut self.pending.reserved_preparation,&mut self.pending.reserved_birth,&*self.tools.tool_jobs,cx))?;return Ok(false)}let bytes=size_of::<Option<OriginalEmissionReceipt>>()+size_of::<bool>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};cx.with_original_retirement(|cx|close_original_retained_turn(cx,d,|_|{self.media.reserved_receipt=None;*finished=Some(operation);RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})),work:1}}))?;return Ok(finished.is_some())}
            let source=(cx.operation(),cx.generation(),cx.original_source_parent()?.source_identity()?);
            if let Some((_,original))=self.media.pending_reserved_producer_permit.as_ref(){if *original!=source{return Ok(false)}}else{let Some(permit)=self.admit_reserved_emit_producer(verb,meta,cx)?else{return Ok(false)};*self.media.pending_reserved_producer_permit=Some((permit,source));return Ok(false)}            OriginalEmissionAdmission::<A>::admit(cx,&mut self.media.reserved_mount_construction,&mut self.media.reserved_mount)?;return Ok(false)
        }
        let owner = self.media.reserved_mount.as_ref().unwrap();
        let phase = owner.phase;
        let owns_terminal_mount = phase == 8 && owner.terminal_is_empty()
            && self.media.reserved_receipt.is_some_and(|receipt| receipt.operation(cx).is_ok());
        if !owner.matches(cx) && !owns_terminal_mount { return Ok(false); }
        match phase{
            0=>{self.media.reserved_mount.as_mut().unwrap().advance_phase(0,3,cx)?;},
            3=>{if self.media.reserved_mount.as_ref().unwrap().mounted.is_some(){self.media.reserved_mount.as_mut().unwrap().advance_phase(3,4,cx)?;return Ok(false)}let proof=self.tools.qualified_tool_proof(&*self.stores,verb)?;let operation=self.media.pending_reserved_producer_permit.as_ref().ok_or_else(||ValueError::invariant("reserved mount lost its producer permit"))?.0.operation;let frontier=OriginalEmissionPublicationFrontier{document_incarnation:Some(self.media.pending_reserved_producer_permit.as_ref().unwrap().0.document_incarnation),canonical_revision:self.stores.store.content_revision_now(),artifact_generation:operation.generation.0,config_generation:self.stores.config_store.generation_now(),draft_generation:self.stores.draft_store.generation_now(),presence_generation:self.stores.presence_store.generation().await,transient_generation:self.stores.transient_store.generation().await,publication_lanes:proof.publication_lanes()};let prepared=self.pending.reserved_preparation.as_mut().ok_or_else(||ValueError::invariant("reserved mount lost its preparation"))?;let verb=&mut prepared.headers.as_mut().ok_or_else(||ValueError::invariant("reserved mount lost its original verb"))?[8];let owner=self.media.reserved_mount.as_mut().unwrap();if MountedTypedCommandFullOperation::<A>::admit_original_reserved(verb,meta,frontier,proof.contract(),&mut self.media.pending_reserved_producer_permit,&mut prepared.job,&mut prepared.completion,&self.tools.tool_cancellations,cx,&mut owner.construction,&mut owner.mounted)?{owner.operation=Some(operation)}},            4=>{let owner=self.media.reserved_mount.as_mut().unwrap();if owner.window_config.as_ref().is_some_and(|capture|capture.handoff_complete()){owner.advance_phase(4,5,cx)?;}else{owner.capture_window_config(&mut self.stores.window_config_store,cx)?;}},
            5=>{let owner=self.media.reserved_mount.as_mut().unwrap();if owner.window_transient.as_ref().is_some_and(|capture|capture.handoff_complete()){owner.advance_phase(5,6,cx)?;}else{owner.capture_window_transient(&mut self.stores.window_transient_store,cx)?;}},
            6=>{let owner=self.media.reserved_mount.as_mut().unwrap();if owner.mounted.as_ref().unwrap().captured_child_content.is_some(){owner.advance_phase(6,7,cx)?;return Ok(false)}let mounted=owner.mounted.as_mut().unwrap();crate::original_emission::capture_child_content(&*self.child_composition.child_content_root,self.child_composition.child_content_generation,mounted,cx)?;},
            7=>{let owner=self.media.reserved_mount.as_ref().unwrap();if owner.mounted.is_none(){self.media.reserved_mount.as_mut().unwrap().advance_phase(7,8,cx)?;return Ok(false)}let operation=owner.operation.ok_or_else(||ValueError::invariant("reserved mount lost its operation"))?;let id=operation.operation.0;if !self.tools.tool_operations.can_insert(id)||self.tools.typed_operation_reservations[id as usize%semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS]!=Some(id){return Err(ValueError::invariant("reserved mount changed its original destination or frontier").into())}let receipt=OriginalEmissionReceipt::capture(operation,cx)?;let mut output=None;if self.media.reserved_mount.as_mut().unwrap().take_mounted_into(&mut output,cx)?{self.tools.tool_operations.insert_admitted(id,output.unwrap());self.tools.release_reserved_emit_slot(id);self.media.reserved_receipt=Some(receipt);self.media.reserved_terminal=Some((id,None));}},
            8=>{let owner=self.media.reserved_mount.as_mut().unwrap();if !owner.terminal_is_empty(){cx.with_original_retirement(|cx|owner.close_step(&self.tools.tool_cancellations,cx))?;return Ok(false)}let d=RetirementDemand{copy_bytes:size_of::<Option<Box<OriginalEmissionAdmission<A>>>>(),release_bytes:size_of::<OriginalEmissionAdmission<A>>(),depth:1,..Default::default()};cx.with_original_retirement(|cx|close_original_retained_turn(cx,d,|_|{if let Some(operation)=self.media.reserved_mount.take().and_then(|owner|owner.operation){self.tools.release_reserved_emit_slot(operation.operation.0)}RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}}))?;},            _=>return Err(ValueError::invariant("reserved mount has an invalid original phase").into())
        }Ok(false)
    }
    pub async fn admit_framework_reserved_spawn(&mut self, verb: &str, raw: &[u8], decoded_items: usize, meta: &ActionMeta,cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<FrameworkReservedCommitPermit>, semio_framework_job::OriginalTurnFailure> {
        let proof = self.tools.qualified_tool_proof(&*self.stores, verb)?;
        if !matches!(proof, QualifiedToolView::FrameworkOwned(_) | QualifiedToolView::AppOwned(_)) {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.reserved-proof"), format!("framework route '{verb}' did not resolve its route-specific factory")).into());
        }
        let key = proof.key();
        let admission = self.tools.tool_jobs.admit_exact_wire(key.controller_id.clone(), key.tool_id.clone(), proof.schema_id(), raw).map_err(|error| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.dispatch"), error.to_string()))?;
        if decoded_items > proof.contract().max_decoded_items || !proof.admits::<A>(&admission) {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.reserved-admission"), format!("framework route '{verb}' failed its exact owner/factory/schema/contract admission")).into());
        }
        let identity_limit = reserved_identity_limit(verb, proof.contract().max_output_bytes);
        let Some((operation,lease,document_incarnation))=self.admit_original_tool_lease(verb,meta,true,cx)?else{return Ok(None)};
        FrameworkReservedCommitPermit::new(operation,lease,document_incarnation,identity_limit).map(Some).map_err(Into::into)
    }

    pub(crate) fn admit_original_tool_lease(&mut self,verb:&str,meta:&ActionMeta,keyed:bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<(semio_framework_job::Operation,ToolCancellationLease,semio_plugin_decl_views::CapturedDocumentIncarnation)>,semio_framework_job::OriginalTurnFailure>{
        if self.tools.pending_tool_lease_admission.is_none(){
            let bytes=size_of::<OriginalToolLeaseAdmission>();let grant=cx.retained_grant();
            if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(None)}
            *self.tools.pending_tool_lease_admission=Some(OriginalToolLeaseAdmission{source:ManuallyDrop::new(None),verb:ManuallyDrop::new(Some(String::new())),operation:None,document_incarnation:None,lease:ManuallyDrop::new(None),retirement:ManuallyDrop::new(None),instance:meta.instance_id,identity:(cx.operation(),cx.generation(),cx.original_source_parent()?.source_identity()?),keyed,copied:false,returning:false});
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(None)
        }
        let pending=self.tools.pending_tool_lease_admission.as_mut().unwrap();
        if pending.identity!=(cx.operation(),cx.generation(),cx.original_source_parent()?.source_identity()?)||pending.instance!=meta.instance_id||pending.keyed!=keyed{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original tool admission requires its retained receiving lane").into())}
        if !pending.returning{
            if pending.source.is_none(){cx.original_source_parent()?.admit_loan(&mut *pending.source,cx)?;return Ok(None)}
            pending.source.as_ref().unwrap().validate_context(cx)?;
        }
        if pending.copied&&pending.verb.as_ref().is_some_and(|original|original!=verb){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original tool admission requires its retained verb").into())}
        if !pending.copied{
            let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<verb.len()||grant.maximum_capacity_bytes<verb.len()||grant.maximum_depth==0{return Ok(None)}
            let target=pending.verb.as_mut().unwrap();target.try_reserve_exact(verb.len()).map_err(|_|ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed,"original tool verb reservation refused"))?;
            target.push_str(verb);pending.copied=true;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:verb.len(),retained_capacity_bytes:target.capacity(),..Default::default()})?;cx.consume_fuel(1);return Ok(None)
        }
        if pending.operation.is_none(){
            let grant=cx.retained_grant();let copied=size_of::<semio_framework_job::Operation>()+size_of::<Option<u64>>();if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<copied||grant.maximum_depth==0{return Ok(None)}
            let Some(operation_id)=self.media.admit_typed_operation_slot(&*self.pending, &*self.tools)else{return Ok(None)};
            let revision=self.stores.store.content_revision_now();let base_revision=semio_framework_job::RevisionId(u64::from_be_bytes(revision[..8].try_into().unwrap()));let generation=semio_framework_job::Generation(self.stores.store.generation_now());
            let operation=semio_framework_job::Operation::new(operation_id,base_revision,generation,operation_id.0);
            self.tools.typed_operation_reservations[operation_id.0 as usize%ARTIFACT_LIVE_OUTPUT_SLOTS]=Some(operation_id.0);let pending=self.tools.pending_tool_lease_admission.as_mut().unwrap();pending.operation=Some(operation);pending.document_incarnation=Some(self.child_composition.document_incarnation);
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()})?;cx.consume_fuel(1);return Ok(None)
        }
        let pending=self.tools.pending_tool_lease_admission.as_mut().unwrap();
        if pending.lease.is_none(){
            let operation=pending.operation.unwrap();let key=ToolOperationKey{app_instance_id:pending.instance,document:ArtifactDocumentAuthority(pending.instance),operation_id:operation.operation,base_revision:operation.base_revision,generation:operation.generation};
            let lease=if keyed{self.tools.tool_cancellations.begin_keyed(&key,cx)?}else{self.tools.tool_cancellations.begin(&key,cx)?};
            *pending.lease=lease;return Ok(None)
        }
        if let Some(original)=pending.verb.as_ref(){
            let bytes=original.capacity();let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_release_bytes<bytes||grant.maximum_depth==0{return Ok(None)}
            drop(pending.verb.take());cx.consume_retained(RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(None)
        }
        if let Some(source)=pending.source.as_mut(){pending.returning=true;source.close_step(cx.original_source_parent()?,cx)?;if source.terminal_is_empty(){pending.source.take();}return Ok(None)}
        let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<size_of::<OriginalToolLeaseAdmission>()||grant.maximum_depth==0{return Ok(None)}
        let document_incarnation=self.tools.pending_tool_lease_admission.as_ref().and_then(|pending|pending.document_incarnation).ok_or_else(||ValueError::invariant("original lease lost its document incarnation"))?;let mut pending=self.tools.pending_tool_lease_admission.take().unwrap();let result=(pending.operation.take().unwrap(),pending.lease.take().unwrap(),semio_plugin_decl_views::CapturedDocumentIncarnation::capture(document_incarnation));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<OriginalToolLeaseAdmission>(),..Default::default()})?;cx.consume_fuel(1);Ok(Some(result))
    }

    /// 🎟️ Seals one genuine publication slot and keyed lease before a reserved producer receives source owners.
    pub fn admit_reserved_emit_producer(&mut self,verb:&str,meta:&ActionMeta,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<FrameworkReservedCommitPermit>,semio_framework_job::OriginalTurnFailure>{
        let proof=self.tools.qualified_tool_proof(&*self.stores, verb)?;
        if !matches!(proof,QualifiedToolView::FrameworkOwned(_)|QualifiedToolView::AppOwned(_)){return Err(plugin_sdk_fault("reserved producer lacks its exact registered publication proof").into())}
        let identity_limit = reserved_identity_limit(verb, proof.contract().max_output_bytes);
        let Some((operation,lease,document_incarnation))=self.admit_original_tool_lease(verb,meta,true,cx)?else{return Ok(None)};
        FrameworkReservedCommitPermit::new(operation,lease,document_incarnation,identity_limit).map(Some).map_err(Into::into)
    }

    /// 🔬️ Exercises real reserved slot admission without exporting private producer authority.
    #[cfg(any(test,feature="artifact-app-testing"))]
    pub fn test_reserved_emit_admission_case(&mut self, occupied: usize, meta: &ActionMeta,cx:&mut semio_framework_job::StepContext<'_>,next_turn:&mut dyn FnMut(&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_value::ValueError>) -> bool {
        let before = self.tools.typed_operation_reservations;
        for slot in 0..occupied { self.tools.typed_operation_reservations[slot] = Some((slot + 128) as u64); }
        let original = self.tools.typed_operation_reservations;
        let mut result = Ok(None);for _ in 0..4096{next_turn(cx).expect("the admission turn is funded");result= self.admit_reserved_emit_producer("cut", meta,cx) ;if !matches!(result,Ok(None)){break}}
        let admitted = match result {
            Ok(Some(permit)) => {
                let id = permit.operation.operation.0;
                let slot = id as usize % ARTIFACT_LIVE_OUTPUT_SLOTS;
                assert_eq!(slot, occupied);
                assert_eq!(self.tools.typed_operation_reservations[slot], Some(id));
                assert!(permit.lease.keyed);
                assert_eq!(permit.document_incarnation.value(),self.child_composition.document_incarnation);
                assert_eq!(permit.lease.key.operation_id, permit.operation.operation);
                assert_eq!(&self.tools.typed_operation_reservations[..occupied], &original[..occupied]);
                self.tools.release_reserved_emit_slot(id + ARTIFACT_LIVE_OUTPUT_SLOTS as u64);
                assert_eq!(self.tools.typed_operation_reservations[slot], Some(id));
                self.tools.finish_reserved_emit_producer(&mut self.pending,permit);
                assert_eq!(self.tools.typed_operation_reservations, original);
                true
            }

            Ok(None)|Err(_) => { assert_eq!(self.tools.typed_operation_reservations, original); false }
        };
        self.tools.typed_operation_reservations = before;
        admitted
    }

    /// 🧪️ Keeps cancelled worker completion tied to the actual original permit through handoff.
    #[cfg(any(test,feature="artifact-app-testing"))]
    pub async fn test_reserved_emit_cancelled_worker_handoff(&mut self,meta:&ActionMeta,grant:semio_framework_value::RetainedCloneGrant)->bool{
        fn now()->Option<u64>{Some(1)}
        let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(899),semio_framework_job::Generation(3),grant,now,u64::MAX,1_000_000);
        let mut permit=None;
        for _ in 0..4096{caller.turn(grant,|cx|{permit=self.admit_reserved_emit_producer("cut",meta,cx)?;Ok(())}).unwrap();if permit.is_some(){break}}
        let permit=permit.expect("original cut producer admission");let id=permit.operation.operation;permit.lease.cancel();
        let retained=permit.operation.operation==id&&self.tools.typed_operation_reservations[id.0 as usize%ARTIFACT_LIVE_OUTPUT_SLOTS]==Some(id.0);
        self.tools.finish_reserved_emit_producer(&mut self.pending,permit);caller.retire(grant);retained
    }

    /// 🧷️ Drives the stepped clipboard `cut` mount until its producer settles into its admitted operation, or `None` while the turns stay unfunded; `next_turn` starts each host turn the way the host births one per poll.
    #[cfg(any(test,feature="artifact-app-testing"))]
    pub async fn test_mount_reserved_cut(&mut self,meta:&ActionMeta,turns:usize,cx:&mut semio_framework_job::StepContext<'_>,next_turn:&mut dyn FnMut(&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_value::ValueError>)->Result<Option<semio_framework_job::Operation>,semio_framework_job::OriginalTurnFailure>{
        let contract=self.tools.qualified_tool_proof(&*self.stores,"cut")?.contract();
        let mut args=None;
        let mut finished=None;
        for _ in 0..turns{next_turn(cx)?;if self.advance_original_reserved_action("cut",&mut args,meta,contract,&mut finished,cx).await?{break}}
        Ok(finished)    }
}
