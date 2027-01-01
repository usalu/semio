//! 📬️ Typed operation unit of the typed operation publication: the publication of one mounted typed operation with its store, history, receipt and result page steps. See [`super`].

use semio_plugin_instance_typed_ops_child_turn::ChildReceiptAcknowledgement;
use super::*;
use semio_plugin_retained_command_operation::typed_operation::{note_publication_wait, ephemeral_rejection_fault};
#[path = "🧾️postcommit/🦀️.rs"]
mod postcommit;

use semio_plugin_retained_command_operation::typed_operation::pending_result_page::{PublicationPageIntent,PublicationPagePlan,PublicationRawReason};

use semio_plugin_instance_children::children_frontier::child_frontier_stale;

enum OriginalPublicationAdvanceFailure{Primary(semio_plugin_ownership::bounded_ownership::PluginLifecyclePrimary),Domain(store::VcsError)}

use semio_plugin_ownership::bounded_ownership::granted_effect;

/// 🔁️ Runs consecutive units of one durable store lane inside ONE receiving scope, paying its headroom once per run: each unit gets what the run has not spent, the result carries the summed receipt, and a later blocked unit reports the earlier progress. `step` answers the unit, its work and whether another unit is admitted.
fn store_unit_run(body:RetainedCloneGrant,work_quote:u64,mut step:impl FnMut(RetainedCloneGrant)->(Result<store::os_store::one_item_publication::ArtifactStoreOneItemAdvance,OriginalPublicationAdvanceFailure>,u64,bool))->(Result<store::os_store::one_item_publication::ArtifactStoreOneItemAdvance,OriginalPublicationAdvanceFailure>,RetainedCloneProgress,u64){
    use store::os_store::one_item_publication::ArtifactStoreOneItemAdvance as Advance;
    let(mut prior,mut work,mut last)=(RetainedCloneProgress::default(),0u64,None);
    loop{
        let left=RetainedCloneGrant{maximum_items:body.maximum_items.saturating_sub(prior.copied_items),maximum_copy_bytes:body.maximum_copy_bytes.saturating_sub(prior.copied_bytes),maximum_capacity_bytes:body.maximum_capacity_bytes.saturating_sub(prior.retained_capacity_bytes),maximum_release_bytes:body.maximum_release_bytes.saturating_sub(prior.released_bytes),..body};
        let(result,spent,more)=step(left);work=work.saturating_add(spent);
        match result{
            Ok(Advance::PreparationProgress(checkpoint,receipt)) if receipt!=RetainedCloneProgress::default()&&receipt.fits(left)=>{
                prior=prior.saturating_add(receipt);
                if !more||work>=work_quote||prior.copied_items>=body.maximum_items{
                    return(Ok(Advance::PreparationProgress(checkpoint,RetainedCloneProgress::default())),prior,work);
                }
                last=Some(checkpoint);continue;
            }
            Ok(Advance::Blocked)=>{return(last.map_or(Ok(Advance::Blocked),|checkpoint|Ok(Advance::PreparationProgress(checkpoint,RetainedCloneProgress::default()))),prior,work)}
            other=>{return(other,prior,work)}
        }
    }
}

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> TypedCtx<'ctx, A, M, X> {
    /// 📬️ Publishes one unit of `mounted` under the caller's `loan`: every ladder phase spends at most one item of it, while a durable store lane's receiving scope runs [`store_unit_run`] over the whole loan so one host turn chains as many store units as it funds.
    pub fn publish_mounted_typed_operation_unit(&mut self, mounted: &mut MountedTypedCommandFullOperation<A>, loan:RetainedCloneGrant, cx:&mut semio_framework_job::StepContext<'_>) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        let retained=RetainedCloneGrant{maximum_items:loan.maximum_items.min(1),..loan};
        let op=mounted.operation.operation.0;
        if !mounted.publication_failure.terminal_is_empty(){let custody=&mut mounted.publication_failure;if !custody.reservation.as_ref().is_some_and(|place|place.ready()){custody.reservation.get_or_insert_with(Default::default).prepare(cx)?;note_publication_wait(op,"the publication failure reservation is not funded yet (fuel, retained items, copy bytes)",[cx.fuel_remaining(),cx.retained_grant().maximum_items as u64,cx.retained_grant().maximum_copy_bytes as u64]);return Ok(())}let place=custody.reservation.as_mut().expect("funded publication failure reservation");if !place.pending(){place.with_body(cx,|_,slot|{*slot=custody.original.take();Ok(())})?;}if let Some(mut failure)=semio_framework_job::admit_original_domain_failure(place,cx)?{if place.terminal_is_empty(){custody.reservation=None}failure.effects=Default::default();return Err(failure.into())}return Ok(())}
        if mounted.outbound_binding.is_some() && mounted.terminal_fault.is_none() && self.stores.store.original_actor_binding()? != mounted.outbound_binding {
            return self.cancel_stale_publication(mounted, cx, "document backbone binding changed");
        }
        if mounted.result_page_retirement_pending() {
            let step=cx.with_retained_loan(retained, |same| mounted.advance_acknowledged_result_page(same))?;
            if step.progress().is_none_or(|progress|progress==RetainedCloneProgress::default()){note_publication_wait(op,"the acknowledged result page retirement made no progress (retained items, copy bytes, fuel)",[retained.maximum_items as u64,retained.maximum_copy_bytes as u64,cx.fuel_remaining()]);}
            return Ok(());
        }
        let ladder=mounted.page_publication.phase_witness();
        if mounted.advance_pending_result_page(cx,None)?{
            if mounted.page_publication.phase_witness()!=ladder{mounted.publication_progress=mounted.publication_progress.saturating_add(1)}
            else{note_publication_wait(op,"the pending result page ladder moved nothing (fuel, retained items, copy bytes)",[cx.fuel_remaining(),cx.retained_grant().maximum_items as u64,cx.retained_grant().maximum_copy_bytes as u64]);}
            return Ok(())
        }
        if let Some((lane,receipt))=mounted.pending_artifact_publication.as_ref().and_then(|owner|owner.accepted_receipt().map(|receipt|(owner.lane().0,receipt))){
            if lane==TypedOperationResultLane::WindowConfig{if mounted.pending_window_config_receipt.is_none(){let d=semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Option<store::os_store::presence::LaneItemReceipt>>(),depth:1,..Default::default()};cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,d,|_|{mounted.pending_window_config_receipt=Some(receipt);semio_framework_value::RetainedWorkOutcome{work:1,result:Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}})?;Ok(())})?;return Ok(())}return self.advance_mounted_window_config_refresh(mounted,retained,cx);}
            let revision=match mounted.pending_artifact_publication.as_ref(){Some(PendingArtifactStorePublication::Artifact(owner))=>{if owner.expected_generation!=receipt.generation_after{return Err(plugin_sdk_fault("accepted artifact receipt changed its retained generation").into())}Some(owner.expected_revision)},_=>None};
            if let (TypedOperationResultLane::Artifact,Some(revision))=(lane,revision) {if !self.tool_runs.wake_published_child(mounted.parent_run_authority,(receipt.generation_after,revision),(self.stores.store.generation_now(),self.stores.store.content_revision_now()),&mut mounted.page_publication.child_wake_acknowledged,cx)? {return Ok(());}}
            if lane==TypedOperationResultLane::Artifact && !mounted.acknowledge_published_artifact(&self.tools.instance_operation_owner,receipt.generation_after,revision.ok_or_else(||plugin_sdk_fault("committed artifact lost its revision"))?,self.stores.store.generation_now(),self.stores.store.content_revision_now(),self.child_composition.document_incarnation,cx)? { note_publication_wait(op,"the committed artifact receipt is not settled",[cx.retained_grant().maximum_items as u64,cx.retained_grant().maximum_copy_bytes as u64,cx.fuel_remaining()]); return Ok(()); }
            if lane==TypedOperationResultLane::WindowTransient && mounted.page_publication.selection_requested && !mounted.page_publication.selection_scheduled { if !mounted.reserve_window_selection_result(cx)? { note_publication_wait(op,"the accepted window selection page reservation is not funded",[cx.fuel_remaining(),cx.retained_grant().maximum_items as u64,cx.retained_grant().maximum_copy_bytes as u64]); } return Ok(()) }
            if !mounted.reserve_store_result(lane,receipt,revision,cx)?{note_publication_wait(op,"the accepted store result page reservation is not funded (fuel, retained items, copy bytes)",[cx.fuel_remaining(),cx.retained_grant().maximum_items as u64,cx.retained_grant().maximum_copy_bytes as u64]);}return Ok(())
        }
        if matches!(mounted.publication, Some(ArtifactToolCompletionValue::ArchiveMedia(..))) && !mounted.published_artifact {
            let cancelled = cx.is_cancelled() || mounted.cancellation_lease.as_ref().is_some_and(ToolCancellationLease::publication_is_cancelled);
            let admitted = matches!(mounted.publication, Some(ArtifactToolCompletionValue::ArchiveMedia(_, _, Some(_))));
            let producing = self.media.original_picker.as_ref().is_some_and(|picker| picker.archive_producer.is_some() || picker.archive_failure.is_some());
            if !cancelled || admitted || producing {
                let before = (cx.retained_progress(), cx.original_work_units_spent());
                let result = self.advance_mounted_archive_media(mounted, cx);
                if before != (cx.retained_progress(), cx.original_work_units_spent()) { mounted.publication_progress = mounted.publication_progress.saturating_add(1); }
                return result;
            }
        }
        if matches!(mounted.publication,Some(ArtifactToolCompletionValue::Genesis(_,Some(_)))) {
            return self.advance_mounted_genesis_replacement(mounted,cx);
        }
        if matches!(mounted.publication,Some(ArtifactToolCompletionValue::Genesis(None,None)|ArtifactToolCompletionValue::ArchiveMedia(..))) && mounted.published_artifact {
            cx.with_original_retirement(|cx|{
                use semio_framework::kernel::UiDirtyScope;
                if !mounted.ui_pending && mounted.terminal_fault.is_some() {
                    mounted.reserve_result_intent(PublicationPageIntent::Raw{lane:TypedOperationResultLane::Fault,reason:PublicationRawReason::Fault},cx)?;
                    return Ok(());
                }
                let copy_bytes=std::mem::size_of::<Option<PublicationPagePlan>>()+std::mem::size_of::<TypedOperationCompletionWitness>()+std::mem::size_of::<bool>();
                let demand=semio_framework_value::RetirementDemand{copy_bytes,depth:1,..Default::default()};
                if cx.retirement_should_yield(){note_publication_wait(op,"the terminal page plan yielded its retirement turn (fuel, copy bytes, depth)",[cx.fuel_remaining(),copy_bytes as u64,1]);return Ok(())}
                if !cx.retained_work_can_enter(demand){note_publication_wait(op,"the terminal page plan cannot enter retained work (items, copy bytes, depth)",[cx.retained_grant().maximum_items as u64,cx.retained_grant().maximum_copy_bytes as u64,copy_bytes as u64]);return Ok(())}
                cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy_bytes,..Default::default()})?;
                cx.consume_fuel(1);
                let token=mounted.next_token();
                let intent=if mounted.ui_pending {
                    if self.tools.typed_ui_outbox.push(UiDirtyScope::Full).is_err(){note_publication_wait(op,"the ui dirty outbox is full",[0,0,0]);return Ok(());}
                    mounted.ui_pending=false;
                    PublicationPageIntent::Ui
                }else{
                    if self.tools.typed_completion_outbox.push(TypedOperationCompletionWitness{operation:token.operation,ui_scope:UiDirtyScope::Full}).is_err(){note_publication_wait(op,"the completion outbox is full",[0,0,0]);return Ok(());}
                    PublicationPageIntent::Raw{lane:TypedOperationResultLane::Terminal,reason:PublicationRawReason::Complete}
                };
                mounted.page_publication.plan=Some(PublicationPagePlan{token,intent});
                Ok(())
            })?;
            return Ok(());
        }
        if mounted.pending_artifact_publication.as_ref().is_some_and(PendingArtifactStorePublication::is_closing){
            let lane=mounted.pending_artifact_publication.as_ref().map_or(0,|pending|pending.lane().0 as u64);
            if mounted.pending_artifact_publication.as_ref().is_some_and(PendingArtifactStorePublication::holds_store_custody){
                let(stores,pending)=(&mut *self.stores,mounted.pending_artifact_publication.as_mut().expect("closing publication checked above"));
                let step=semio_plugin_ownership::bounded_ownership::plugin_effect_turn(cx,|effect|stores.return_publication_custody(pending,effect).map(|progress|semio_framework_value::RetainedCloneStep::Progress(progress.unwrap_or_default())))?;
                if step.progress()==RetainedCloneProgress::default(){note_publication_wait(op,"the closing publication's store custody return made no progress (lane, retained items, fuel)",[lane,retained.maximum_items as u64,cx.fuel_remaining()]);}
                return Ok(())
            }
            let step=cx.with_retained_loan(retained,|same|mounted.advance_closing_publication(same))?;
            if step.progress().is_none_or(|progress|progress==RetainedCloneProgress::default()){note_publication_wait(op,"the closing pending publication retirement made no progress (lane, retained items, fuel)",[lane,retained.maximum_items as u64,cx.fuel_remaining()]);}
            return Ok(())
        }
        if mounted.reject_cancelled_publication()? {
            mounted.reserve_cancelled_result(cx)?;
            if !self.stores.handoff_mounted_durable_publication(mounted)? {if let Some(pending)=mounted.pending_artifact_publication.as_mut(){pending.begin_close(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled,"pending publication was cancelled before its commit"));}}
            return Ok(());
        }
        let lease = mounted.cancellation_lease.as_ref().ok_or_else(|| plugin_sdk_fault("typed-operation publication lacks its exact cancellation lease"))?;
        let Some(_permit) = lease.try_claim_publication() else {
            if lease.publication_is_closed() && !lease.publication_is_cancelled() { return Err(plugin_sdk_fault("typed-operation publication claim is finished").into()); }
            return Ok(());
        };
        if mounted.publication.is_none(){
            let bytes=2*std::mem::size_of::<ArtifactToolCompletionValue<A>>()+std::mem::size_of::<bool>();let grant=cx.retained_grant();
            if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{note_publication_wait(op,"the completion take is not funded or yielded (items, copy bytes, depth)",[grant.maximum_items as u64,grant.maximum_copy_bytes as u64,grant.maximum_depth as u64]);return Ok(())}
            let completion=mounted.completion.as_ref().ok_or_else(||plugin_sdk_fault("typed-operation completion owner was retired before publication"))?;
            mounted.publication=completion.take()?;
            if mounted.publication.is_none(){note_publication_wait(op,"the worker completion is not ready (retained items, copy bytes, fuel)",[grant.maximum_items as u64,grant.maximum_copy_bytes as u64,cx.fuel_remaining()]);return Ok(())}
            mounted.ui_pending=matches!(mounted.publication,Some(ArtifactToolCompletionValue::Emit(Ok(_),_)));
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);
            return Ok(())
        }
        let child_generation = mounted.captured_child_content.as_ref().map(|_| mounted.captured_child_content_generation);
        if child_frontier_stale(A::command_reads_child_content(&mounted.verb), mounted.published_artifact, child_generation, self.child_composition.child_content_generation) {
            return self.cancel_stale_publication(mounted, cx, "typed-operation pending publication rejected a stale child-content frontier");
        }
        if let Some(ArtifactToolCompletionValue::Genesis(original,slot))=mounted.publication.as_mut() {
            let expected=(mounted.artifact_generation,mounted.canonical_revision);
            if let Some(handle)=self.ingest.begin_original_genesis_replacement(&*self.stores,&*self.child_composition,original,mounted.operation.operation,expected,cx)? {
                *slot=Some((handle.operation.0,handle.generation.0));
            }
            return Ok(());
        }
        if mounted.tool_stage!=semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Complete{
            use semio_plugin_retained_command_operation::typed_operation::ToolSettlementUnit as Unit;
            let settled=self.as_render().settle_tool_operation(mounted.operation.operation.0,&mounted.canonical_revision,&mounted.meta.actor,mounted.publication.as_mut().expect("mounted publication retains its accepted emit"),&mut mounted.tool_stage,&mut mounted.tool_press_result,&mut mounted.command_logged,cx)?;
            match settled{
                Unit::Complete=>{}
                Unit::Advanced=>{note_publication_wait(op,"the tool settlement advanced but is not complete (stage, retained items, fuel)",[mounted.tool_stage as u64,cx.retained_grant().maximum_items as u64,cx.fuel_remaining()]);return Ok(())}
                Unit::Waiting(wait)=>{semio_plugin_retained_command_operation::typed_operation::note_publication_unit_wait(op,wait);return Ok(())}
            }
            let bytes=std::mem::size_of::<semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage>()+std::mem::size_of::<bool>();let grant=cx.retained_grant();
            if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{note_publication_wait(op,"the tool settlement close is not funded or yielded (items, copy bytes, depth)",[grant.maximum_items as u64,grant.maximum_copy_bytes as u64,grant.maximum_depth as u64]);return Ok(())}
            if mounted.tool_stage==semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Scrub{if let Some(ArtifactToolCompletionValue::Emit(Ok(emit),_))=mounted.publication.as_ref(){if emit.transaction.is_none(){mounted.command_logged=true}}}
            mounted.tool_stage=semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Complete;
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);
            if let Some(ArtifactToolCompletionValue::Emit(Ok(emit),_))=mounted.publication.as_mut(){let verbs=take_inline_interaction_verbs(&mut emit.effects);if !verbs.is_empty(){self.tools.typed_inline_interaction_verbs.retain(|(operation,_)|*operation!=mounted.operation.operation.0);self.tools.typed_inline_interaction_verbs.push((mounted.operation.operation.0,verbs));}}
            return Ok(())
        }
        if let Some((generation,revision))=mounted.pending_stream_abort.as_ref().and_then(|owner|owner.published_frontier()){
            if generation!=self.stores.store.generation_now()||revision!=self.stores.store.content_revision_now(){return Err(plugin_sdk_fault("stream abort original published frontier changed before mounted acknowledgement").into())}
            if mounted.artifact_generation!=generation{let bytes=2*std::mem::size_of::<u64>()+2*std::mem::size_of::<[u8;32]>();let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{note_publication_wait(op,"the stream abort frontier adoption is not funded or yielded (items, copy bytes, depth)",[grant.maximum_items as u64,grant.maximum_copy_bytes as u64,grant.maximum_depth as u64]);return Ok(())}mounted.artifact_generation=generation;mounted.canonical_revision=revision;mounted.operation.base_revision=semio_framework_job::RevisionId(u64::from_be_bytes(revision[..8].try_into().unwrap()));mounted.operation.generation=semio_framework_job::Generation(generation);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())}
        }
        let live_revision = self.stores.store.content_revision_now();
        let live_generation = self.stores.store.generation_now();
        let window_config_selected = matches!(mounted.pending_artifact_publication, Some(PendingArtifactStorePublication::WindowConfig(_)))
            || matches!(mounted.publication.as_ref(), Some(ArtifactToolCompletionValue::Emit(Ok(emit), _)) if !emit.window_config_mutations.is_empty());
        let stale_window_config = window_config_selected && mounted.window_config_authority.as_ref().is_some_and(|authority| {
            self.stores.window_config_store.borrow(&authority.window_kind_id, &authority.window_id)
                .is_none_or(|live| !authority.matches_committed(&live))
        });
        let outlives_document_edit = (mounted.published_artifact || mounted.published_config || mounted.published_window_config || A::command_ignores_document(&mounted.verb) || matches!(mounted.verb.as_str(), semio_framework::SET_ACTIVE_TOOL_ACTION_ID | semio_framework::SET_ACTIVE_UTILITY_ACTION_ID))
            && matches!(mounted.publication.as_ref(), Some(ArtifactToolCompletionValue::Emit(Ok(emit), ephemeral)) if !emit.has_artifact_mutations() && emit.child_emits.is_empty() && emit.owned_child_emits.is_empty() && emit.child_preparations.is_empty() && emit.transaction.is_none() && emit.draft_mutations.is_empty() && emit.extension_invocations.is_empty() && emit.events.is_empty() && emit.tasks.is_empty() && emit.effects.iter().all(|effect| matches!(effect, Effect::Notify { .. } | Effect::SetActiveTool { .. } | Effect::SetActiveUtility { .. } | Effect::OpenWindow { .. } | Effect::CloseWindow { .. } | Effect::DispatchAction { .. } | Effect::ReplayShellCommand { .. })) && ephemeral.presence.is_empty() && ephemeral.transient.is_empty() && ephemeral.window_transient.is_empty());
        if outlives_document_edit && matches!(mounted.pending_artifact_publication, None | Some(PendingArtifactStorePublication::Config(_) | PendingArtifactStorePublication::WindowConfig(_))) && mounted.pending_child_publication.is_none() && mounted.owned_child_group.is_none() && mounted.pending_stream_abort.is_none() && (mounted.artifact_generation != live_generation || mounted.canonical_revision != live_revision) {
            mounted.artifact_generation = live_generation;
            mounted.canonical_revision = live_revision;
            mounted.operation.base_revision = semio_framework_job::RevisionId(u64::from_be_bytes(live_revision[..8].try_into().expect("revision lane width")));
            mounted.operation.generation = semio_framework_job::Generation(live_generation);
        }
        let rebasable = !stale_window_config && mounted.pending_artifact_publication.is_none() && mounted.contract.is_some_and(|contract| contract.rebases());
        if rebasable && self.stores.store.open_transaction().is_some() {
            mounted.publication_stall_streak = 0;
            note_publication_wait(op, "the rebasable publication waits for the open tool transaction to close", [live_generation, 0, 0]);
            return Ok(());
        }
        if rebasable && (mounted.artifact_generation != live_generation || mounted.canonical_revision != live_revision) {
            let locale = mounted.meta.view_state.as_deref().map_or("en", |view| view.locale.as_str());
            let verdict = match mounted.publication.as_ref() {
                Some(ArtifactToolCompletionValue::Emit(Ok(emit), _)) => A::admit_rebased_publication(self.stores.store.snapshot_ref(), &emit.artifact_mutations, locale),
                _ => Ok(false),
            };
            match verdict {
                Ok(true) => {
                    mounted.artifact_generation = live_generation;
                    mounted.canonical_revision = live_revision;
                }
                Ok(false) => {}
                Err(fault) => return self.end_publication(mounted, cx, fault.code.as_str(), &fault.message),
            }
        }
        let adopted = mounted.contract.is_some_and(|contract| contract.rebases()) && mounted.canonical_revision == live_revision && mounted.artifact_generation == live_generation;
        if !(adopted || typed_operation_document_is_fresh(&mounted.operation, mounted.canonical_revision, live_revision, live_generation)) || stale_window_config {
            let message = if stale_window_config {
                "typed-operation pending publication rejected a stale window configuration root"
            } else {
                "typed-operation pending publication rejected a stale immutable document root"
            };
            return self.cancel_stale_publication(mounted, cx, message);
        }
        if mounted.pending_artifact_publication.is_none() && matches!(mounted.publication.as_ref(),Some(ArtifactToolCompletionValue::Emit(Ok(emit),_))if emit.has_artifact_mutations()||!emit.config_mutations.is_empty()||!emit.draft_mutations.is_empty()||!emit.window_config_mutations.is_empty()) && mounted.admit_actor_capture(retained,cx)? {return Ok(());}
        if mounted.pending_artifact_publication.is_none() {
            if let Some(ArtifactToolCompletionValue::Emit(Ok(emit), ephemeral)) = mounted.publication.as_ref() {
                if ephemeral.presence.is_empty() && ephemeral.transient.is_empty() && ephemeral.window_transient.is_empty()
                    && emit.artifact_mutations.len() == 1 && emit.artifact_mutation_pages.is_none()
                    && emit.child_emits.is_empty() && emit.owned_child_emits.is_empty() && emit.child_preparations.is_empty()
                    && emit.transaction.is_none() && emit.config_mutations.is_empty() && emit.draft_mutations.is_empty()
                    && emit.window_config_mutations.is_empty() && emit.effects.is_empty() && emit.events.is_empty() && emit.tasks.is_empty()
                {
                    if let Some(id) = A::original_picker_replacement_id(&mounted.verb, &emit.artifact_mutations[0]) {
                        if let Some(picker) = self.media.original_picker.as_mut().filter(|owner|
                            owner.mount_id == Some(mounted.operation.operation) && owner.source.matches(cx)) {
                            if let Some(incarnation) = mounted.document_incarnation.map(|value| value.value()) {
                                if incarnation == self.child_composition.document_incarnation {
                                    let already = picker.has_replacement();
                                    if !picker.capture_replacement(mounted.operation.operation, incarnation, id, cx)? || !already { return Ok(()); }
                                }
                            }
                        }
                    }
                }
            }
        }
        if matches!(mounted.pending_artifact_publication, Some(PendingArtifactStorePublication::Artifact(_)))
            && mounted.parent_run_authority.is_some_and(|fence| !fence.allows_artifact(
                self.tool_runs.child_publication_parent_context(), self.tool_runs.next_run,
                |epoch| self.tool_machines.child_publication_gesture_current(epoch, mounted.operation.operation.0),
            )) {
            return self.cancel_stale_publication(mounted, cx, "retained child parent or gesture authority changed before artifact publication");
        }
        if let Some(PendingArtifactStorePublication::Artifact(publication)) = mounted.pending_artifact_publication.as_mut() {
            let generation = semio_framework_job::Generation(mounted.admission_generation);
            if publication.caller_generation != Some(generation) {
                if cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(()); }
                let Some(progress) = publication.admit_caller_generation(mounted.operation.operation, generation, mounted.outbound_binding, cx.retained_grant())? else { return Ok(()) };
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
                return Ok(());
            }
        }
        if let Some(pending) = mounted.pending_artifact_publication.as_mut() {
            let durable=matches!(pending,PendingArtifactStorePublication::Artifact(_)|PendingArtifactStorePublication::Config(_)|PendingArtifactStorePublication::Draft(_));
            let capture=if durable{2*std::mem::size_of::<Option<semio_plugin_retained_command_operation::typed_operation::OriginalPublicationFailure>>()}else{0};
            let picker_commit_bytes = if matches!(pending, PendingArtifactStorePublication::Artifact(_)) {
                self.media.original_picker.as_ref().filter(|owner| owner.mount_id == Some(mounted.operation.operation) && owner.source.matches(cx))
                    .map_or(0, |owner| std::mem::size_of_val(&owner.committed))
            } else { 0 };
            let reserved_copy = capture.checked_add(picker_commit_bytes).ok_or_else(|| semio_framework_value::ValueError::invariant("picker commit reservation overflow"))?;
            let (scope_items, scope_copy, scope_work) = if cx.original_receiving_scope_held() { (0, 0, 0) } else { semio_framework_job::original_receiving_scope_headroom() };
            let phase = cx.retained_grant();
            let fuel = cx.fuel_remaining();
            let receiving_quote = RetainedCloneGrant {
                maximum_items: (if durable{loan}else{retained}).maximum_items.min(phase.maximum_items.saturating_sub(scope_items)),
                maximum_copy_bytes: retained.maximum_copy_bytes.min(phase.maximum_copy_bytes.saturating_sub(scope_copy)),
                ..retained
            };
            if receiving_quote.maximum_items == 0 || receiving_quote.maximum_depth == 0 || receiving_quote.maximum_copy_bytes < reserved_copy || fuel <= scope_work {
                note_publication_wait(mounted.operation.operation.0,"the turn grant cannot fund one receiving step (items, copy bytes, fuel)",[receiving_quote.maximum_items as u64,receiving_quote.maximum_copy_bytes as u64,fuel]);
                return Ok(());
            }
            let (pending_lane, _) = pending.lane();
            if mounted.pending_window_config_receipt.is_some() { return self.advance_mounted_window_config_refresh(mounted, retained,cx); }
            let pending = mounted.pending_artifact_publication.as_mut().expect("pending publication checked above");
            let overtaken = match pending {
                PendingArtifactStorePublication::Presence(publication) => self.stores.presence_store.withdraw_overtaken(publication),
                PendingArtifactStorePublication::Transient(publication) => self.stores.transient_store.withdraw_overtaken(publication),
                PendingArtifactStorePublication::WindowTransient(publication) => self.stores.window_transient_store.withdraw_overtaken(publication.as_mut()),
                _ => false,
            };
            if overtaken {
                mounted.publication_progress = mounted.publication_progress.saturating_add(1);
                return Ok(());
            }
            if let PendingArtifactStorePublication::Artifact(publication) = pending {
                if self.stores.store.snapshot_reads_need_pump(PUBLICATION_RETURNED_ROOT_ALLOWANCE) {
                    let checkpoint = publication.progress();
                    let step = semio_plugin_ownership::bounded_ownership::plugin_effect_turn(cx, |effect| {
                        self.ingest.advance_document_snapshot_read_return(&mut *self.stores, effect)
                    })?;
                    if step.progress() != RetainedCloneProgress::default() {
                        mounted.note_publication_progress(checkpoint, step.progress());
                    }else{note_publication_wait(op,"the returned snapshot read return made no progress (returned reads, allowance, fuel)",[self.stores.store.returned_snapshot_read_count() as u64,PUBLICATION_RETURNED_ROOT_ALLOWANCE as u64,cx.fuel_remaining()]);}
                    return Ok(());
                }
            }
            if let PendingArtifactStorePublication::WindowConfig(publication) = pending {
                if publication.store_batch_phase().is_none() {
                    if let Some(ownership) = self.stores.window_config_store.admit_store_batch(publication.as_mut(), retained)? {
                        mounted.publication_progress = mounted.publication_progress.saturating_add(1);
                        mounted.publication_ownership_progress = Some((retained, ownership));
                    }else{note_publication_wait(op,"the window config store batch was not admitted (items, copy bytes, depth)",[retained.maximum_items as u64,retained.maximum_copy_bytes as u64,retained.maximum_depth as u64]);}
                    return Ok(());
                }
            }
            let mut turn_ceiling = semio_plugin_ownership::bounded_ownership::original_plugin_turn_grant(
                self.mounted_policy.preparation,
                cx.original_turn_ceiling().0,
            );
            turn_ceiling.maximum_items = turn_ceiling.maximum_items.saturating_sub(scope_items);
            turn_ceiling.maximum_copy_bytes = turn_ceiling.maximum_copy_bytes.saturating_sub(scope_copy).saturating_sub(reserved_copy);
            let mut scope = None;
            let mut stepped = None;
            let receiving_work = fuel.div_ceil(2).min(fuel - scope_work);
            let mut work_refusal = None;
            let mut short_funding = None;
            if !cx.with_native_receiving_adaptive_work(&mut scope, (receiving_quote, receiving_work), &mut work_refusal, |receiving, issued, issued_work| {
                let funded = receiving_quote.restricted_by(issued);
                if funded.maximum_copy_bytes < reserved_copy { short_funding = Some(funded); return Ok(()); }
                let body_grant = RetainedCloneGrant { maximum_copy_bytes: funded.maximum_copy_bytes - reserved_copy, ..funded };
                let grant=store::os_store::one_item::ArtifactStoreOneItemGrant::from_retained(body_grant);
                let single=|result|(result,RetainedCloneProgress::default(),0u64);
                let (result,prior,work)=match pending {
                    PendingArtifactStorePublication::Artifact(publication) => {let stores=&mut *self.stores;store_unit_run(body_grant,issued_work,|body|{let result=stores.store.advance_apply_batch_with_turn_ceiling(publication, body.maximum_copy_bytes, store::os_store::one_item::ArtifactStoreOneItemGrant::from_retained(body), turn_ceiling, receiving).map_err(OriginalPublicationAdvanceFailure::Domain);(result,publication.last_turn_work(),stores.store.returned_snapshot_read_count()<=PUBLICATION_RETURNED_ROOT_ALLOWANCE)})},
                    PendingArtifactStorePublication::Config(publication) => {let stores=&mut *self.stores;store_unit_run(body_grant,issued_work,|body|{let result=stores.config_store.advance_apply_batch_with_turn_ceiling(publication, body.maximum_copy_bytes, store::os_store::one_item::ArtifactStoreOneItemGrant::from_retained(body), turn_ceiling, receiving).map_err(OriginalPublicationAdvanceFailure::Domain);(result,publication.last_turn_work(),true)})},
                    PendingArtifactStorePublication::Draft(publication) => {let stores=&mut *self.stores;store_unit_run(body_grant,issued_work,|body|{let result=stores.draft_store.advance_apply_batch_with_turn_ceiling(publication, body.maximum_copy_bytes, store::os_store::one_item::ArtifactStoreOneItemGrant::from_retained(body), turn_ceiling, receiving).map_err(OriginalPublicationAdvanceFailure::Domain);(result,publication.last_turn_work(),true)})},
                    PendingArtifactStorePublication::Presence(publication) => single(self.stores.presence_store.advance_publish_one(publication, grant,receiving).map_err(|error|OriginalPublicationAdvanceFailure::Primary(error.into()))),
                    PendingArtifactStorePublication::Transient(publication) => single(self.stores.transient_store.advance_publish_one(publication, grant,receiving).map_err(|error|OriginalPublicationAdvanceFailure::Primary(error.into()))),
                    PendingArtifactStorePublication::WindowConfig(publication) => {let stores=&mut *self.stores;store_unit_run(body_grant,issued_work,|body|{let result=stores.window_config_store.advance(publication.as_mut(),body.maximum_copy_bytes, store::os_store::one_item::ArtifactStoreOneItemGrant::from_retained(body), turn_ceiling, receiving).map_err(|error|OriginalPublicationAdvanceFailure::Primary(error.into()));(result,publication.last_turn_work(),true)})},
                    PendingArtifactStorePublication::WindowTransient(publication) => single(self.stores.window_transient_store.advance(publication.as_mut(), grant,receiving).map_err(OriginalPublicationAdvanceFailure::Primary)),
                };
                stepped = Some((funded, grant, result, prior, work));
                Ok(())
            })? {
                note_publication_wait(mounted.operation.operation.0,"the original receiving scope was not admitted for this turn",[receiving_quote.maximum_items as u64,receiving_quote.maximum_copy_bytes as u64,fuel]);
                return Ok(());
            }
            let scope = scope.ok_or_else(|| semio_framework_value::ValueError::invariant("original receiving scope vanished"))?;
            if let Some(funded) = short_funding {
                let receipt = cx.consume_receiving_retained(funded, RetainedCloneProgress::default());
                if scope.source_refusal.is_some() || scope.call.is_err() { let mut failure = semio_framework_job::OriginalTurnFailure::from(semio_framework_job::OriginalTurnPrimary::NativeSource(scope)); failure.receipt_refusal = receipt.err(); return Err(failure.into()); }
                receipt?;
                return Ok(());
            }
            if let PendingArtifactStorePublication::WindowConfig(publication)=&*pending{use store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase as Phase;cx.set_stage(match publication.store_batch_phase(){None=>"window-config.begin",Some(Phase::Preparing)=>"window-config.preparing",Some(Phase::PreparingCursor)=>"window-config.preparing-cursor",Some(Phase::PreflightingCommit)=>"window-config.preflighting-commit",Some(Phase::Publishing)=>"window-config.publishing",Some(Phase::AwaitingAck)=>"window-config.awaiting-ack",Some(Phase::Closing)=>"window-config.closing",Some(Phase::Complete)=>"window-config.complete",Some(Phase::Fault)=>"window-config.fault"});}
            let (funded, grant, result, prior, work) = stepped.ok_or_else(|| semio_framework_value::ValueError::invariant("original receiving step did not run"))?;
            cx.consume_fuel(work);
            let ownership=prior.checked_add(match &result{Ok(store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::PreparationProgress(_,receipt)|store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_,receipt))=>*receipt,Ok(store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::PreparationRefused)=>pending.preparation_refusal_progress().ok_or_else(||plugin_sdk_fault("typed preparation refused without its original retained failure"))?,Err(OriginalPublicationAdvanceFailure::Primary(error))=>error.retained_progress(),Err(OriginalPublicationAdvanceFailure::Domain(error))=>{let mut progress=match error{store::VcsError::InverseRefused(error)|store::VcsError::NativeEncoding(error)=>error.retained_progress(),_=>Default::default()};progress.copied_items=progress.copied_items.max(1);progress.copied_bytes=progress.copied_bytes.checked_add(capture).ok_or_else(||semio_framework_value::ValueError::invariant("publication failure capture exceeds original receipt"))?;progress},_=>Default::default()})?;
            let ownership = if picker_commit_bytes != 0 && matches!(&result, Ok(store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _))) {
                ownership.checked_add(RetainedCloneProgress { copied_bytes: picker_commit_bytes, ..Default::default() })?
            } else { ownership };
            let receipt = cx.consume_receiving_retained(funded, ownership);
            semio_plugin_operation::record_publication_admission(ownership == RetainedCloneProgress::default());
            if semio_framework_trace::runtime_diagnostics_enabled() {
                eprintln!("[TRACE] publication admission lane={:?} stage={} receipt={receipt:?}", pending.lane().0, cx.stage());
            }
            if scope.source_refusal.is_some()||scope.call.is_err(){let mut failure=semio_framework_job::OriginalTurnFailure::from(semio_framework_job::OriginalTurnPrimary::NativeSource(scope));failure.receipt_refusal=receipt.err();return Err(failure.into())}
            let advance=match result{Err(OriginalPublicationAdvanceFailure::Primary(primary))=>return Err(primary.with_receiving_receipt(receipt)),Err(OriginalPublicationAdvanceFailure::Domain(source))=>{assert!(mounted.publication_failure.original.is_none());mounted.publication_failure.original=Some(semio_plugin_retained_command_operation::typed_operation::OriginalPublicationFailure::new(source,ownership,receipt.err()));return Ok(())},Ok(advance)=>{receipt?;advance}};
            return match advance {
                store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(receipt, _) => {
                    if let Some(ArtifactToolCompletionValue::Emit(Ok(_), ephemeral) | ArtifactToolCompletionValue::Download(Ok(_), ephemeral)) = mounted.publication.as_mut() {
                        match pending_lane {
                            TypedOperationResultLane::Presence => if let Some(mutation) = ephemeral.presence.pop() { self.stores.presence_store.record_published(mounted.operation.operation, &mutation) },
                            TypedOperationResultLane::Transient => if let Some(mutation) = ephemeral.transient.pop() { self.stores.transient_store.record_published(mounted.operation.operation, &mutation) },
                            TypedOperationResultLane::WindowTransient => drop(ephemeral.window_transient.pop()),
                            _ => {}
                        }
                    }
                    match pending_lane {
                        TypedOperationResultLane::Artifact => {
                            mounted.published_artifact = true;
                            self.stores.note_document_publication(op, &mounted.verb);
                            if let Some(owner) = self.media.natural_source.as_mut().filter(|owner|
                                owner.mount_id == Some(mounted.operation.operation) && owner.source.matches(cx)) {
                                owner.committed = true;
                            }
                            if let Some(owner) = self.media.original_picker.as_mut().filter(|owner|
                                owner.mount_id == Some(mounted.operation.operation) && owner.source.matches(cx)) {
                                owner.mark_committed(mounted.operation.operation.0, receipt.generation_after, self.stores.store.content_revision_now());
                            }
                            self.as_dispatch().record_typed_operation_lane(mounted);
                            mounted.artifact_generation = receipt.generation_after;
                            mounted.canonical_revision = self.stores.store.content_revision_now();
                            mounted.operation.base_revision = semio_framework_job::RevisionId(u64::from_be_bytes(mounted.canonical_revision[..8].try_into().expect("revision lane width")));
                            mounted.operation.generation = semio_framework_job::Generation(receipt.generation_after);
                        }
                        TypedOperationResultLane::Config => {
                            mounted.published_config = true;
                            mounted.config_generation = receipt.generation_after;
                        }
                        TypedOperationResultLane::Draft => mounted.draft_generation = receipt.generation_after,
                        TypedOperationResultLane::Presence => mounted.presence_generation = receipt.generation_after,
                        TypedOperationResultLane::Transient => mounted.transient_generation = receipt.generation_after,
                        TypedOperationResultLane::WindowConfig => {
                            mounted.published_window_config = true;
                            mounted.pending_window_config_receipt = Some(receipt);
                            return Ok(());
                        }
                        TypedOperationResultLane::WindowTransient => {
                            let authority = mounted.window_transient_authority.as_mut().ok_or_else(|| plugin_sdk_fault("window transient receipt lost its captured window authority"))?;
                            authority.generation = receipt.generation_after;
                        }
                        _ => unreachable!("pending artifact publication has one durable store lane"),
                    }
                    Ok(())
                }
                store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Progress(checkpoint) => {
                    mounted.note_publication_progress(checkpoint, RetainedCloneProgress::default());
                    Ok(())
                }
                store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::PreparationProgress(checkpoint, _) => {
                    if !ownership.fits(grant.retained_grant())||grant.maximum_depth==0&&ownership!=RetainedCloneProgress::default(){return Err(plugin_sdk_fault("typed preparation violated its original full grant").into());}
                    mounted.note_publication_progress(checkpoint, ownership);
                    Ok(())
                }
                store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::PreparationRefused => {
                    note_publication_wait(mounted.operation.operation.0,"the store owner refused the preparation and is closing",[0,0,0]);
                    Ok(())
                },
                store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Blocked => {
                    if work_refusal.is_some_and(|(_, exhausted)| exhausted) {
                        return Err(semio_framework_value::ValueError::literal(
                            semio_framework_value::ValueRefusalKind::WorkLimit,
                            "typed publication cannot fund its next action from the original Source Work",
                        ).into());
                    }
                    match mounted.pending_artifact_publication.as_ref().and_then(PendingArtifactStorePublication::digest_witness) {
                        Some(witness) => note_publication_wait(mounted.operation.operation.0,"the commit-preflight digest made no progress (seal state bits, work quote, next copy demand)",witness),
                        None => note_publication_wait(mounted.operation.operation.0,"the store owner refused the granted page (copy bytes, capacity bytes, depth)",[grant.maximum_copy_bytes as u64,grant.maximum_capacity_bytes as u64,grant.maximum_depth as u64]),
                    }
                    Ok(())
                },
                store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::AwaitingAck(_) => {
                    note_publication_wait(mounted.operation.operation.0,"the store published and awaits the result acknowledgement",[0,0,0]);
                    Ok(())
                },
                store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Complete => Err(plugin_sdk_fault("artifact-store publication completed before result ACK").into()),
            };
        }
        let token = mounted.next_token();
        let publication_lanes = mounted.publication_lanes;
        let intent = match mounted.publication.as_mut().expect("publication owner was installed") {
            ArtifactToolCompletionValue::Genesis(..) | ArtifactToolCompletionValue::ArchiveMedia(..) => unreachable!("document replacement follows its retained route"),
            ArtifactToolCompletionValue::Emit(Err(fault), _) | ArtifactToolCompletionValue::Download(Err(fault), _) => {
                let _=fault;
                PublicationPageIntent::Raw{lane:TypedOperationResultLane::Fault,reason:PublicationRawReason::Fault}
            }
            ArtifactToolCompletionValue::Download(Ok(download), ephemeral) => {
                if !download.notices.is_empty() {
                    let d=semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Effect>()+std::mem::size_of::<semio_plugin_instance_jobs::jobs_components::OwnedHostEffect>()+std::mem::size_of::<Option<PublicationPagePlan>>()+2*std::mem::size_of::<bool>(),depth:1,..Default::default()};
                    if !cx.retained_work_can_enter(d){note_publication_wait(op,"the download notice page is not funded (retained items, copy bytes, depth)",[cx.retained_grant().maximum_items as u64,cx.retained_grant().maximum_copy_bytes as u64,d.copy_bytes as u64]);return Ok(())}
                    let Some(message)=download.notices.pop()else{unreachable!("the notice was just observed")};
                    let owner=semio_plugin_instance_jobs::jobs_components::HostEffectOwner::Mounted{origin:mounted.mounted_origin,operation:token.operation,generation:token.generation,instance:token.receiver};
                    if let Err(owned)=self.tools.typed_effect_outbox.push(semio_plugin_instance_jobs::jobs_components::OwnedHostEffect{effect:Effect::Notify{message},owner,issuance:Some(semio_plugin_instance_jobs::jobs_components::HostEffectIssuance{sequence:token.sequence,attempt:token.attempt})}){if let Effect::Notify{message}=owned.effect{download.notices.push(message)}return Err(plugin_sdk_fault("typed-operation effect receiver is saturated").into())}
                    mounted.page_publication.effect_handed_off=true;mounted.progress_pending=true;
                    mounted.page_publication.plan=Some(PublicationPagePlan{token,intent:PublicationPageIntent::Accepted{lane:TypedOperationResultLane::Effect,count:self.tools.typed_effect_outbox.len()as u64}});
                    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())
                }
                if (!ephemeral.presence.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::Presence))
                    || (!ephemeral.transient.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::Transient))
                    || (!ephemeral.window_transient.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::WindowTransient))
                {
                    return Err(plugin_sdk_fault("typed-operation emitted an undeclared ephemeral publication lane").into());
                }
                if let Some(mutation) = ephemeral.presence.pop() {
                    if self.stores.presence_store.supersedes(mounted.operation.operation, &mutation) {
                        mounted.publication_progress = mounted.publication_progress.saturating_add(1);
                        return Ok(());
                    }
                    let kept = mutation.clone();
                    match self.stores.presence_store.begin_publish_one(mounted.operation.operation, self.stores.presence_store.generation_now(), mutation, self.stores.presence_one_item_factory.as_deref(), self.stores.presence_local_root_retirement_factory.clone()) {
                        Ok(publication) => {
                            mounted.pending_artifact_publication = Some(PendingArtifactStorePublication::Presence(publication));
                            ephemeral.presence.push(kept);
                            return Ok(());
                        }
                        Err(rejected) => {
                            let (reason, mutation) = rejected.into_owners();
                            ephemeral.presence.push(mutation);
                            return Err(ephemeral_rejection_fault(reason).into());
                        }
                    }
                } else if let Some(mutation) = ephemeral.transient.pop() {
                    if self.stores.transient_store.supersedes(mounted.operation.operation, &mutation) {
                        mounted.publication_progress = mounted.publication_progress.saturating_add(1);
                        return Ok(());
                    }
                    let kept = mutation.clone();
                    match self.stores.transient_store.begin_publish_one(mounted.operation.operation, self.stores.transient_store.generation_now(), mutation, self.stores.transient_one_item_factory.as_deref(), self.stores.transient_local_root_retirement_factory.clone()) {
                        Ok(publication) => {
                            mounted.pending_artifact_publication = Some(PendingArtifactStorePublication::Transient(publication));
                            ephemeral.transient.push(kept);
                            return Ok(());
                        }
                        Err(rejected) => {
                            let (reason, mutation) = rejected.into_owners();
                            ephemeral.transient.push(mutation);
                            return Err(ephemeral_rejection_fault(reason).into());
                        }
                    }
                } else if let Some(mutation) = ephemeral.window_transient.pop() {
                    let authority = match mounted.window_transient_authority.as_mut() {
                        Some(authority) => authority,
                        None => {
                            ephemeral.window_transient.push(mutation);
                            return Err(plugin_sdk_fault("window transient emission requires one exact captured ViewModel window authority").into());
                        }
                    };
                    let grant=self.mounted_policy.maintenance;
                    let refresh=match self.stores.window_transient_store.refresh_demands(authority,grant.maximum_copy_bytes){Ok(_)=>match granted_effect(cx,grant,|effect|self.stores.window_transient_store.refresh(authority,effect)){Ok(Some(step))=>step,Ok(None)=>Ok(semio_plugin_window_config_mutation::refresh::WindowAuthorityRefreshStep::Pending(Default::default())),Err(failure)=>{ephemeral.window_transient.push(mutation);return Err(failure.into());}},Err(error)=>Err(plugin_retirement_fault(error))};
                    match refresh{Ok(semio_plugin_window_config_mutation::refresh::WindowAuthorityRefreshStep::Ready(_))=>{},Ok(semio_plugin_window_config_mutation::refresh::WindowAuthorityRefreshStep::Pending(_))=>{ephemeral.window_transient.push(mutation);note_publication_wait(op,"the window transient authority refresh is pending (retained items, copy bytes, fuel)",[grant.maximum_items as u64,grant.maximum_copy_bytes as u64,cx.fuel_remaining()]);return Ok(());},Err(fault)=>{ephemeral.window_transient.push(mutation);return Err(fault.into());}}
                    if self.stores.window_transient_store.replaced(authority) {
                        mounted.publication_progress = mounted.publication_progress.saturating_add(1);
                        return Ok(());
                    }
                    if self.stores.window_transient_store.overtaken(authority) {
                        ephemeral.window_transient.push(mutation);
                        note_publication_wait(op,"another write moved the window transient root past the refreshed authority",[authority.generation,0,0]);
                        return Ok(());
                    }
                    let kept = semio_plugin_window_transient::window_transient::WindowTransientMutation { window_id: mutation.window_id.clone(), window_kind_id: mutation.window_kind_id, mutation: mutation.mutation.clone_boxed() };
                    match self.stores.window_transient_store.begin(mounted.operation.operation, authority, mutation) {
                        Ok(mut publication) => {
                            assert!(publication.request_committed_read(), "new Window transient publication must admit its operation-owned read request");
                            mounted.pending_artifact_publication = Some(PendingArtifactStorePublication::WindowTransient(publication));
                            ephemeral.window_transient.push(kept);
                            return Ok(());
                        }
                        Err(semio_plugin_window_transient::window_transient::RejectedWindowTransientEmission { mutation, fault }) => {
                            ephemeral.window_transient.push(mutation);
                            return Err(fault.into());
                        }
                    }
                } else {
                    let _=download;PublicationPageIntent::Download
                }
            }
            ArtifactToolCompletionValue::Emit(Ok(emit), ephemeral) => {
                let outcome=emit.prepare_child_original(cx);let preparation=match outcome{Ok(step)=>step,Err(fault)=>{
                    let progress=fault.retained_progress();if !progress.fits(retained){return Err(plugin_sdk_fault("original child preparation error exceeded mounted caller policy").into());}
                    if progress!=RetainedCloneProgress::default(){assert!(mounted.publication_ownership_progress.is_none(),"child preparation error cannot overwrite an original receipt");mounted.publication_ownership_progress=Some((retained,progress));}return Err(fault.into());
                }};
                let progress=preparation.progress();
                if !progress.fits(retained){return Err(plugin_sdk_fault("original emitted child preparation exceeded mounted caller policy").into());}
                if progress!=RetainedCloneProgress::default(){
                    assert!(mounted.publication_ownership_progress.is_none(),"child preparation cannot overwrite an original receipt");mounted.publication_ownership_progress=Some((retained,progress));return Ok(());
                }
                match preparation{ChildEmitPreparationStep::Ready(_)=>{},ChildEmitPreparationStep::Pending(_)=>{note_publication_wait(op,"the child emit preparation is pending (retained items, copy bytes, fuel)",[retained.maximum_items as u64,retained.maximum_copy_bytes as u64,cx.fuel_remaining()]);return Ok(())},ChildEmitPreparationStep::Refused(fault,_)=>return Err(fault.into())}
                if (emit.has_artifact_mutations() && !publication_lanes.contains(&ArtifactToolPublicationLane::Artifact))
                    || (!emit.config_mutations.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::Config) && !(mounted.published_artifact && A::config_follows_document_edit(&mounted.verb)))
                    || (!emit.window_config_mutations.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::WindowConfig))
                    || (!emit.draft_mutations.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::Draft))
                    || (!ephemeral.presence.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::Presence))
                    || (!ephemeral.transient.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::Transient))
                    || (!ephemeral.window_transient.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::WindowTransient))
                    || ((!emit.child_emits.is_empty() || !emit.owned_child_emits.is_empty()) && !publication_lanes.contains(&ArtifactToolPublicationLane::Child))
                    || (!emit.interaction_writes.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::Interaction))
                    || (!emit.ephemeral_writes.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::EphemeralWrite))
                {
                    return Err(plugin_sdk_fault("typed-operation emitted a store lane absent from its exact factory publication contract").into());
                }
                if !emit.ephemeral_writes.is_empty() {
                    return Err(plugin_sdk_fault("typed-operation ephemeral write publication unit is not landed: the EphemeralWrite lane has no publisher yet").into());
                }
                if emit.artifact_mutation_pages.is_some() && (!emit.child_emits.is_empty() || !emit.owned_child_emits.is_empty()) {
                    return Err(plugin_sdk_fault("paged document mutations require their local mounted edit owner").into());
                }
                if emit.has_artifact_mutations() || !emit.owned_child_emits.is_empty() {
                    self.media.require_operation_emitting_kind(&mounted.verb, self.tools.declared_dispatch_kind(&*self.host_events, &mounted.verb))?;
                    if A::ROLE == AppRole::Viewer {
                        return Err(viewer_read_only_fault(&mounted.verb).into());
                    }
                    if let Some(fault) = X::mutation_refusal(&*self.time_travel, &*self.tool_runs, &mounted.verb) {
                        return Err(fault.into());
                    }
                    if let Some(pending_txn_id) = self.txn.pending_transaction.as_ref().map(|pending| pending.txn_id.clone()) {
                        return Err(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.instance-busy", format!("verb {:?} would emit artifact mutations while transaction {pending_txn_id:?} is pending on this instance", mounted.verb)).into());
                    }
                    if emit.artifact_mutation_iter().any(Mutation::may_emit_foreign_steps) {
                        let mut running = self.stores.store.snapshot().map_err(|error| error.into_fault())?;
                        let foreign = Vec::new();
                        for op in emit.artifact_mutation_iter() {
                            if store::ColdMutation::foreign_step_source(op, &running, 0).map_err(|error| error.into_fault())?.is_some() { return Err(plugin_sdk_fault("foreign transaction output awaits its original staged preparation recipient").into()); }
                            let outcome = op.diff(&running);
                            if !outcome.is_applicable(protocol::MergePolicy::default()) {
                                return Err(MediaTransfers::<A>::transaction_fault(FaultOrigin::App, "transaction.member-rejected", format!("mutation outcome was rejected: {:?}", outcome.messages())).into());
                            }
                            running = protocol::apply_diff_cold(outcome.diff(), &running).map_err(|error| MediaTransfers::<A>::transaction_fault(FaultOrigin::App, "transaction.member-rejected", error.to_string()))?;
                        }
                        if !foreign.is_empty() {
                            let mut local_ops = Vec::with_capacity(emit.artifact_mutation_count());
                            for op in emit.artifact_mutation_iter() {
                                local_ops.push(::protocol::OpBinary::encode_op(op).unwrap_or_default());
                            }
                            self.txn.pending_transaction_proposal = Some(TransactionProposalDraft { local_ops, foreign });
                            emit.artifact_mutations.clear();
                            return Ok(());
                        }
                    }
                }
                if let Some(fault) = tool_transaction_shape_fault(
                    &mounted.verb,
                    emit.transaction.as_ref(),
                    emit.transaction_phase,
                    !emit.child_emits.is_empty() || !emit.owned_child_emits.is_empty(),
                    emit.has_artifact_mutations(),
                    emit.artifact_mutation_iter().any(Mutation::may_emit_foreign_steps),
                ) {
                    return Err(fault.into());
                }
                if emit.has_artifact_mutations() || !emit.child_emits.is_empty() || !emit.owned_child_emits.is_empty() {
                    if let Some(fault) = X::document_refusal(&*self.time_travel, &*self.tool_runs, &mounted.verb) {
                        return Err(fault.into());
                    }
                }
                if !self.history.close_streamed_transaction_unit(&mut *self.stores,emit,&mut mounted.pending_stream_abort,&mut mounted.stream_abort_resident,&mut mounted.stream_abort_completed,cx)?{note_publication_wait(op,"the streamed transaction close is not complete (fuel, retained items, copy bytes)",[cx.fuel_remaining(),cx.retained_grant().maximum_items as u64,cx.retained_grant().maximum_copy_bytes as u64]);return Ok(())}
                if !emit.owned_child_emits.is_empty() {
                    if !emit.child_emits.is_empty() || emit.owned_child_emits.len() > PRIVATE_CHILD_GROUP_MAXIMUM_CHILDREN { return Err(plugin_sdk_fault("mounted owned child group requires its one exact admitted typed source family").into()); }
                    let operation = mounted.operation.operation.0;
                    let captured_millis = i64::try_from(store::os_store::document_materialize::now_ms()).map_err(|_|plugin_sdk_fault("mounted child publication requires its original UTC clock capture"))?;
                    let grant=retained;
                    let step=self.child_composition.admit_private_child_group_frame(operation, captured_millis, u64::MAX, grant)?;
                    let progress=step.progress();
                    if !progress.fits(grant){return Err(plugin_sdk_fault("mounted child frame exceeded its original preparation grant").into());}
                    if progress!=RetainedCloneProgress::default(){
                        assert!(mounted.publication_ownership_progress.is_none(),"mounted child frame cannot overwrite its original unreturned receipt");
                        mounted.publication_ownership_progress=Some((retained,progress));
                    }
                    if self.child_composition.private_child_groups.get(operation).is_some(){mounted.owned_child_group=Some(operation);}
                    else if progress==RetainedCloneProgress::default(){note_publication_wait(op,"the private child group frame is not admitted (retained items, capacity bytes, depth)",[grant.maximum_items as u64,grant.maximum_capacity_bytes as u64,grant.maximum_depth as u64]);}
                    return Ok(());
                }
                if emit.child_emits.is_empty() && emit.owned_child_emits.is_empty() && emit.has_artifact_mutations() {
                    if let Some(fault) = self.stores.open_transaction_admission_fault(emit.transaction.as_ref()) {
                        return Err(fault.into());
                    }
                    if let Err(error) = store::os_store::one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<A::Snapshot, A::Mutation>(emit.artifact_mutation_iter()) {
                        return Err(error.into_fault().into());
                    }
                    let growth = store::os_store::one_item::ArtifactStoreOneItemFootprint::history_growth::<A::Snapshot, A::Mutation>(emit.artifact_mutation_iter()).map_err(|error| error.into_fault())?;
                    if !protocol::admit_document_archive_growth(mounted.operation.operation.0, growth) {
                        return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("document.archive-full"), "the document is as large as it can be saved and opened again").into());
                    }
                    let following = A::config_following_edit(self.stores.store.snapshot_ref(), &mut emit.artifact_mutation_iter(), self.stores.config_store.snapshot_ref(), &self.stores.store.envelope().id);
                    if let Err(error) = self.stores.store.admit_edit_room(emit.artifact_mutation_iter().count()).and_then(|()| self.stores.config_store.admit_edit_room(emit.config_mutations.len() + following.len())).and_then(|()| self.stores.draft_store.admit_edit_room(emit.draft_mutations.len())) {
                        return Err(store_publication_fault(error).into());
                    }
                    let streams=emit.transaction_phase==TransactionPhase::Stream;
                    let outbound=self.stores.store.backbone_ref().is_some();
                    let admitted = if self.media.original_picker.as_ref().is_some_and(|owner|
                        owner.mount_id == Some(mounted.operation.operation) && owner.source.matches(cx)) {
                        if !emit.artifact_mutations.is_empty() || emit.transaction.is_some() || streams {
                            return Err(plugin_sdk_fault("Original picker requires one internally qualified paged edit").into());
                        }
                        self.stores.store.admit_original_media_batch_with_pages(
                            mounted.operation.operation, mounted.artifact_generation, mounted.canonical_revision,
                            &mut mounted.actor_capture, &mut emit.artifact_mutation_pages, self.stores.artifact_one_item_factory.as_ref(),
                            self.tools.tool_controller_id(), Some(&mounted.verb), None, retained,
                        )
                    } else {
                        self.stores.store.admit_apply_batch_with_pages(mounted.operation.operation,mounted.artifact_generation,mounted.canonical_revision,&mut mounted.actor_capture,&mut emit.artifact_mutations,&mut emit.artifact_mutation_pages,HistoryLane::Document,self.stores.artifact_one_item_factory.as_ref(),&mut emit.transaction,Some(&mounted.verb),None,outbound,retained)
                    };
                    if let Some((mut publication,ownership)) = admitted.map_err(|error|batch_admission_fault(error,self.stores.store.envelope().vcs.edits.len()))? {
                        publication.set_transaction_open(streams);
                        emit.transaction_phase=TransactionPhase::Commit;
                        emit.config_mutations.extend(following);
                        mounted.publication_ownership_progress=Some((retained,ownership));
                        mounted.pending_artifact_publication=Some(PendingArtifactStorePublication::Artifact(publication));
                    }else{note_publication_wait(op,"the artifact batch admission was not funded (retained items, copy bytes, capacity bytes)",[retained.maximum_items as u64,retained.maximum_copy_bytes as u64,retained.maximum_capacity_bytes as u64]);}
                    return Ok(());
                }
                if !emit.config_mutations.is_empty() {
                    self.stores.note_config_publication(op,&emit.config_mutations)?;
                    let revision=self.stores.config_store.content_revision_now();
                    mounted.config_generation=self.stores.config_store.generation();
                    let mut transaction=None;
                    if let Some((publication,ownership))=self.stores.config_store.admit_apply_batch(mounted.operation.operation,mounted.config_generation,revision,&mut mounted.actor_capture,&mut emit.config_mutations,HistoryLane::Document,self.stores.config_one_item_factory.as_ref(),&mut transaction,Some(&mounted.verb),None,false,retained).map_err(|error|batch_admission_fault(error,self.stores.config_store.envelope().vcs.edits.len()))? {
                        mounted.publication_ownership_progress=Some((retained,ownership));
                        mounted.pending_artifact_publication=Some(PendingArtifactStorePublication::Config(publication));
                    }
                    return Ok(());
                } else if !emit.window_config_mutations.is_empty() {
                    let authority = mounted.window_config_authority.as_ref().ok_or_else(|| plugin_sdk_fault("window config emission requires one exact captured ViewModel window authority"))?;
                    let begun=match self.stores.window_config_store.admit_begin(mounted.operation.operation,&mut mounted.actor_capture,&mut emit.window_config_mutations,authority,retained){Err(error) if error.kind==semio_framework_value::ValueRefusalKind::Canceled=>return self.cancel_stale_publication(mounted,cx,"typed-operation window configuration root went stale before its begin was admitted"),other=>other.map_err(|error|error.into_fault())?};
                    if let Some((publication,ownership))=begun {
                        mounted.publication_ownership_progress=Some((retained,ownership));
                        mounted.pending_artifact_publication=Some(PendingArtifactStorePublication::WindowConfig(publication));
                    }
                    return Ok(());
                } else if !emit.draft_mutations.is_empty() {
                    let revision=self.stores.draft_store.content_revision_now();
                    let mut transaction=None;
                    if let Some((publication,ownership))=self.stores.draft_store.admit_apply_batch(mounted.operation.operation,mounted.draft_generation,revision,&mut mounted.actor_capture,&mut emit.draft_mutations,HistoryLane::Document,self.stores.draft_one_item_factory.as_ref(),&mut transaction,Some(&mounted.verb),None,false,retained).map_err(|error|batch_admission_fault(error,self.stores.draft_store.envelope().vcs.edits.len()))? {
                        mounted.publication_ownership_progress=Some((retained,ownership));
                        mounted.pending_artifact_publication=Some(PendingArtifactStorePublication::Draft(publication));
                    }
                    return Ok(());
                } else if !emit.child_emits.is_empty() {
                    if mounted.pending_child_publication.is_some() {
                        return Err(plugin_sdk_fault("typed-operation retained more than one child-group publication owner").into());
                    }
                    if let Err(error) = self.stores.store.admit_edit_room(emit.artifact_mutations.len()).and_then(|()| self.stores.config_store.admit_edit_room(emit.config_mutations.len())).and_then(|()| self.stores.draft_store.admit_edit_room(emit.draft_mutations.len())) {
                        return Err(store_publication_fault(error).into());
                    }
                    mounted.pending_child_publication = Some(PendingChildGroupPublication::new(std::mem::take(&mut emit.artifact_mutations), std::mem::take(&mut emit.child_emits), emit.transaction.take())?);
                    return Ok(());
                } else {
                    MediaTransfers::<A>::mint_extension_invocations(mounted.meta.instance_id, emit)?;
                    if let Some(Effect::DownloadMediaExport{filename,mime_type,data,encoding:Some(encoding)})=emit.effects.last().filter(|effect|matches!(effect,Effect::DownloadMediaExport{encoding:Some(encoding),..} if encoding=="retained-byte-range-v1")) {
                        if emit.effects.len()!=1 || filename.is_empty() || filename.len()>255 || mime_type.is_empty() || mime_type.len()>128 || data.is_empty() || data.len()>2048 || !emit.events.is_empty() || !emit.tasks.is_empty() || !ephemeral.presence.is_empty() || !ephemeral.transient.is_empty() || !ephemeral.window_transient.is_empty() { return Err(plugin_sdk_fault("retained range requires one bounded terminal effect").into()); }
                        let _=encoding; PublicationPageIntent::RetainedRange
                    } else if !emit.effects.is_empty(){
                        let typed_load=matches!(emit.effects.last(),Some(Effect::LoadDocument{..}));
                        let origin_bytes=if typed_load{token.operation.checked_ilog10().unwrap_or(0) as usize+token.generation.checked_ilog10().unwrap_or(0) as usize+2}else{0};
                        let d=semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Effect>()+std::mem::size_of::<semio_plugin_instance_jobs::jobs_components::OwnedHostEffect>()+std::mem::size_of::<Option<PublicationPagePlan>>()+2*std::mem::size_of::<bool>()+origin_bytes,capacity_bytes:if typed_load{40}else{0},depth:1,..Default::default()};
                        if !cx.retained_work_can_enter(d){note_publication_wait(op,"the effect outbox page is not funded (retained items, copy bytes, depth)",[cx.retained_grant().maximum_items as u64,cx.retained_grant().maximum_copy_bytes as u64,d.copy_bytes as u64]);return Ok(())}
                        let effect=emit.effects.pop().unwrap();let effect=self.child_composition.keep_load_effect_now(&*self.stores,effect,&mounted.verb)?;
                        let effect=match effect{Effect::LoadDocument{pack,spr}=>Effect::LoadOperationDocument{pack,spr,origin:semio_framework::kernel::HostEffectOrigin{receiver:token.receiver,operation:token.operation.to_string(),generation:token.generation.to_string(),sequence:token.sequence,attempt:token.attempt}},other=>other};
                        let retained=match &effect{Effect::LoadOperationDocument{origin,..}=>origin.operation.capacity()+origin.generation.capacity(),_=>0};
                        let owner=semio_plugin_instance_jobs::jobs_components::HostEffectOwner::Mounted{origin:mounted.mounted_origin,operation:token.operation,generation:token.generation,instance:token.receiver};
                        if let Err(owned)=self.tools.typed_effect_outbox.push(semio_plugin_instance_jobs::jobs_components::OwnedHostEffect{effect,owner,issuance:Some(semio_plugin_instance_jobs::jobs_components::HostEffectIssuance{sequence:token.sequence,attempt:token.attempt})}){let effect=owned.effect;emit.effects.push(match effect{Effect::LoadOperationDocument{pack,spr,..}=>Effect::LoadDocument{pack,spr},other=>other});return Err(plugin_sdk_fault("typed-operation effect receiver is saturated").into())}
                        mounted.page_publication.effect_handed_off=true;mounted.progress_pending=true;
                        mounted.page_publication.plan=Some(PublicationPagePlan{token,intent:PublicationPageIntent::Accepted{lane:TypedOperationResultLane::Effect,count:self.tools.typed_effect_outbox.len()as u64}});
                        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:retained,..Default::default()})?;cx.consume_fuel(1);return Ok(())
                    }else if !emit.events.is_empty(){
                        let d=semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of_val(emit.events.last().unwrap())+std::mem::size_of::<Option<PublicationPagePlan>>(),depth:1,..Default::default()};
                        if !cx.retained_work_can_enter(d){note_publication_wait(op,"the event outbox page is not funded (retained items, copy bytes, depth)",[cx.retained_grant().maximum_items as u64,cx.retained_grant().maximum_copy_bytes as u64,d.copy_bytes as u64]);return Ok(())}
                        let event=emit.events.pop().unwrap();if let Err(event)=self.tools.typed_event_outbox.push(event){emit.events.push(event);return Err(plugin_sdk_fault("typed-operation event receiver is saturated").into())}
                        mounted.page_publication.plan=Some(PublicationPagePlan{token,intent:PublicationPageIntent::Accepted{lane:TypedOperationResultLane::Event,count:self.tools.typed_event_outbox.len()as u64}});
                        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())
                    }else if !emit.tasks.is_empty(){
                        let task=emit.tasks.remove(0);semio_plugin_reactor_tasks::tasks_task_lane::spawn_task(mounted.meta.instance_id,&mounted.meta,task)?;return Ok(())
                } else if let Some(mutation) = ephemeral.presence.pop() {
                    if self.stores.presence_store.supersedes(mounted.operation.operation, &mutation) {
                        mounted.publication_progress = mounted.publication_progress.saturating_add(1);
                        return Ok(());
                    }
                    let kept = mutation.clone();
                    match self.stores.presence_store.begin_publish_one(mounted.operation.operation, self.stores.presence_store.generation_now(), mutation, self.stores.presence_one_item_factory.as_deref(), self.stores.presence_local_root_retirement_factory.clone()) {
                        Ok(publication) => {
                            mounted.pending_artifact_publication = Some(PendingArtifactStorePublication::Presence(publication));
                            ephemeral.presence.push(kept);
                            return Ok(());
                        }
                        Err(rejected) => {
                            let (reason, mutation) = rejected.into_owners();
                            ephemeral.presence.push(mutation);
                            return Err(ephemeral_rejection_fault(reason).into());
                        }
                    }
                } else if let Some(mutation) = ephemeral.transient.pop() {
                    if self.stores.transient_store.supersedes(mounted.operation.operation, &mutation) {
                        mounted.publication_progress = mounted.publication_progress.saturating_add(1);
                        return Ok(());
                    }
                    let kept = mutation.clone();
                    match self.stores.transient_store.begin_publish_one(mounted.operation.operation, self.stores.transient_store.generation_now(), mutation, self.stores.transient_one_item_factory.as_deref(), self.stores.transient_local_root_retirement_factory.clone()) {
                        Ok(publication) => {
                            mounted.pending_artifact_publication = Some(PendingArtifactStorePublication::Transient(publication));
                            ephemeral.transient.push(kept);
                            return Ok(());
                        }
                        Err(rejected) => {
                            let (reason, mutation) = rejected.into_owners();
                            ephemeral.transient.push(mutation);
                            return Err(ephemeral_rejection_fault(reason).into());
                        }
                    }
                } else if let Some(mutation) = ephemeral.window_transient.pop() {
                    let authority = match mounted.window_transient_authority.as_mut() {
                        Some(authority) => authority,
                        None => {
                            ephemeral.window_transient.push(mutation);
                            return Err(plugin_sdk_fault("window transient emission requires one exact captured ViewModel window authority").into());
                        }
                    };
                    let grant=self.mounted_policy.maintenance;
                    let refresh=match self.stores.window_transient_store.refresh_demands(authority,grant.maximum_copy_bytes){Ok(_)=>match granted_effect(cx,grant,|effect|self.stores.window_transient_store.refresh(authority,effect)){Ok(Some(step))=>step,Ok(None)=>Ok(semio_plugin_window_config_mutation::refresh::WindowAuthorityRefreshStep::Pending(Default::default())),Err(failure)=>{ephemeral.window_transient.push(mutation);return Err(failure.into());}},Err(error)=>Err(plugin_retirement_fault(error))};
                    match refresh{Ok(semio_plugin_window_config_mutation::refresh::WindowAuthorityRefreshStep::Ready(_))=>{},Ok(semio_plugin_window_config_mutation::refresh::WindowAuthorityRefreshStep::Pending(_))=>{ephemeral.window_transient.push(mutation);note_publication_wait(op,"the window transient authority refresh is pending (retained items, copy bytes, fuel)",[grant.maximum_items as u64,grant.maximum_copy_bytes as u64,cx.fuel_remaining()]);return Ok(());},Err(fault)=>{ephemeral.window_transient.push(mutation);return Err(fault.into());}}
                    if self.stores.window_transient_store.replaced(authority) {
                        mounted.publication_progress = mounted.publication_progress.saturating_add(1);
                        return Ok(());
                    }
                    let kept = semio_plugin_window_transient::window_transient::WindowTransientMutation { window_id: mutation.window_id.clone(), window_kind_id: mutation.window_kind_id, mutation: mutation.mutation.clone_boxed() };
                    match self.stores.window_transient_store.begin(mounted.operation.operation, authority, mutation) {
                        Ok(mut publication) => {
                            assert!(publication.request_committed_read(), "new Window transient publication must admit its operation-owned read request");
                            mounted.pending_artifact_publication = Some(PendingArtifactStorePublication::WindowTransient(publication));
                            ephemeral.window_transient.push(kept);
                            return Ok(());
                        }
                        Err(semio_plugin_window_transient::window_transient::RejectedWindowTransientEmission { mutation, fault }) => {
                            ephemeral.window_transient.push(mutation);
                            return Err(fault.into());
                        }
                    }
                    }else{
                        if mounted.ui_pending&&self.tool_machines.refold_owed&&(!self.tool_machines.typing.is_empty()||!self.tool_machines.gestures.is_empty()||!self.tool_machines.presses.is_empty()){
                            if let semio_plugin_retained_command_operation::typed_operation::ToolSettlementUnit::Waiting(wait)=self.as_render().follow_before_writer(cx,"ui refresh")?{semio_plugin_retained_command_operation::typed_operation::note_publication_unit_wait(op,wait);}
                            return Ok(());
                        }
                        let copy=&mut mounted.page_publication.ui_copy;
                        if !copy.ready(){let d=copy.demands(&emit.ui_scope,retained.maximum_copy_bytes)?;semio_framework_job::close_original_retained_step(cx,d,|g|copy.advance(&emit.ui_scope,g))?;return Ok(())}
                        let mut d=semio_plugin_retained_command_operation::typed_operation::MountedUiCopy::transfer_demands();d.copy_bytes+=std::mem::size_of::<Option<PublicationPagePlan>>()+std::mem::size_of::<bool>();
                        if !cx.retained_work_can_enter(d){note_publication_wait(op,"the ui outbox page is not funded (retained items, copy bytes, depth)",[cx.retained_grant().maximum_items as u64,cx.retained_grant().maximum_copy_bytes as u64,d.copy_bytes as u64]);return Ok(())}
                        let scope=copy.take();
                        let intent=if mounted.ui_pending{match self.tools.typed_ui_outbox.push(scope){Ok(())=>{},Err(scope)=>{copy.restore(scope);return Err(plugin_sdk_fault("typed-operation UI receiver is saturated").into())}}mounted.ui_pending=false;PublicationPageIntent::Ui}
                        else{match self.tools.typed_completion_outbox.push(TypedOperationCompletionWitness{operation:token.operation,ui_scope:scope}){Ok(())=>{},Err(witness)=>{copy.restore(witness.ui_scope);return Err(plugin_sdk_fault("typed-operation completion receiver is saturated").into())}}PublicationPageIntent::Raw{lane:TypedOperationResultLane::Terminal,reason:PublicationRawReason::Complete}};
                        mounted.page_publication.plan=Some(PublicationPagePlan{token,intent});cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())
                    }
                }
            }
        };
        mounted.reserve_result_intent(intent,cx)?;Ok(())
    }
    /// 🛑️ Cancels one mounted publication whose captured root a newer commit superseded, as a benign `interactive-job.stale` terminal fault.
    fn cancel_stale_publication(&mut self, mounted: &mut MountedTypedCommandFullOperation<A>, cx: &mut semio_framework_job::StepContext<'_>, message: &'static str) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        let landed = mounted.published_artifact || mounted.published_config || mounted.published_window_config;
        self.end_publication(mounted, cx, if landed { "interactive-job.partially-applied" } else { "interactive-job.stale" }, message)
    }
    /// 🧾️ Cancels one mounted publication under the terminal fault it is refused with.
    fn end_publication(&mut self, mounted: &mut MountedTypedCommandFullOperation<A>, cx: &mut semio_framework_job::StepContext<'_>, code: &str, message: &str) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
            let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of_val(&mounted.terminal_fault), depth: 1, ..Default::default() };
            cx.with_original_retirement(|cx| {
                semio_framework_job::close_original_retained_step(cx, demand, |_| {
                    mounted.terminal_fault = Some(semio_plugin_decl_app::completion_fault::borrowed_report(
                        FaultOrigin::Framework, code, semio_framework::Severity::Error,
                        message, false,
                    ));
                    mounted.cancellation_lease.as_ref().expect("claimed publication lease").cancel();
                    semio_framework_value::RetainedWorkOutcome {
                        work: 1,
                        result: Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })),
                    }
                })?;
                Ok(())
            })?;
            return Ok(());
    }
    fn advance_mounted_archive_media(&mut self, mounted: &mut MountedTypedCommandFullOperation<A>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        use protocol::DocumentArchiveLoadState as State;
        use semio_framework_value::RetirementDemand;
        let cancelled = cx.is_cancelled() || mounted.cancellation_lease.as_ref().is_some_and(ToolCancellationLease::publication_is_cancelled);
        let Some(picker) = self.media.original_picker.as_mut() else { return Err(plugin_sdk_fault("archive completion lost its picker owner").into()); };
        if picker.mount_id != Some(mounted.operation.operation) || !picker.source.matches(cx) { return Err(plugin_sdk_fault("archive completion changed its picker source").into()); }
        let Some(ArtifactToolCompletionValue::ArchiveMedia(media, archive, operation)) = mounted.publication.as_mut() else { return Err(plugin_sdk_fault("archive completion changed its owner").into()); };
        if picker.archive_failure.is_some() {
            if picker.archive_producer.is_some() { picker.close_input(cx)?; return Ok(()); }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<semio_framework_job::OriginalTurnFailure>>(), ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(()); }
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            return Err(picker.archive_failure.take().expect("retained archive failure").into());
        }
        if let Some(id) = *operation {
            let load = self.ingest.document_archive_loads.get(id).ok_or_else(|| plugin_sdk_fault("mounted archive operation disappeared"))?;
            if load.picker_authority != Some((mounted.operation.operation,id,mounted.canonical_revision,picker.source)) { return Err(plugin_sdk_fault("mounted archive picker authority changed before receipt").into()); }
            let state = load.status().state;
            let frontier = load.committed_frontier;
            let incarnation = load.committed_incarnation;
            if matches!(state, State::Pending | State::Running) {
                if cancelled { self.ingest.request_document_archive_cancel(id); }
                return Ok(());
            }
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<u64>>() + size_of::<Option<(u64, [u8; 32])>>() + std::mem::size_of_val(&picker.committed) + 4 * size_of::<bool>(), depth: 1, ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(()); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.ingest.acknowledge_document_archive_load(id)?;
            *operation = None;
            if state == State::Ready {
                let (generation, revision) = frontier.ok_or_else(|| plugin_sdk_fault("ready archive lost its committed frontier"))?;
                let incarnation = incarnation.ok_or_else(|| plugin_sdk_fault("ready archive lost its committed incarnation"))?;
                if incarnation != self.child_composition.document_incarnation { return Err(Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.stale"),"archive commit incarnation changed before picker receipt").into()); }
                if generation != self.stores.store.generation_now() || revision != self.stores.store.content_revision_now() { return Err(plugin_sdk_fault("archive committed frontier changed before picker receipt").into()); }
                mounted.archive_committed_incarnation = Some(incarnation);
                mounted.artifact_generation = generation;
                mounted.canonical_revision = revision;
                mounted.operation.base_revision = semio_framework_job::RevisionId(u64::from_be_bytes(revision[..8].try_into().expect("revision lane width")));
                mounted.operation.generation = semio_framework_job::Generation(generation);
                mounted.published_artifact = true;
                mounted.ui_pending = true;
                mounted.command_logged = true;
                picker.mark_committed(mounted.operation.operation.0, generation, revision);
            } else {
                if state == State::Cancelled { if let Some(lease) = mounted.cancellation_lease.as_ref() { lease.cancel(); } mounted.reserve_cancelled_result(cx)?; }
                else { return Err(plugin_sdk_fault("mounted archive import failed").into()); }
            }
            return Ok(());
        }
        if cancelled {
            if picker.archive_producer.is_some() { picker.close_input(cx)?; return Ok(()); }
            mounted.reject_cancelled_publication()?;
            mounted.reserve_cancelled_result(cx)?;
            return Ok(());
        }
        let lease = mounted.cancellation_lease.as_ref().ok_or_else(|| plugin_sdk_fault("mounted archive lacks its cancellation lease"))?;
        let Some(_permit) = lease.try_claim_publication() else { return Ok(()); };
        if self.stores.store.generation_now() != mounted.artifact_generation || self.stores.store.content_revision_now() != mounted.canonical_revision {
            if picker.archive_producer.is_some() { picker.close_input(cx)?; return Ok(()); }
            return Err(plugin_sdk_fault("mounted archive source became stale").into());
        }
        let (port, media) = media.as_ref().ok_or_else(|| plugin_sdk_fault("archive completion lost its source media"))?;
        let semio_framework::MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::Bytes(_) } = &media.payload else { return Err(plugin_sdk_fault("archive completion is not intrinsic byte media").into()); };
        if !A::original_archive_media_type(port, schema).is_some_and(|expected| expected == media.media_type) { return Err(plugin_sdk_fault("archive completion changed its declared port, schema or media type").into()); }
        if archive.is_none() {
            let envelope = self.stores.store.envelope();
            let target = semio_plugin_decl_app::OriginalMediaArchiveTarget { document_id: &envelope.id, dialect: A::DIALECT, owner: envelope.owner.as_ref(), witness: (self.child_composition.document_incarnation, self.stores.store.generation_now()) };
            if picker.archive_producer.is_none() {
                let reserve = size_of::<Option<semio_framework_job::OriginalTurnFailure>>();
                let grant = cx.retained_grant();
                if grant.maximum_items < 2 || grant.maximum_copy_bytes < reserve || grant.maximum_depth == 0 { return Ok(()); }
                let loan = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - reserve, ..grant };
                match cx.with_retained_loan(loan, |cx| A::begin_original_archive_media(target, media, &mut picker.archive_producer, cx)) {
                    Ok(admitted) if admitted == picker.archive_producer.is_some() => {},
                    Ok(_) => {
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: reserve, ..Default::default() })?;
                        picker.archive_failure = Some(ValueError::invariant("archive producer admission changed its owner").into());
                    }
                    Err(failure) => {
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: reserve, ..Default::default() })?;
                        picker.archive_failure = Some(failure);
                    }
                }
                return Ok(());
            }
            let reserve = size_of::<Option<semio_framework_job::OriginalTurnFailure>>();
            let grant = cx.retained_grant();
            if grant.maximum_items < 2 || grant.maximum_copy_bytes < reserve || grant.maximum_depth == 0 { return Ok(()); }
            let loan = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - reserve, ..grant };
            let result = cx.with_retained_loan(loan, |cx| picker.archive_producer.as_mut().expect("admitted producer").advance(target, media, archive, cx));
            if let Err(failure) = result {
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: reserve, ..Default::default() })?;
                picker.archive_failure = Some(failure);
            }
            return Ok(());
        }
        if picker.archive_producer.is_some() { picker.close_input(cx)?; return Ok(()); }
        let id = mounted.operation.operation.0;
        let authority = (mounted.operation.operation, id, mounted.canonical_revision, picker.source, (self.child_composition.document_incarnation, self.stores.store.generation_now()));
        if self.ingest.begin_document_archive_load(id, archive.as_mut().expect("archive owner"), None, &mut picker.archive_admission, semio_plugin_instance_docs::ArchiveLoadIntent::Restore, Some(authority), cx)? {
            *operation = Some(id);
        }
        Ok(())
    }

    fn advance_mounted_genesis_replacement(&mut self,mounted:&mut MountedTypedCommandFullOperation<A>,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        use semio_plugin_decl_app::tool_contract::ArtifactBoundedToolFault;
        use semio_plugin_instance_docs::docs_ingress::{ArtifactEnvelopeDecodeOperationHandle as Handle, ArtifactEnvelopeDecodeOperationPoll as Poll};
        let Some(ArtifactToolCompletionValue::Genesis(None,Some((operation,generation))))=mounted.publication.as_ref() else {
            return Err(plugin_sdk_fault("mounted genesis replacement lost its exact handle").into());
        };
        let handle=Handle{operation:semio_framework_job::OperationId(*operation),generation:semio_framework_job::Generation(*generation)};
        let cancelled=cx.is_cancelled()||mounted.cancellation_lease.as_ref().is_some_and(ToolCancellationLease::publication_is_cancelled);
        let status=self.ingest.poll_artifact_store_replacement(handle);
        if matches!(status,Poll::Pending|Poll::Progress) {
            if cancelled { self.ingest.cancel_artifact_store_replacement(handle)?; }
            return Ok(());
        }
        let natural = self.media.natural_source.as_ref().is_some_and(|owner|
            owner.mount_id == Some(mounted.operation.operation) && owner.source.matches(cx));
        let natural_receipt = if natural { size_of::<bool>() } else { 0 };
        let frontier=self.ingest.artifact_store_genesis_replacement_frontier(handle,mounted.operation.operation);
        let demand=semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Option<(u64,u64)>>() + 2*std::mem::size_of::<[u8;32]>() + 4*std::mem::size_of::<u64>() + 3*std::mem::size_of::<bool>() + std::mem::size_of::<Option<u64>>() + natural_receipt + std::mem::size_of::<Option<ArtifactBoundedToolFault>>(),depth:1,..Default::default()};
        let settled=cx.with_original_retirement(|cx|->Result<_,semio_framework_job::OriginalTurnFailure>{
            if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(None); }
            let fault=if status==Poll::Fault {self.ingest.artifact_store_replacement_refusal(handle)} else {None};
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;
            cx.consume_fuel(1);
            if !self.ingest.acknowledge_artifact_store_replacement(handle)? {
                return Err(plugin_sdk_fault("terminal typed genesis replacement lost its acknowledgment authority").into());
            }
            let Some(ArtifactToolCompletionValue::Genesis(_,slot))=mounted.publication.as_mut() else {unreachable!()};
            *slot=None;
            Ok(Some(fault))
        })?;
        let Some(fault)=settled else {return Ok(())};
        if let Some((generation,revision,incarnation))=frontier {
            if generation!=self.stores.store.generation_now()||revision!=self.stores.store.content_revision_now(){
                return Err(plugin_sdk_fault("committed typed genesis frontier changed before acknowledgment").into());
            }
            mounted.genesis_committed_incarnation=Some(incarnation);
            mounted.artifact_generation=generation;
            mounted.canonical_revision=revision;
            mounted.operation.base_revision=semio_framework_job::RevisionId(u64::from_be_bytes(revision[..8].try_into().unwrap()));
            mounted.operation.generation=semio_framework_job::Generation(generation);
            mounted.published_artifact=true;
            if natural { self.media.natural_source.as_mut().expect("matched natural publication").committed = true; }
            mounted.ui_pending=true;
            mounted.command_logged=true;
        }
        match status {
            Poll::Ready if frontier.is_some()=>Ok(()),
            Poll::Cancelled=>{if let Some(lease)=mounted.cancellation_lease.as_ref(){lease.cancel();}mounted.reserve_cancelled_result(cx)?;Ok(())},
            _=>{
                let fault=fault.unwrap_or_else(||plugin_sdk_fault("typed genesis replacement returned no authorized commit"));
                mounted.terminal_fault=Some(ArtifactBoundedToolFault::from_fault(&fault));
                if let Some(lease)=mounted.cancellation_lease.as_ref(){lease.cancel();}
                Err(fault.into())
            },
        }
    }

}


