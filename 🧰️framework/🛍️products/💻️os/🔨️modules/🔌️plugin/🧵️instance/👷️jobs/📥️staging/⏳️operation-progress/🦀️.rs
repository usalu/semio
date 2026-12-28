//! 🛖️ Staged slice of the `operation-progress` band of the mounted artifact instance: its `instance-jobs` members (WP6 step S0 of the instance family).
//!
//! ⏳️ The instance's operation-progress publication.
use semio_plugin_composition_publication::MountedTypedCommandFullOperationStage;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_operation::ArtifactOperationProgress;
use semio_plugin_operation::CANCEL_TYPED_OPERATION_ACTION_ID;
use semio_framework_value::DslValue;
use semio_framework::{Fault, FaultCode, FaultOrigin};
use semio_framework::kernel::UiDirtyScope;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_plugin_decl_emission::Emit;
use semio_framework::FaultFrom;
use store::Mutation;
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_reactor_app::operation_progress::{decode_operation_cancellation, operation_cancellation_target_admitted, operation_progress_dirty_scope};
use semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS;
use semio_plugin_decl_emission::ActionMeta;
use std::future::Future;
use semio_framework::kernel::InvocationResult;
use store::{MemberFactory, SpaceMember};
use crate::jobs_components::ToolOperations;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_ui_contract::*;
#[cfg(test)]
use semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobFactory;
use semio_framework_value_derive::{FromValue, ToValue};
use store::MutationDiff;
use protocol::OpBinary;
#[cfg(test)]
use semio_plugin_decl_views::tool_run_contract::ToolRunRetargetableJob;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_window_config::WindowConfigOwner;
use semio_ui_contract::*;

impl<A: ArtifactApp> ToolOperations<A> {
    pub fn operation_progress_snapshot(&self) -> Vec<ArtifactOperationProgress> {
        let mut result = Vec::new();
        self.tool_operations.each_id(|id| {
            let Some(operation) = self.tool_operations.get(id) else { return };
            let awaiting_host_effect = operation.publication_lanes.iter().any(|lane| matches!(lane, semio_plugin_decl_tool_records::ArtifactToolPublicationLane::HostOnly)) && !operation.page_publication.effect_handed_off && operation.terminal_fault.is_none() && operation.cancellation_lease.is_some();
            let awaiting_archive = matches!(operation.publication.as_ref(), Some(semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue::ArchiveMedia(..))) && !operation.published_artifact && operation.terminal_fault.is_none();
            let awaiting_completion = operation.publication.is_none() && operation.completion.is_some() && operation.terminal_fault.is_none();
            let batch = operation.batch_progress();
            if operation.terminal_seen && batch.is_none() && !awaiting_host_effect && !awaiting_archive && !awaiting_completion { return }
            let resumable = operation.contract.is_some_and(|contract| matches!(contract.shape, semio_framework::ToolExecutionShape::Resumable));
            let Some(completed_units) = batch.map(|(folded, _)| folded).or(operation.progress).or(resumable.then_some(0)) else { return };
            let Some(label) = self.registry.get(&operation.verb).map(|definition| definition.label.clone()).or_else(|| self.registry.get_command(&operation.verb).map(|definition| definition.label.clone())) else { return };
            result.push(ArtifactOperationProgress {
                tool_id: operation.verb.clone(),
                actor: operation.meta.actor.as_str().to_owned(),
                app_instance_id: operation.meta.instance_id,
                window_id: operation.meta.view_state.as_deref().and_then(|view| view.window_id.clone()),
                operation_id: operation.operation.operation.0,
                generation: operation.admission_generation,
                label,
                completed_units,
                total_units: batch.map(|(_, total)| total).or_else(|| A::operation_progress_total(&operation.verb)),
                cancelling: operation.cancellation_lease.as_ref().is_some_and(|lease| lease.cancel_token().is_cancelled_now()),
            });
        });
        self.latest_wins_commands.each_id(|id| {
            if self.tool_operations.get(id).is_some() { return }
            let Some(pending) = self.latest_wins_commands.get(id) else { return };
            let (Some(admission), Some(meta)) = (pending.admission.as_ref(), pending.meta.as_ref()) else { return };
            if pending.closing || !matches!(admission.proof.contract().shape, semio_framework::ToolExecutionShape::Resumable) { return }
            let Some(label) = self.registry.get(&admission.verb).map(|definition| definition.label.clone()).or_else(|| self.registry.get_command(&admission.verb).map(|definition| definition.label.clone())) else { return };
            result.push(ArtifactOperationProgress {
                tool_id: admission.verb.clone(),
                actor: meta.actor.as_str().to_owned(),
                app_instance_id: meta.instance_id,
                window_id: meta.view_state.as_deref().and_then(|view| view.window_id.clone()),
                operation_id: pending.operation.operation.0,
                generation: pending.admission_generation,
                label,
                completed_units: 0,
                total_units: A::operation_progress_total(&admission.verb),
                cancelling: pending.cancel_requested || pending.lease.as_ref().is_some_and(|lease| lease.cancel_token().is_cancelled_now()),
            });
        });
        result
    }

    /// ⏳️ The app's declared operation-progress scope ([`ArtifactApp::operation_progress_scope`]) once an operation's
    /// progress changed or it retired; `None` when nothing changed or the app renders no progress.
    pub fn take_operation_progress_scope(&mut self) -> Option<UiDirtyScope> {
        let mut changed = std::mem::take(&mut self.operation_progress_retired);
        for index in 0..ARTIFACT_LIVE_OUTPUT_SLOTS {
            if let Some((_, operation)) = self.tool_operations.entry_mut(index) {
                changed |= std::mem::take(&mut operation.progress_pending);
            }
        }
        operation_progress_dirty_scope(changed, A::operation_progress_scope)
    }

    /// ↩️ Cancels the newest long preparation of this actor that has published nothing yet, so an undo takes back the running
    /// import and no edit before it; `false` when there is none.
    pub fn cancel_unpublished_preparation(&mut self, meta: &ActionMeta) -> bool {
        let newest = self.tool_operations.entries_from(0).filter(|(_, (_, operation))| {
            operation.contract.is_some_and(|contract| contract.rebases()) && operation.meta.instance_id == meta.instance_id && operation.meta.actor == meta.actor && !operation.user_cancel_requested
                && !(operation.published_artifact || operation.published_config || operation.published_window_config) && !operation.page_publication.effect_handed_off
                && matches!(operation.stage, MountedTypedCommandFullOperationStage::Worker | MountedTypedCommandFullOperationStage::Publishing) && operation.cancellation_lease.is_some()
        }).map(|(_, (id, _))| *id).max();
        let Some(operation) = newest.and_then(|id| self.tool_operations.get_mut(id)) else { return false };
        operation.user_cancel_requested = true;
        if let Some(lease) = operation.cancellation_lease.as_ref() { lease.cancel(); }
        self.operation_progress_retired = true;
        true
    }

    /// 🛑️ Cancels one live operation by its exact identity; an unknown target is a benign no-op. The id is never
    /// reused and a running operation's generation only advances (it adopts the live document's when it rebases),
    /// so a Cancel naming an earlier generation still names this operation; only one it never had is refused.
    pub async fn dispatch_operation_cancellation(&mut self, args: Option<&DslValue>, meta: &ActionMeta) -> Result<InvocationResult, Fault> {
        let (id, generation) = args.and_then(decode_operation_cancellation).ok_or_else(|| plugin_sdk_fault("operation cancellation requires exact operationId and generation"))?;
        if self.tool_operations.get(id).is_none() {
            let Some(pending) = self.latest_wins_commands.get_mut(id) else { return Ok(ToolOperations::<A>::empty_result(CANCEL_TYPED_OPERATION_ACTION_ID, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await); };
            let Some(pending_meta) = pending.meta.as_ref() else { return Ok(ToolOperations::<A>::empty_result(CANCEL_TYPED_OPERATION_ACTION_ID, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await); };
            if pending_meta.instance_id != meta.instance_id || pending_meta.actor != meta.actor || pending.admission_generation != generation {
                return Err(plugin_sdk_fault(format!("operation cancellation authority does not match: instance {}/{} actor {}/{} generation {}/{} (operation/request)",pending_meta.instance_id,meta.instance_id,pending_meta.actor.as_str(),meta.actor.as_str(),pending.admission_generation,generation)));
            }
            if !operation_cancellation_target_admitted(true, false, true) || pending.closing {
                return Ok(ToolOperations::<A>::empty_result(CANCEL_TYPED_OPERATION_ACTION_ID, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await);
            }
            pending.cancel_requested = true;
            if let Some(lease) = pending.lease.as_ref() { lease.cancel(); }
            self.operation_progress_retired = true;
            return Ok(ToolOperations::<A>::empty_result(CANCEL_TYPED_OPERATION_ACTION_ID, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await);
        }
        let Some(operation) = self.tool_operations.get_mut(id) else { return Ok(ToolOperations::<A>::empty_result(CANCEL_TYPED_OPERATION_ACTION_ID, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await); };
        if operation.meta.instance_id != meta.instance_id || operation.meta.actor != meta.actor || operation.admission_generation != generation {
            return Err(plugin_sdk_fault(format!("operation cancellation authority does not match: instance {}/{} actor {}/{} generation {}/{} (operation/request)",operation.meta.instance_id,meta.instance_id,operation.meta.actor.as_str(),meta.actor.as_str(),operation.admission_generation,generation)));
        }
        if (operation.published_artifact || operation.published_config || operation.published_window_config) && !operation.user_cancel_requested { return Err(operation_already_finished_fault()); }
        if operation.page_publication.effect_handed_off { return Ok(ToolOperations::<A>::empty_result(CANCEL_TYPED_OPERATION_ACTION_ID, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await); }
        if !operation_cancellation_target_admitted(true, operation.user_cancel_requested, operation.cancellation_lease.is_some()) {
            return Ok(ToolOperations::<A>::empty_result(CANCEL_TYPED_OPERATION_ACTION_ID, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await);
        }
        operation.user_cancel_requested = true;
        operation.cancellation_lease.as_ref().expect("admitted cancellation has a lease").cancel();
        operation.progress_pending = true;
        Ok(ToolOperations::<A>::empty_result(CANCEL_TYPED_OPERATION_ACTION_ID, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await)
    }
}

/// 🏁️ The operation a Cancel names has already finished: a real refusal with a localized notice instead of a silent no-op.
fn operation_already_finished_fault() -> Fault {
    Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.cancellation-already-finished"), "the operation to cancel has already finished")
}
