//! 🏂️ Staged `typed-command` members of the `instance-dispatch` use cases, as methods of the borrowed bundle (WP7 of the instance family).
//!
//! ⌨️ Typed command admission and start: roots capture, wire admission, import media and configuration commands.
use semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS;
use semio_plugin_decl_emission::{ActionMeta, Emit};
use semio_plugin_command::command_admission::{AdmittedToolCommand, CapturedDocumentIncarnation, PendingBoundedEmission, PendingLatestWinsCommand};
use semio_framework::{AppRole, Fault, FaultCode, FaultFrom, FaultOrigin, Media};
#[cfg(any(test, feature = "artifact-app-testing"))]
use std::sync::Arc;
use semio_plugin_decl_app::{ArtifactApp, ArtifactOwnedContextHandle};
use store::os_store::store_schema::ArtifactCommand;
use semio_plugin_decl_media::ArtifactOutputChunks;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use semio_plugin_decl_app::tool_contract::{ArtifactOwnedToolJobContext,ArtifactOwnedToolJobInputs,ArtifactOwnedToolJobRequest,ArtifactOwnedToolJobSnapshots,ArtifactToolCompletion};
use semio_plugin_decl_tool_records::ArtifactToolRawInput;
use pack::snapshot::ArtifactPack;
use semio_plugin_decl_views::child_view::ChildContentView;
use crate::dispatch_bundle::DispatchCtx;
use semio_framework_value::{DslValue, RetirementDemand, ValueError};
use semio_plugin_job::reserved_jobs::{FrameworkConfigurationBinaryJob, FrameworkConfigurationBinaryStage, QualifiedToolProof,QualifiedToolView};
use std::future::Future;
use semio_plugin_instance_extension::InstanceExtension;
use semio_framework::kernel::{InvocationResult, UiDirtyScope};
use std::mem::ManuallyDrop;
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use semio_plugin_retained_command_operation::typed_operation::{MountedTypedCommandFullOperation, PendingPublicationOutcome};
use semio_plugin_composition_publication::MountedTypedCommandFullOperationStage;
use protocol::OpText;
use semio_plugin_decl_views::PeerPresenceRoot;
use semio_plugin_reactor_app::PluginApp;
use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
use semio_plugin_operation::ToolCancellationLease;
use semio_plugin_instance_jobs::jobs_components::ToolOperations;
use semio_plugin_job::lifted_full_operation_job::{TypedCommandFullOperationJob, TypedCommandFullOperationPhase};
use semio_plugin_job::TypedCommandRoots;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_ui_contract::*;
use semio_plugin_instance_docs::docs_instance_root::artifact_handle_of;
use semio_plugin_instance_docs::docs_instance_root::viewer_read_only_fault;
use semio_plugin_instance_docs::docs_maintenance_ladder::removed;

impl<'ctx, A: ArtifactApp, M: store::ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> DispatchCtx<'ctx, A, M, X> {
    pub async fn dispatch_typed_command_inner(&mut self,source:&mut semio_plugin_command::command_admission::original_typed_command::OriginalTypedCommandSource<A>,tool_tag:&mut Option<semio_plugin_tool_machine::ToolTag>,metadata:&mut Option<ActionMeta>,commit_witness:bool,_identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure>{
        let result=self.admit_typed_command_inner(source,tool_tag,metadata,commit_witness,_identity,cx).await;
        if result.is_err()||cx.is_cancelled(){self.report_unadmitted_command(source);}
        result
    }

    /// 📭️ Tells the app, or the watcher of the operation already reserved for it, that a command still held here never
    /// became a mounted operation.
    fn report_unadmitted_command(&mut self,source:&semio_plugin_command::command_admission::original_typed_command::OriginalTypedCommandSource<A>){
        let (Some(command),Ok(meta))=(source.command.as_ref(),source.metadata())else{return};
        let learns=match source.operation{
            Some(operation)=>semio_plugin_retained_command_operation::typed_operation::operation_retired(meta.instance_id,operation.operation.0),
            None=>A::command_admitted(command,meta.instance_id,meta.view_state.as_deref().and_then(|view|view.window_id.as_deref()),None),
        };
        if learns{let _=self.tools.typed_ui_outbox.push(semio_framework::kernel::UiDirtyScope::Full);}
    }

    /// 🎫️ One funded step of admitting a typed command and handing it to its pending owner.
    async fn admit_typed_command_inner(&mut self,source:&mut semio_plugin_command::command_admission::original_typed_command::OriginalTypedCommandSource<A>,tool_tag:&mut Option<semio_plugin_tool_machine::ToolTag>,metadata:&mut Option<ActionMeta>,commit_witness:bool,_identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure>{
        if !source.admit(cx)?{cx.note_silent_gate("typed-dispatch#source-admit-pending",None);return Ok(None)}
        if source.receipt.is_some(){let advanced=source.advance_receipt(cx)?;if advanced.is_none(){cx.note_silent_gate("typed-dispatch#receipt-advance-pending",None);}return Ok(advanced)}
        if !source.capture_metadata(metadata,cx)?{cx.note_silent_gate("typed-dispatch#metadata-capture-pending",None);return Ok(None)}
        let meta=source.metadata()?;
        meta.admit_document_revision(&self.stores.store.content_revision_now(),self.tools.live_runtime_instance_id)?;
        if self.tools.live_runtime_instance_id!=Some(meta.instance_id){return Err(plugin_sdk_fault("typed command does not belong to its original mounted app instance").into())}
        let admission=source.admission.as_ref().ok_or_else(||plugin_sdk_fault("typed source has no exact admitted wire"))?;
        self.media.require_complete_tool_operation_pipeline(admission)?;
        let command=source.command.as_ref().ok_or_else(||plugin_sdk_fault("typed source has no original command"))?;
        let verb=A::command_id(command).await;
        if admission.verb!=verb{return Err(plugin_sdk_fault("typed source changed its admitted command identity").into())}
        if let Some(fault)=self.ingest.document_loading_refusal(&*self.tools,verb,X::admitted_while_loading(verb)){return Err(fault.into())}
        let QualifiedToolProof::AppOwned(registration)=&admission.proof else{return Err(plugin_sdk_fault("typed admission requires its registered original application producer").into())};
        let ordinary=(registration.latest_wins_target)(command.as_ref()).is_none();
        if source.operation.is_none(){
            use semio_plugin_decl_app::{ChildPublicationFence, LiveParentRequirement};
            let active = self.tool_runs.child_publication_parent_context();
            let capture_parent = |parent| {
                if !self.tool_machines.child_publication_gesture_clear(None) { return Err(plugin_sdk_fault("retained child requires no open or unsettled gesture")); }
                let epoch = self.tool_machines.gesture_admission_epoch;
                if epoch == u64::MAX { return Err(plugin_sdk_fault("gesture admission epoch exhausted")); }
                Ok(ChildPublicationFence::live(parent, epoch))
            };
            let parent_run_authority = match A::command_live_parent_requirement(verb) {
                LiveParentRequirement::None => None,
                LiveParentRequirement::Required => Some(capture_parent(active.ok_or_else(|| plugin_sdk_fault("retained child requires a live mutating ToolRun parent"))?.1)?),
                LiveParentRequirement::WhenActive(tool_id) => match active {
                    Some((active_tool, parent)) if active_tool == tool_id => Some(capture_parent(parent)?),
                    _ => Some(ChildPublicationFence::NoMatchingParent { tool_id, next_run: self.tool_runs.next_run }),
                },
            };
            let outbound_binding=self.stores.store.original_actor_binding()?;
            if source.picker_custody==Some(true) && outbound_binding.is_none(){return Err(plugin_sdk_fault("picker custody requires a live bound actor Port").into())}
            let Some(operation_id)=self.media.admit_typed_operation_slot(&*self.pending,&*self.tools)else{cx.note_silent_gate("typed-dispatch#operation-slot-unavailable",None);return Ok(None)};
            let revision=self.stores.store.content_revision_now();let generation=semio_framework_job::Generation(self.stores.store.generation_now());let base_revision=semio_framework_job::RevisionId(u64::from_be_bytes(revision[..8].try_into().unwrap()));let operation=semio_framework_job::Operation::new(operation_id,base_revision,generation,operation_id.0);
            let bytes=size_of::<semio_framework_job::Operation>()+(if parent_run_authority.is_some(){size_of::<Option<semio_plugin_decl_app::ChildPublicationFence>>()}else{0})+size_of::<Option<Option<[u8;32]>>>()+size_of::<Option<u64>>()+if source.host_event{size_of::<Option<u64>>()}else{0};let p=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};
            if !cx.is_cancelled()&&!cx.should_yield()&&cx.fuel_remaining()>=1&&p.fits(cx.retained_grant()){cx.consume_retained(p)?;cx.consume_fuel(1);source.operation=Some(operation);source.parent_run_authority=parent_run_authority;source.outbound_binding=Some(outbound_binding);if source.host_event{self.host_events.host_event_operations.insert(operation_id.0);}self.tools.typed_operation_reservations[operation_id.0 as usize%ARTIFACT_LIVE_OUTPUT_SLOTS]=Some(operation_id.0);let meta=source.metadata()?;if A::command_admitted(command,meta.instance_id,meta.view_state.as_deref().and_then(|view|view.window_id.as_deref()),Some(operation_id.0)){semio_plugin_retained_command_operation::typed_operation::watch_operation(meta.instance_id,operation_id.0);}}else{cx.note_silent_gate("typed-dispatch#operation-capture-unpaid",None);}return Ok(None)
        }
        if source.outbound_binding != Some(self.stores.store.original_actor_binding()?) { return Err(plugin_sdk_fault("typed command actor Port binding changed").into()) }
        let operation=source.operation.unwrap();let id=operation.operation.0;
        if !self.tools.latest_wins_commands.can_insert(id)||self.tools.typed_operation_reservations[id as usize%ARTIFACT_LIVE_OUTPUT_SLOTS]!=Some(id){return Err(plugin_sdk_fault("typed pending source lost its original fixed registry reservation").into())}
        let document_incarnation=self.child_composition.document_incarnation;
        let revision=self.stores.store.content_revision_now();let generation=self.stores.store.generation_now();let base=u64::from_be_bytes(revision[..8].try_into().unwrap());let operation=if operation.generation.0==generation&&operation.base_revision.0==base{operation}else{let recaptured=semio_framework_job::Operation::new(operation.operation,semio_framework_job::RevisionId(base),semio_framework_job::Generation(generation),id);source.operation=Some(recaptured);recaptured};
        let receipt=semio_plugin_job::original_emission::OriginalEmissionReceipt::capture(operation,cx)?;
        let body=source.original_body()?;let decoder=source.original_decoder()?;let binding=source.original_binding()?;
        let mut pending=None;
        if source.handoff(cx,&mut pending,&mut *self.tool_machines,tool_tag,|source|PendingLatestWinsCommand{
            mounted_origin:source.mounted_origin.flatten(),parent_run_authority:source.parent_run_authority,command:ManuallyDrop::new(source.command.take()),command_retirement:Default::default(),admission:source.admission.take(),meta:ManuallyDrop::new(source.metadata.take()),original_caller:ManuallyDrop::new(source.caller.take()),original_body:body,original_decoder:decoder,metadata_retirement:Default::default(),context_view:ManuallyDrop::new(None),context_ready:false,operation,admission_generation:operation.generation.0,document_incarnation:CapturedDocumentIncarnation::capture(document_incarnation),retain_composed_result:false,commit_witness,window_selection:source.window_selection.unwrap_or(false),picker_custody:source.picker_custody.unwrap_or(false),outbound_binding:source.outbound_binding.flatten(),source_identity:binding,revision,lease:None,cancellation_retirement:None,key_copy:None,key:None,lookup_started:false,accepted:ordinary,restarting:false,closing:false,receipt:None,fault:ManuallyDrop::new(None),refusal:None,fault_retirement:None,children:ManuallyDrop::new(None),children_generation:0,children_retirement:None,original_read_wake:ManuallyDrop::new(None),original_read_authority:ManuallyDrop::new(None),original_context:ManuallyDrop::new(None),sealed_context:ManuallyDrop::new(None),context_frontier:None,cancel_requested:false,bounded:ManuallyDrop::new(None),construction:Default::default(),
        })?{let pending=pending.unwrap();let resumable=pending.admission.as_ref().is_some_and(|admission|matches!(admission.proof.contract().shape,semio_framework::ToolExecutionShape::Resumable));self.tools.latest_wins_commands.insert_admitted(id,pending);self.tools.operation_progress_retired|=resumable;self.tools.latest_wins_order.push(id).expect("original typed FIFO reservation");source.receipt=Some(receipt);}else{cx.note_silent_gate("typed-dispatch#handoff-pending",None);}
        Ok(None)
    }

    /// 🪟️ Captures the command's exact window config input, defaulting to the dispatching window.
    /// A declared target must match a registered roster entry. Publication checks write lanes separately.
    pub async fn capture_window_config_authority(&mut self, command: &A::Command, meta: &ActionMeta) -> Result<Option<semio_plugin_window_config::WindowConfigAuthority>, Fault> {
        let view = meta.view_state.as_deref();
        let verb = A::command_id(command).await;
        let target = A::retained_typed_window_config_target(verb, command, view)?;
        let registry = &mut self.stores.window_config_store;
        match target {
            Some((id, kind)) => registry.capture_for_target(view, id, kind).await.map(Some),
            None => registry.capture(view).await,
        }
    }

    /// 📸️ The roots one typed command runs against, captured once and identically for the shell lane
    /// that mounts the operation ([`Self::start_typed_command_operation`]) and for the agent lane's prepare
    /// phase that only previews it ([`Self::preview_addressed_action`]) — so the two lanes can never run
    /// the same verb against different state.
    pub async fn capture_typed_command_roots(&mut self, command: &A::Command, meta: &ActionMeta) -> Result<TypedCommandRoots<A>, Fault> {
        self.as_render().refresh_cache().await?;
        let (snapshot, config, history) = self.history.command_cache_inputs();
        let canonical_base_revision = self.stores.store.content_revision();
        let window_config_authority = self.capture_window_config_authority(command, meta).await?;
        let targeted_window_transient_view = match A::retained_window_transient_target(command, meta.view_state.as_deref())? {
            Some((window_id, expected_kind)) => {
                let view = meta.view_state.as_deref().ok_or_else(|| plugin_sdk_fault("targeted window transient capture requires an exact ViewModel roster"))?;
                let window = view.window_instances.iter().find(|window| window.id == window_id).ok_or_else(|| plugin_sdk_fault("targeted window transient capture requires an attached window instance"))?;
                if window.window_kind_id != expected_kind {
                    return Err(plugin_sdk_fault("targeted window transient capture does not match the command owner's expected window kind"));
                }
                Some(view.scope_window_instance(window_id).ok_or_else(|| plugin_sdk_fault("targeted window transient capture lost its attached window instance"))?)
            }
            None => None,
        };
        let window_transient_authority = self.stores.window_transient_store.capture(targeted_window_transient_view.as_deref().or(meta.view_state.as_deref()))?;
        Ok(TypedCommandRoots {
            snapshot,
            config,
            history,
            children: std::sync::Arc::new(ChildContentView::clone(&self.child_composition.child_content_root)),
            draft_snapshot: self.stores.draft_store.snapshot_root(),
            interaction_state: self.stores.interaction_store.snapshot_root(),
            interaction_hover: self.interaction.interaction_hover.clone(),
            presence_peers: self.stores.presence_store.peers_root(),
            transient: self.stores.transient_store.current_root(),
            peer_presence: std::sync::Arc::clone(self.roster.peer_presence.as_ref().ok_or_else(||plugin_sdk_fault("peer presence root retired before command capture"))?),
            canonical_base_revision,
            base_revision: semio_framework_job::RevisionId(u64::from_be_bytes(canonical_base_revision[..8].try_into().expect("revision lane width"))),
            generation: semio_framework_job::Generation(self.stores.store.generation()),
            config_generation: self.stores.config_store.generation(),
            draft_generation: self.stores.draft_store.generation(),
            presence_generation: self.stores.presence_store.generation().await,
            transient_generation: self.stores.transient_store.generation().await,
            window_config_authority,
            window_transient_authority,
        })
    }

    /// 🧪️ Observes actual capture authority without exposing production dispatch preparation.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub async fn test_capture_presence_roots(&mut self, command: &A::Command, meta: &ActionMeta) -> Result<(std::sync::Arc<PeerPresenceRoot>, std::sync::Arc<store::os_store::presence::PresencePeersRoot<A::Presence>>), Fault> {
        let TypedCommandRoots { peer_presence, presence_peers, .. } = self.capture_typed_command_roots(command, meta).await?;
        Ok((peer_presence, presence_peers))
    }

    /// 🧵️ Advances one stepped typed mount of the pending keyed command: its shared child content is admitted first and stays resident in the pending owner across unfunded turns, then the gesture slot is funded, the roots are captured and the worker is mounted in one turn. `Ok(false)` leaves every source owner untouched for the next funded turn; `Ok(true)` means the worker is mounted and the pending owner holds nothing but its metadata.
    pub async fn start_typed_command_operation(
        &mut self,
        pending:&mut PendingLatestWinsCommand<A>,
        cx:&mut semio_framework_job::StepContext<'_>) -> Result<bool, Fault> {
        let operation_id=pending.operation.operation;
        let (metadata,original_caller,original_body,original_decoder,context_view)=(&mut pending.meta,&mut pending.original_caller,pending.original_body,pending.original_decoder,&mut pending.context_view);
        let meta=metadata.as_ref().ok_or_else(||plugin_sdk_fault("typed worker requires its original retained metadata"))?;
        assert!(self.tools.tool_operations.can_insert(operation_id.0), "typed worker handoff retains its exact empty operation slot");
        assert_eq!(self.tools.typed_operation_reservations[operation_id.0 as usize % ARTIFACT_LIVE_OUTPUT_SLOTS], Some(operation_id.0), "worker handoff owns its exact pending reservation");
        if !pending.admission.as_ref().is_some_and(|admission|matches!(&admission.proof,QualifiedToolProof::AppOwned(_))){return Err(plugin_sdk_fault("typed worker handoff requires its exact registered application producer"));}
        if pending.admission.as_ref().is_some_and(|admission|matches!(admission.proof.contract().shape,semio_framework::ToolExecutionShape::BoundedOneShot)){return self.run_bounded_one_shot(pending,cx).await}
        if !self.ingest.snapshot_read_headroom(&mut *self.stores,&mut *self.interaction,0,cx).map_err(|failure|plugin_sdk_fault(failure.diagnostic()))?{return Ok(false)}
        if !self.ingest.snapshot_read_headroom(&mut *self.stores,&mut *self.interaction,2,cx).map_err(|failure|plugin_sdk_fault(failure.diagnostic()))?{return Ok(false)}
        if !self.ingest.snapshot_read_headroom(&mut *self.stores,&mut *self.interaction,3,cx).map_err(|failure|plugin_sdk_fault(failure.diagnostic()))?{return Ok(false)}
        if !self.ingest.snapshot_read_headroom(&mut *self.stores,&mut *self.interaction,4,cx).map_err(|failure|plugin_sdk_fault(failure.diagnostic()))?{return Ok(false)}
        if pending.children.is_none(){
            *pending.children=crate::original_emission::admit_child_content(&self.child_composition.child_content_root,cx).map_err(|_|plugin_sdk_fault("typed mount child content capture was refused"))?;
            pending.children_generation=self.child_composition.child_content_generation;
            return Ok(false);
        }
        if pending.children_generation!=self.child_composition.child_content_generation{return Err(plugin_sdk_fault("typed mount child content changed before its worker mounted"));}
        if pending.admission.as_ref().is_some_and(|admission| matches!(&admission.proof,QualifiedToolProof::AppOwned(registration) if registration.permits_document_original_read())) && pending.original_read_wake.is_none() {
            semio_plugin_decl_original_read::DocumentOriginalReadWake::admit(&mut *pending.original_read_wake,cx).map_err(|failure|plugin_sdk_fault(failure.diagnostic()))?;
            return Ok(false);
        }
        if pending.original_read_authority.is_none() && pending.sealed_context.is_none() && pending.original_context.as_ref().is_none_or(|context| !context.has_document_original_read()) {
            if let Some(QualifiedToolProof::AppOwned(registration)) = pending.admission.as_ref().map(|admission| &admission.proof) {
                if registration.permits_document_original_read() {
                    let host = semio_plugin_reactor_tasks::tasks_extension_continuation::host_for_instance(meta.instance_id);
                    let document = &self.stores.store.envelope().id;
                    let admission = semio_plugin_decl_original_read::DocumentOriginalReadAdmission::for_tool(registration, meta.instance_id, &host, document, pending.operation, pending.revision, pending.original_read_wake.as_ref(), (cx.operation(), cx.generation()))
                        .ok_or_else(|| plugin_sdk_fault("typed original document read requires its qualified mounted host and document"))?;
                    let bytes = std::mem::size_of::<Option<semio_plugin_decl_original_read::DocumentOriginalReadAuthority>>();
                    let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
                    if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
                    let Some((turn, _)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| {
                        if !effect.performed(1)? { return Ok::<_, ValueError>(semio_framework_value::RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }); }
                        *pending.original_read_authority = Some(admission.capture());
                        Ok(semio_framework_value::RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 })
                    }).map_err(FaultFrom::into_fault)? else { return Ok(false) };
                    semio_framework_job::receive_original_retained_work(cx, turn.map_err(FaultFrom::into_fault)?).map_err(|failure| plugin_sdk_fault(failure.diagnostic()))?;
                    return Ok(false);
                }
            }
        }
        let gesture = if pending.original_context.is_none() && pending.sealed_context.is_none() {
            if pending.parent_run_authority.is_some_and(|fence| !fence.allows_artifact(self.tool_runs.child_publication_parent_context(), self.tool_runs.next_run, |epoch| {
                self.tool_machines.gesture_admission_epoch == epoch && self.tool_machines.child_publication_gesture_clear(None)
            })) { return Err(plugin_sdk_fault("retained child was overtaken by a tool run or gesture admission").into()); }
            let bytes = std::mem::size_of::<Option<ArtifactOwnedToolJobContext<A>>>() + std::mem::size_of::<Option<[u64; 4]>>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() < 2 || !cx.retained_work_can_enter(demand) { return Ok(false); }
            let mut gesture_grant=cx.retained_grant();
            if gesture_grant.maximum_items < 3 || gesture_grant.maximum_copy_bytes < bytes + std::mem::size_of::<u64>() { return Ok(false); }
            gesture_grant.maximum_items -= 1;
            gesture_grant.maximum_copy_bytes -= bytes;
            let gesture_base=self.stores.store.content_revision();
            let Some((admitted,performed))=({let mut render=self.as_render();cx.with_original_effect(gesture_grant,|_,effect|render.admit_gesture_slot(operation_id.0,&gesture_base,meta,effect)).map_err(|failure|plugin_sdk_fault(failure.to_string()))?})else{return Ok(false)};
            let (gesture,gesture_progress)=admitted?;
            cx.consume_retained(gesture_progress).map_err(FaultFrom::into_fault)?;
            cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
            Some(gesture)
        } else { None };
        let command=pending.command.as_ref().ok_or_else(||plugin_sdk_fault("typed mount lost its original command"))?;
        let admission=pending.admission.as_ref().ok_or_else(||plugin_sdk_fault("typed mount lost its exact admitted wire"))?;
        let cancellation_lease=pending.lease.as_ref().ok_or_else(||plugin_sdk_fault("typed mount lost its cancellation lease"))?;
        if pending.children.is_none(){return Err(plugin_sdk_fault("typed mount lost its captured child content"))}
        let verb = admission.verb.clone();
        let ordinary_serial=matches!(&admission.proof,QualifiedToolProof::AppOwned(registration) if (registration.latest_wins_target)(command.as_ref()).is_none());
        let TypedCommandRoots {
            snapshot,
            config,
            history,
            children,
            draft_snapshot,
            interaction_state,
            interaction_hover,
            presence_peers,
            transient,
            peer_presence,
            canonical_base_revision,
            base_revision,
            generation,
            config_generation,
            draft_generation,
            presence_generation,
            transient_generation,
            window_config_authority,
            window_transient_authority,
        } = self.capture_typed_command_roots(command.as_ref(), meta).await?;
        let captured_frontier = [config_generation, draft_generation, presence_generation, transient_generation];
        if pending.context_frontier.is_some_and(|frontier| frontier != captured_frontier) {
            return Err(plugin_sdk_fault("typed original context frontier changed before worker admission"));
        }
        let captured = pending.original_context.as_ref().or_else(|| pending.sealed_context.as_ref().map(|handle| handle.get()));
        if let Some(context) = captured {
            fn same_config(a: Option<&semio_plugin_window_config::WindowConfigSnapshot>, b: Option<&semio_plugin_window_config::WindowConfigSnapshot>) -> bool {
                match (a, b) { (None, None) => true, (Some(a), Some(b)) => a.window_id() == b.window_id() && a.window_kind_id() == b.window_kind_id() && a.generation() == b.generation() && a.revision() == b.revision(), _ => false }
            }
            fn same_transient(a: Option<&semio_plugin_window_transient::window_transient::WindowTransientSnapshot>, b: Option<&semio_plugin_window_transient::window_transient::WindowTransientSnapshot>) -> bool {
                match (a, b) { (None, None) => true, (Some(a), Some(b)) => a.window_id() == b.window_id() && a.window_kind_id() == b.window_kind_id() && a.generation() == b.generation() && a.document_generation() == b.document_generation(), _ => false }
            }
            if context.canonical_base_revision != canonical_base_revision
                || context.children.identity_digest() != children.identity_digest()
                || !same_config(context.window_config.as_ref(), window_config_authority.as_ref().map(|authority| &authority.snapshot))
                || !same_transient(context.window_transient.as_ref(), window_transient_authority.as_ref().map(|authority| &authority.snapshot))
            {
                return Err(plugin_sdk_fault("typed original context roots changed before worker admission"));
            }
        }
        let parent_document_id = self.stores.store.envelope().id.clone();
        let seed_handle = artifact_handle_of(&format!("{}/{}/{verb}/{}", meta.instance_id, self.tools.tool_controller_id(), base_revision.0)).await;
        let operation = semio_framework_job::Operation::new(operation_id, base_revision, generation, (seed_handle.0 as u64) ^ ((seed_handle.0 >> 64) as u64));
        if cancellation_lease.key.base_revision!=base_revision||cancellation_lease.key.generation!=generation{return Err(plugin_sdk_fault("typed mount frontier moved past its revision-bound cancellation lease"));}
        let payload_schema_id = admission.proof.schema_id();
        let qualified_key = admission.proof.key();
        let publication_lanes = admission.proof.publication_lanes();
        let completion = ArtifactToolCompletion::<A>::new();
        let app_owned_retained_route = matches!(&admission.proof, QualifiedToolProof::AppOwned(_));
        let output_chunks = ArtifactOutputChunks::new(admission.proof.contract().max_output_bytes);
        let owned_context = if let QualifiedToolProof::AppOwned(registration) = &admission.proof {
          if pending.original_context.is_none() && pending.sealed_context.is_none() {
            let presence_local = self.stores.presence_store.local_read().map_err(Fault::from)?;
            let context_bytes = std::mem::size_of::<Option<ArtifactOwnedToolJobContext<A>>>() + std::mem::size_of::<Option<[u64; 4]>>();
            let mut capture_grant = cx.retained_grant();
            if capture_grant.maximum_items == 0 || capture_grant.maximum_copy_bytes < context_bytes || cx.fuel_remaining() == 0 {
                return Err(plugin_sdk_fault("typed original context placement lost its reserved Source grant"));
            }
            capture_grant.maximum_items -= 1;
            capture_grant.maximum_copy_bytes -= context_bytes;
            let capture_fuel = cx.fuel_remaining() - 1;
            let deadline = cx.original_absolute_deadline_us();
            let mut original_tool_run = None;
            let child_generation = pending.children_generation;
            cx.with_original_work_loan(capture_fuel, deadline, |cx| {
                cx.with_retained_loan(capture_grant, |cx| {
                    original_tool_run = self.tool_runs.capture_original_view_for(meta.view_state.as_deref().and_then(|view| view.window_id.as_deref()), child_generation, cx)?;
                    Ok(())
                })
            }).map_err(|failure| plugin_sdk_fault(failure.diagnostic()))?;
            let original = ArtifactOwnedToolJobContext::new(
                meta.instance_id,
                context_view.take().map(semio_plugin_decl_emission::ViewLease::into_arc),
                canonical_base_revision,
                draft_generation,
                transient_generation,
                ArtifactOwnedToolJobSnapshots {
                    children: std::sync::Arc::clone(&children),
                    draft: std::sync::Arc::clone(&draft_snapshot),
                    transient: std::sync::Arc::clone(&transient),
                    window_config: window_config_authority.as_ref().map(|authority| authority.snapshot.try_duplicate()).transpose().map_err(|error| error.into_fault())?,
                    window_transient: window_transient_authority.as_ref().map(|authority| authority.snapshot.try_duplicate()).transpose().map_err(|error| error.into_fault())?,
                },
            )
            .with_source_issuers(&self.stores.draft_store, &self.stores.transient_store)
            .with_presence(presence_local, std::sync::Arc::clone(&presence_peers), self.stores.presence_store.peer_retirement_factory())
            .with_original_tool_run(original_tool_run)
            .with_provisional(self.tool_machines.provisional_values(), self.tool_machines.provisional_generation())
            .with_gesture(gesture.expect("new context retains its original gesture"));
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: context_bytes, ..Default::default() };
            cx.consume_retained(progress).map_err(FaultFrom::into_fault)?;
            cx.consume_fuel(1);
            *pending.original_context = Some(original);
            pending.context_frontier = Some(captured_frontier);
            return Ok(false);
          }
          if let Some(original) = pending.original_context.as_mut() {
            if original.canonical_base_revision != canonical_base_revision || original.draft_generation != draft_generation || original.transient_generation != transient_generation {
                return Err(plugin_sdk_fault("typed original context frontier changed before worker admission"));
            }
            if registration.permits_document_original_read() && !original.has_document_original_read() {
                let grant = cx.retained_grant();
                let Some((turn, _)) = cx.with_original_source_effect(grant, |_, effect| {
                    let result = original.install_document_original_read(&mut *pending.original_read_authority, effect);
                    Ok::<_, ValueError>(semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_work() })
                }).map_err(FaultFrom::into_fault)? else { return Ok(false) };
                let step = semio_framework_job::receive_original_retained_work(cx, turn.map_err(FaultFrom::into_fault)?).map_err(|failure| plugin_sdk_fault(failure.diagnostic()))?;
                if !matches!(step, RetainedCloneStep::Complete(_)) { return Ok(false); }
            }
            if !ArtifactOwnedContextHandle::stage_original_step(&mut *pending.original_context, &mut *pending.sealed_context, cx).map_err(|failure| plugin_sdk_fault(failure.diagnostic()))? { return Ok(false); }
          }
          let context = pending.sealed_context.as_mut().expect("staged original context remains owned");
          if !context.advance_admission(cx).map_err(|failure| plugin_sdk_fault(failure.diagnostic()))? { return Ok(false); }
          Some(())
        } else { None };
        let mut request_snapshot_read = if app_owned_retained_route { Some(self.stores.store.snapshot_read().map_err(FaultFrom::into_fault)?) } else { None };
        let mut request_window_config = if app_owned_retained_route { window_config_authority.as_ref().map(|authority| authority.snapshot.try_duplicate()).transpose().map_err(|error| error.into_fault())? } else { None };
        let mut identity_observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| !cancellation_lease.token.is_cancelled_now() && !cancellation_lease.publication_claim.is_cancelled();
        let identity = semio_framework_value::NativeEncodeControl::new(admission.proof.contract().max_output_bytes.saturating_add(store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES), &mut identity_observer).pause().map_err(|(error,_)| plugin_sdk_fault(error.to_string()))?;
        drop(identity_observer);
        completion.install_authoring_identity(identity, &cancellation_lease)?;
        let command=pending.command.take().expect("typed mount keeps its original command until every fallible step passed");
        let admission=pending.admission.take().expect("typed mount keeps its exact admitted wire until every fallible step passed");
        let cancellation_lease=pending.lease.take().expect("typed mount keeps its cancellation lease until every fallible step passed");
        let captured_children=pending.children.take().expect("typed mount keeps its captured child content until every fallible step passed");
        let mut retained_wire = Some(admission.raw_wire);
        let producer_request = Some(ArtifactOwnedToolJobRequest::new(ArtifactOwnedToolJobInputs {
            source_binding: semio_framework::action_bus::OriginalToolSourceBinding::borrow(cx),
                picker_custody:pending.picker_custody,
                retained:self.mounted_policy.maintenance,
                command: semio_plugin_decl_app::tool_contract::ArtifactOriginalToolCommand::from_admitted_op_binary(command,retained_wire.as_ref().expect("original typed wire remains retained"),semio_framework::action_bus::OriginalToolSourceBinding::borrow(cx)),
                input: retained_wire.take(),
                checkpoint: None,
                operation,
                controller_id: qualified_key.controller_id,
                tool_id: qualified_key.tool_id,
                payload_schema_id,
                contract: admission.proof.contract(),
                decoded_items: admission.decoded_items,
                app_instance_id: meta.instance_id,
                parent_document_id,
                canonical_base_revision,
                authoring_seed: self.stores.authoring_seed(&meta.actor),
                snapshot,
                snapshot_read: request_snapshot_read.take().expect("app-owned route retains its request snapshot read"),
                config,
                window_config: request_window_config.take(),
                history,
                interaction_state,
                interaction_hover: std::sync::Arc::new(interaction_hover),
                context: { owned_context.expect("app-owned route retains its original admitted context"); pending.sealed_context.take().expect("sealed original context remains owned") },
                instance_operation_owner: self.tools.instance_operation_owner.clone(),
                output_chunks: output_chunks.clone(),
                completion: completion.clone(),
            }));
        let session=None;let session_rejected=None;
        self.tools.tool_operations.insert_admitted(
            operation_id.0,
            Box::new(MountedTypedCommandFullOperation {
                verb: verb.clone(),
                meta: metadata.take().unwrap(),
                operation,
                mounted_origin:pending.mounted_origin,
                source_identity:semio_framework_job::OriginalSourceBinding::borrow(cx),
                original_emission_caller:original_caller.take(),original_emission_decoder:Some(original_decoder),original_emission_body:Some(original_body),
                document_incarnation: Some(pending.document_incarnation), genesis_committed_incarnation: None, archive_committed_incarnation: None, canonical_revision: canonical_base_revision,
                artifact_generation: generation.0,
                config_generation,
                draft_generation,
                presence_generation,
                transient_generation,
                window_config_authority,
                window_transient_authority,
                publication_lanes,
                contract: Some(admission.proof.contract()),
                session,
                session_rejected,
                producer_source: producer_request.as_ref().map(|request|request.source_binding),
                producer_request,
                producer_request_retirement: None,
                original_read_wake: pending.original_read_wake.take(),
                original_read_wake_retirement: None,
                reserved_producer: None,
                reserved_construction: Default::default(),
                completion: Some(completion),
                completion_retirement:None,
                publication_retirement:None,
                output_retirement:None,raw_input: None,
                output_chunks: Some(output_chunks),
                cancellation_lease: Some(cancellation_lease),
                identity: None,
                identity_progress: semio_framework_value::native_encoding::NativeEncodeProgress { completed: 0, total: 0, owned_bytes: 0 },
                worker_semantic_pending: false,
                worker_outcome_pending: false,
                worker_fault_capture: None,
                terminal_seen: false,
                worker_resume_pending: false,
                publication: None,
                tool_stage:semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Capture,tool_press_result:None,pending_artifact_publication:None,publication_failure:Default::default(), pending_stream_abort:None,stream_abort_resident:Default::default(), stream_abort_completed:false, pending_publication_outcome:PendingPublicationOutcome::new(),pending_window_config_receipt:None,cancellation_retirement:None,
                pending_child_publication: None,
                owned_child_group: None,
                owned_child_committed: false,
                owned_child_result_pending: false, committed_witness: None, admission_generation: pending.admission_generation, picker_custody: pending.picker_custody, outbound_binding: pending.outbound_binding, retain_composed_result: pending.retain_composed_result,
                parent_run_authority:pending.parent_run_authority,captured_child_content: Some(captured_children),
                captured_child_content_generation: self.child_composition.child_content_generation,
                page_publication:semio_plugin_retained_command_operation::typed_operation::MountedPagePublication::with_receipts(pending.commit_witness,pending.window_selection),result_page:None,
                diagnostics:None,
                result_page_presented: false,
                result_sequence: 0,
                publication_progress: 0,
                publication_checkpoint: None,
                publication_ownership_progress: None,
                original_retirement_receipt:None,
                publication_recovery_scope:None,
                actor_capture: None,actor_capture_pending:semio_plugin_mounted_owner::actor_capture::ActorCapture::new(),
                publication_stall_streak: 0,
                ui_pending: false,
                progress: None,
                progress_pending: matches!(admission.proof.contract().shape, semio_framework::ToolExecutionShape::Resumable),
                user_cancel_requested: false,
                published_artifact: false,
                published_config: false,
                published_window_config: false,
                command_logged: false,
                interaction_revalidated: false, ordinary_serial,
                terminal_fault: None,
                retained_close_fault: None, retained_close_fault_retirement:None,retained_close_fault_refusal:None,
                stage: MountedTypedCommandFullOperationStage::Worker,
            }),
        );
        self.tools.typed_operation_reservations[operation_id.0 as usize % ARTIFACT_LIVE_OUTPUT_SLOTS] = None;
        if let QualifiedToolProof::FrameworkOwned(mut alias)|QualifiedToolProof::AppOwned(mut alias)=admission.proof{
            while !alias.terminal_is_empty(){
                let demand=alias.close_demands(cx.retained_grant().maximum_copy_bytes).map_err(|error|plugin_sdk_fault(error.to_string()))?;
                let before=(cx.retained_progress(),cx.fuel_remaining());
                semio_plugin_job::original_steps::retired(cx,demand,|effect|alias.close_step(effect)).map_err(|_|plugin_sdk_fault("typed operation admission proof refused its original close"))?;
                if (cx.retained_progress(),cx.fuel_remaining())==before{std::mem::forget(alias);return Err(plugin_sdk_fault("typed operation admission proof could not be retired within this turn's funded floor"))}
            }
        }
        Ok(true)
    }

    /// 🕰️ One funded step of `PluginApp::import_media`: `None` until the stepped preparation and reserved mount have all been funded.
    ///
    /// 🔒️ Contract §2.3 clause 1 — `import` is not a string action (see `VIEWER_REJECTED_ACTION_IDS`'s
    /// own doc), so it is guarded here instead of `dispatch_action`.
    pub async fn dispatch_import_media(&mut self,port:&str,media:&mut Option<Media>,meta:&ActionMeta,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure>{
        if A::ROLE==AppRole::Viewer{return Err(viewer_read_only_fault("import").into())}
        let mut finished=None;
        if !self.advance_original_reserved_media(port,media,meta,&mut finished,cx).await?{return Ok(None)}
        let operation=finished.ok_or_else(||plugin_sdk_fault("media import settled without its operation"))?;
        Ok(Some(self.reserved_started_result("import-media",meta,operation).await))
    }

    /// 🧮️ B1: dispatches a binary-encoded `store::os_store::store_schema::ArtifactCommand<A::ConfigMutation>` against
    /// the config store — real work for `AppCommand::ConfigCommand` (replaces the deleted
    /// `apply_config_bytes` whole-record-replace legacy path).
    pub async fn dispatch_config_command_inner(&mut self,command_bytes:&mut Vec<u8>,meta:&ActionMeta,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure>{
        if self.pending.pending_configuration_source.is_some_and(|source|!source.matches(cx)){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"configuration source refused different original roots or clock").into())}
        if self.pending.pending_configuration_rejected{self.tools.close_configuration_failure(&mut self.pending,cx,self.mounted_policy.close).map_err(semio_framework_job::OriginalTurnFailure::from)?;return Ok(None)}
        if cx.is_cancelled(){if self.pending.pending_configuration_source.is_some(){self.pending.pending_configuration_rejected=true;self.tools.close_configuration_failure(&mut self.pending,cx,self.mounted_policy.close).map_err(semio_framework_job::OriginalTurnFailure::from)?;return Ok(None)}return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled,"configuration caller cancelled before any source was admitted").into())}
        if self.pending.pending_configuration_worker.is_some(){
            let permit=self.pending.pending_configuration_permit.as_ref().expect("configuration source retains its original permit");
            let done=self.pending.pending_configuration_worker.as_mut().unwrap().advance(cx,permit.lease.cancel_token())?;
            if !done{return Ok(None)}
            let mut worker=self.pending.pending_configuration_worker.take().unwrap();let failure=worker.take_failure();assert!(worker.terminal_is_empty());drop(worker);
            if let Some(failure)=failure{self.pending.pending_configuration_rejected=true;*self.pending.pending_configuration_failure=Some(semio_plugin_job::reserved_jobs::OriginalConfigurationFailure::Original(failure));let _=self.pending.receive_configuration_failure(cx)?;return Ok(None)}
            let command=self.pending.pending_configuration_completion.as_ref().unwrap().original.as_ref().unwrap().lock().unwrap_or_else(std::sync::PoisonError::into_inner).take().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"configuration binary job completed without a decoded command"))?;
            match command{Ok(command)=>*self.pending.pending_configuration_command=Some(command),Err(source)=>{self.pending.pending_configuration_rejected=true;self.pending.pending_configuration_source=Some(semio_framework::action_bus::OriginalToolSourceBinding::borrow(cx));*self.pending.pending_configuration_failure=Some(semio_plugin_job::reserved_jobs::OriginalConfigurationFailure::Original(source));let _=self.pending.receive_configuration_failure(cx)?;return Ok(None)}}
            return self.finish_configuration_command(meta,identity,cx).await
        }
        if self.pending.receive_configuration_failure(cx)?{return Ok(None)}
        if self.pending.pending_configuration_permit.is_some()&&self.pending.pending_configuration_command.is_some(){return self.finish_configuration_command(meta,identity,cx).await}
        let proof=self.tools.qualified_tool_proof(&*self.stores,"configuration-binary")?;let key=proof.key();
        let admission=match self.tools.tool_jobs.admit_exact_wire(key.controller_id,key.tool_id,proof.schema_id(),command_bytes){Ok(admission)=>admission,Err(source)=>{*self.pending.pending_configuration_failure=Some(semio_plugin_job::reserved_jobs::OriginalConfigurationFailure::Admission(source));self.pending.pending_configuration_identity=Some((cx.operation(),cx.generation()));let _=self.pending.receive_configuration_failure(cx)?;return Ok(None)}};
        if !matches!(proof,QualifiedToolView::FrameworkOwned(_)|QualifiedToolView::AppOwned(_))||proof.contract().max_decoded_items<1||!proof.admits::<A>(&admission){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"configuration producer failed its exact owner/factory/schema/contract admission").into())}
        if self.pending.pending_configuration_permit.is_none(){let Some(authority)=self.admit_reserved_emit_producer("configuration-binary",meta,cx)?else{return Ok(None)};self.pending.pending_configuration_permit=Some(authority);self.pending.pending_configuration_source=Some(semio_framework::action_bus::OriginalToolSourceBinding::borrow(cx));self.pending.pending_configuration_identity=Some((cx.operation(),cx.generation()));return Ok(None)}
        if self.pending.pending_configuration_identity!=Some((cx.operation(),cx.generation())){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"configuration admission requires its unchanged original receiving caller").into())}
        type Completion<M>=std::sync::Mutex<Option<Result<ArtifactCommand<M>,semio_framework_job::OriginalTurnFailure>>>;
        let bytes=semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<Completion<A::ConfigMutation>>();let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_capacity_bytes<bytes{return Ok(None)}
        let decoded=std::sync::Arc::new(std::sync::Mutex::new(None));cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:bytes,..Default::default()}).expect("exact original configuration completion preflight remains exclusive");cx.consume_fuel(1);
        self.pending.pending_configuration_identity=Some((cx.operation(),cx.generation()));
        self.pending.pending_configuration_completion=Some(semio_plugin_job::reserved_jobs::ConfigurationDecodeRetirement{original:ManuallyDrop::new(Some(decoded.clone())),payload:None});
        let job=FrameworkConfigurationBinaryJob::<A>{raw:std::mem::take(command_bytes),cursor:0,stage:FrameworkConfigurationBinaryStage::Envelope,operation:Some(self.pending.pending_configuration_permit.as_ref().unwrap().operation),decoded:ManuallyDrop::new(Some(decoded)),decoded_close:None,receiving:ManuallyDrop::new(None),receiving_close:Default::default(),native:semio_framework_job_native_decode::OriginalNativeDecodeSource::empty(semio_framework_job_native_decode::OriginalNativeDecodePolicy{maximum_owned_bytes:semio_plugin_job::reserved_jobs::FRAMEWORK_CONFIGURATION_NATIVE_OWNED_BYTES}),failure:ManuallyDrop::new(None),place:ManuallyDrop::new(None),state:[0;8],pending:None,outcomes:semio_plugin_decl_app::tool_contract::ReservedJobOutcomes::new(),closing:false};
        let operation=self.pending.pending_configuration_permit.as_ref().unwrap().operation;
        self.pending.pending_configuration_worker=Some(semio_plugin_job::reserved_jobs::configuration_worker::ConfigurationWorker::new(job,operation,proof.contract().max_output_bytes,proof.contract().max_work_units_per_step,self.mounted_policy.preparation,self.mounted_policy.close,cx));
        Ok(None)
    }

    async fn finish_configuration_command(&mut self,meta:&ActionMeta,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure>{
        if self.pending.pending_configuration_identity!=Some((cx.operation(),cx.generation())){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"configuration commit requires its unchanged original caller").into())}
        if let Some(owner)=self.pending.pending_configuration_completion.as_mut(){
            let demand=if owner.terminal_is_empty(){RetirementDemand{depth:1,..Default::default()}}else{owner.demand(cx.retained_grant().maximum_copy_bytes)?};
            let terminal=owner.terminal_is_empty();let mut removed=false;
            semio_plugin_job::original_steps::retired(cx,demand,|effect|{if terminal{removed=true;let _=effect.performed(1);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,..Default::default()}))}else{owner.step(effect)}})?;
            if removed{self.pending.pending_configuration_completion.take();}return Ok(None)
        }
        let permit=self.pending.pending_configuration_permit.as_ref().expect("configuration commit retains its admitted permit");self.stores.validate_framework_reserved_commit(X::reserved_action_refusal(&*self.time_travel, &*self.tool_runs, "configuration-binary"), "configuration-binary", permit).await?;
        if permit.is_cancelled().await{return Err(Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.cancelled"),"configuration binary was cancelled before config-store commit").into())}
        let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
        let command=self.pending.pending_configuration_command.take().expect("configuration commit retains its original typed command");cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);
        let dispatched=self.stores.config_store.dispatch(command,identity).await;let permit=self.pending.pending_configuration_permit.take().unwrap();self.tools.finish_reserved_emit_producer(&mut self.pending,permit);if let Err(source)=dispatched{*self.pending.pending_configuration_failure=Some(semio_plugin_job::reserved_jobs::OriginalConfigurationFailure::Store(source));let _=self.pending.receive_configuration_failure(cx)?;return Ok(None)}self.pending.pending_configuration_identity=None;self.pending.pending_configuration_source=None;self.pending.pending_configuration_rejected=false;self.history.invalidate_cache();Ok(Some(ToolOperations::<A>::empty_result("configCommand", meta, Vec::new(), Vec::new(), UiDirtyScope::Full).await))
    }

    /// 🎯️ Runs the one reducer pass of a `BoundedOneShot` command inline over the captured roots: no worker job, session or snapshot read exists, the cancellation lease and the revision-bound operation stay, and the finished emission waits in the pending command while its source owners retire, then mounts as a direct emission ([`PendingBoundedEmission`]). `Ok(false)` leaves every owner untouched for the next funded turn.
    async fn run_bounded_one_shot(&mut self,pending:&mut PendingLatestWinsCommand<A>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,Fault>{
        if pending.bounded.is_some(){return Ok(false)}
        let operation_id=pending.operation.operation;
        let funded=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<PendingBoundedEmission<A>>(),..Default::default()};
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()<1||!funded.fits(cx.retained_grant()){return Ok(false)}
        cx.consume_retained(funded).map_err(FaultFrom::into_fault)?;cx.consume_fuel(1);
        let meta=pending.meta.as_ref().ok_or_else(||plugin_sdk_fault("bounded one-shot command requires its original retained metadata"))?;
        let admission=pending.admission.as_ref().ok_or_else(||plugin_sdk_fault("bounded one-shot command lost its exact admitted wire"))?;
        let command=pending.command.as_deref().ok_or_else(||plugin_sdk_fault("bounded one-shot command lost its original command"))?;
        let lease=pending.lease.as_ref().ok_or_else(||plugin_sdk_fault("bounded one-shot command lost its cancellation lease"))?;
        let contract=admission.proof.contract();
        if admission.decoded_items>contract.max_decoded_items{return Err(plugin_sdk_fault("bounded one-shot command exceeds its declared decoded item cap"))}
        self.as_render().refresh_cache().await?;
        let (snapshot,config,history)=self.history.command_cache_inputs();
        let interaction=self.stores.interaction_store.snapshot_root();
        let canonical_revision=self.stores.store.content_revision();
        let base_revision=semio_framework_job::RevisionId(u64::from_be_bytes(canonical_revision[..8].try_into().expect("revision lane width")));
        let generation=semio_framework_job::Generation(self.stores.store.generation());
        if lease.key.base_revision!=base_revision||lease.key.generation!=generation{return Err(plugin_sdk_fault("bounded one-shot frontier moved past its revision-bound cancellation lease"))}
        let verb=admission.verb.clone();
        let mut identity_observer=|_:semio_framework_value::native_encoding::NativeEncodeProgress|!lease.token.is_cancelled_now()&&!lease.publication_claim.is_cancelled();
        let identity=semio_framework_value::NativeEncodeControl::new(contract.max_output_bytes.saturating_add(store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES),&mut identity_observer).pause().map_err(|(error,_)|plugin_sdk_fault(error.to_string()))?;
        drop(identity_observer);
        let window_config_authority=self.capture_window_config_authority(command,meta).await?;
        let seed=artifact_handle_of(&format!("{}/{}/{verb}/{}",meta.instance_id,self.tools.tool_controller_id(),base_revision.0)).await;
        let operation=semio_framework_job::Operation::new(operation_id,base_revision,generation,(seed.0 as u64)^((seed.0>>64) as u64));
        let context=semio_plugin_decl_views::AppOperationContext{app_instance_id:meta.instance_id,parent_document_id:self.stores.store.envelope().id.clone(),operation_id:operation_id.0,generation:generation.0,canonical_base_revision:canonical_revision,retained:self.mounted_policy.maintenance,authoring_seed:self.stores.authoring_seed(&meta.actor)};
        let reduced=A::bounded_one_shot_reduce(&semio_plugin_decl_app::tool_contract::ArtifactBoundedOneShotInputs{command,snapshot:&snapshot,config:&config,history:&history,interaction:&interaction,hover:&self.interaction.interaction_hover,view:meta.view_state.as_deref(),window_config:window_config_authority.as_ref().map(|authority|&authority.snapshot),operation:&context});
        let reduced=match reduced{Ok(emit) if !emit.child_emits.is_empty()||!emit.owned_child_emits.is_empty()||!emit.child_preparations.is_empty()=>Err(plugin_sdk_fault("bounded one-shot command emitted retained children, which only the stepped worker route lands")),other=>other};
        let refusal=reduced.as_ref().err().map(semio_plugin_decl_tool_records::ArtifactBoundedToolFault::from_fault);
        let emit=reduced.map_err(semio_plugin_decl_tool_records::completion_fault::ArtifactCompletionFault::new);
        let ordinary_serial=matches!(&admission.proof,QualifiedToolProof::AppOwned(registration) if (registration.latest_wins_target)(command).is_none());
        let generations=[generation.0,self.stores.config_store.generation(),self.stores.draft_store.generation(),self.stores.presence_store.generation().await,self.stores.transient_store.generation().await];
        let bounded=PendingBoundedEmission{emit,verb,operation,canonical_revision,contract,lanes:admission.proof.publication_lanes(),generations,ordinary_serial,window_config_authority,identity:Some(identity),refusal};
        *pending.bounded=Some(Box::new(bounded));pending.closing=true;
        Ok(false)
    }
}
