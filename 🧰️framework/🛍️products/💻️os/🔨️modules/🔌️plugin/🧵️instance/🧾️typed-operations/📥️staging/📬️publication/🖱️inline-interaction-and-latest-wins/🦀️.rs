//! 🖱️ Inline interaction and latest wins of the typed operation publication: the inline interaction unit and the latest wins command advance. See [`super`].

use super::*;

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> TypedCtx<'ctx, A, M, X> {
    /// 🔀️ Ticket 26/09/16/INPUT-CAUSALITY-LEDGER §2 C — the typed-operation twin of
    /// `dispatch_emit`'s inline interaction fold, for the ladder every app command
    /// (`dispatch_typed_command_inner`) and retained tool publishes through and that never enters
    /// `dispatch_emit`. Peels every interaction verb out of the retained emit's effect list as ONE
    /// unit (the same one-transition-per-domain reasoning as the `InteractionWrite` unit above),
    /// applies each through `apply_interaction_verb`, and widens the emit's `ui_scope` with the
    /// verbs' app-declared refresh scopes so the `Ui` page and the completion witness — published
    /// later in this same ladder — already carry them. No result page is queued: the host has
    /// nothing to acknowledge, because the verb it used to be asked to replay never leaves the
    /// reactor, and the ladder simply continues with the remaining effects next pump.
    ///
    /// 🩹 A verb that could not be applied is reported on the runtime's `[TRACE]` diagnostics line
    /// and dropped — the typed ladder has no `InvocationResult.diagnostics` lane (its only fault
    /// lane is terminal), and failing the carrying command for a pick that already happened is
    /// exactly what `fold_inline_interaction_verbs` exists to prevent.
    pub(super) async fn publish_mounted_typed_inline_interaction_unit(&mut self, mounted: &mut MountedTypedCommandFullOperation<A>, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<(), Fault> {
        let Some(ArtifactToolCompletionValue::Emit(Ok(emit), _)) = mounted.publication.as_mut() else {
            return Err(plugin_sdk_fault("typed-operation inline interaction publication lost its emit owner"));
        };
        let mut folded: Vec<(String, Option<DslValue>)> = Vec::new();
        if let Some(index) = self.tools.typed_inline_interaction_verbs.iter().position(|(operation, _)| *operation == mounted.operation.operation.0) {
            folded = self.tools.typed_inline_interaction_verbs.swap_remove(index).1;
        }
        folded.extend(take_inline_interaction_verbs(&mut emit.effects));
        let scope = emit.ui_scope.clone();
        let meta = mounted.meta.clone();
        let fold = self.as_render().fold_inline_interaction_verbs(&mounted.verb, folded, &meta, scope, identity).await;
        let Some(ArtifactToolCompletionValue::Emit(Ok(emit), _)) = mounted.publication.as_mut() else {
            return Err(plugin_sdk_fault("typed-operation inline interaction publication lost its emit owner after the fold"));
        };
        emit.ui_scope = fold.scope;
        if let Some(view) = fold.leftover {
            self.tools.typed_inline_interaction_leftover = Some(TypedOperationLeftover { operation: mounted.operation.operation.0, view });
        }
        for diagnostic in fold.diagnostics {
            semio_plugin_reactor_app::debug_runtime_line(format_args!("[TRACE] {} {}", diagnostic.code.0, diagnostic.message));
        }
        Ok(())
    }

    /// 🚦️ Whether an ordinary typed command of this instance is still computing or publishing, so the next ordinary start must wait to capture the published root.
    fn ordinary_typed_operation_unsettled(&self)->bool{self.tools.tool_operations.entries_from(0).any(|(_,(_,operation))|operation.ordinary_serial&&matches!(operation.stage,MountedTypedCommandFullOperationStage::Worker|MountedTypedCommandFullOperationStage::Publishing))}

    /// 🎯️ Retires the source owners of a finished `BoundedOneShot` pending command in as many paid steps as this turn's grant funds and posts their summed progress as the one receipt the caller takes back, so the retirement costs the items of its steps and not one host turn per step.
    fn retire_bounded_pending_sources(&mut self,pending:&mut semio_plugin_command::command_admission::PendingLatestWinsCommand<A>,retained:RetainedCloneGrant,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        let mut spent=RetainedCloneProgress::default();
        for _ in 0..TYPED_OPERATION_PUBLICATION_PUMPS{
            let grant=semio_plugin_reactor_app::remaining_plugin_turn_grant(retained,spent);
            if grant.maximum_items==0||grant.maximum_depth==0||cx.should_yield()||cx.fuel_exhausted(){break}
            let before=(spent,cx.retained_progress());
            if !pending.context_metadata_is_empty(){pending.close_context_metadata(cx)?;}
            else if !pending.command_owners_are_empty(){
                self.tools.advance_latest_wins_admission_unit(&mut *self.stores,pending,grant,cx)?;
                if let Some((_,progress))=pending.receipt.take(){spent=spent.checked_add(progress)?;}
            }else{break}
            if (spent,cx.retained_progress())==before{break}
        }
        if spent!=RetainedCloneProgress::default(){pending.record_original_receipt(retained,spent)?;}
        Ok(())
    }

    pub async fn advance_latest_wins_command_one(&mut self,retained:RetainedCloneGrant, cx:&mut semio_framework_job::StepContext<'_>) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        if retained.maximum_items==0||retained.maximum_depth==0{return Ok(());}
        let Some(operation_id) = self.tools.latest_wins_order.items.front().copied() else { return Ok(()) };
        if self.tools.latest_wins_commands.get(operation_id).is_some_and(|pending| pending.receipt.is_some()) {
            return Ok(());
        }
        let mut pending = self.tools.latest_wins_commands.remove(operation_id).expect("exact pending keyed command");
        if pending.bounded.is_some()&&pending.closing&&!(pending.command_owners_are_empty()&&pending.context_metadata_is_empty()){
            let retired=self.retire_bounded_pending_sources(&mut pending,retained,cx);
            self.tools.latest_wins_commands.insert_admitted(operation_id,pending);
            return retired;
        }
        if pending.closing&&!pending.authorities_are_empty(){let result=pending.close_authorities(cx);self.tools.latest_wins_commands.insert_admitted(operation_id,pending);result?;return Ok(())}
        if !pending.closing&&pending.lease.is_none(){
            let result=pending.admit_original_lease(&mut self.tools.tool_cancellations,cx);
            self.tools.latest_wins_commands.insert_admitted(operation_id,pending);
            result?;
            return Ok(());
        }
        if !pending.closing{
            let before=cx.retained_progress();
            let ensured=match pending.metadata(){
                Ok(metadata)=>{
                    let view=metadata.view_state.as_deref();
                    let target=match (pending.command.as_ref(),pending.admission.as_ref()) {
                        (Some(command),Some(admission))=>A::retained_typed_window_config_target(&admission.verb,command.as_ref(),view).map_err(semio_framework_job::OriginalTurnFailure::from),
                        _=>Ok(None),
                    };
                    match target { Ok(Some((id,kind)))=>self.stores.window_config_store.ensure_for_target(view,id,kind,cx), Ok(None)=>self.stores.window_config_store.ensure_for_view(view,cx), Err(error)=>Err(error) }
                },
                Err(error)=>{self.tools.latest_wins_commands.insert_admitted(operation_id,pending);return Err(error.into());},
            };
            match ensured{
                Ok(true) if cx.retained_progress()==before=>{},
                Ok(_)=>{self.tools.latest_wins_commands.insert_admitted(operation_id,pending);return Ok(());},
                Err(error)=>{self.tools.latest_wins_commands.insert_admitted(operation_id,pending);return Err(error.into());},
            }
        }
        let ready = match self.tools.advance_latest_wins_admission_unit(&mut *self.stores, &mut pending, retained, cx) {
            Ok(ready) => ready,
            Err(fault) => {
                *pending.fault=Some(fault.into());
                pending.quote_refusal();
                pending.closing = true;
                if let Some(lease) = pending.lease.as_ref() {
                    lease.cancel();
                }
                false
            }
        };
        if pending.receipt.is_some() {
            self.tools.latest_wins_commands.insert_admitted(operation_id, pending);
            return Ok(());
        }
        let reserved = self.tools.typed_operation_reservations[operation_id as usize % ARTIFACT_LIVE_OUTPUT_SLOTS] == Some(operation_id);
        if !reserved || !self.tools.tool_operations.can_insert(operation_id) {
            pending.closing = true;
            if let Some(lease)=pending.lease.as_ref(){lease.cancel();}
            if !self.tools.tool_operations.can_insert(operation_id) || self.tools.typed_operation_reservations[operation_id as usize % ARTIFACT_LIVE_OUTPUT_SLOTS].is_some_and(|owner| owner != operation_id) {
                self.tools.latest_wins_commands.insert_admitted(operation_id, pending);
                return Ok(());
            }
        }
        if ready && !pending.closing {
            if pending.ordinary()&&self.ordinary_typed_operation_unsettled(){self.tools.latest_wins_commands.insert_admitted(operation_id,pending);return Ok(())}
            if !pending.context_ready{let result=pending.prepare_context_metadata(cx);self.tools.latest_wins_commands.insert_admitted(operation_id,pending);result?;return Ok(())}
            if !pending.construction.terminal_is_empty(){let result=semio_plugin_job::original_steps::unbuilt(cx,&mut pending.construction);self.tools.latest_wins_commands.insert_admitted(operation_id,pending);result?;return Ok(())}
            let started=self.as_dispatch().start_typed_command_operation(&mut pending,cx).await;
            match started{
                Ok(true)=>{assert_eq!(self.tools.latest_wins_order.pop(),Some(operation_id));}
                Ok(false)=>{self.tools.latest_wins_commands.insert_admitted(operation_id,pending);}
                Err(fault)=>{self.tools.typed_operation_reservations[operation_id as usize % ARTIFACT_LIVE_OUTPUT_SLOTS]=None;self.as_render().request_gesture_cancellation(operation_id);*pending.fault=Some(fault.into());pending.quote_refusal();pending.closing=true;if let Some(lease)=pending.lease.as_ref(){lease.cancel();}self.tools.latest_wins_commands.insert_admitted(operation_id,pending);}
            }
            return Ok(());
        }
        if pending.closing && pending.command_owners_are_empty() {
            if let Err(failure)=pending.validate_original(cx){self.tools.latest_wins_commands.insert_admitted(operation_id,pending);return Err(failure.into());}
            if !pending.construction.terminal_is_empty(){let result=semio_plugin_job::original_steps::unbuilt(cx,&mut pending.construction);self.tools.latest_wins_commands.insert_admitted(operation_id,pending);result?;return Ok(())}

            let mut demand=MountedTypedCommandFullOperation::<A>::original_emission_birth_demands();
            demand.copy_bytes+=2*size_of::<semio_plugin_retained_command_operation::typed_operation::pending_result_page::PublicationPagePlan>();
            let mut admitted=false;
            let retired=cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{let result:Result<_,semio_framework_value::ValueError>=(||{
            let cancelled=pending.lease.as_ref().is_none_or(|lease|lease.token.is_cancelled_now());
            let mut window_config_authority=None;
            let mut identity=None;
            let mut canonical_refusal=None;
            let bounded=pending.bounded.take().map(|owner|{let mut owner=*owner;window_config_authority=owner.window_config_authority.take();identity=owner.identity.take().filter(|_|!cancelled);canonical_refusal=owner.refusal.take();owner}).filter(|_|!cancelled);
            let (verb,publication,operation,canonical_revision,contract,lanes,generations,ordinary_serial)=match bounded{
                Some(owner)=>(owner.verb,Some(ArtifactToolCompletionValue::Emit(owner.emit,semio_plugin_decl_app::app_emission::EphemeralEmit::default())),owner.operation,owner.canonical_revision,Some(owner.contract),owner.lanes,owner.generations,owner.ordinary_serial),
                None=>(String::new(),None,pending.operation,pending.revision,None,&[][..],[pending.operation.generation.0,0,0,0,0],false),
            };
            let ui_pending=matches!(publication,Some(ArtifactToolCompletionValue::Emit(Ok(_),_)));
            let refusal=match &publication{Some(ArtifactToolCompletionValue::Emit(Err(fault),_))=>Some(canonical_refusal.unwrap_or(fault.bounded)),Some(_)=>None,None=>pending.refusal.filter(|_|!pending.cancel_requested)};
            let mut mounted=Box::write(Box::<MountedTypedCommandFullOperation<A>>::new_uninit(),MountedTypedCommandFullOperation::<A>{
                verb,
                meta: pending.meta.take().expect("cancelled admission retains original metadata"),
                original_emission_caller:pending.original_caller.take(),original_emission_decoder:Some(pending.original_decoder),original_emission_body:Some(pending.original_body),
                operation,
                mounted_origin:pending.mounted_origin,
                source_identity:pending.source_identity,
                document_incarnation: Some(pending.document_incarnation), genesis_committed_incarnation: None, archive_committed_incarnation: None, canonical_revision,
                artifact_generation: generations[0],
                config_generation: generations[1],
                draft_generation: generations[2],
                presence_generation: generations[3],
                transient_generation: generations[4],
                window_config_authority,
                window_transient_authority: None,
                publication_lanes:lanes,contract,
                session: None,
                session_rejected: None,producer_source:None,producer_request:None,producer_request_retirement:None,
                reserved_producer: None,reserved_construction: Default::default(),
                completion: None,
                completion_retirement:None,
                publication_retirement:None,
                output_retirement:None,raw_input: None,
                output_chunks: None,
                cancellation_lease: pending.lease.take(),
                identity,
                identity_progress: semio_framework_value::native_encoding::NativeEncodeProgress { completed: 0, total: 0, owned_bytes: 0 },
                worker_semantic_pending: false,
                worker_outcome_pending: false,
                original_read_wake: None,
                original_read_wake_retirement: None,
                retain_composed_result: pending.retain_composed_result,
                worker_fault_capture: None,
                terminal_seen: true,
                worker_resume_pending: false,
                publication,
                tool_stage:semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Capture,tool_press_result:None,pending_artifact_publication:None,publication_failure:Default::default(), pending_stream_abort:None,stream_abort_resident:Default::default(), stream_abort_completed:false, pending_publication_outcome:PendingPublicationOutcome::new(),pending_window_config_receipt:None,cancellation_retirement:None,
                pending_child_publication: None,
                owned_child_group: None,
                admission_generation:pending.admission_generation,picker_custody:pending.picker_custody,outbound_binding:pending.outbound_binding,committed_witness:None,owned_child_committed: false,
                owned_child_result_pending: false,
                parent_run_authority:None,captured_child_content:None,
                captured_child_content_generation: 0,
                page_publication:semio_plugin_retained_command_operation::typed_operation::MountedPagePublication::new(),result_page:None,
                diagnostics: None,
                result_page_presented: false,
                result_sequence: 0,
                publication_progress: 0,
                publication_checkpoint: None,
                publication_ownership_progress: None,
                original_retirement_receipt:None,publication_recovery_scope:None,
                actor_capture: None,actor_capture_pending:semio_plugin_mounted_owner::actor_capture::ActorCapture::new(),
                publication_stall_streak: 0,
                ui_pending,
                progress: None,
                progress_pending: false,
                user_cancel_requested: pending.cancel_requested,
                published_artifact: false,
                published_config: false,
                published_window_config: false,
                command_logged: false,
                interaction_revalidated: false, ordinary_serial,
                terminal_fault: refusal,
                retained_close_fault: None, retained_close_fault_retirement:None,retained_close_fault_refusal:None,
                stage: MountedTypedCommandFullOperationStage::Publishing,
            });
            if refusal.is_some(){if let Some(lease)=mounted.cancellation_lease.as_ref(){lease.cancel();}}
            if mounted.publication.is_none(){mounted.page_publication.plan=Some(semio_plugin_retained_command_operation::typed_operation::pending_result_page::PublicationPagePlan{token:mounted.next_token(),intent:semio_plugin_retained_command_operation::typed_operation::pending_result_page::PublicationPageIntent::Raw{lane:if pending.cancel_requested{TypedOperationResultLane::Terminal}else{TypedOperationResultLane::Fault},reason:if refusal.is_some(){semio_plugin_retained_command_operation::typed_operation::pending_result_page::PublicationRawReason::Fault}else{semio_plugin_retained_command_operation::typed_operation::pending_result_page::PublicationRawReason::AdmissionCancelled}}});}
            self.tools.tool_operations.insert_admitted(operation_id,mounted);admitted=true;
            Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()}))})();semio_framework_value::RetainedWorkOutcome{result,work:1}})?;Ok(())});
            if !admitted{self.tools.latest_wins_commands.insert_admitted(operation_id,pending);return retired.map_err(Into::into)}
            self.tools.typed_operation_reservations[operation_id as usize % ARTIFACT_LIVE_OUTPUT_SLOTS] = None;
            assert_eq!(self.tools.latest_wins_order.pop(), Some(operation_id));
            retired?;
        } else {
            self.tools.latest_wins_commands.insert_admitted(operation_id, pending);
        }
        Ok(())
    }

}
