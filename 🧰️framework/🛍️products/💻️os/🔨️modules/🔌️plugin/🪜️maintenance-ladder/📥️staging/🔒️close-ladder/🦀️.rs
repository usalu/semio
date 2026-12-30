//! 🛶️ Staged slice of the `close-ladder` band of the mounted artifact instance: its `instance-ladders` members (WP6 step S0 of the instance family).
//!
//! 🪜️ The retained-field rung of one hosted app's close ladder: every owned field the app retains
//! beyond its stores is released through exact per-axis quotes and an unchanged caller grant.
use semio_plugin_ownership::bounded_ownership::{ARTIFACT_LIVE_OUTPUT_SLOTS, ArtifactFixedRegistry, PluginLifecycleStep, plugin_retirement_fault};
use semio_plugin_instance_stores::stores_components::{ActionIngress, PeerRoster};
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_store_lifecycle::store_lifecycle::{ArtifactOwnedDisposer, ArtifactSnapshotCloseRetention};
use pack::snapshot::ArtifactPack;
use semio_plugin_child::ChildContentRetirement;
use semio_plugin_decl_views::child_view::ChildContentView;
use semio_plugin_decl_emission::Emit;
use semio_framework::{Fault, FaultFrom};
use std::future::Future;
use semio_plugin_instance_extension::InstanceExtension;
use crate::ladder_bundle::{LadderCtx, LadderRef};
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use semio_plugin_composition_publication::MountedTypedCommandFullOperationStage;
use protocol::OpText;
use semio_plugin_decl_views::PeerPresenceRoot;
use semio_plugin_peer::{PeerPresenceRootRetirement, PeerRosterPublication};
use semio_plugin_instance_jobs::jobs_components::PendingReserved;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_operation::TOOL_CANCELLATION_SLOTS;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_ui_contract::*;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure;
use semio_framework_value::{RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_plugin_instance_docs::docs_maintenance_ladder::idle;
use semio_plugin_instance_jobs::jobs_close_ladder::{handoff, handoff_demand, release_demand};
use crate::ladders_envelope_ladder::{erased_demand, erased_step};
use crate::ladders_lifecycle_stores::ORIGINAL_STORE_LANES;

#[path = "🧺️empty-backings/🦀️.rs"]
mod empty_backings;

#[doc(hidden)]
pub fn released(bytes: usize) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() }
}

/// 🏷️ A declared-tool close turn keeps its settled progress and surfaces a failure as the plugin fault.
#[doc(hidden)]
pub fn declared_poll(result: Result<RetainedCloneStep, ValueError>) -> Result<RetainedCloneStep, Fault> {
    result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(|error| plugin_sdk_fault(error.to_string()))
}

#[doc(hidden)]
pub fn nested(mut demand: RetirementDemand) -> Result<RetirementDemand, ValueError> {
    demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "retained field depth overflow"))?;
    Ok(demand)
}

#[doc(hidden)]
pub fn child_grant(grant: RetainedCloneGrant) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant }
}

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> LadderCtx<'ctx, A, M, X> {
    /// ♻️ Releases exactly one retained field owner under the caller's unchanged grant; a grant below the quote yields.
    pub fn retained_fields_close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, Fault> {
        let grant = effect.grant();
        let value_fault = |error: ValueError| plugin_sdk_fault(error.into_message());
        let idle = RetainedCloneProgress::default();
        if self.shared().retained_fields_own_terminal_is_empty() {
            return Ok(RetainedCloneStep::Complete(idle));
        }
        if grant.maximum_items == 0 {
            return Ok(RetainedCloneStep::Progress(idle));
        }
        let demand = self.shared().retained_fields_close_demand(grant.maximum_copy_bytes).map_err(value_fault)?;
        if grant.maximum_depth < demand.depth {
            return Err(plugin_sdk_fault("retained app fields exceed their admitted close depth"));
        }
        if grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes {
            return Ok(RetainedCloneStep::Progress(idle));
        }
        let child = child_grant(grant);
        let done = |progress: RetainedCloneProgress| Ok(RetainedCloneStep::Progress(progress));
        if self.history.chunked_read.take().is_some() {
            return done(handoff());
        }
        if self.history.history_view.take().is_some() {
            return done(handoff());
        }
        if self.history.cache_retirement.is_some() || self.history.cache.is_some() || !self.history.cache_parked.is_empty() {
            let progress = self.history.retire_cache_step(true, effect).map_err(value_fault)?.unwrap_or(idle);
            return done(progress);
        }
        if !self.history.command_log.terminal_is_empty() {
            return self.history.command_log.close_step(child).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(value_fault);
        }
        if let Some(sequence) = self.history.history_dirty_sequences.iter().next().copied() {
            self.history.history_dirty_sequences.remove(&sequence);
            return done(handoff());
        }
        if let Some(pin) = self.child_composition.pending_child_pins.pop() {
            drop(pin);
            return done(handoff());
        }
        if !self.child_composition.composition.terminal_is_empty() {
            return self.child_composition.composition.close_step(child).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(value_fault);
        }
        if let Some((domain, hover)) = self.interaction.interaction_hover.pop_first() {
            let bytes = domain.capacity();
            drop((domain, hover));
            return done(released(bytes));
        }
        if let Some(domain) = self.interaction.interaction_ui_topology.keys().next().cloned() {
            let bytes = domain.capacity();
            drop(self.interaction.interaction_ui_topology.remove(&domain));
            drop(domain);
            return done(released(bytes));
        }
        if let Some(transaction) = self.txn.pending_transaction.as_mut() {
            if let Some(operation) = transaction.ops.pop() {
                drop(operation);
                return done(handoff());
            }
            if let Some(child_emit) = transaction.children.last_mut() {
                return Ok(match child_emit.close_one(child).map_err(value_fault)? {
                    RetainedCloneStep::Complete(progress) => {
                        transaction.children.pop();
                        RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: progress.copied_items.max(1), ..progress })
                    }
                    step => step,
                });
            }
        }
        if let Some(transaction) = self.txn.pending_transaction.take() {
            drop(transaction);
            return done(handoff());
        }
        if let Some(proposal) = self.txn.pending_transaction_proposal.as_mut() {
            if let Some(operation) = proposal.local_ops.pop() {
                let bytes = operation.capacity();
                drop(operation);
                return done(released(bytes));
            }
            if let Some(foreign) = proposal.foreign.pop() {
                drop(foreign);
                return done(handoff());
            }
        }
        if let Some(proposal) = self.txn.pending_transaction_proposal.take() {
            drop(proposal);
            return done(handoff());
        }
        if let Some(presence) = self.roster.pending_presence.pop() {
            drop(presence);
            return done(handoff());
        }
        if let Some(wire) = self.pending.last_emit_wire.as_mut() {
            for bytes in [&mut wire.document, &mut wire.config, &mut wire.draft, &mut wire.children] {
                if bytes.capacity() != 0 {
                    let capacity = bytes.capacity();
                    drop(std::mem::take(bytes));
                    return done(released(capacity));
                }
            }
        }
        if self.pending.last_emit_wire.take().is_some() {
            return done(handoff());
        }
        if let Some(effect) = self.tools.typed_effect_outbox.pop() {
            drop(effect);
            return done(handoff());
        }
        if let Some(event) = self.tools.typed_event_outbox.pop() {
            drop(event);
            return done(handoff());
        }
        if let Some(scope) = self.tools.typed_ui_outbox.pop() {
            drop(scope);
            return done(handoff());
        }
        if std::mem::take(&mut self.tools.operation_progress_retired) {
            return done(handoff());
        }
        if let Some(completion) = self.tools.typed_completion_outbox.pop() {
            drop(completion);
            return done(handoff());
        }
        if let Some(composed) = self.tools.typed_composed_outbox.pop() {
            drop(composed);
            return done(handoff());
        }
        if !self.tools.registry.terminal_is_empty() {
            return self.tools.registry.close_step(&mut effect.nested(child)).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(|fault| fault);
        }
        if !self.tools.tool_jobs.original_terminal_is_empty(){return Ok(RetainedCloneStep::Progress(self.tools.tool_jobs.original_close_step(child).progress()))}
        if let Some(owner)=self.tools.declared_tools.as_mut(){if owner.terminal_is_empty(){self.tools.declared_tools.take();return done(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<semio_plugin_instance_jobs::jobs_components::DeclaredToolCatalogAlias>>(),..Default::default()})}return declared_poll(owner.close_step(&mut effect.nested(child)))}
        if let Some(owner)=self.tools.declared_owner.as_mut(){if owner.terminal_is_empty(){self.tools.declared_owner.take();return done(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<semio_plugin_job::original_declared_tools::OriginalDeclaredToolCatalog>>(),..Default::default()})}return declared_poll(owner.close_step(&mut effect.nested(child)))}
        if self.tools.bounded_tool_proofs.pop_first().is_some() {
            return done(handoff());
        }
        if let Some(contract) = self.tools.bounded_tool_contracts.pop() {
            drop(contract);
            return done(handoff());
        }
        if let Some((_, registration)) = self.tools.framework_tool_registrations.pop_first() {
            drop(registration);
            return done(handoff());
        }
        if let Some((_, registration)) = self.tools.app_tool_registrations.pop_first() {
            drop(registration);
            return done(handoff());
        }
        if self.tools.tool_job_controller_id.capacity() != 0 {
            let capacity = self.tools.tool_job_controller_id.capacity();
            drop(std::mem::take(&mut self.tools.tool_job_controller_id));
            return done(released(capacity));
        }
        if !self.ingest.envelope_field_decoders.custody_is_closed(){return self.ingest.envelope_field_decoders.close_step(child).map(|step|RetainedCloneStep::Progress(step.progress())).map_err(ValueError::into_fault)}
        if !self.ingest.envelope_completed_records.custody_is_closed(){return self.ingest.envelope_completed_records.close_step(child).map(|step|RetainedCloneStep::Progress(step.progress())).map_err(ValueError::into_fault)}
        Ok(RetainedCloneStep::Complete(idle))
    }
}

impl<'v, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> LadderRef<'v, A, M, X> {
    /// 📏️ Quotes the next retained-field turn on every independent axis; nothing is owed once every field is empty.
    pub fn retained_fields_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.history.history_view.is_some() {
            return Ok(handoff_demand());
        }
        if let Some(demand) = self.history.cache_retirement_demand(true, body)? {
            return Ok(demand);
        }
        if !self.history.command_log.terminal_is_empty() {
            return nested(self.history.command_log.retirement_demands()?);
        }
        if !self.history.history_dirty_sequences.is_empty() || !self.child_composition.pending_child_pins.is_empty() {
            return Ok(handoff_demand());
        }
        if !self.child_composition.composition.terminal_is_empty() {
            return nested(RetirementDemand {
                copy_bytes: self.child_composition.composition.next_close_copy_byte_demand()?,
                capacity_bytes: self.child_composition.composition.next_close_capacity_byte_demand(body)?,
                release_bytes: self.child_composition.composition.next_close_release_byte_demand()?,
                depth: self.child_composition.composition.next_close_depth_demand()?,
            })
            ;
        }
        if let Some((domain, _)) = self.interaction.interaction_hover.first_key_value() {
            return Ok(release_demand(domain.capacity()));
        }
        if let Some(domain) = self.interaction.interaction_ui_topology.keys().next() {
            return Ok(release_demand(domain.capacity()));
        }
        if let Some(transaction) = self.txn.pending_transaction.as_ref() {
            if !transaction.ops.is_empty() {
                return Ok(handoff_demand());
            }
            if let Some(child) = transaction.children.last() {
                return child.retirement_demands();
            }
            return Ok(handoff_demand());
        }
        if let Some(proposal) = self.txn.pending_transaction_proposal.as_ref() {
            if let Some(operation) = proposal.local_ops.last() {
                return Ok(release_demand(operation.capacity()));
            }
            return Ok(handoff_demand());
        }
        if !self.roster.pending_presence.is_empty() || self.pending.last_emit_wire.is_some() {
            if let Some(wire) = self.pending.last_emit_wire.as_ref() {
                if let Some(bytes) = [&wire.document, &wire.config, &wire.draft, &wire.children].into_iter().map(Vec::capacity).find(|capacity| *capacity != 0) {
                    return Ok(release_demand(bytes));
                }
            }
            return Ok(handoff_demand());
        }
        if self.tools.typed_effect_outbox.len() != 0 || self.tools.typed_event_outbox.len() != 0 || self.tools.typed_ui_outbox.len() != 0 || self.tools.operation_progress_retired || self.tools.typed_completion_outbox.len() != 0 || self.tools.typed_composed_outbox.len() != 0 {
            return Ok(handoff_demand());
        }
        if !self.tools.registry.terminal_is_empty() {
            return nested(self.tools.registry.retirement_demands());
        }
        if !self.tools.tool_jobs.original_terminal_is_empty(){return nested(self.tools.tool_jobs.original_close_demands())}
        if let Some(owner)=self.tools.declared_tools.as_ref(){return nested(if owner.terminal_is_empty(){RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_plugin_instance_jobs::jobs_components::DeclaredToolCatalogAlias>>(),depth:1,..Default::default()}}else{owner.close_demands(body)?})}
        if let Some(owner)=self.tools.declared_owner.as_ref(){return nested(if owner.terminal_is_empty(){RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_plugin_job::original_declared_tools::OriginalDeclaredToolCatalog>>(),depth:1,..Default::default()}}else{owner.close_demands(body)?})}
        if !self.tools.bounded_tool_proofs.is_empty() || !self.tools.bounded_tool_contracts.is_empty() || !self.tools.framework_tool_registrations.is_empty() || !self.tools.app_tool_registrations.is_empty() {
            return Ok(handoff_demand());
        }
        if self.tools.tool_job_controller_id.capacity() != 0 {
            return Ok(release_demand(self.tools.tool_job_controller_id.capacity()));
        }
        if !self.ingest.envelope_field_decoders.custody_is_closed(){return nested(self.ingest.envelope_field_decoders.close_demands()?)}
        if !self.ingest.envelope_completed_records.custody_is_closed(){return nested(self.ingest.envelope_completed_records.close_demands()?)}
        Ok(Default::default())
    }
}

impl<'v, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> LadderRef<'v, A, M, X> {
    /// 🪹️ Every field owner the retained-field rung releases is empty.
    pub fn retained_fields_own_terminal_is_empty(&self) -> bool {
        self.history.cache.is_none()
            && self.history.cache_parked.is_empty()
            && self.history.cache_retirement.is_none()
            && self.history.history_view.is_none()
            && self.history.chunked_read.is_none()
            && self.history.command_log.terminal_is_empty()
            && self.history.history_dirty_sequences.is_empty()
            && self.child_composition.pending_child_pins.is_empty()
            && self.child_composition.composition.terminal_is_empty()
            && self.interaction.interaction_hover.is_empty()
            && self.interaction.interaction_ui_topology.is_empty()
            && self.txn.pending_transaction.is_none()
            && self.txn.pending_transaction_proposal.is_none()
            && self.roster.pending_presence.is_empty()
            && self.pending.last_emit_wire.is_none()
            && self.tools.typed_effect_outbox.len() == 0
            && self.tools.typed_event_outbox.len() == 0
            && self.tools.typed_ui_outbox.len() == 0
            && !self.tools.operation_progress_retired
            && self.tools.typed_completion_outbox.len() == 0
            && self.tools.typed_composed_outbox.len() == 0
            && self.tools.registry.terminal_is_empty()
            && self.tools.declared_tools.is_none()
            && self.tools.declared_owner.is_none()
            && self.tools.tool_jobs.original_terminal_is_empty()
            && self.tools.bounded_tool_proofs.is_empty()
            && self.tools.bounded_tool_contracts.is_empty()
            && self.tools.framework_tool_registrations.is_empty()
            && self.tools.app_tool_registrations.is_empty()
            && self.tools.tool_job_controller_id.is_empty()
            && self.ingest.envelope_field_decoders.custody_is_closed()
            && self.ingest.envelope_completed_records.custody_is_closed()
    }
}

/// 🪜️ One frontier of the close ladder, in the order the ladder drains them.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseRung {
    Begin,
    DirectIngress,
    CommandPrune,
    GrantedMounted,
    PrivateChildGroups,
    PendingReserved,
    ReservedCommit,
    ReservedOutcome,
    ToolRuns,
    TimeTravel,
    ToolOverlay,
    LocalQuery,
    SnapshotReturns,
    ChildSnapshotReturns,
    PresenceLocalReads,
    MountedJobs,
    CancellationSlots,
    LatestWinsKeys,
    LatestWinsCommands,
    TypedOperations,
    InstanceOwner,
    AgentPreview,
    ConfigurationFailure,
    RenderFailure,
    MediaRefusal,
    ActionIngress,
    MediaExports,
    MediaClosures,
    Segments,
    SegmentClosures,
    SnapshotRetentions,
    ChildMemberRetirements,
    ChildRootRetirements,
    DetachChildRoot,
    ClosingChildMember,
    DetachChildren,
    PeerRoster,
    PeerRosterOutcomes,
    PeerPresenceRetirements,
    PresencePeerRetirements,
    DetachPeerPresence,
    EnvelopeIngress,
    EnvelopeDecode,
    StoreReplacement,
    DocumentArchive,
    WindowRetirements,
    OwnedStores,
    RetainedFields,
    CancellationIssuer,
    DocumentWindowAdmission,
    ToolLeaseAdmission,
    FinalBackings,
    Uncovered,
}

const CANCELLATION_SLOT_SPAN: usize = TOOL_CANCELLATION_SLOTS + ARTIFACT_LIVE_OUTPUT_SLOTS;

/// 📏️ Quotes the registry owner at `cursor`, or one hand-off when it only awaits removal.
pub fn registry_demands<T: ClosingOwner>(registry: &ArtifactFixedRegistry<T>, cursor: usize, body: usize) -> Result<RetirementDemand, ValueError> {
    let Some((_, id)) = registry.next_id_from(cursor) else { return Ok(RetirementDemand::default()) };
    let Some(owner) = registry.get(id) else { return Ok(handoff_demand()) };
    if owner.closing_terminal_is_empty() { return Ok(handoff_demand()); }
    owner.closing_demands(body)
}

/// 🎟️ Advances the registry owner at `cursor` by one granted turn and removes it at its terminal-empty witness; answers the removed id.
pub fn registry_step<T: ClosingOwner>(registry: &mut ArtifactFixedRegistry<T>, cursor: &mut usize, cx:&mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Result<(PluginLifecycleStep, Option<u64>),PluginLifecycleFailure> {
    let idle = RetainedCloneProgress::default();
    let Some((index, id)) = registry.next_id_from(*cursor) else { return Ok((PluginLifecycleStep::Complete(idle), None)) };
    let owner = registry.get_mut(id).ok_or_else(|| plugin_sdk_fault("closing registry owner changed during one fixed step"))?;
    let progress = if owner.closing_terminal_is_empty() {
        idle
    } else {
        match owner.closing_step(cx,grant)? {
            PluginLifecycleStep::Progress(progress) => {
                if !owner.closing_terminal_is_empty() {
                    *cursor = index;
                    return Ok((PluginLifecycleStep::Progress(progress), None));
                }
                progress
            }
            PluginLifecycleStep::Complete(progress) => {
                if !owner.closing_terminal_is_empty() { return Err(plugin_sdk_fault("closing registry owner reported Complete without its exact terminal-empty witness").into()); }
                progress
            }
            blocked => {
                *cursor = (index + 1) % ARTIFACT_LIVE_OUTPUT_SLOTS;
                return Ok((blocked, None));
            }
        }
    };
    drop(registry.remove(id));
    *cursor = (index + 1) % ARTIFACT_LIVE_OUTPUT_SLOTS;
    Ok((PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: progress.copied_items.max(1), ..progress }), Some(id)))
}

/// 🧺️ One owner of a fixed registry that the close ladder drains in place: its next turn quote, its granted turn and its terminal witness.
#[doc(hidden)]
pub trait ClosingOwner {
    fn closing_demands(&self, body: usize) -> Result<RetirementDemand, ValueError>;
    fn closing_step(&mut self, _cx:&mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep,PluginLifecycleFailure>;
    fn closing_terminal_is_empty(&self) -> bool;
}

impl ClosingOwner for ArtifactSnapshotCloseRetention {
    fn closing_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.retirement_demands(body) }
    fn closing_step(&mut self, cx:&mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep,PluginLifecycleFailure> { self.close_step(cx,grant).map_err(Into::into) }
    fn closing_terminal_is_empty(&self) -> bool { self.terminal_is_empty() }
}

/// 📏️ Quotes the selected roster owner with its original live cancellation scope.
pub fn peer_roster_registry_demands<A: ArtifactApp>(registry: &ArtifactFixedRegistry<PeerRosterPublication<A>>, cursor: usize, body: usize, scope: &semio_framework_job::CancelToken) -> Result<RetirementDemand, ValueError> {
    let Some((_, id)) = registry.next_id_from(cursor) else { return Ok(RetirementDemand::default()) };
    let owner = registry.get(id).ok_or_else(|| ValueError::invariant("peer roster owner disappeared"))?;
    let demand = owner.close_demands(body, scope)?;
    if demand == RetirementDemand::default() && !owner.fault.terminal_is_empty() { owner.fault.close_demands(body) } else if demand == RetirementDemand::default() { Ok(peer_roster_handoff_demand::<A>()) } else { Ok(demand) }
}

fn peer_roster_handoff_demand<A: ArtifactApp>() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<(u64, PeerRosterPublication<A>)>() + size_of::<u64>() + size_of::<usize>() + size_of::<Option<(u64, u64)>>(), depth: 1, ..Default::default() }
}

/// 🪢️ Retires one roster with its parent witness and removes only its empty original owner.
pub fn peer_roster_registry_step<A: ArtifactApp>(registry: &mut ArtifactFixedRegistry<PeerRosterPublication<A>>, cursor: &mut usize, reservations: &mut [Option<(u64, u64)>; ARTIFACT_LIVE_OUTPUT_SLOTS], scope: &semio_framework_job::CancelToken, cx: &mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Result<(PluginLifecycleStep, Option<u64>), PluginLifecycleFailure> {
    let Some((index, id)) = registry.next_id_from(*cursor) else { return Ok((PluginLifecycleStep::Complete(Default::default()), None)) };
    let owner = registry.get_mut(id).ok_or_else(|| plugin_sdk_fault("closing peer roster owner disappeared"))?;
    if owner.terminal_is_empty() && owner.fault.terminal_is_empty() {
        let demand = peer_roster_handoff_demand::<A>();
        let mut removed = false;
        let step = semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx, grant, demand, |_, effect| {
            if !effect.performed(1).map_err(plugin_retirement_fault)? { return Ok((PluginLifecycleStep::Progress(Default::default()), false)); }
            drop(registry.remove(id).ok_or_else(|| plugin_sdk_fault("closing peer roster owner disappeared"))?);
            let slot = id as usize % ARTIFACT_LIVE_OUTPUT_SLOTS;
            if reservations[slot].is_some_and(|(reserved, _)| reserved == id) { reservations[slot] = None; }
            *cursor = (index + 1) % ARTIFACT_LIVE_OUTPUT_SLOTS;
            removed = true;
            Ok((PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }), false))
        })?;
        return Ok((step, removed.then_some(id)));
    }
    let step = if owner.decode_parked() { owner.abandon_decode(cx, grant)? } else if owner.terminal_is_empty() && !owner.fault.terminal_is_empty() {
        let demand = owner.fault.close_demands(grant.maximum_copy_bytes)?;
        semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx, grant, demand, |_, effect| { let step = owner.fault.close_step(effect).map_err(plugin_retirement_fault)?; Ok((step, owner.fault.terminal_is_empty())) })?
    } else if owner.terminal_is_empty() { PluginLifecycleStep::Complete(Default::default()) } else {
        let demand = owner.close_demands(grant.maximum_copy_bytes, scope)?;
        semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx, grant, demand, |_, effect| { let step = owner.close_step(scope, effect)?; Ok((step, owner.terminal_is_empty())) })?
    };
    Ok((match step { PluginLifecycleStep::Complete(progress) => PluginLifecycleStep::Progress(progress), other => other }, None))
}

impl ClosingOwner for PeerPresenceRootRetirement {
    fn closing_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.retirement_demands(body) }
    fn closing_step(&mut self, cx:&mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep,PluginLifecycleFailure> { let demand = self.retirement_demands(grant.maximum_copy_bytes)?; semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx, grant, demand, |_, effect| { let step = self.close_step(effect)?; Ok((step, self.terminal_is_empty())) }) }
    fn closing_terminal_is_empty(&self) -> bool { self.terminal_is_empty() }
}

impl<P: Send + Sync + 'static> ClosingOwner for store::os_store::presence::PresencePeersRetirement<P> {
    fn closing_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> { erased_demand(self, body) }
    fn closing_step(&mut self, cx:&mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep,PluginLifecycleFailure> { erased_step(cx, self, grant).map(|step| PluginLifecycleStep::Progress(step.progress())) }
    fn closing_terminal_is_empty(&self) -> bool { store::os_store::presence::PresencePeersRetirement::terminal_is_empty(self) }
}

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> LadderCtx<'ctx, A, M, X> {
    pub fn close_typed_operation_unit(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<PluginLifecycleStep,PluginLifecycleFailure>{
        let grant=cx.retained_grant();let demand=self.tools.close_typed_operation_demands(&*self.child_composition, &*self.stores, grant.maximum_copy_bytes)?;
        semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|same,actual|self.close_typed_operation_granted(same,actual).map(|step|(step,false)))
    }

    fn close_typed_operation_granted(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant)->Result<PluginLifecycleStep,PluginLifecycleFailure>{
        if let Some(admission)=self.tools.original_emission_construction.as_mut().filter(|admission|!admission.terminal_is_empty()){
            let before=cx.retained_progress();admission.close_step(cx)?;let after=cx.retained_progress();return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes}))
        }
        if let Some(source)=self.tools.original_emission_admission.as_mut(){
            if source.terminal_is_empty(){let bytes=std::mem::size_of_val(&**source);if let Some(operation)=source.operation{self.tools.release_reserved_emit_slot(operation.operation.0)}drop(self.tools.original_emission_admission.take());return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<usize>(),released_bytes:bytes,..Default::default()}))}
            let before=cx.retained_progress();source.close_step(&self.tools.tool_cancellations,cx)?;let after=cx.retained_progress();return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes}))
        }
        if self.tools.original_emission_result.is_some(){drop(self.tools.original_emission_result.take());return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<semio_framework::kernel::InvocationResult>>(),..Default::default()}))}
        if self.tools.original_emission_receipt.is_some(){self.tools.original_emission_receipt=None;return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<semio_plugin_job::original_emission::OriginalEmissionReceipt>>(),..Default::default()}))}
        let Some((_, operation_id)) = self.tools.tool_operations.next_id_from(0) else { return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress::default())) };
        let operation = self.tools.tool_operations.get_mut(operation_id).ok_or_else(|| plugin_sdk_fault("typed operation owner changed during bounded close"))?;
        if operation.stream_abort_open(){let before=cx.retained_progress();cx.with_original_retirement(|cx|operation.close_stream_abort(&mut self.stores.store,cx))?;return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}
        if operation.stage == MountedTypedCommandFullOperationStage::Retiring { return self.as_typed().retire_typed_operation_unit(operation_id,cx); }
        let step = operation.close_step(cx)?;
        let PluginLifecycleStep::Complete(progress) = step else { return Ok(step) };
        if !operation.terminal_is_empty() { return Err(plugin_sdk_fault("typed operation close reported Complete without exact terminal emptiness").into()); }
        Ok(PluginLifecycleStep::Progress(progress))
    }

    pub fn detach_child_root_step(&mut self) -> Result<RetainedCloneStep, Fault> {
        let generation = if self.child_composition.child_content_root.root.as_ref().is_some_and(|root| root.len != 0) {
            let generation = self.child_composition.child_content_generation.checked_add(1).ok_or_else(|| plugin_sdk_fault("child root close generation exhausted before exact ownership transfer"))?;
            if !self.child_composition.child_content_retirements.can_insert(generation) { return Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())); }
            Some(generation)
        } else {
            None
        };
        let previous = std::mem::replace(&mut *self.child_composition.child_content_root, ChildContentView::EMPTY);
        if let Some(generation) = generation {
            self.child_composition.child_content_retirements.insert_admitted(generation, ChildContentRetirement::new(previous, true));
            self.child_composition.child_content_generation = generation;
        } else {
            drop(previous);
        }
        self.close.close_child_root_detached = true;
        Ok(RetainedCloneStep::Progress(handoff()))
    }

    /// ♻️ Retains the exact final presence root until its independently paid retirement finishes.
    pub fn detach_peer_presence_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,Fault>{
        let demand=peer_presence_detach_demand(&*self.roster,grant.maximum_copy_bytes).map_err(plugin_retirement_fault)?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}
        if let Some(owner)=self.roster.peer_presence_close.as_mut(){
            if !owner.terminal_is_empty(){
                let Some((step,performed))=cx.with_original_effect(grant,|_,effect|owner.close_step(effect)).map_err(plugin_retirement_fault)? else{return Ok(RetainedCloneStep::Progress(Default::default()))};cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let step=step.map_err(plugin_retirement_fault)?;
                return Ok(RetainedCloneStep::Progress(step.progress().unwrap_or_default()))
            }
            self.roster.peer_presence_close.take();
            self.close.close_peer_presence_detached=true;
        }else if let Some(root)=self.roster.peer_presence.take(){
            *self.roster.peer_presence_close=Some(PeerPresenceRootRetirement::new(root));
        }else{self.close.close_peer_presence_detached=true;}
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }
}

fn peer_presence_detach_demand<A:ArtifactApp>(roster:&PeerRoster<A>,body:usize)->Result<RetirementDemand,ValueError>{
    if let Some(owner)=roster.peer_presence_close.as_ref(){
        return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<PeerPresenceRootRetirement>>()+size_of::<bool>(),depth:1,..Default::default()})}else{owner.retirement_demands(body)}
    }
    Ok(RetirementDemand{copy_bytes:if roster.peer_presence.is_some(){2*size_of::<Option<PeerPresenceRootRetirement>>()+2*size_of::<Option<std::sync::Arc<PeerPresenceRoot>>>()}else{size_of::<bool>()},depth:1,..Default::default()})
}

impl<'v, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> LadderRef<'v, A, M, X> {
    /// 📐️ The final presence close quotes its actual owner instead of an empty replacement root.
    pub fn detach_peer_presence_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{peer_presence_detach_demand(self.roster,body)}

    /// 🩺️ The ladder frontier a stalled close is parked on, named for deadline reports.
    pub fn close_rung_name(&self) -> String {
        match self.close_rung() {
            CloseRung::RetainedFields => format!("RetainedFields/{}", self.retained_fields_frontier()),
            rung => format!("{rung:?}"),
        }
    }

    /// 🩺️ The first retained-field owner still holding custody, in the order [`LadderCtx::retained_fields_close_step`] releases them.
    pub fn retained_fields_frontier(&self) -> &'static str {
        let tools = &self.tools;
        [
            (self.history.history_view.is_none(), "history_view"),
            (self.history.cache_retirement.is_none(), "cache_retirement"),
            (self.history.cache_parked.is_empty(), "cache_parked"),
            (self.history.cache.is_none(), "cache"),
            (self.history.chunked_read.is_none(), "chunked_read"),
            (self.history.command_log.terminal_is_empty(), "command_log"),
            (self.history.history_dirty_sequences.is_empty(), "history_dirty_sequences"),
            (self.child_composition.pending_child_pins.is_empty(), "pending_child_pins"),
            (self.child_composition.composition.terminal_is_empty(), "composition"),
            (self.interaction.interaction_hover.is_empty(), "interaction_hover"),
            (self.interaction.interaction_ui_topology.is_empty(), "interaction_ui_topology"),
            (self.txn.pending_transaction.is_none(), "pending_transaction"),
            (self.txn.pending_transaction_proposal.is_none(), "pending_transaction_proposal"),
            (self.roster.pending_presence.is_empty(), "pending_presence"),
            (self.pending.last_emit_wire.is_none(), "last_emit_wire"),
            (tools.typed_effect_outbox.len() == 0, "typed_effect_outbox"),
            (tools.typed_event_outbox.len() == 0, "typed_event_outbox"),
            (tools.typed_ui_outbox.len() == 0, "typed_ui_outbox"),
            (!tools.operation_progress_retired, "operation_progress_retired"),
            (tools.typed_completion_outbox.len() == 0, "typed_completion_outbox"),
            (tools.typed_composed_outbox.len() == 0, "typed_composed_outbox"),
            (tools.registry.terminal_is_empty(), "registry"),
            (tools.declared_tools.is_none(), "declared_tools"),
            (tools.declared_owner.is_none(), "declared_owner"),
            (tools.tool_jobs.original_terminal_is_empty(), "tool_jobs"),
            (tools.bounded_tool_proofs.is_empty(), "bounded_tool_proofs"),
            (tools.bounded_tool_contracts.is_empty(), "bounded_tool_contracts"),
            (tools.framework_tool_registrations.is_empty(), "framework_tool_registrations"),
            (tools.app_tool_registrations.is_empty(), "app_tool_registrations"),
            (tools.tool_job_controller_id.is_empty(), "tool_job_controller_id"),
            (self.ingest.envelope_field_decoders.custody_is_closed(), "envelope_field_decoders"),
            (self.ingest.envelope_completed_records.custody_is_closed(), "envelope_completed_records"),
        ].into_iter().find_map(|(empty, name)| (!empty).then_some(name)).unwrap_or("none")
    }

    pub fn close_rung(&self) -> CloseRung {
        if !self.close.close_started { return CloseRung::Begin; }
        if !self.stores.window_config_store.direct_ingress_terminal_is_empty() { return CloseRung::DirectIngress; }
        if self.history.pending_command_prune.is_some() || self.history.command_prune_requested() || !self.history.command_log.pruned_terminal_is_empty() { return CloseRung::CommandPrune; }
        if self.next_granted_mounted_retirement().is_some() { return CloseRung::GrantedMounted; }
        if !self.child_composition.private_child_groups_terminal_is_empty() { return CloseRung::PrivateChildGroups; }
        if self.pending.pending_reserved.next_id_from(0).is_some() { return CloseRung::PendingReserved; }
        if !self.pending.reserved_commits.is_empty() { return CloseRung::ReservedCommit; }
        if self.pending.reserved_commit_outcome.is_some() { return CloseRung::ReservedOutcome; }
        if !self.tool_runs.terminal_is_empty() { return CloseRung::ToolRuns; }
        if !self.time_travel.terminal_is_empty() { return CloseRung::TimeTravel; }
        if self.render_ref().tool_overlay_retirement_pending() { return CloseRung::ToolOverlay; }
        if self.interaction.local_interaction_query.is_some() { return CloseRung::LocalQuery; }
        if self.ingest.next_snapshot_read_return_stage(&*self.stores, &*self.interaction).is_some() { return CloseRung::SnapshotReturns; }
        if !self.child_composition.child_snapshot_read_returns_are_empty() { return CloseRung::ChildSnapshotReturns; }
        if !self.stores.presence_store.retirement_started() && !self.stores.presence_store.local_read_maintenance_is_idle() { return CloseRung::PresenceLocalReads; }
        if self.tools.live_runtime_instance_id.is_some_and(|instance_id| !A::mounted_jobs_terminal_is_empty(instance_id)) { return CloseRung::MountedJobs; }
        if !self.tools.latest_wins_keys.terminal_is_empty() { return CloseRung::LatestWinsKeys; }
        if self.tools.latest_wins_order.items.front().is_some() { return CloseRung::LatestWinsCommands; }
        if !self.close.close_instance_operation_owner_drained||!self.tools.instance_operation_owner.inference_is_empty(){return CloseRung::InstanceOwner;}
        if self.tools.agent_lane_preview.is_some(){return CloseRung::AgentPreview;}
        if !self.pending.configuration_failure_terminal_is_empty(){return CloseRung::ConfigurationFailure;}
        if !self.pending.render_failure_terminal_is_empty(){return CloseRung::RenderFailure;}
        if !self.media.media_submission_refusal_terminal_is_empty(){return CloseRung::MediaRefusal;}
        if !self.ingress.action_ingress_sources_closed(){return CloseRung::ActionIngress;}
        if !self.media.media_exports.is_empty() { return CloseRung::MediaExports; }
        if !self.media.media_closures.is_empty() { return CloseRung::MediaClosures; }
        if !self.media.segmented_downloads.is_empty() { return CloseRung::Segments; }
        if !self.media.segmented_closures.is_empty() { return CloseRung::SegmentClosures; }
        if !self.media.snapshot_retirements.is_empty() { return CloseRung::SnapshotRetentions; }
        let child_root_detached = self.close.close_child_root_detached;
        if self.child_composition.child_member_retirements.empty_backing_byte_demand() != Some(0) && (child_root_detached || !self.child_composition.child_member_retirements.is_empty()) { return CloseRung::ChildMemberRetirements; }
        if self.child_composition.child_content_retirements.empty_backing_byte_demand() != Some(0) && (child_root_detached || !self.child_composition.child_content_retirements.is_empty()) { return CloseRung::ChildRootRetirements; }
        if !child_root_detached { return CloseRung::DetachChildRoot; }
        if self.close.close_child_member.is_some() { return CloseRung::ClosingChildMember; }
        if !self.child_composition.children.is_empty() { return CloseRung::DetachChildren; }
        if !self.roster.peer_roster_publications.is_empty() { return CloseRung::PeerRoster; }
        if !self.roster.peer_roster_outcomes.is_empty() { return CloseRung::PeerRosterOutcomes; }
        if !self.roster.peer_presence_retirements.is_empty() { return CloseRung::PeerPresenceRetirements; }
        if !self.roster.presence_peer_retirements.is_empty() { return CloseRung::PresencePeerRetirements; }
        if !self.close.close_peer_presence_detached { return CloseRung::DetachPeerPresence; }
        if !self.ingest.envelope_ingress.is_empty() { return CloseRung::EnvelopeIngress; }
        if !self.ingest.envelope_decode_terminal_is_empty() { return CloseRung::EnvelopeDecode; }
        if !self.ingest.store_replacement_jobs.is_empty() { return CloseRung::StoreReplacement; }
        if self.ingest.document_archive_loads.empty_backing_byte_demand() != Some(0) || !self.ingest.replay_ingress_terminal_is_empty() { return CloseRung::DocumentArchive; }
        if self.stores.retired_window_transient_stores.empty_backing_byte_demand() != Some(0) { return CloseRung::WindowRetirements; }
        if self.close.close_owned_stage < ORIGINAL_STORE_LANES.len() as u8 || self.close.close_owned_advance_ready { return CloseRung::OwnedStores; }
        if !self.retained_fields_own_terminal_is_empty() { return CloseRung::RetainedFields; }
        if self.tools.pending_tool_lease_admission.is_some()||self.media.pending_reserved_producer_permit.is_some(){return CloseRung::ToolLeaseAdmission;}
        if self.pending.pending_document_window_admission.is_some(){return CloseRung::DocumentWindowAdmission;}
        if self.tools.tool_cancellations.ready() && self.close.close_cancellation_cursor < CANCELLATION_SLOT_SPAN { return CloseRung::CancellationSlots; }
        if !self.tools.tool_cancellations.terminal_is_empty() { return CloseRung::CancellationIssuer; }
        if !self.mounted_final_backings_are_empty(){return CloseRung::FinalBackings;}
        CloseRung::Uncovered
    }
}

impl<'v, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> LadderRef<'v, A, M, X> {
    pub fn retained_fields_terminal_is_empty(&self) -> bool {
        self.retained_fields_own_terminal_is_empty() && self.child_composition.children.is_empty() && self.interaction.local_interaction_query.is_none() && self.ingest.snapshot_read_returns_terminal_is_empty(&*self.stores, &*self.interaction)
    }
}
