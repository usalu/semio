//! 🏅️ Staged `retirement` members of the `instance-typed-ops` use cases, as methods of the borrowed bundle (WP7 of the instance family).
//!
//! ♻️ Typed operation retirement under the granted lifecycle step.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_plugin_decl_emission::Emit;
use semio_framework::{Fault, FaultCode, FaultFrom, FaultOrigin};
use std::future::Future;
use semio_plugin_job::{INTERACTIVE_TURN_WORKER_PUMPS, interactive_turn_worker_wall_reached};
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

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn retirement_batch_continues_after_paid_lease_work_and_stops_on_idle(){
  let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
  for row in law["cases"].as_array().unwrap(){let progress=RetainedCloneProgress{copied_items:row["items"].as_u64().unwrap()as usize,..Default::default()};assert_eq!(retirement_unit_advanced(progress,row["lease"].as_bool().unwrap(),u128::from(row["before"].as_u64().unwrap()),u128::from(row["after"].as_u64().unwrap())),row["advance"].as_bool().unwrap());}
 }
}

fn retirement_unit_advanced(progress:RetainedCloneProgress,lease:bool,work_before:u128,work_after:u128)->bool{progress!=RetainedCloneProgress::default()||(lease&&work_after>work_before)}

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> TypedCtx<'ctx, A, M, X> {
    #[inline(never)]
    pub fn retire_typed_operation_unit(&mut self,operation_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        self.retire_typed_operation_unit_in_window(operation_id,cx,None)
    }

    fn retire_typed_operation_unit_in_window(&mut self,operation_id:u64,cx:&mut semio_framework_job::StepContext<'_>,publication:Option<(RetainedCloneGrant,RetainedCloneProgress)>)->Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        if self.tools.detached_retirement_receipt.is_some(){return Ok(PluginLifecycleStep::Progress(Default::default()))}
        let archive_mounted = self.tools.tool_operations.get(operation_id).is_some_and(|owner| matches!(owner.publication.as_ref(), Some(semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue::ArchiveMedia(..))));
        if let Some(picker) = self.media.original_picker.as_mut().filter(|picker| picker.mount_id.is_some_and(|id| id.0 == operation_id)) {
            if archive_mounted && !picker.source.matches(cx) { return Ok(PluginLifecycleStep::AwaitingInput { reason: "mounted archive retirement awaits its original picker source" }); }
            if picker.archive_producer.is_some() || picker.archive_failure.is_some() {
                let before = cx.retained_progress();
                picker.close_input(cx)?;
                return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?));
            }
        }
        let archive = self.tools.tool_operations.get(operation_id).and_then(|owner| match owner.publication.as_ref() {
            Some(semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue::ArchiveMedia(_, _, Some(id))) => Some(*id),
            _ => None,
        });
        if let Some(id) = archive {
            let state = self.ingest.document_archive_loads.get(id).ok_or_else(|| ValueError::invariant("retiring picker lost its archive operation"))?.wire_state();
            if matches!(state, protocol::DocumentArchiveLoadState::Pending | protocol::DocumentArchiveLoadState::Running) {
                let load = self.ingest.document_archive_loads.get(id).ok_or_else(|| ValueError::invariant("retiring picker lost its archive owner"))?;
                if load.terminal_target.is_some() { return Ok(PluginLifecycleStep::Progress(Default::default())); }
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of_val(&load.terminal_target) + size_of::<bool>(), ..Default::default() };
                if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(PluginLifecycleStep::Progress(Default::default())); }
                let changed = cx.with_original_retirement(|cx| {
                    let changed = self.ingest.request_document_archive_cancel(id);
                    if changed { cx.consume_retained(progress)?; cx.consume_fuel(1); }
                    Ok(changed)
                })?;
                return Ok(PluginLifecycleStep::Progress(if changed { progress } else { Default::default() }));
            }
            let load = self.ingest.document_archive_loads.get(id).ok_or_else(|| ValueError::invariant("retiring picker lost its terminal archive"))?;
            let picker = self.media.original_picker.as_ref().filter(|picker|picker.mount_id.is_some_and(|parent|parent.0==operation_id)).ok_or_else(||ValueError::invariant("retiring archive lost its picker"))?;
            let owner = self.tools.tool_operations.get(operation_id).ok_or_else(||ValueError::invariant("retiring archive lost its mounted owner"))?;
            if load.picker_authority!=Some((owner.operation.operation,id,owner.canonical_revision,picker.source)){return Err(ValueError::invariant("retiring archive picker authority changed").into())}
            let frontier = if state == protocol::DocumentArchiveLoadState::Ready {load.committed_frontier.map(|(generation,revision)|(generation,revision,load.committed_incarnation))}else{None};
            if !load.inputs_are_empty() { return Ok(PluginLifecycleStep::Progress(Default::default())); }
            let removal = load.terminal_removal_demands();
            let picker_commit_bytes = self.media.original_picker.as_ref().map_or(0, |picker| size_of_val(&picker.committed));
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: removal.copy_bytes.saturating_add(2 * size_of::<Option<u64>>() + size_of::<Option<(u64, [u8; 32])>>() + picker_commit_bytes + size_of::<bool>()), released_bytes: removal.release_bytes, ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth < removal.depth.max(1) || !progress.fits(cx.retained_grant()) { return Ok(PluginLifecycleStep::Progress(Default::default())); }
            cx.with_original_retirement(|cx| {
                self.ingest.acknowledge_document_archive_load(id)?;
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
                let owner = self.tools.tool_operations.get_mut(operation_id).ok_or_else(|| ValueError::invariant("retiring picker lost its mounted operation"))?;
                let Some(semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue::ArchiveMedia(_, _, slot)) = owner.publication.as_mut() else { return Err(ValueError::invariant("retiring picker changed its archive completion").into()); };
                *slot = None;
                Ok(())
            })?;
            if let Some((generation, revision, Some(incarnation))) = frontier {
                if incarnation == self.child_composition.document_incarnation && generation == self.stores.store.generation_now() && revision == self.stores.store.content_revision_now() {
                    let picker = self.media.original_picker.as_mut().filter(|picker| picker.mount_id.is_some_and(|parent| parent.0 == operation_id)).ok_or_else(|| ValueError::invariant("committed retiring archive lost its picker"))?;
                    picker.mark_committed(operation_id, u64::from_be_bytes(revision[..8].try_into().expect("revision lane width")));
                }
            }
            return Ok(PluginLifecycleStep::Progress(progress));
        }
        if self.tools.tool_operations.get(operation_id).is_some_and(|owner|owner.lease_retirement_ready()){let body=cx.retained_grant().maximum_copy_bytes;let canonical=&self.tools.tool_cancellations;let owner=self.tools.tool_operations.get_mut(operation_id).unwrap();let demand=owner.lease_retirement_demands(canonical,body)?;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|semio_framework_value::RetainedWorkPoll::Complete(owner.lease_retirement_step(canonical,effect)))?;return Ok(PluginLifecycleStep::Progress(step.progress()))}
        let grant=cx.retained_grant();
        let demand=self.tools.typed_operation_retirement_demands(&*self.child_composition,operation_id,&*self.stores,grant.maximum_copy_bytes,publication.is_some())?;
        let result=semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|same,actual|self.retire_typed_operation_granted(operation_id,same,actual,publication).map(|step|(step,false)));
        let step=result.map_err(|mut failure|{
            if let Some((_,_,spent))=self.tools.detached_retirement_receipt.take(){
                failure.effects=spent.saturating_add(failure.effects);
            }
            failure
        })?;
        self.tools.settle_detached_retirement_receipt(step.progress().unwrap_or_default())?;
        Ok(step)
    }

    fn retire_typed_operation_granted(&mut self,operation_id:u64,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant,publication:Option<(RetainedCloneGrant,RetainedCloneProgress)>)->Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        if self.tools.tool_operations.get(operation_id).is_some_and(|owner|owner.stream_abort_open()){let before=cx.retained_progress();cx.with_original_retirement(|cx|self.tools.tool_operations.get_mut(operation_id).unwrap().close_stream_abort(&mut self.stores.store,cx))?;return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}
        if self.tools.tool_operations.get(operation_id).is_some_and(|owner|owner.terminal_is_empty()){
            return Ok(PluginLifecycleStep::Progress(self.tools.release_terminal_typed_operation(operation_id,grant,publication)?))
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
        if let PluginLifecycleStep::Progress(progress) = step {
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
    /// owner, same `INTERACTIVE_TURN_WORKER_PUMPS`/`interactive_turn_worker_wall_reached` bound. Without it a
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
            let demand = self.tools.typed_operation_retirement_demands(&*self.child_composition,operation_id,&*self.stores,grant.maximum_copy_bytes,true)?;
            let lease=self.tools.tool_operations.get(operation_id).is_some_and(|owner|owner.lease_retirement_ready());
            if !plugin_grant_funds(demand,grant) {
                if let Some(owner)=self.tools.tool_operations.get(operation_id){owner.clear_retire_exit();owner.note_retire_exit("outer retirement grant denied",Some(demand),Some(grant),[("lease",u64::from(lease)),("fuel",cx.fuel_remaining())]);}
                return Ok(());
            }
            let work_before=cx.original_work_units_spent();
            match cx.with_retained_loan(grant,|same|self.retire_typed_operation_unit_in_window(operation_id,same,Some((authority,direct))).map_err(Into::into))? {
                PluginLifecycleStep::Blocked { .. } | PluginLifecycleStep::AwaitingInput { .. } => {
                    if let Some(owner)=self.tools.tool_operations.get(operation_id){owner.clear_retire_exit();owner.note_retire_exit("outer retirement blocked or awaiting input",Some(demand),Some(grant),[("lease",u64::from(lease)),("fuel",cx.fuel_remaining())]);}
                    return Ok(());
                }
                PluginLifecycleStep::Progress(progress) | PluginLifecycleStep::Complete(progress) => {
                    if !progress.fits(grant) {
                        return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"typed operation retirement exceeded its issuer grant").with_retained_progress(progress).into());
                    }
                    match self.tools.tool_operations.get_mut(operation_id).and_then(|owner| owner.original_retirement_receipt.as_mut()) {
                        Some((_, receipt)) => *receipt = receipt.checked_add(progress)?,
                        None => direct = direct.checked_add(progress)?,
                    }
                    let work_after = cx.original_work_units_spent();
                    if !retirement_unit_advanced(progress,lease,work_before,work_after) {
                        if let Some(owner)=self.tools.tool_operations.get(operation_id){owner.clear_retire_exit();owner.note_retire_exit("outer retirement no progress or work",Some(demand),Some(grant),[("lease",u64::from(lease)),("fuel",cx.fuel_remaining())]);}
                        return Ok(());
                    }
                }
            }
            if cx.should_yield() {
                if let Some(owner)=self.tools.tool_operations.get(operation_id){owner.clear_retire_exit();owner.note_retire_exit("outer retirement yielded",Some(demand),Some(grant),[("lease",u64::from(lease)),("fuel",cx.fuel_remaining())]);}
                return Ok(());
            }
            if started_us.is_some_and(|started_us|cx.now_us().is_some_and(|now_us|interactive_turn_worker_wall_reached(cx.deadline_us(),started_us,now_us))) {
                if let Some(owner)=self.tools.tool_operations.get(operation_id){owner.clear_retire_exit();owner.note_retire_exit("outer retirement wall limit",Some(demand),Some(grant),[("lease",u64::from(lease)),("fuel",cx.fuel_remaining())]);}
                return Ok(());
            }
        }
        if let Some(owner)=self.tools.tool_operations.get(operation_id){owner.clear_retire_exit();owner.note_retire_exit("outer retirement pump limit",None,Some(cx.retained_grant()),[("direct items",direct.copied_items as u64),("fuel",cx.fuel_remaining())]);}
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
                owner.clear_retire_exit();
                let remaining = remaining_plugin_turn_grant(grant, spent);
                if remaining.maximum_items == 0 || !owner.granted_retirement_ready() || !owner.granted_retirement_pending() {
                    owner.note_retire_exit("run window exhausted or not ready",None,Some(remaining),[("issued items",grant.maximum_items as u64),("spent items",spent.copied_items as u64)]);
                    break;
                }
                let actual = semio_plugin_ownership::bounded_ownership::original_lifecycle_grant(cx, remaining);
                let demand = owner.granted_retirement_demands(actual.maximum_copy_bytes)?;
                let step = original_lifecycle_step(cx, remaining, demand, |same, actual| {
                    let step = owner.granted_retirement_step(same, actual)?;
                    Ok((PluginLifecycleStep::Progress(step.progress()), false))
                })?;
                let progress = step.progress().unwrap_or_default();
                if progress == RetainedCloneProgress::default() {
                    owner.note_retire_exit("lifecycle step made no progress",Some(demand),Some(remaining),[("yield",u64::from(cx.retirement_should_yield())),("progress route",u64::from(step.progress().is_some()))]);
                }
                if !progress.fits(remaining) {
                    return Err(ValueError::invariant("original typed operation retirement exceeded its issuer grant").with_retained_progress(progress).into());
                }
                spent = spent.checked_add(progress)?;
                if progress == RetainedCloneProgress::default() || cx.should_yield()
                    || started_us.is_some_and(|started| cx.now_us().is_some_and(|now| interactive_turn_worker_wall_reached(cx.deadline_us(), started, now)))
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
