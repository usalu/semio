//! 🏅️ Staged `retirement` members of the `instance-typed-ops` use cases, as methods of the borrowed bundle (WP7 of the instance family).
//!
//! ♻️ Typed operation retirement under the granted lifecycle step.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_plugin_decl_emission::Emit;
use semio_framework::{Fault, FaultCode, FaultFrom, FaultOrigin};
use std::future::Future;
use semio_plugin_job::{INTERACTIVE_TURN_WORKER_PUMPS, INTERACTIVE_TURN_WORKER_WALL_US};
use semio_plugin_instance_extension::InstanceExtension;
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation;
use semio_plugin_composition_publication::MountedTypedCommandFullOperationStage;
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_ownership::bounded_ownership::{PluginLifecycleStep, original_lifecycle_step, original_plugin_turn_grant, plugin_grant_funds, plugin_retirement_fault};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_plugin_reactor_app::remaining_plugin_turn_grant;
use crate::typed_bundle::TypedCtx;
use semio_framework_value::ValueError;
use semio_ui_contract::*;
use semio_plugin_instance_docs::docs_maintenance_ladder::item;

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> TypedCtx<'ctx, A, M, X> {
    #[inline(never)]
    pub fn retire_typed_operation_unit(&mut self,operation_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        if self.tools.tool_operations.get(operation_id).is_some_and(|owner|owner.lease_retirement_ready()){let body=cx.retained_grant().maximum_copy_bytes;let canonical=&self.tools.tool_cancellations;let owner=self.tools.tool_operations.get_mut(operation_id).unwrap();let demand=owner.lease_retirement_demands(canonical,body)?;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|semio_framework_value::RetainedWorkPoll::Complete(owner.lease_retirement_step(canonical,effect)))?;return Ok(PluginLifecycleStep::Progress(step.progress()))}
        let grant=cx.retained_grant();let demand=self.tools.typed_operation_retirement_demands(&*self.child_composition, operation_id, &*self.stores, grant.maximum_copy_bytes)?;
        semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|same,actual|self.retire_typed_operation_granted(operation_id,same,actual).map(|step|(step,false)))
    }

    fn retire_typed_operation_granted(&mut self,operation_id:u64,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant)->Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        if self.tools.tool_operations.get(operation_id).is_some_and(|owner|owner.stream_abort_open()){let before=cx.retained_progress();cx.with_original_retirement(|cx|self.tools.tool_operations.get_mut(operation_id).unwrap().close_stream_abort(&mut self.stores.store,cx))?;return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}
        if self.tools.tool_operations.get(operation_id).is_some_and(|owner|owner.terminal_is_empty()){
            let d=self.tools.tool_operations.get(operation_id).unwrap().original_frame_release_demands();if !plugin_grant_funds(d,grant){return Ok(PluginLifecycleStep::Progress(Default::default()))}
            let original=self.tools.tool_operations.remove(operation_id).unwrap();self.tools.operation_progress_retired|=(original.progress.is_some()||original.contract.is_some_and(|contract|matches!(contract.shape,semio_framework::ToolExecutionShape::Resumable)));drop(original);
            return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))
        }
        self.as_render().request_gesture_cancellation(operation_id);
        let item = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        if self.tools.tool_operations.get(operation_id).is_some_and(|owner|owner.close_fault_pending()){let operation=self.tools.tool_operations.get_mut(operation_id).unwrap();let demand=operation.close_fault_demands(grant.maximum_copy_bytes)?;return semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx,grant,demand,|_,effect|Ok((PluginLifecycleStep::Progress(operation.close_fault_step(effect)?.progress()),false)));}
        if let Some(group) = self.tools.tool_operations.get(operation_id).and_then(|operation| operation.owned_child_group) {
            if self.child_composition.private_child_groups.get(group).is_some() {
                return Ok(match self.child_composition.close_private_child_group_operation_step(&mut *self.stores, group, cx, grant)? {
                    semio_framework_job::InteractiveJobCloseStep::Pending { progress } | semio_framework_job::InteractiveJobCloseStep::Complete { progress } => PluginLifecycleStep::Progress(progress),
                    semio_framework_job::InteractiveJobCloseStep::Blocked => PluginLifecycleStep::Blocked { reason: "private child group close awaits its owner" },
                });
            }
            if grant.maximum_items == 0 { return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress::default())); }
            self.tools.tool_operations.get_mut(operation_id).unwrap().owned_child_group = None;
            return Ok(PluginLifecycleStep::Progress(item));
        }
        if self.tools.tool_operations.get(operation_id).is_some_and(|owner|owner.lease_retirement_ready()){unreachable!("selected lease uses its original quoted turn")}
        self.tools.record_settled_typed_operation_command(&mut *self.history, &mut *self.host_events, operation_id);
        let operation = self
            .tools.tool_operations
            .get_mut(operation_id)
            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.typed-operation-retirement-authority"), "typed operation owner changed during one bounded retirement unit"))?;
        let step = operation.retirement_step(cx)?;
        if let PluginLifecycleStep::Progress(mut progress) = step {
            if progress.copied_items != 0 && self.tools.tool_operations.get(operation_id).is_some_and(|owner| owner.terminal_is_empty()) {
                let frame = self.tools.tool_operations.get(operation_id).unwrap().original_frame_release_demands();
                if plugin_grant_funds(frame, grant) {
                    let original = self.tools.tool_operations.remove(operation_id).unwrap();
                    self.tools.operation_progress_retired |= (original.progress.is_some()||original.contract.is_some_and(|contract|matches!(contract.shape,semio_framework::ToolExecutionShape::Resumable)));
                    drop(original);
                    progress.copied_bytes = progress.copied_bytes.saturating_add(frame.copy_bytes);
                    progress.released_bytes = progress.released_bytes.saturating_add(frame.release_bytes);
                }
            }
            return Ok(PluginLifecycleStep::Progress(progress));
        }
        let PluginLifecycleStep::Complete(progress) = step else { return Ok(step) };
        if !self.tools.tool_operations.get(operation_id).is_some_and(|owner|owner.terminal_is_empty()) {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.typed-operation-terminal"), "typed operation reported Complete without exact terminal emptiness").into());
        }
        Ok(PluginLifecycleStep::Progress(progress))
    }

    /// ♻️ Drives ONE retiring typed operation for a bounded slice of this turn, the exact twin of the
    /// slice [`Self::drive_typed_operation_worker`] gives a Worker-stage operation — same ladder, same
    /// owner, same `INTERACTIVE_TURN_WORKER_PUMPS`/`INTERACTIVE_TURN_WORKER_WALL_US` bound. Without it a
    /// `Retiring` operation answered `has_runnable_typed_operations` forever while the turn driver advanced nothing
    /// for it: the slot was released only by `maintenance_step` stage 0 of [`MAINTENANCE_STAGES`], one
    /// unit per rotation on the shared live-cleanup job, so a sustained action rate filled all
    /// [`ARTIFACT_LIVE_OUTPUT_SLOTS`] classes and every later action was refused
    /// `interactive-job.typed-operation-capacity`.
    /// 🧾️ One publication window batches direct units while the turn grant funds and each call progresses, and ends with the granted run whose original receipt carries the window's direct progress; every unit is funded from what the same turn authority has left, so the receipt never exceeds it.
    pub(super) fn retire_typed_operation_run(&mut self,operation_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        let started_us=cx.now_us();
        let authority=original_plugin_turn_grant(self.mounted_policy.close, cx.retained_grant());
        let mut direct=RetainedCloneProgress::default();
        for _ in 0..INTERACTIVE_TURN_WORKER_PUMPS {
            if !self.tools.tool_operations.get(operation_id).is_some_and(|operation| operation.stage == MountedTypedCommandFullOperationStage::Retiring) {
                return Ok(());
            }
            if self.tools.tool_operations.get(operation_id).is_some_and(|operation|operation.granted_retirement_ready()&&operation.granted_retirement_pending()){
                let made=self.retire_granted_typed_operation_run(operation_id, cx, started_us, authority, direct)?;
                if !made {
                    return Ok(());
                }
                continue;
            }
            let window = match self.tools.tool_operations.get(operation_id).and_then(|owner| owner.original_retirement_receipt) {
                Some((receipt_grant, receipt)) => remaining_plugin_turn_grant(receipt_grant, receipt),
                None => remaining_plugin_turn_grant(authority, direct),
            };
            let grant = semio_plugin_ownership::bounded_ownership::original_plugin_turn_grant(window, cx.retained_grant());
            let demand = self.tools.typed_operation_retirement_demands(&*self.child_composition, operation_id, &*self.stores, grant.maximum_copy_bytes)?;
            if !plugin_grant_funds(demand,grant) {
                return Ok(());
            }
            match cx.with_retained_loan(grant,|same|self.retire_typed_operation_unit(operation_id,same).map_err(Into::into))? {
                PluginLifecycleStep::Blocked { .. } | PluginLifecycleStep::AwaitingInput { .. } => return Ok(()),
                PluginLifecycleStep::Progress(progress) | PluginLifecycleStep::Complete(progress) => {
                    if !progress.fits(grant) {
                        return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"typed operation retirement exceeded its issuer grant").with_retained_progress(progress).into());
                    }
                    match self.tools.tool_operations.get_mut(operation_id).and_then(|owner| owner.original_retirement_receipt.as_mut()) {
                        Some((_, receipt)) => *receipt = receipt.checked_add(progress)?,
                        None => direct = direct.checked_add(progress)?,
                    }
                    if progress == RetainedCloneProgress::default() {
                        return Ok(());
                    }
                }
            }
            if cx.should_yield()||started_us.is_some_and(|started_us|cx.now_us().is_some_and(|now_us|now_us.saturating_sub(started_us)>=INTERACTIVE_TURN_WORKER_WALL_US)) {
                return Ok(());
            }
        }
        Ok(())
    }

    /// 🧾️ Returns the consecutive granted retirement units of one Close turn in a single original receipt, extending the receipt an earlier run of the same turn left unposted.
    fn retire_granted_typed_operation_run(
        &mut self,
        operation_id: u64,
        cx: &mut semio_framework_job::StepContext<'_>,
        started_us: Option<u64>,
        fresh: RetainedCloneGrant,
        direct: RetainedCloneProgress,
    ) -> Result<bool, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        let owner = self.tools.tool_operations.get_mut(operation_id).expect("the selected retiring operation is mounted");
        let (grant, mut spent) = owner.original_retirement_receipt.take().unwrap_or((fresh, direct));
        let before = spent;
        let outcome = (|| -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
            for _ in 0..INTERACTIVE_TURN_WORKER_PUMPS {
                let remaining = remaining_plugin_turn_grant(grant, spent);
                if remaining.maximum_items == 0 || !owner.granted_retirement_ready() || !owner.granted_retirement_pending() {
                    break;
                }
                let demand = owner.granted_retirement_demands(remaining.maximum_copy_bytes)?;
                let step = original_lifecycle_step(cx, remaining, demand, |same, actual| {
                    let step = owner.granted_retirement_step(same, actual)?;
                    Ok((PluginLifecycleStep::Progress(step.progress()), false))
                })?;
                let progress = step.progress().unwrap_or_default();
                if !progress.fits(remaining) {
                    return Err(ValueError::invariant("original typed operation retirement exceeded its issuer grant").with_retained_progress(progress).into());
                }
                spent = spent.checked_add(progress)?;
                if progress == RetainedCloneProgress::default() || cx.should_yield()
                    || started_us.is_some_and(|started| cx.now_us().is_some_and(|now| now.saturating_sub(started) >= INTERACTIVE_TURN_WORKER_WALL_US))
                {
                    break;
                }
            }
            Ok(())
        })();
        if let Err(mut failure) = outcome {
            failure.effects = spent.saturating_add(failure.effects);
            return Err(failure);
        }
        if spent != RetainedCloneProgress::default() {
            owner.original_retirement_receipt = Some((grant, spent));
        }
        Ok(spent != before)
    }
}
