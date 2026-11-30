//! 🛖️ Staged slice of the `operation-progress` band of the mounted artifact instance: its `instance-jobs` members (WP6 step S0 of the instance family).
//!
//! ⏳️ The instance's operation-progress publication.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_operation::ArtifactOperationProgress;
use semio_plugin_operation::CANCEL_TYPED_OPERATION_ACTION_ID;
use semio_framework_value::DslValue;
use semio_framework::Fault;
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
            if operation.terminal_seen { return }
            let resumable = operation.contract.is_some_and(|contract| matches!(contract.shape, semio_framework::ToolExecutionShape::Resumable));
            let Some(completed_units) = operation.progress.or(resumable.then_some(0)) else { return };
            let Some(label) = self.registry.get(&operation.verb).map(|definition| definition.label.clone()).or_else(|| self.registry.get_command(&operation.verb).map(|definition| definition.label.clone())) else { return };
            result.push(ArtifactOperationProgress {
                tool_id: operation.verb.clone(),
                actor: operation.meta.actor.as_str().to_owned(),
                app_instance_id: operation.meta.instance_id,
                window_id: operation.meta.view_state.as_deref().and_then(|view| view.window_id.clone()),
                operation_id: operation.operation.operation.0,
                generation: operation.operation.generation.0,
                label,
                completed_units,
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
                generation: pending.operation.generation.0,
                label,
                completed_units: 0,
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

    pub async fn dispatch_operation_cancellation(&mut self, args: Option<&DslValue>, meta: &ActionMeta) -> Result<InvocationResult, Fault> {
        let (id, generation) = args.and_then(decode_operation_cancellation).ok_or_else(|| plugin_sdk_fault("operation cancellation requires exact operationId and generation"))?;
        if self.tool_operations.get(id).is_none() {
            let pending = self.latest_wins_commands.get_mut(id).ok_or_else(|| plugin_sdk_fault("operation cancellation target is no longer live"))?;
            let Some(pending_meta) = pending.meta.as_ref() else { return Err(plugin_sdk_fault("operation cancellation target is no longer cancellable")) };
            if pending_meta.instance_id != meta.instance_id || pending_meta.actor != meta.actor || pending.operation.generation.0 != generation {
                return Err(plugin_sdk_fault("operation cancellation authority does not match"));
            }
            if !operation_cancellation_target_admitted(true, false, true) || pending.closing {
                return Err(plugin_sdk_fault("operation cancellation target is no longer cancellable"));
            }
            pending.cancel_requested = true;
            if let Some(lease) = pending.lease.as_ref() { lease.cancel(); }
            self.operation_progress_retired = true;
            return Ok(ToolOperations::<A>::empty_result(CANCEL_TYPED_OPERATION_ACTION_ID, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await);
        }
        let operation = self.tool_operations.get_mut(id).ok_or_else(|| plugin_sdk_fault("operation cancellation target is no longer live"))?;
        if operation.meta.instance_id != meta.instance_id || operation.meta.actor != meta.actor || operation.operation.generation.0 != generation {
            return Err(plugin_sdk_fault("operation cancellation authority does not match"));
        }
        if !operation_cancellation_target_admitted(true, operation.terminal_seen, operation.cancellation_lease.is_some()) {
            return Err(plugin_sdk_fault("operation cancellation target is no longer cancellable"));
        }
        operation.user_cancel_requested = true;
        operation.cancellation_lease.as_ref().expect("admitted cancellation has a lease").cancel();
        operation.progress_pending = true;
        Ok(ToolOperations::<A>::empty_result(CANCEL_TYPED_OPERATION_ACTION_ID, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await)
    }
}
