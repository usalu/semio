//! 🔧️ Staged slice of the `ingress` band of the mounted artifact instance: its `instance-jobs` members (WP6 step S0 of the instance family).
//!
//! 🚪️ Ingress of the mounted artifact instance: framework-reserved job driving, constructors, store-constructor units, envelope ingress and decode, document archive genesis and merge, child members and packs.
use semio_plugin_ownership::bounded_ownership::{ARTIFACT_LIVE_OUTPUT_SLOTS, plugin_grant_funds, plugin_retirement_fault};
use semio_os_kernel::SpaceMember;
use semio_framework::{ActionKind, Fault, FaultCode, FaultFrom, FaultOrigin};
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use std::collections::{BTreeMap, BTreeSet};
use semio_plugin_instance_children::children_components::ChildComposition;
use semio_plugin_instance_history::history_components::{CommandHistory, HostEvents};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin_job::reserved_jobs::{FrameworkReservedCommitPermit, QualifiedToolView};
use semio_plugin_instance_stores::stores_components::InstanceStores;
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_operation::ToolCancellationHandle;
use crate::jobs_components::ToolOperations;
use semio_plugin_window_kits::validate_ui_dispatch_classification;
use semio_ui_contract::*;

fn checked_retirement_receipt(grant: RetainedCloneGrant, spent: RetainedCloneProgress, progress: RetainedCloneProgress) -> Result<RetainedCloneProgress, ValueError> {
    let total = spent.checked_add(progress)?;
    if !total.fits(grant) {
        return Err(ValueError::invariant("detached retirement receipt exceeds its original grant"));
    }
    Ok(total)
}

impl<A: ArtifactApp> ToolOperations<A> {
    /// 📏️ Quotes the terminal frame and the original receipt's move to its fixed caller-owned slot.
    pub fn typed_operation_frame_release_demands(&self, operation_id: u64, publish: bool) -> Result<RetirementDemand, ValueError> {
        let owner = self.tool_operations.get(operation_id).ok_or_else(|| ValueError::invariant("terminal typed operation is absent"))?;
        let mut demand = owner.original_frame_release_demands();
        if publish || owner.original_retirement_receipt.is_some() {
            demand.copy_bytes = demand.copy_bytes
                .checked_add(std::mem::size_of_val(&self.detached_retirement_receipt))
                .ok_or_else(|| ValueError::invariant("typed retirement receipt transfer overflow"))?;
        }
        if owner.original_retirement_receipt.is_some() {
            demand.copy_bytes = demand.copy_bytes
                .checked_add(std::mem::size_of_val(&owner.original_retirement_receipt))
                .ok_or_else(|| ValueError::invariant("typed retirement receipt transfer overflow"))?;
        }
        Ok(demand)
    }
    /// 📦️ Preserves the original retirement receipt while releasing its terminal owner frame.
    pub fn release_terminal_typed_operation(&mut self, operation_id: u64, grant: RetainedCloneGrant, publication: Option<(RetainedCloneGrant, RetainedCloneProgress)>) -> Result<RetainedCloneProgress, ValueError> {
        let owner = self.tool_operations.get(operation_id).ok_or_else(|| ValueError::invariant("terminal typed operation is absent"))?;
        if !owner.terminal_is_empty() || self.detached_retirement_receipt.is_some() {
            return Ok(Default::default());
        }
        let demand = self.typed_operation_frame_release_demands(operation_id, publication.is_some())?;
        if !plugin_grant_funds(demand, grant) || grant.maximum_items == 0 {
            return Ok(Default::default());
        }
        let progress = RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: demand.copy_bytes,
            released_bytes: demand.release_bytes,
            ..Default::default()
        };
        let receipt = owner.original_retirement_receipt.or(publication);
        if let Some((original, spent)) = receipt {
            if checked_retirement_receipt(original, spent, progress).is_err() {
                return Ok(Default::default());
            }
        }
        let owner = self.tool_operations.remove(operation_id).expect("validated terminal typed operation");
        if let Some((original, spent)) = receipt {
            self.detached_retirement_receipt = Some((owner.operation.operation, original, spent));
        }
        self.operation_progress_retired |= owner.progress.is_some() || owner.contract.is_some_and(|contract| matches!(contract.shape, semio_framework::ToolExecutionShape::Resumable));
        if semio_plugin_retained_command_operation::typed_operation::operation_retired(owner.meta.instance_id, owner.operation.operation.0) {
            let _ = self.typed_ui_outbox.push(semio_framework::kernel::UiDirtyScope::Full);
        }
        drop(owner);
        Ok(progress)
    }
    /// 🧾️ Adds the settled frame receipt to its original detached Source authority.
    pub fn settle_detached_retirement_receipt(&mut self, progress: RetainedCloneProgress) -> Result<(), ValueError> {
        if let Some((_, grant, spent)) = self.detached_retirement_receipt.as_mut() {
            *spent = checked_retirement_receipt(*grant, *spent, progress)?;
        }
        Ok(())
    }
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn test_registered_tool_keys(&self) -> BTreeSet<(String, String)> {
        self.tool_jobs.keys().into_iter().map(|key| (key.controller_id, key.tool_id)).collect()
    }

    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn test_framework_tool_registrations(&self) -> BTreeMap<String, (semio_framework::ToolFactoryKey, String, std::any::TypeId, &'static str, semio_framework::ToolExecutionContract)> {
        self.framework_registrations()
            .map(|(tool_id, registration)| (tool_id.clone(), (registration.key.clone(), registration.schema_id.clone(), registration.factory_type_id, registration.factory_type_name, registration.contract)))
            .collect()
    }

    pub fn tool_cancellation_handle(&self) -> &ToolCancellationHandle {
        &self.tool_cancellations
    }

    /// 🧷️ Clears only the original reserved publication identity without changing a foreign slot.
    pub fn release_reserved_emit_slot(&mut self, operation: u64) {
        let reservation = &mut self.typed_operation_reservations[operation as usize % ARTIFACT_LIVE_OUTPUT_SLOTS];
        if *reservation == Some(operation) { *reservation = None; }
    }

    /// 🏁️ Returns a reserved producer's original slot and keyed cancellation authority after ordinary completion.
    pub fn finish_reserved_emit_producer(&mut self, pending: &mut crate::jobs_components::PendingReserved<A>, permit: FrameworkReservedCommitPermit) {
        self.release_reserved_emit_slot(permit.operation.operation.0);
        pending.retire_reserved_permit(permit);
    }



    pub fn qualified_tool_proof(&self, stores: &InstanceStores<A>, verb: &str) -> Result<QualifiedToolView<'_>, Fault> {
        use semio_plugin_decl_tool_records::{NATURAL_SOURCE_TOOL_CONTRACT,NATURAL_SOURCE_TOOL_ID,NATURAL_SOURCE_TOOL_SCHEMA};
        if verb == NATURAL_SOURCE_TOOL_ID {
            return self.framework_registration(verb)
                .filter(|row| row.key.tool_id == NATURAL_SOURCE_TOOL_ID && row.schema_id == NATURAL_SOURCE_TOOL_SCHEMA
                    && row.contract == NATURAL_SOURCE_TOOL_CONTRACT
                    && row.factory_type_id == std::any::TypeId::of::<semio_plugin_job::reserved_jobs::FrameworkImportNaturalSourceJobFactory<A>>())
                .map(QualifiedToolView::FrameworkOwned)
                .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.missing-factory"),
                    "paged natural source has no registered original decoder factory"));
        }
        if let Some(lane) = stores.unsupported_publication_contracts.get(verb) {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.publication-authority-missing"), format!("typed command '{verb}' declares the unsupported {lane} publication lane")));
        }
        if let Some(registration) = self.app_registration(verb) {
            return Ok(QualifiedToolView::AppOwned(registration));
        }
        if let Some(registration) = self.framework_registration(verb) {
            return Ok(QualifiedToolView::FrameworkOwned(registration));
        }
        if self.bounded_proof(verb).is_some() {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.missing-owned-reducer"), format!("typed command '{verb}' has only a generic proof and no exact app-owned retained decoder/reducer factory")));
        }
        Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.missing-factory"), format!("typed command '{verb}' has no exact controller/owner/factory/tool/schema proof")))
    }

    pub(crate) fn qualified_host_configuration_tool_proof(&self, stores: &InstanceStores<A>, verb: &str) -> Result<QualifiedToolView<'_>, Fault> {
        if let Some(lane) = stores.unsupported_publication_contracts.get(verb) {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.publication-authority-missing"), format!("host configuration command '{verb}' declares the unsupported {lane} publication lane")));
        }
        if let Some(registration) = self.app_registration(verb) {
            return Ok(QualifiedToolView::AppOwned(registration));
        }
        if let Some(registration) = self.framework_registration(verb) {
            return Ok(QualifiedToolView::FrameworkOwned(registration));
        }
        if let Some(proof) = self.bounded_proof(verb) {
            return Ok(QualifiedToolView::Bounded(proof));
        }
        Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.missing-factory"), format!("host configuration command '{verb}' has no exact controller/owner/factory/tool/schema proof")))
    }

    /// 🚦️ The UI-safety backstop, read from the app's own manifest declaration: a verb that is not
    /// `Migrated` is refused by NAME here, before any factory, proof or wire admission is resolved.
    /// Resolving the proof first answered `interactive-job.missing-factory` for a verb whose real
    /// refusal is `interactive-job.not-ui-safe` — a non-migrated verb has no factory precisely
    /// BECAUSE it is not migrated, so the proof lookup reported the consequence, not the cause.
    pub fn require_ui_safe_declaration(&self, verb: &str) -> Result<(), Fault> {
        let declaration = match self.registry.get(verb) {
            Some(definition) => definition.semantics.execution.interactive_job,
            None => self
                .registry
                .get_command(verb)
                .map(|definition| definition.semantics.execution.interactive_job)
                .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.unknown-key"), format!("typed command '{verb}' has no exact manifest declaration")))?,
        };
        validate_ui_dispatch_classification("owner", verb, declaration)
    }

    /// 🧾️ A settled typed operation that published no document lane and no shared-config lane still
    /// owes the history panel one row, on the admitting completion: `dispatch_emit`'s empty
    /// `artifact_mutations` branch files the verb under its declared kind (`View` for `select`,
    /// `Mutation` for a reducer that emitted nothing, `edit_id: None`). Recording that row only from
    /// retirement lands it after [`Self::take_typed_operation_completion`] has built `history_patch`,
    /// so the row surfaced on the next command. Both the completion take and
    /// [`Self::retire_typed_operation_unit`] call this; `command_logged` makes the second a no-op.
    /// Silent for a faulted operation, exactly as `dispatch_emit`'s `Err` path is, and for a `View`
    /// whose only durable emission is the per-window config lane — an orbit tick is not a command.
    pub fn record_settled_typed_operation_command(&mut self, history: &mut CommandHistory<A>, host_events: &mut HostEvents, operation_id: u64) {
        if host_events.host_event_operations.remove(&operation_id) {
            if let Some(operation) = self.tool_operations.get_mut(operation_id) {
                operation.command_logged = true;
            }
            return;
        }
        let logged = {
            let Some(operation) = self.tool_operations.get(operation_id) else { return };
            if operation.command_logged || operation.terminal_fault.is_some() || operation.published_artifact || operation.published_config {
                return;
            }
            let kind = self.typed_operation_command_kind(host_events, &operation.verb, false);
            if operation.published_window_config && matches!(kind, ActionKind::View) {
                return;
            }
            (operation.verb.clone(), kind)
        };
        let (verb, kind) = logged;
        if let Some(operation) = self.tool_operations.get_mut(operation_id) {
            operation.command_logged = true;
        }
        self.record_command(history, &verb, kind, None, None, Vec::new(), None);
    }

    /// 🧾️ The declared [`ActionKind`] one migrated verb logs under — the same three-step resolution
    /// [`Self::dispatch_emit`] runs, with the same last resort: an unresolved verb that reached a
    /// document store is a `Mutation`, one that reached nothing is a `View`.
    pub fn typed_operation_command_kind(&self, host_events: &HostEvents, verb: &str, artifact_lane: bool) -> ActionKind {
        match host_events.invocation_kind {
            Some(kind) => kind,
            None => match self.registry.get(verb).map(|definition| definition.kind) {
                Some(kind) => kind,
                None => match self.registry.get_command(verb) {
                    Some(definition) => definition.kind,
                    None if artifact_lane => ActionKind::Mutation,
                    None => ActionKind::View,
                },
            },
        }
    }

    /// 📏️ Quotes the next retiring typed-operation turn: its private child group's close, one owner hand-off, or the operation's own retirement.
    pub fn typed_operation_retirement_demands<M: SpaceMember + MemberFactory + 'static>(&self, child_composition: &ChildComposition<M>, operation_id: u64, stores:&InstanceStores<A>, body: usize, publish: bool) -> Result<RetirementDemand, Fault> {
        let operation = self.tool_operations.get(operation_id).ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.typed-operation-retirement-authority"), "typed operation owner changed before its retirement quote"))?;
        if operation.stream_abort_open(){return operation.stream_abort_close_demands(&stores.store,body).map_err(plugin_retirement_fault)}
        if operation.terminal_is_empty(){return self.typed_operation_frame_release_demands(operation_id,publish).map_err(plugin_retirement_fault)}
        if operation.close_fault_pending(){return operation.close_fault_demands(body).map_err(plugin_retirement_fault);}
        if let Some(group) = operation.owned_child_group {
            if child_composition.private_child_groups.get(group).is_some() { return child_composition.private_child_group_operation_close_demands(group, body).map_err(plugin_retirement_fault); }
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        if operation.lease_retirement_ready(){return operation.lease_retirement_demands(&self.tool_cancellations,body).map_err(plugin_retirement_fault);}
        operation.retirement_demands(body).map_err(plugin_retirement_fault)
    }
}
