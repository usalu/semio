//! 🔌️ The `PluginApp` implementation of the mounted artifact instance with the framework-reserved settle helpers and the maintenance stage constants.

use semio_framework_job::{OriginalTurnFailure, StepContext, StepLedger};
/// 🔗️ Paid units one command advance may chain (route capture plus dispatch) before it yields to the host.
const COMMAND_UNITS_PER_TURN:usize=128;
use semio_plugin_instance_reserved::ReservedPreparation;
use semio_plugin_ownership::bounded_ownership::{original_lifecycle_delta, original_lifecycle_step};
use semio_framework_value::RetainedCloneStep;
use store::os_store::serialization::ArtifactPackFiles;
use semio_framework_async::poll::resolve_ready;
use semio_plugin_instance_ladders::ladders_close_ladder::CloseRung;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure;
use semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority;
use semio_plugin_ownership::bounded_ownership::{ARTIFACT_LIVE_OUTPUT_SLOTS, PluginLifecycleStep, plugin_retirement_fault, plugin_turn_admitted};
use semio_plugin_decl_media::{ArtifactMediaExportHandle, ArtifactMediaExportPoll};
use semio_plugin_decl_media::original_media::{RawMediaPicker, issue::pending_picker_effect, runtime::RawLiveDocument};
use semio_framework::{Fault, FaultCode, FaultFrom, FaultOrigin, Media, MediaError, MediaFingerprint, ViewModel};
use semio_plugin_decl_emission::ActionMeta;
use semio_plugin_document_media::{ActiveDocumentArchiveLoad, MediaArtifact, document_archive_history_decoder};
use semio_framework::kernel::{AppEvent, Effect, FRAMEWORK_RESERVED_JOB_KIND, FixedCommandPage, HistoryPatch, InvocationResult, UiDirtyScope};
#[cfg(any(test, feature = "artifact-app-testing"))]
use std::sync::Arc;
use semio_plugin_decl_app::{ArtifactApp, DOCUMENT_LOAD_OPERATION_UNKNOWN_CODE, EphemeralSnapshot, MediaConsumption, TransactionPrepareOutcome, document_load_fault};
use store::os_store::store_schema::ArtifactCommand;
use semio_framework_artifact_reference::ArtifactDialect;
use pack::snapshot::ArtifactPack;
use semio_plugin_operation::original_catalog_constructor::{ArtifactStoreConstructorKind, ArtifactStoreConstructorPhase};
use semio_plugin_decl_app::tool_contract::{ArtifactToolPublicContract, ToolOwnerWitness};
use semio_plugin_decl_views::{ArtifactView, ConfigView};
use std::collections::{BTreeMap, HashMap};
use semio_plugin_decl_views::child_view::ChildContentView;
use semio_ui_runtime::ComponentTree;
use semio_plugin_composition_publication::{ComposedGestureResult, MountedTypedCommandFullOperationStage};
use semio_ui_layout::layout::{ContextMenuItemSpec, ContextMenuRequest, WindowEngagement, WindowMeasure};
use semio_framework_value::{DslValue, RetirementDemand, ValueError};
use semio_plugin_job::{EmitWire, TransactionProposalDraft, TypedOperationCompletion, TypedOperationResultPage, TypedOperationResultToken, TypedOperationUiProgress};
use semio_plugin_job::reserved_jobs::FrameworkReservedCommitProgress;
use std::future::Future;
use semio_plugin_instance_extension::InstanceExtension;
use crate::{InstanceExtensions, PastReplay, VcsArtifactApp};
use semio_plugin_instance_stores::stores_components::InstanceStores;
use semio_framework::manifest::CommandAddress as ManifestCommandAddress;
use store::{MemberFactory, ReferenceSpaceMember, SpaceMember};
use semio_plugin_mounted_owner::{MountedOwnerPhaseV1, MountedOwnerTurnV1};
use protocol::OpText;
use semio_plugin_command::PURE_HISTORY_UNAVAILABLE_CODE;
use semio_plugin_peer::{PresenceRosterAdmission, PresenceRosterOutcome};
use semio_plugin_reactor_app::PluginApp;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_tool_run::ToolRunTraceCursor;
use semio_plugin_window_config::WindowConfigPack;
use semio_plugin_reactor_jobs::reserved::drive_framework_reserved_registry_job;
use semio_plugin_window_kits::validate_ui_dispatch_classification;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_ui_contract::*;
use semio_plugin_tool_run::TOOL_RUN_TRACE_DELTA_BYTES;


use semio_plugin_instance_docs::archive_byte_references::{archive_member_reference_query, archive_byte_reference_query, archive_byte_reference_dispatch, archive_kept_loads, archive_safe_transitions, archive_collect_line, current_byte_reference_query, current_byte_reference_receipt, current_byte_reference_query_receipt, CURRENT_BYTE_REFERENCE_CAPABILITY, archive_collect_references, archive_parse_reference_receipt, archive_member_reference_receipt, archive_parent_reference_receipt, ArchiveMemberReferences};

#[path = "🕹️ephemeral-interaction/🦀️.rs"]
mod ephemeral_interaction;

#[path = "🎞️media-transfer/🦀️.rs"]
mod media_transfer;

#[path = "🎟️picker-publication/🦀️.rs"]
mod picker_publication;
#[path = "🎟️natural-publication/🦀️.rs"]
mod natural_publication;

/// 🧪 Guest laws in dependent crates (puzzle 3d) settle Isolated reserved admits the host would. Every job step and commit unit is preceded by `renew`, so a caller under an armed host grant funds each unit with its own turn the way the reactor does.
pub async fn settle_framework_reserved_admission<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static>(app: &mut VcsArtifactApp<A, M>, admitted: InvocationResult,cx:&mut StepContext<'_>,renew:&mut dyn FnMut(&mut StepContext<'_>)->Result<(),ValueError>) -> Result<InvocationResult,OriginalTurnFailure> {
    settle_framework_reserved_admission_measured(app,admitted,cx,renew).await.map(|(settled,_)|settled)
}

/// 📏️ [`settle_framework_reserved_admission`] that also answers how many job step crossings the reserved job drive took.
pub async fn settle_framework_reserved_admission_measured<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static>(app: &mut VcsArtifactApp<A, M>, admitted: InvocationResult,cx:&mut StepContext<'_>,renew:&mut dyn FnMut(&mut StepContext<'_>)->Result<(),ValueError>) -> Result<(InvocationResult,u32),OriginalTurnFailure> {
    let Some((job, input)) = admitted.requested_effects.iter().find_map(|effect| match effect {
        Effect::SpawnJob { job, kind, input, .. } if kind == FRAMEWORK_RESERVED_JOB_KIND => Some((*job, input.clone())),
        _ => None,
    }) else {
        return Ok((admitted,0));
    };
    let (output, steps) = drive_framework_reserved_registry_job(job, input, cx, renew)?;
    let settled = settle_framework_reserved_commit(app,job,Ok(output),cx,renew).await?;
    Ok((settled,steps))
}

/// 🪜️ Most units one reserved commit may take in a settle law — one per composed child or undone
/// edit, well above anything a fixture composes.
pub const FRAMEWORK_RESERVED_COMMIT_SETTLE_UNITS: usize = 4_096;

/// 🔖️ Hands a finished reserved spawn-job to `app`'s commit queue and drives the commit one unit
/// per call — the same units the reactor's typed-operation continuation runs across turns — to its
/// outcome.
pub async fn settle_framework_reserved_commit<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static>(app: &mut VcsArtifactApp<A, M>, job: u64, output: Result<Vec<u8>, Fault>,cx:&mut StepContext<'_>,renew:&mut dyn FnMut(&mut StepContext<'_>)->Result<(),ValueError>) -> Result<InvocationResult,OriginalTurnFailure> {
    if !app.pending.admit_framework_reserved_commit(&mut app.history, &app.stores.store.content_revision_now(), job, output)? {
        return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.reserved-spawn-missing"), "framework reserved spawn-job had no pending admit").into());
    }
    for _ in 0..FRAMEWORK_RESERVED_COMMIT_SETTLE_UNITS {
        renew(cx)?;
        app.command_ctx().step_framework_reserved_commit(cx).await?;
        if let Some(outcome) = app.pending.take_framework_reserved_commit_outcome() {
            return outcome.map_err(Into::into);
        }
    }
    Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.reserved-commit-stall"), format!("framework reserved commit did not finish within {FRAMEWORK_RESERVED_COMMIT_SETTLE_UNITS} units")).into())
}

/// 💼️ Browser `driveSpawnedJob` contract: the isolated reserved dummy job is admitted from its original request and driven
/// by funded `step_job` turns to its terminal output, which is then settled through the reserved commit; the turn count is returned.
#[cfg(any(test, feature = "artifact-app-testing"))]
pub async fn drive_framework_reserved_spawn_like_host<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static>(app: &mut VcsArtifactApp<A, M>, admitted: InvocationResult,cx:&mut StepContext<'_>,renew:&mut dyn FnMut(&mut StepContext<'_>)->Result<(),ValueError>) -> Result<(InvocationResult,u32),OriginalTurnFailure> {
    let Some((job, input)) = admitted.requested_effects.iter().find_map(|effect| match effect {
        Effect::SpawnJob { job, kind, input, .. } if kind == FRAMEWORK_RESERVED_JOB_KIND => Some((*job, input.clone())),
        _ => None,
    }) else {
        return Ok((admitted, 0));
    };
    let (output, steps) = drive_framework_reserved_registry_job(job, input, cx, renew)?;
    let settled = settle_framework_reserved_commit(app, job, Ok(output),cx,renew).await?;
    Ok((settled, steps))
}

/// 🎟️ Narrows a quoted close frontier to the actual remaining mounted loan.
fn original_quoted_close_step<'a>(cx:&mut StepContext<'a>,loan:RetainedCloneGrant,advance:impl FnOnce(&mut StepContext<'a>)->Result<RetainedCloneStep,PluginLifecycleFailure>)->Result<RetainedCloneStep,PluginLifecycleFailure>{
    cx.with_retained_loan(loan,|same|advance(same).map_err(Into::into)).map_err(Into::into)
}

#[cfg(test)]
#[path="🧪️tests/quoted-close.rs"]
mod quoted_close_tests;

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static> VcsArtifactApp<A, M> {
    /// 📚️ Includes typed genesis, head and every forward and inverse operation of this history and of every document a load keeps in it, in one bounded parent receipt.
    async fn archive_parent_byte_references_v1(&self) -> Option<Vec<u8>> {
        let envelope = self.stores.store.envelope();
        if !archive_safe_transitions(envelope.transitions.iter()) { return None; }
        let mut kept = archive_kept_loads(envelope.transitions.iter())?;
        let revision = u64::from_be_bytes(self.stores.store.content_revision_now()[..8].try_into().ok()?);
        if envelope.vcs.edits.iter().next().is_none() && envelope.transitions.iter().next().is_none() {
            let answer = archive_byte_reference_dispatch(|capability, payload, output, admit| A::document_query(self.stores.store.snapshot_ref(), revision, capability, payload, output, admit))?;
            let mut roots = archive_parse_reference_receipt(&answer)?;
            return archive_parent_reference_receipt(&mut roots);
        }
        let work = std::cell::Cell::new(0u64); let refused = std::cell::Cell::new(false);
        let mut admit = |amount: u64| { let next = work.get().saturating_add(amount); work.set(next); if next > 10_000_000 { refused.set(true); false } else { true } };
        let mut scratch = vec![protocol::ByteReference { root: [0; 32], byte_size: 0 }; 1024];
        let mut roots = BTreeMap::new();
        let mut operations = 0usize;
        let mut collect = |snapshots: [&A::Snapshot; 2], mutations: &mut dyn Iterator<Item = &A::Mutation>, transitions: &mut dyn Iterator<Item = &protocol::MutationEnvelope>, roots: &mut BTreeMap<[u8; 32], u64>| -> Option<()> {
            for snapshot in snapshots {
                let count = A::snapshot_byte_references(snapshot, &mut scratch, &mut admit)?;
                if refused.get() || count > scratch.len() { return None; }
                archive_collect_references(roots, &scratch[..count])?;
            }
            for mutation in mutations {
                operations = operations.checked_add(1)?; if operations > 4096 { return None; }
                let count = A::mutation_byte_references(mutation, &mut scratch, &mut admit)?;
                if refused.get() || count > scratch.len() { return None; }
                archive_collect_references(roots, &scratch[..count])?;
            }
            for transition in transitions {
                if let Some(line) = transition.references.as_deref() { archive_collect_line(roots, line)?; }
                if protocol::peek_history_load(&transition.diff.payload).is_some() { continue; }
                match protocol::decode_history_transition(&transition.diff.payload).ok()? {
                    protocol::HistoryTransition::Supersede(batch) => for input in &batch.inputs {
                        let protocol::InputReplacement::Input { payload, .. } = &input.replacement else { continue };
                        let Ok(mutation) = <A::Mutation as protocol::OpBinary>::decode_op(payload) else { continue };
                        operations = operations.checked_add(1)?; if operations > 4096 { return None; }
                        let count = A::mutation_byte_references(&mutation, &mut scratch, &mut admit)?;
                        if refused.get() || count > scratch.len() { return None; }
                        archive_collect_references(roots, &scratch[..count])?;
                    },
                    protocol::HistoryTransition::Members { members } => for member in &members {
                        let Ok(events) = protocol::decode_envelopes(&member.events) else { continue };
                        for line in events.iter().filter_map(|event| event.references.as_deref()) { archive_collect_line(roots, line)?; }
                    },
                    _ => {}
                }
            }
            Some(())
        };
        let mut edits = envelope.vcs.edits.iter().count();
        if edits > 4096 { return None; }
        collect([envelope.vcs.genesis.facts().snapshot(), self.stores.store.snapshot_ref()], &mut envelope.vcs.edits.iter().flat_map(|edit| edit.forwards.iter().chain(edit.inverse.iter())), &mut envelope.transitions.iter(), &mut roots)?;
        while let Some(load) = kept.pop() {
            let raw = protocol::deflate_decompress(&load.archive, load.archive_bytes, protocol::DOCUMENT_ARCHIVE_MAXIMUM_BYTES as u64).ok()?;
            let document = protocol::decode_document_archive_bytes(&raw).await.ok()?;
            let parsed: store::os_store::text_format::ParsedDocumentText<A::Snapshot, A::Mutation> = store::os_store::text_format::parse_document_pack(&document.parent_pack, &document.parent_spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.ok()?;
            let mut derived = true;
            for member in &document.members {
                let Ok((pack, _)) = store::os_store::serialization::decode_document_pack_bytes(&member.envelope_pack).await else { derived = false; break };
                if A::genesis_child_pack(&parsed.snapshot, &member.owner.slot, &member.owner.child_id).ok().flatten() != Some(pack) { derived = false; break }
            }
            if !derived { parsed.into_envelope().retire_unadopted(); return None; }
            edits = edits.saturating_add(parsed.envelope.vcs.edits.iter().count());
            let complete = (edits <= 4096).then_some(()).and_then(|()| collect([parsed.envelope.vcs.genesis.facts().snapshot(), &parsed.snapshot], &mut parsed.envelope.vcs.edits.iter().flat_map(|edit| edit.forwards.iter().chain(edit.inverse.iter())), &mut parsed.envelope.transitions.iter(), &mut roots)).and_then(|()| archive_kept_loads(parsed.envelope.transitions.iter()));
            parsed.into_envelope().retire_unadopted();
            kept.extend(complete?);
        }
        let mut roots: Vec<_> = roots.into_iter().map(|(root, byte_size)| protocol::ByteReference { root, byte_size }).collect();
        archive_parent_reference_receipt(&mut roots)
    }

    /// 🗂️ Captures every exact owned member before answering a bounded portable byte-file query.
    fn archive_member_byte_references_v2(&self, parent: &[u8]) -> Option<Vec<u8>> {
        let parent_references = archive_parse_reference_receipt(parent)?;
        if self.child_composition.children.len() > 1024 { return None; }
        let envelope = self.stores.store.envelope();
        if !archive_safe_transitions(envelope.transitions.iter()) { return None; }
        let mut metadata = 0usize;
        let mut identities = BTreeMap::new();
        for entry in self.child_composition.children.entries() {
            if identities.insert(entry.reference.artifact_id.as_str(), &entry.reference).is_some() { return None; }
        }
        for (key, entry) in self.child_composition.children.keyed_entries() {
            if !entry.member.archive_byte_reference_history_empty() { return None; }
            let identity = entry.member.member_identity()?;
            if identity.artifact_id != entry.reference.artifact_id || identity.dialect != &entry.reference.dialect || identity.owner != Some(&entry.owner) || key.slot != entry.owner.slot || key.child_id != entry.owner.child_id { return None; }
            if key.owner.is_empty() {
                if entry.owner.parent.artifact_id != envelope.id || envelope.dialect.as_ref() != Some(&entry.owner.parent.dialect) { return None; }
            } else if key.owner != entry.owner.parent.artifact_id || identities.get(key.owner).copied() != Some(&entry.owner.parent) { return None; }
            for field in [&entry.reference.artifact_id, &entry.reference.dialect.artifact_kind, &entry.reference.dialect.standard, &entry.reference.dialect.subset, &entry.owner.parent.artifact_id, &entry.owner.parent.dialect.artifact_kind, &entry.owner.parent.dialect.standard, &entry.owner.parent.dialect.subset, &entry.owner.slot, &entry.owner.child_id] {
                if field.len() > 256 { return None; }
                metadata = metadata.checked_add(field.len())?;
            }
        }
        if metadata > 8192 { return None; }
        let mut members = Vec::new(); members.try_reserve_exact(self.child_composition.children.len()).ok()?;
        let mut total = parent_references.len();
        let mut scratch = vec![protocol::ByteReference { root: [0; 32], byte_size: 0 }; 1024 - total];
        let work = std::cell::Cell::new(0u64); let refused = std::cell::Cell::new(false);
        let mut admit = |amount: u64| { let next = work.get().saturating_add(amount); work.set(next); if next > 10_000_000 { refused.set(true); false } else { true } };
        for (_, entry) in self.child_composition.children.keyed_entries() {
            let read = entry.member.snapshot_read_erased_now().ok()?;
            let generation = entry.member.native_pack_generation(); let revision = entry.member.content_revision_now();
            if !read.commit_authority_matches(generation, revision) { return None; }
            let remaining = 1024usize.checked_sub(total)?;
            let count = entry.member.archive_byte_references_for_read(&read, &mut scratch[..remaining], &mut admit)?;
            if refused.get() || count > remaining || !read.commit_authority_matches(entry.member.native_pack_generation(), entry.member.content_revision_now()) { return None; }
            let mut references = Vec::new(); references.try_reserve_exact(count).ok()?;
            references.extend_from_slice(&scratch[..count]); total = total.checked_add(count)?;
            members.push(ArchiveMemberReferences {
                reference: [&entry.reference.artifact_id, &entry.reference.dialect.artifact_kind, &entry.reference.dialect.standard, &entry.reference.dialect.subset],
                owner_parent: [&entry.owner.parent.artifact_id, &entry.owner.parent.dialect.artifact_kind, &entry.owner.parent.dialect.standard, &entry.owner.parent.dialect.subset],
                slot: &entry.owner.slot, child_id: &entry.owner.child_id, references,
            });
        }
        archive_member_reference_receipt(&parent_references, &mut members)
    }

    /// 🪆️ Every composed child as a description lists it, addressed as a value transaction names it.
    fn composed_members(&self) -> Vec<description::ComposedMemberV1> {
        let children: Vec<_> = self.child_composition.children.keyed_entries().filter(|(key, _)| key.owner.is_empty()).collect();
        children
            .iter()
            .map(|(key, entry)| {
                let (descriptors, inputs) = entry.member.mutation_vocabulary();
                let in_slot = children.iter().filter(|(other, _)| other.slot == key.slot).count();
                description::ComposedMemberV1 { address: semio_plugin_instance_members::member_address_v1(key.slot, key.child_id, in_slot), kind: entry.reference.dialect.artifact_kind.to_string(), descriptors, inputs }
            })
            .collect()
    }

    fn close_projection_capture_exact(&mut self, operation:u64, cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.lifecycle_ref().owns_original_reserved_mount(cx) { self.lifecycle_ctx().close_original_reserved_mount(cx)?; return Ok(false); }
        if ReservedPreparation::<A>::owns_birth(&self.pending.reserved_preparation,&self.pending.reserved_birth,cx) {
            cx.with_original_retirement(|cx|ReservedPreparation::<A>::close_slot(&mut self.pending.reserved_preparation,&mut self.pending.reserved_birth,&*self.tools.tool_jobs,cx))?;
            return Ok(false);
        }
        if self.lifecycle_ref().owns_original_reserved_permit(cx) {
            if !self.lifecycle_ref().reserved_permit_waits(cx) { let grant=cx.retained_grant(); self.media.close_original_tool_lease(&mut self.tools,cx,grant)?; }
            return Ok(false);
        }
        if let Some(id)=self.ingest.projection_capture_mount_id(operation,cx) {
            if let Some(worker)=self.tools.tool_operations.get(id.0) {
                if !worker.source_identity.matches(cx) || (worker.verb != semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_ID && !worker.verb.is_empty()) {
                    return Err(semio_framework_value::ValueError::invariant("projection close changed its mounted worker").into());
                }
                self.typed_ctx().retire_typed_operation_unit(id.0,cx)?;
                return Ok(false);
            }
        }
        self.ingest.projection_capture_close_step(cx)?;
        Ok(self.ingest.projection_capture_terminal_is_empty())
    }
}

#[path = "📐️description/🦀️.rs"]
mod description;

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static> PluginApp for VcsArtifactApp<A, M> {
    fn document_query(&self, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        let revision = self.stores.store.content_revision_now();
        if capability == CURRENT_BYTE_REFERENCE_CAPABILITY {
            if !admit(1) { return None; }
            let receipt = current_byte_reference_query_receipt(revision, self.stores.store.generation_now(),
                self.child_composition.document_incarnation, payload, |rows, budget|
                    A::snapshot_byte_references(self.stores.store.snapshot_ref(), rows, &mut |work| budget(work) && admit(work)))?;
            if !admit(receipt.len() as u64) { return None; }
            output.get_mut(..receipt.len())?.copy_from_slice(&receipt);
            return Some(receipt.len());
        }
        let revision = u64::from_be_bytes(revision[..8].try_into().ok()?);
        A::document_query(self.stores.store.snapshot_ref(), revision, capability, payload, output, admit)
    }

    fn begin_projection_capture(&mut self, operation:u64, receipt:[u8;32], maximum_bytes:usize, cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let instance=self.tools.live_runtime_instance_id.ok_or_else(|| plugin_sdk_fault("projection capture requires the live instance"))?;
        if !self.ingest.begin_projection_capture(&self.stores.store,instance,&self.stores.store.local_actor_id().0,operation,receipt,maximum_bytes,cx)? { return Ok(false); }
        let mut owner=self.ingest.projection_mount_owner.take();
        let result=(|| {
            let mount=owner.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("projection capture lost its mount owner"))?;
            if !mount.source.matches(cx) { return Err(semio_framework_value::ValueError::invariant("projection mount changed its original source").into()); }
            if mount.operation.is_none() {
                let meta=mount.meta.as_ref().ok_or_else(|| semio_framework_value::ValueError::invariant("projection mount lost its metadata"))?;
                resolve_ready(std::pin::pin!(self.dispatch_ctx().advance_original_projection_capture(meta,&mut mount.operation,cx)))?;
                if mount.operation.is_none() { return Ok(false); }
            }
            if !self.ingest.install_projection_receipt(&self.stores.store,cx)? { return Ok(false); }
            if !mount.close_input(cx)? { return Ok(false); }
            cx.with_original_retirement(|cx| semio_plugin_instance_docs_envelope::projection_mount::ProjectionMount::retire(&mut owner,cx))
        })();
        self.ingest.projection_mount_owner=owner;
        result
    }
    fn projection_capture_continuation(&self,operation:u64,receipt:&[u8;32],cx:&StepContext<'_>)->bool{self.ingest.projection_capture_continuation(operation,receipt,cx)}
    fn projection_capture_poll_continuation(&self,operation:u64,cx:&StepContext<'_>)->bool{self.ingest.projection_capture_poll_continuation(operation,cx)}
    fn advance_projection_capture_worker(&mut self,identity:&mut EntityIdentityAuthority<'_>,cx:&mut StepContext<'_>)->Result<(),PluginLifecycleFailure>{let _=identity;match self.ingest.advance_projection_capture_output(&mut self.tools,&self.stores.store,cx)?{Some(mount)=>self.tools.drive_typed_operation_worker(&self.mounted_policy,mount.0,cx),None=>Ok(())}}
    fn take_projection_capture_receipt(&mut self,cx:&StepContext<'_>)->Option<(semio_framework_job::OperationId,RetainedCloneGrant,RetainedCloneProgress,bool)>{self.ingest.take_projection_capture_receipt(&mut self.tools,self.media.reserved_mount.as_ref().and_then(|mount| mount.operation.as_ref().map(|operation| operation.operation)),cx)}
    fn projection_capture_ack_allowed(&self,operation:u64,cx:&StepContext<'_>)->bool{self.ingest.projection_capture_ack_allowed(operation,cx)}
    fn advance_projection_capture_ack(&mut self,operation:u64,identity:&mut EntityIdentityAuthority<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{{let _=identity;if !self.ingest.projection_capture_begin_ack(operation,cx)? {return Ok(false)} self.close_projection_capture_exact(operation,cx)}}
    fn poll_projection_capture(&mut self,operation:u64,output:&mut Option<semio_plugin_reactor_app::ProjectionCaptureStatus>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.ingest.poll_projection_capture(&self.tools,&self.stores.store,operation,output,cx)}
    fn read_projection_capture_page(&mut self,operation:u64,offset:u64,maximum_bytes:u32,output:&mut Vec<u8>,cx:&mut StepContext<'_>)->Result<semio_plugin_reactor_app::ProjectionCapturePageProgress,OriginalTurnFailure>{self.ingest.read_projection_capture_page(&self.stores.store,operation,offset,maximum_bytes,output,cx)}
    fn projection_capture_cancel_allowed(&self,operation:u64,cx:&StepContext<'_>)->bool{self.ingest.projection_capture_cancel_allowed(operation,cx)}
    fn cancel_projection_capture(&mut self,operation:u64,identity:&mut EntityIdentityAuthority<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{{let _=identity;if !self.ingest.projection_capture_begin_cancel(operation,cx)? {return Ok(false)} self.close_projection_capture_exact(operation,cx)}}
    fn cancel_partial_projection_capture(&mut self,operation:u64,receipt:&[u8;32],identity:&mut EntityIdentityAuthority<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.ingest.projection_capture_terminal_is_empty(){return Ok(true)}
        if !self.ingest.projection_partial_cancel_allowed(operation,receipt,cx){return Err(semio_framework_value::ValueError::invariant("partial projection cancellation changed its original request").into())}
        self.cancel_projection_capture(operation,identity,cx)
    }

    fn admit_cancellation_issuer(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let parent=cx.original_source_parent()?;self.tools.tool_cancellations.admit_step(parent,cx)}

    fn birth_identity(&self)->Option<(u32,String)>{self.tools.live_runtime_instance_id.map(|id|(id,self.stores.store.local_actor_id().0.to_string()))}

    fn take_mounted_pending_effects_retry(&mut self,instance_id:u32)->bool{self.tools.live_runtime_instance_id==Some(instance_id)&&A::take_mounted_pending_effects_retry(instance_id)}

    fn mounted_deferred_retirement_pending(&self,instance_id:u32)->bool{self.tools.live_runtime_instance_id==Some(instance_id)&&A::mounted_deferred_retirement_pending(instance_id)}

    fn fixture_app_definition(&self)->Option<&semio_framework::AppDefinition>{self.tools.registry.definition()}

    fn mounted_owner_maintenance_phase(&self) -> Result<MountedOwnerPhaseV1, Fault> {
        let instance_id = self.tools.live_runtime_instance_id.ok_or_else(|| plugin_sdk_fault("mounted phase requires the live instance"))?;
        if self.ingest.document_blocks_pending_effects() {
            return Ok(MountedOwnerPhaseV1::Maintenance);
        }
        Ok(A::mounted_job_maintenance_phase(instance_id).unwrap_or(MountedOwnerPhaseV1::Maintenance))
    }

    fn mounted_owner_maintenance_step(&mut self,turn:&mut MountedOwnerTurnV1<'_,'_>)->Result<PluginLifecycleStep,PluginLifecycleFailure>{
        let identity=turn.identity();if self.tools.live_runtime_instance_id!=Some(identity.instance_id)||!matches!(turn.phase(),MountedOwnerPhaseV1::Preparation|MountedOwnerPhaseV1::Maintenance){return Err(plugin_sdk_fault("mounted maintenance does not own this live instance and phase").into())}
        let step = turn.advance_covering_lifecycle(PluginLifecycleStep::with_progress, |cx, loan| {
            if self.ingest.document_blocks_pending_effects()
                || A::mounted_job_maintenance_phase(identity.instance_id) != Some(MountedOwnerPhaseV1::Preparation)
            {
                return self.maintenance_step(cx, loan);
            }
            let demand = A::mounted_job_maintenance_demands(identity.instance_id, loan.maximum_copy_bytes)?;
            original_lifecycle_step(cx, loan, demand, |same, actual| {
                Ok((A::mounted_job_maintenance_step(identity.instance_id, same, actual)?, true))
            })
        })?;
        Ok(match step{PluginLifecycleStep::Complete(progress)if !self.maintenance_terminal_is_empty()=>PluginLifecycleStep::Progress(progress),step=>step})
    }

    fn mounted_owner_close_step(&mut self,turn:&mut MountedOwnerTurnV1<'_,'_>)->Result<PluginLifecycleStep,PluginLifecycleFailure>{
        let identity=turn.identity();if self.tools.live_runtime_instance_id!=Some(identity.instance_id)||turn.phase()!=MountedOwnerPhaseV1::Close{return Err(plugin_sdk_fault("mounted close does not own this live instance and phase").into())}
        let baseline = turn.grant();
        let step = turn.advance_close_batch(PluginLifecycleStep::with_progress, |cx, loan| {
            if A::mounted_jobs_terminal_is_empty(identity.instance_id) {
                let demand = self.close_retirement_demands(loan.maximum_copy_bytes)?;
                let covered = semio_plugin_mounted_owner::covering_close_grant(loan, baseline, demand, cx.retained_grant());
                return self.close_step(cx, covered);
            }
            let demand = A::mounted_job_close_demands(identity.instance_id, loan.maximum_copy_bytes)?;
            let covered = semio_plugin_mounted_owner::covering_close_grant(loan, baseline, demand, cx.retained_grant());
            original_lifecycle_step(cx, covered, demand, |same, actual| {
                Ok((A::mounted_job_close_step(identity.instance_id, same, actual)?, A::mounted_jobs_terminal_is_empty(identity.instance_id)))
            })
        })?;
        Ok(match step{PluginLifecycleStep::Complete(progress)if !self.lifecycle_ref().close_terminal_is_empty()=>PluginLifecycleStep::Progress(progress),step=>step})
    }

    fn close_retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(owner)=self.original_controller_close.as_ref().filter(|owner|!(owner.terminal)(&self.app)){return (owner.demands)(&self.app,body)}
        if self.constructor.has_constructor_receipt() || self.tools.detached_retirement_receipt.is_some() { return Ok(Default::default()); }
        if !self.constructor.constructor_terminal_is_empty() { return self.stores.constructor_close_demands(&self.constructor, body); }
        if let Some(source) = self.media.natural_source.as_ref().filter(|_| self.natural_source_can_close()) {
            return source.close_demands(body);
        }
        self.lifecycle_ref().close_ladder_demand(body)
    }

    fn maintenance_retirement_demands(&self, body: usize,maximum_work_units:u64) -> Result<RetirementDemand, ValueError> {
        self.ladder_ref().maintenance_ladder_demands(body,maximum_work_units)
    }

    fn maintenance_source_close_demands(&self,body:usize,cx:&StepContext<'_>)->Result<RetirementDemand,ValueError>{
        if self.ingest.owns_projection_capture_source(cx){return self.ingest.projection_capture_close_demands(body)}
        if ReservedPreparation::<A>::owns_birth(&self.pending.reserved_preparation,&self.pending.reserved_birth,cx){return ReservedPreparation::<A>::slot_close_demands(&self.pending.reserved_preparation,&self.pending.reserved_birth,body)}
        if self.lifecycle_ref().owns_original_reserved_mount(cx){return self.lifecycle_ref().reserved_mount_close_demands(body)}
        if self.lifecycle_ref().owns_original_reserved_permit(cx){return if self.lifecycle_ref().reserved_permit_waits(cx){Ok(Default::default())}else{self.media.original_tool_lease_close_demands(&self.tools,body)}}
        if self.lifecycle_ref().host_event_routing_ref().owns_original_host_event_source(cx){return self.lifecycle_ref().host_event_routing_ref().original_host_event_close_demands(body)}
        if self.lifecycle_ref().command_lease_release_ready(cx){return Ok(Default::default())}
        if !self.lifecycle_ref().host_event_routing_ref().owns_original_command_scope(cx)&&self.ingress.owns_original_action_ingress(cx){return self.ingress.original_action_ingress_close_demands(body,cx)}
        if self.tools.original_tool_tag_capture.is_some()||self.tools.original_tool_tag_retirement.is_some()||self.tools.original_scrub_dispatch.is_some()||self.tools.original_press_settlement.is_some()||self.tools.original_typing_settlement.is_some()||self.tools.original_tool_follow.is_some(){return self.render_ref().tool_overlay_close_demand(body)}
        if self.original_typed_tag.is_some()||!self.original_typed_tag_close.is_empty(){return self.lifecycle_ref().original_typed_tag_close_demands(body)}
        if self.original_typed_command.pending(){return semio_plugin_instance_dispatch::dispatch_runtime_command::original_typed_source_close_demands(&self.original_typed_command,body)}
        if self.original_typing.pending(){return self.original_typing.close_demands()}
        if self.original_emission.pending(){return self.original_emission.close_demands()}
        if self.host_events.routes.cache_busy(){return self.host_events.routes.capture_close_demands(body)}
        if self.host_events.delivering||!self.host_events.action_delivery.terminal_is_empty(){return self.lifecycle_ref().host_event_routing_ref().action_host_event_close_demands(body)}
        Ok(Default::default())
    }
    fn maintenance_source_close_step(&mut self,cx:&mut StepContext<'_>,loan:RetainedCloneGrant)->Result<PluginLifecycleStep,PluginLifecycleFailure>{
        let demand=self.maintenance_source_close_demands(loan.maximum_copy_bytes,cx)?;
        original_lifecycle_step(cx,loan,demand,|same,actual|{
            if self.maintenance_source_terminal_is_empty(same){return Ok((PluginLifecycleStep::Complete(Default::default()),true))}
            if !self.ingest.owns_projection_capture_source(same) && self.lifecycle_ref().command_lease_release_ready(same){
                self.lifecycle_ctx().host_event_routing_ctx().release_original_command_scope(same);
                let terminal=self.maintenance_source_terminal_is_empty(same);
                return Ok((if terminal{PluginLifecycleStep::Complete(Default::default())}else{PluginLifecycleStep::Progress(Default::default())},terminal))
            }
            let step=if self.ingest.owns_projection_capture_source(same){self.ingest.projection_capture_close_step(same)?}else if ReservedPreparation::<A>::owns_birth(&self.pending.reserved_preparation,&self.pending.reserved_birth,same){let before=same.retained_progress();ReservedPreparation::<A>::close_slot(&mut self.pending.reserved_preparation,&mut self.pending.reserved_birth,&*self.tools.tool_jobs,same)?;RetainedCloneStep::Progress(original_lifecycle_delta(before,same.retained_progress())?)}else if self.lifecycle_ref().owns_original_reserved_mount(same){self.lifecycle_ctx().close_original_reserved_mount(same)?}else if self.lifecycle_ref().owns_original_reserved_permit(same){if self.lifecycle_ref().reserved_permit_waits(same){RetainedCloneStep::Progress(Default::default())}else{self.media.close_original_tool_lease(&mut self.tools,same,actual)?}}else if self.lifecycle_ref().host_event_routing_ref().owns_original_host_event_source(same){self.lifecycle_ctx().host_event_routing_ctx().close_original_host_event_source(same)?}else if !self.lifecycle_ref().host_event_routing_ref().owns_original_command_scope(same)&&self.ingress.owns_original_action_ingress(same){let before=same.retained_progress();self.ingress.close_original_action_ingress(same,actual)?;RetainedCloneStep::Progress(original_lifecycle_delta(before,same.retained_progress())?)}else if self.tools.original_tool_tag_capture.is_some()||self.tools.original_tool_tag_retirement.is_some()||self.tools.original_scrub_dispatch.is_some()||self.tools.original_press_settlement.is_some()||self.tools.original_typing_settlement.is_some()||self.tools.original_tool_follow.is_some(){self.render_ctx().tool_overlay_retirement_step(same,actual,true)?}else if self.original_typed_tag.is_some()||!self.original_typed_tag_close.is_empty(){self.lifecycle_ctx().close_original_typed_tag(same)?}else{let before=same.retained_progress();if self.original_typed_command.pending(){semio_plugin_instance_dispatch::dispatch_runtime_command::close_original_typed_source(&mut self.original_typed_command,&mut self.tools.typed_operation_reservations,&mut self.host_events.host_event_operations,same)?;}else if self.original_typing.pending(){self.original_typing.close_step(same)?;}else if self.original_emission.pending(){self.original_emission.close_step(same)?;}else if self.host_events.routes.cache_busy(){self.host_events.routes.settle_capture(same)?;}else{self.lifecycle_ctx().host_event_routing_ctx().close_action_host_events(same)?;}RetainedCloneStep::Progress(original_lifecycle_delta(before,same.retained_progress())?)};
            let terminal=self.maintenance_source_terminal_is_empty(same);Ok((if terminal{PluginLifecycleStep::Complete(step.progress())}else{PluginLifecycleStep::Progress(step.progress())},terminal))
        })
    }
    fn maintenance_source_terminal_is_empty(&self,cx:&StepContext<'_>)->bool{!self.ingest.owns_projection_capture_source(cx)&&!ReservedPreparation::<A>::owns_birth(&self.pending.reserved_preparation,&self.pending.reserved_birth,cx)&&!self.lifecycle_ref().owns_original_reserved_mount(cx)&&!self.lifecycle_ref().owns_original_reserved_permit(cx)&&!self.lifecycle_ref().host_event_routing_ref().owns_original_host_event_source(cx)&&!self.lifecycle_ref().host_event_routing_ref().owns_original_command_scope(cx)&&!self.lifecycle_ref().host_event_routing_ref().awaits_original_command_scope(cx)&&!self.ingress.owns_original_action_ingress(cx)}


    async fn bind_instance_id(&mut self, instance_id: u32) {
        self.tools.live_runtime_instance_id = Some(instance_id);
    }

    fn bind_original_opening(&mut self,instance_id:u32,actor:&str,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.stores.store.local_actor_id().0.as_str()!=actor||self.stores.config_store.local_actor_id().0.as_str()!=actor||self.stores.draft_store.local_actor_id().0.as_str()!=actor||self.stores.interaction_store.local_actor_id().0.as_str()!=actor||self.stores.window_config_store.local_actor_id().0.as_str()!=actor{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original opening actor differs from its admitted Store and Window sources").into())}
        if self.tools.live_runtime_instance_id==Some(instance_id){return Ok(true)}if self.tools.live_runtime_instance_id.is_some(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original opening instance identity changed after binding").into())}
        let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<u32>>(),..Default::default()};if !cx.is_cancelled()&&!cx.should_yield()&&cx.fuel_remaining()>=1&&p.fits(cx.retained_grant()){cx.consume_retained(p)?;cx.consume_fuel(1);self.tools.live_runtime_instance_id=Some(instance_id);}Ok(false)
    }

    async fn bind_actor(&mut self, actor: &str) {
        assert_eq!(self.stores.store.local_actor_id().0.as_str(), actor, "opening actor must own the document store from construction");
        assert_eq!(self.stores.config_store.local_actor_id().0.as_str(), actor, "opening actor must own the config store from construction");
        assert_eq!(self.stores.draft_store.local_actor_id().0.as_str(), actor, "opening actor must own the draft store from construction");
        assert_eq!(self.stores.interaction_store.local_actor_id().0.as_str(), actor, "opening actor must own the interaction store from construction");
        assert_eq!(self.stores.window_config_store.local_actor_id().0.as_str(), actor, "opening actor must own the window config registry from construction");
    }

    /// 🎟️ Advances one genuine original owner under the complete caller grant.
    fn close_step(&mut self,cx:&mut StepContext<'_>,loan:RetainedCloneGrant)->Result<PluginLifecycleStep,PluginLifecycleFailure>{
        if self.constructor.has_constructor_receipt(){return Ok(PluginLifecycleStep::AwaitingInput{reason:"original constructor receipt awaits its phase recipient"})}
        if self.tools.detached_retirement_receipt.is_some(){return Ok(PluginLifecycleStep::AwaitingInput{reason:"original typed operation retirement receipt awaits its phase recipient"})}
        if self.media.natural_source.is_some() && self.natural_source_can_close()
            && self.original_controller_close.as_ref().is_none_or(|owner| (owner.terminal)(&self.app))
            && self.constructor.constructor_terminal_is_empty()
        {
            return semio_plugin_instance_natural_publication::NaturalFilePublication::close_mounted(
                &mut self.media.natural_source, cx, loan,
            );
        }
        if self.original_controller_close.as_ref().is_none_or(|owner|(owner.terminal)(&self.app))&&self.constructor.constructor_terminal_is_empty()&&self.lifecycle_ref().close_ladder_quoted_retirement_selected(){let step=original_quoted_close_step(cx,loan,|same|self.lifecycle_ctx().close_ladder_step(same,loan))?;return Ok(PluginLifecycleStep::retained(step,self.lifecycle_ref().close_terminal_is_empty()))}
        let demand=self.close_retirement_demands(loan.maximum_copy_bytes)?;
        if self.original_controller_close.as_ref().is_none_or(|owner|(owner.terminal)(&self.app))&&!self.constructor.constructor_terminal_is_empty(){return semio_plugin_ownership::bounded_ownership::original_lifecycle_effect_step(cx,loan,demand,|_,effect|{self.stores.close_store_constructor_unit(&mut self.constructor, effect)?;let progress=self.constructor.constructor_receipt().map_or(Default::default(),|(_,_,_,progress)|*progress);self.constructor.take_constructor_receipt();Ok((PluginLifecycleStep::Progress(progress),false))})}
        semio_plugin_document_media::original_composed_lifecycle_step(cx,loan,demand,|same,grant|{
            if let Some(owner)=self.original_controller_close.as_ref().filter(|owner|!(owner.terminal)(&self.app)){let before=same.retained_progress();(owner.step)(&mut self.app,same)?;let p=original_lifecycle_delta(before,same.retained_progress())?;return Ok((PluginLifecycleStep::Progress(p),false))}
            let step=self.lifecycle_ctx().close_ladder_step(same,grant)?;let terminal=self.lifecycle_ref().close_terminal_is_empty();Ok((PluginLifecycleStep::retained(step,terminal),terminal))
        })
    }

    fn close_terminal_is_empty(&self) -> bool { self.lifecycle_ref().close_terminal_is_empty() }

    /// 🎡️ Visits the live-maintenance units in fair order and forwards the unchanged grant to the first that releases something.
    fn maintenance_step(&mut self, cx:&mut StepContext<'_>, loan:RetainedCloneGrant) -> Result<PluginLifecycleStep,PluginLifecycleFailure> {
        self.lifecycle_ctx().maintenance_ladder_step(cx,loan)
    }

    fn maintenance_terminal_is_empty(&self) -> bool {
        self.ladder_ref().maintenance_ladder_terminal_is_empty()
    }

    fn maintenance_quiescent_under_live_preview(&self) -> bool {
        self.ladder_ref().maintenance_ladder_quiescent_under_live_preview()
    }

    fn maintenance_under_pressure(&self) -> bool {
        self.ladder_ref().maintenance_ladder_under_pressure()
    }

    async fn app_id(&self) -> &str {
        self.app.instance_id().await
    }

    async fn artifact_schema(&self) -> &str {
        A::DOCUMENT_SCHEMA
    }

    async fn tool_owner_witness(&self) -> ToolOwnerWitness {
        ToolOwnerWitness::of::<A>()
    }

    async fn tool_public_contracts(&self) -> Vec<ArtifactToolPublicContract> { self.tools.bounded_contracts().cloned().chain(self.tools.framework_registrations().chain(self.tools.app_registrations()).map(|(_,row)|ArtifactToolPublicContract {
        owner: row.owner, controller_id: row.key.controller_id.clone(), tool_id: row.key.tool_id.clone(), schema_id: row.schema_id.clone(),
        max_raw_wire_bytes: row.contract.max_raw_wire_bytes, publication_lanes: row.publication_lanes,
    })).collect() }

    async fn advance_typed_operation_publication(&mut self, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<(), PluginLifecycleFailure> {
        if self.tools.detached_retirement_receipt.is_some(){return Ok(())}
        let mut retained=cx.retained_grant();if cx.should_yield(){return Ok(())}
        if self.interaction.local_interaction_query_receipt.is_some(){return Ok(())}
        if self.constructor.has_constructor_receipt() { return Ok(()); }
        if self.constructor.store_constructor_is_pending() { ({ let __a0 = semio_plugin_ownership::bounded_ownership::original_plugin_turn_grant(self.mounted_policy.preparation,retained); self.stores.drive_store_constructor_unit(&mut self.constructor, cx, __a0) })?; return Ok(()); }
        if self.tools.tool_operations.is_empty() && self.child_composition.derivable_follow_awaits_retirement(&self.stores) { self.child_composition.follow_derivable_children(&mut self.stores, identity).await.map_err(PluginLifecycleFailure::from)?; return Ok(()) }
        if InstanceExtensions::holds_receipt(&self.time_travel, &self.tool_runs) || self.tools.tool_operations.entries_from(0).any(|(_, (_, owner))| owner.publication_ownership_progress.is_some() || owner.original_retirement_receipt.is_some()){return Ok(());}
        if !self.pending.reserved_commits.is_empty() && self.pending.reserved_commit_outcome.is_none() {
            resolve_ready(std::pin::pin!(self.command_ctx().step_framework_reserved_commit(cx)))?;
            return Ok(());
        }
        if !self.host_events.delivering&&(self.original_host_event_command.pending()||self.host_events.routes.runnable(self.lifecycle_ref().shared_command_source_pending()||self.ingress.action_source_pending()))&&self.host_events.routes.take_turn(){
            if !self.lifecycle_ctx().host_event_routing_ctx().claim_original_host_event_scope(cx)?{return Ok(())}
            let mut source=std::mem::take(&mut self.original_host_event_command);
            let stepped = resolve_ready(std::pin::pin!(self.dispatch_ctx().background_host_event_step(&mut source, identity, cx)));
            self.original_host_event_command=source;
            return stepped.map_err(Into::into)
        }
        let command_source_pending = self.lifecycle_ref().shared_command_source_pending() || self.ingress.action_source_pending();
        if !self.host_events.resumes.runnable() {
            self.original_command_scope.release_idle(cx, command_source_pending);
        }
        if cx.is_cancelled() && self.host_events.resumes.runnable() && !self.host_events.resumes.in_flight() {
            self.host_events.resumes.plan(true, self.original_typed_command.pending(), self.host_events.delivering);
            return Ok(());
        }
        if self.host_events.resumes.runnable()&&(self.host_events.resumes.in_flight()||!command_source_pending)&&self.host_events.resumes.take_turn(){
            if !self.lifecycle_ctx().host_event_routing_ctx().claim_original_command_scope(cx)?{return Ok(())}
            let mut source = std::mem::take(&mut self.original_typed_command);
            let stepped = resolve_ready(std::pin::pin!(self.dispatch_ctx().task_resume_step(&mut source, identity, cx)));
            self.original_typed_command = source;
            if stepped.is_err()||!self.host_events.resumes.in_flight()&&!self.original_typed_command.pending(){self.original_command_scope.release(cx);}
            return stepped.map_err(Into::into);
        }
        let command_waiting = !self.tools.latest_wins_commands.is_empty() || self.tools.has_runnable_tool_operation();
        self.maintenance.extension_turn = !(command_waiting && self.maintenance.extension_turn) && resolve_ready(std::pin::pin!(InstanceExtensions::drive_turn(&mut self.extension_ctx(), &mut retained, identity, cx)))?;
        if self.maintenance.extension_turn {
            return Ok(());
        }
        if self.interaction.local_interaction_query.as_ref().is_some_and(|query| query.has_pending_work()) {
            self.interaction.local_interaction_query_turn = !self.interaction.local_interaction_query_turn;
            if self.interaction.local_interaction_query_turn {
                self.interaction.advance_local_interaction_query_one(cx, store::os_store::one_item::ArtifactStoreOneItemGrant::from_retained(retained.restricted_by(cx.retained_grant())), semio_plugin_interaction::query::LOCAL_INTERACTION_QUERY_PAGE_BYTES)?;
                return Ok(());
            }
        }
        if self.ingest.has_pending_mounted_genesis_replacements() {
            self.maintenance.mounted_genesis_turn=!self.maintenance.mounted_genesis_turn;
            if self.maintenance.mounted_genesis_turn {
                let grant=semio_plugin_ownership::bounded_ownership::original_plugin_turn_grant(self.mounted_policy.maintenance,cx.retained_grant());
                self.ladder_ctx().drive_store_replacement_jobs(cx,grant,false)?;
                return Ok(());
            }
        }
        resolve_ready(std::pin::pin!(self.typed_ctx().advance_typed_operation_publication_turn(identity, cx))).map_err(Into::into)
    }

    fn take_typed_operation_preparation_receipt(&mut self) -> Option<(semio_framework_job::OperationId, RetainedCloneGrant, RetainedCloneProgress, bool)> { self.tools.take_typed_operation_preparation_receipt() }

    fn take_typed_operation_retirement_receipt(&mut self) -> Option<(semio_framework_job::OperationId, RetainedCloneGrant, RetainedCloneProgress)> {
        if self.tools.detached_retirement_receipt.is_some(){return self.tools.detached_retirement_receipt.take()}
        for index in 0..ARTIFACT_LIVE_OUTPUT_SLOTS{let Some((_,owner))=self.tools.tool_operations.entry_mut(index)else{continue;};if let Some((grant,progress))=owner.original_retirement_receipt.take(){return Some((owner.operation.operation,grant,progress));}}None
    }

    fn take_history_command_receipt(&mut self) -> Option<(RetainedCloneGrant, RetainedCloneProgress)> {
        self.time_travel.take_command_receipt()
    }

    fn take_tool_run_receipt(&mut self) -> Option<(RetainedCloneGrant, RetainedCloneProgress)> {
        self.tool_runs.take_original_receipt()
    }

    fn take_local_interaction_query_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.interaction.local_interaction_query_receipt.take()}

    fn store_constructor_is_pending(&self) -> bool { self.constructor.store_constructor_is_pending() }

    fn take_constructor_receipt(&mut self) -> Option<(ArtifactStoreConstructorKind, ArtifactStoreConstructorPhase, RetainedCloneGrant, RetainedCloneProgress)> { self.constructor.take_constructor_receipt() }

    fn tool_run_presence(&self) -> Option<protocol::PresenceToolRun> {
        self.tool_runs.presence()
    }

    fn tool_run_trace_delta(&self, cursor: Option<ToolRunTraceCursor>) -> Option<String> {
        self.tool_runs.trace_delta(cursor, TOOL_RUN_TRACE_DELTA_BYTES)
    }

    fn typed_operation_refusal(&self) -> Option<String> {
        (0..ARTIFACT_LIVE_OUTPUT_SLOTS).find_map(|index| {
            let (_, operation) = self.tools.tool_operations.entry(index)?;
            operation.retained_structural_refusal().map(|reason| format!("typed operation '{}' {reason}", operation.verb))
        })
    }

    fn document_load_diagnostic(&self, grant: RetainedCloneGrant) -> String { self.ladder_ref().document_load_diagnostic(grant) }

    fn close_diagnostic(&self) -> String {
        let ladder = self.ladder_ref();
        if matches!(ladder.close_rung(), CloseRung::OwnedStores) {
            let lane = semio_plugin_instance_ladders::ladders_lifecycle_stores::ORIGINAL_STORE_LANES
                .get(usize::from(self.close.close_owned_stage)).copied().unwrap_or("complete");
            let window = &self.stores.window_config_store;
            return format!("OwnedStores {lane} phase={} advance={} window registry={}/{} preview={} actor={}/{}", self.stores.store.close_owned_phase_witness(), self.close.close_owned_advance_ready, window.owners.len(), window.birth.terminal_is_empty(), window.preview_active_epoch.is_some(), window.actor.is_some(), window.actor_retirement.is_some());
        }
        if matches!(ladder.close_rung(), CloseRung::StoreReplacement) {
            if let Some((operation, replacement)) = (0..ARTIFACT_LIVE_OUTPUT_SLOTS).find_map(|index| self.ingest.store_replacement_jobs.entry(index)) {
                let worker = replacement.session.as_ref().map(|session| session.poll());
                let owner = replacement.retirement_owner_diagnostic();
                return format!("StoreReplacement operation={operation} state={:?} owner={owner} worker={worker:?} target={:?} outcome={} resume={}", replacement.state, replacement.terminal_target, replacement.outcome_pending, replacement.resume_pending);
            }
        }
        if matches!(ladder.close_rung(), CloseRung::DocumentArchive) {
            if let Some((operation, load)) = (0..ARTIFACT_LIVE_OUTPUT_SLOTS).find_map(|index| self.ingest.document_archive_loads.entry(index)) {
                let hydration = load.hydration.as_ref().map(|owner| (owner.phase, owner.remaining_owner(), owner.requires_original_close()));
                return format!("DocumentArchive operation={operation} state={:?} phase={:?} target={:?} hydration={hydration:?} history={} retained={}", load.state, load.phase, load.terminal_target, load.history.is_some(), load.retained.is_some());
            }
        }
        if matches!(ladder.close_rung(), CloseRung::TimeTravel) {
            #[cfg(feature = "artifact-app-testing")]
            return format!("TimeTravel residue={:?} {}", self.time_travel.residue(), self.time_travel.original_close_diagnostic());
            #[cfg(not(feature = "artifact-app-testing"))]
            return format!("TimeTravel residue={:?}", self.time_travel.residue());
        }
        ladder.close_rung_name()
    }

    fn typed_operation_diagnostic(&self) -> String {
        let operations = (0..ARTIFACT_LIVE_OUTPUT_SLOTS).filter_map(|index| {
            let (id, operation) = self.tools.tool_operations.entry(index)?;
            Some(format!("op {id} '{}' {:?} page={}/{} s={} rej={}/{} cancel={} term={} sem={} out={} res={} fc={} prod={} ref={} wait={:?} retire_blocker={} holders=[{}]", operation.verb, operation.stage, operation.result_page.is_some(), operation.result_page_presented, operation.session.is_some(), operation.session_rejected.is_some(), operation.session_rejected.as_ref().is_some_and(|rejected| rejected.admission_pending()), operation.user_cancel_requested, operation.terminal_seen, operation.worker_semantic_pending, operation.worker_outcome_pending, operation.worker_resume_pending, operation.worker_fault_capture.is_some(), operation.producer_request.is_some(), operation.retained_structural_refusal().unwrap_or_else(|| "none".into()), semio_plugin_retained_command_operation::typed_operation::last_publication_wait(*id),operation.retirement_blocker(),operation.completion_holders()))
        }).collect::<Vec<_>>().join("; ");
        let lw=(0..ARTIFACT_LIVE_OUTPUT_SLOTS).find_map(|i|self.tools.latest_wins_commands.entry(i)).map(|(id,p)|format!(" lw{id}:ctx/lookup/accepted/closing/key={:?}",(p.context_ready,p.lookup_started,p.accepted,p.closing,p.key_copy.as_ref().map(|k|(k.part,k.prefix,k.offset))))).unwrap_or_default();
        let command = format!("command idle={} shared pending={} reason={:?} route cache={} route delivery={} action delivery={} original emission={} original typed command={}", self.original_command_scope.is_idle(), self.lifecycle_ref().shared_command_source_pending(), self.lifecycle_ref().shared_command_source_pending_reason(), self.host_events.routes.cache_busy(), self.host_events.routes.delivering, !self.host_events.action_delivery.terminal_is_empty(), self.original_emission.pending(), self.original_typed_command.pending());
        let diagnostic = format!("{operations}{lw} | {command} | gates resumes={} delivering={} typing={} emission_host={} emission_input={} typed_input={} typed_receipt={} typed_meta={} typed_production={} action_source={} | lw={} ob={}/{}/{}/{} pr={} fa={} q={} ctor={} ext={} reserved={}/{} resumes_pending={} routes_pending={}", self.host_events.resumes.in_flight(), self.host_events.delivering, self.original_typing.pending(), self.original_emission.host_active(), self.original_emission.input.is_some(), self.original_typed_command.input_ready(), self.original_typed_command.receipt.is_some(), self.original_typed_command.metadata.is_some(), self.original_typed_command.production_pending(), self.ingress.action_source_pending(), self.tools.latest_wins_commands.len(), self.tools.typed_effect_outbox.len(), self.tools.typed_event_outbox.len(), self.tools.typed_ui_outbox.len(), self.tools.typed_completion_outbox.len(), self.tools.operation_progress_retired, self.child_composition.derivable_follow_awaits_retirement(&self.stores), self.interaction.local_interaction_query.as_ref().is_some_and(|query| query.has_pending_work()),self.constructor.store_constructor_is_pending(),InstanceExtensions::has_pending_work(&self.extension_ref()),self.pending.reserved_commits.len(),self.pending.reserved_commit_outcome.is_some(),self.host_events.resumes.pending(),self.host_events.routes.pending());
        let run_frontier = self.tool_runs.entries.first().map(|entry| { let (sequence,phase,bytes,page,op)=entry.native.diagnostic_frontier(); let (rank,group)=entry.trace.diagnostic_compaction(); format!("{}:{}:{sequence}:{phase}:{bytes}:{page}:{op}:{rank}:{group}",entry.slot.run,entry.slot.generation) }).unwrap_or_default();
        #[cfg(feature = "artifact-app-testing")]
        let run_domain = self.tool_runs.entries.first().map(|entry| (entry.operations.diagnostic_cursor(&self.stores.store, semio_framework_job::INTERACTIVE_LANE_FUEL), entry.operations.diagnostic_ingress(&self.stores.store, semio_framework_job::INTERACTIVE_LANE_FUEL)));
        #[cfg(not(feature = "artifact-app-testing"))]
        let run_domain: Option<()> = None;
        format!("{diagnostic} | run_frontier={run_frontier} | run_domain={run_domain:?} | follow={:?} refold={}/{} | {} {} | close blockers: {}", self.tools.original_tool_follow.as_ref().map(|follow|follow.progress()), self.tool_machines.refold_owed, self.tool_machines.refold_request, semio_framework_job::StepLedger::silent_gate_text(), semio_framework_job::StepLedger::silent_gate_detail_text(), self.lifecycle_ref().close_blockers_debug().replace('\n', "; "))
    }

    fn has_pending_typed_operations(&self) -> bool {
        self.constructor.store_constructor_is_pending() || self.tools.operation_progress_retired || self.tools.detached_retirement_receipt.is_some()
            || self.child_composition.derivable_follow_awaits_retirement(&self.stores)
            || InstanceExtensions::has_pending_work(&self.extension_ref())
            || !self.pending.reserved_commits.is_empty()
            || self.pending.reserved_commit_outcome.is_some()
            || self.host_events.resumes.pending()
            || self.host_events.routes.pending() || self.original_host_event_command.pending()
            || !self.tools.tool_operations.is_empty()
            || !self.tools.latest_wins_commands.is_empty()
            || self.tools.typed_effect_outbox.len() != 0
            || self.tools.typed_event_outbox.len() != 0
            || self.tools.typed_ui_outbox.len() != 0
            || self.tools.typed_completion_outbox.len() != 0
            || self.interaction.local_interaction_query.as_ref().is_some_and(|query| query.has_pending_work())
    }

    fn live_typed_operation_slots(&self) -> usize {
        VcsArtifactApp::<A, M>::live_typed_operation_slots(self)
    }

    fn has_runnable_typed_operations(&self) -> bool {
        self.constructor.store_constructor_is_pending() || self.tools.operation_progress_retired
            || self.child_composition.derivable_follow_awaits_retirement(&self.stores)
            || InstanceExtensions::has_pending_work(&self.extension_ref())
            || !self.pending.reserved_commits.is_empty()
            || self.pending.reserved_commit_outcome.is_some()
            || self.host_events.resumes.pending()
            || self.host_events.routes.pending() || self.original_host_event_command.pending()
            || self.tools.has_runnable_tool_operation()
            || self.ingest.has_runnable_artifact_envelope_decode_worker_step()
            || !self.tools.latest_wins_commands.is_empty()
            || self.tools.typed_effect_outbox.len() != 0
            || self.tools.typed_event_outbox.len() != 0
            || self.tools.typed_ui_outbox.len() != 0
            || self.tools.typed_completion_outbox.len() != 0
            || self.interaction.local_interaction_query.as_ref().is_some_and(|query| query.has_pending_work())
            || InstanceExtensions::holds_receipt(&self.time_travel, &self.tool_runs)
    }

    fn begin_local_interaction_query(&mut self, request_id: u64, query_generation: u64) -> Option<protocol::LocalInteractionQueryReply> { self.begin_local_interaction_query(request_id, query_generation) }

    fn acknowledge_local_interaction_query(&mut self, token: &protocol::LocalInteractionQueryToken) -> bool {
        self.interaction.local_interaction_query.as_mut().is_some_and(|query| query.acknowledge(token))
    }

    fn cancel_local_interaction_query(&mut self, token: &protocol::LocalInteractionQueryToken) -> bool {
        self.interaction.local_interaction_query.as_mut().is_some_and(|query| query.cancel_authorized(token))
    }

    fn take_local_interaction_query_reply(&mut self) -> Option<protocol::LocalInteractionQueryReply> {
        self.lifecycle_ctx().take_local_interaction_query_reply()
    }

    fn publish_local_interaction_query_reply(&mut self, frames: &mut Vec<Vec<u8>>, maximum_frames: usize) -> bool { self.publish_local_interaction_query_reply(frames, maximum_frames) }

    fn typed_operation_result_page_demands(&self, receiver: u32) -> Result<RetirementDemand, Fault> {
        let Some((_, operation_id)) = self.lifecycle_ref().selected_typed_result_page(receiver) else { return Ok(Default::default()) };
        let mut demand = self.tools.tool_operations.get(operation_id).expect("selected result owner remains mounted").result_page_presentation_demands().map_err(plugin_retirement_fault)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<usize>()).ok_or_else(|| plugin_sdk_fault("original result page cursor quote overflows"))?;
        Ok(demand)
    }

    fn take_typed_operation_result_page(&mut self, receiver: u32,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(Option<TypedOperationResultPage> ,RetainedCloneProgress),Fault>{
        let grant=effect.grant();let selected = self.lifecycle_ref().selected_typed_result_page(receiver);
        let Some((index,operation_id))=selected else{return Ok((None,Default::default()))};let demand=self.typed_operation_result_page_demands(receiver)?;
        if !plugin_turn_admitted(demand,grant)?{return Ok((None,Default::default()))}
        let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-std::mem::size_of::<usize>(),..grant};let(page,mut progress)=self.tools.tool_operations.get_mut(operation_id).expect("selected result owner remains mounted").take_result_page(&mut effect.nested(child))?;
        if page.is_some(){self.tools.typed_result_cursor = (index + 1) % ARTIFACT_LIVE_OUTPUT_SLOTS;
        progress.copied_bytes+=std::mem::size_of::<usize>()
    ;}Ok((page,progress))
    }

    fn admit_picker_outbound_fence(&mut self, token: TypedOperationResultToken, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        let owner = self.tools.tool_operations.get(token.operation).ok_or_else(|| ValueError::invariant("picker fence lost its mounted operation"))?;
        let page = owner.result_page.as_ref().ok_or_else(|| ValueError::invariant("picker fence lost its terminal page"))?;
        if owner.meta.instance_id != token.receiver || !owner.result_page_presented || owner.stage != MountedTypedCommandFullOperationStage::AwaitingAck || page.token != token || !matches!(page.lane, semio_plugin_decl_app::tool_contract::TypedOperationResultLane::Terminal | semio_plugin_decl_app::tool_contract::TypedOperationResultLane::Fault | semio_plugin_decl_app::tool_contract::TypedOperationResultLane::Download) {
            return Err(ValueError::invariant("picker fence terminal authority changed"));
        }
        if !owner.picker_custody { return Ok((true, RetainedCloneProgress::default())); }
        let generation = owner.admission_generation;
        let binding = owner.outbound_binding.ok_or_else(|| ValueError::invariant("picker fence lost its original binding"))?;
        self.stores.store.admit_original_backbone_drained(token.operation, generation, binding, effect)
    }

    fn acknowledge_typed_operation_result(&mut self, token: TypedOperationResultToken) -> Result<bool, Fault> { self.members_ctx().acknowledge_typed_operation_result(token) }

    fn enqueue_selection_ack_request(&mut self,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64,cx:&mut StepContext<'_>)->Result<Option<bool>,OriginalTurnFailure>{self.members_ctx().enqueue_selection_ack_request(token,birth,origin,request_id,cx)}
    fn selection_ack_receipt_settled(&mut self,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64)->Option<bool>{self.members_ctx().selection_ack_receipt_settled(token,birth,origin,request_id)}
    fn release_selection_ack(&mut self,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.members_ctx().release_selection_ack(token,birth,origin,request_id,cx)}
    fn enqueue_witness_ack_request(&mut self,token:TypedOperationResultToken,birth:u64,request_id:u64,cx:&mut StepContext<'_>)->Result<Option<bool>,OriginalTurnFailure>{self.members_ctx().enqueue_witness_ack_request(token,birth,request_id,cx)}
    fn witness_ack_receipt_settled(&mut self,token:TypedOperationResultToken,birth:u64,request_id:u64)->Option<bool>{self.members_ctx().witness_ack_receipt_settled(token,birth,request_id)}
    fn enqueue_witness_ack_release(&mut self,token:TypedOperationResultToken,birth:u64,request_id:u64,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.members_ctx().enqueue_witness_ack_release(token,birth,request_id,cx)}
    fn request_witness_abandon(&mut self,receiver:u32,operation:u64,generation:u64,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.members_ctx().request_witness_abandon(receiver,operation,generation,cx)}
    fn witness_abandon_ready(&mut self,receiver:u32,operation:u64,generation:u64)->Option<bool>{self.members_ctx().witness_abandon_ready(receiver,operation,generation)}
    fn acknowledge_witness_abandon(&mut self,receiver:u32,operation:u64,generation:u64,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.members_ctx().acknowledge_witness_abandon(receiver,operation,generation,cx)}
    fn take_typed_operation_effect(&mut self) -> Option<Effect> {
        if self.tools.typed_effect_outbox.items.front().is_some_and(|owned|pending_picker_effect(&owned.effect)) {
            return None;
        }
        self.tools.typed_effect_outbox.pop().map(|owned|owned.effect)
    }

    fn original_picker_effect(&mut self) -> Option<&mut Effect> {
        self.tools.typed_effect_outbox.items.front_mut().filter(|owned|pending_picker_effect(&owned.effect)).map(|owned|&mut owned.effect)
    }

    fn original_picker_custody(&self)->Option<(semio_framework::kernel::MountedUiActionOrigin,u64,u64,u32)>{
        self.tools.typed_effect_outbox.items.front().filter(|owned|pending_picker_effect(&owned.effect))?.mounted_action_custody()
    }

    fn original_picker_retained_bytes(&self)->usize { std::mem::size_of::<Option<semio_plugin_instance_jobs::jobs_components::OwnedHostEffect>>() }

    fn discard_original_picker_effect(&mut self) {
        if self.original_picker_effect().is_some() {
            drop(self.tools.typed_effect_outbox.pop());
        }
    }

    fn take_typed_operation_event(&mut self) -> Option<AppEvent> {
        self.tools.typed_event_outbox.pop()
    }

    fn take_typed_operation_ui_scope(&mut self) -> Option<UiDirtyScope> {
        self.tools.typed_ui_outbox.pop().or_else(|| self.tools.take_operation_progress_scope())
    }

    fn take_typed_operation_ui_progress(&mut self) -> Option<TypedOperationUiProgress> {
        let ui_scope = match self.tools.typed_ui_outbox.pop().or_else(|| self.tools.take_operation_progress_scope()) {
            Some(scope) => scope,
            None if self.time_travel.has_patch() => UiDirtyScope::None,
            None => return None,
        };
        Some(TypedOperationUiProgress { ui_scope, leftover: self.tools.typed_inline_interaction_leftover.take(), history_patch: self.time_travel.take_patch() })
    }

    async fn take_typed_operation_completion(&mut self) -> Result<Option<TypedOperationCompletion>, Fault> { self.members_ctx().take_typed_operation_completion().await }

    fn take_typed_operation_composed_result(&mut self) -> Option<ComposedGestureResult> {
        self.tools.typed_composed_outbox.pop()
    }

    async fn begin_dispatch_report(&mut self) {
        self.pending.reset_dispatch_report(&mut self.stores).await;
    }

    async fn dispatch_report(&self) -> &protocol::DispatchReport {
        &self.pending.dispatch_report
    }

    async fn set_merge_policy(&mut self, policy: protocol::MergePolicy) {
        self.pending.apply_merge_policy(&mut self.stores, policy).await;
    }

    async fn resolve_conflict(&mut self, conflict_id: &str, resolution: protocol::ConflictResolution) -> Result<protocol::MergeReport, Fault> {
        self.pending.resolve_store_conflict(&mut self.stores, &mut self.history, conflict_id, resolution).await
    }

    async fn open_conflicts(&self) -> Vec<protocol::Conflict> {
        self.stores.current_open_conflicts().await
    }

    async fn handle_action(&mut self, action: &str, args: &mut Option<DslValue>, meta: &mut Option<ActionMeta>, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<Option<InvocationResult>, OriginalTurnFailure> {
        let outcome:Result<Option<InvocationResult>,OriginalTurnFailure>=async{
        if !self.capture_command_host_event_route(meta.as_ref(),cx)?{return Ok(None)}
        let log_generation_before = self.history.log_generation;
        let result = self.command_ctx().dispatch_action(action, args, &mut None, false, false, false, None, meta, identity, cx).await?;
        let Some(result)=result else{return Ok(None)};
        self.child_composition.follow_derivable_children(&mut self.stores, identity).await?;
        Ok(Some(self.render_ctx().finish_recorded(log_generation_before, action, result).await))
        }.await;
        self.lifecycle_ctx().settle_command_lease(&outcome,cx);
        outcome
    }

    fn admit_reserved_spawned_job(&mut self, job: u64, output: Result<Vec<u8>, Fault>) -> Result<bool, Fault> {
        self.pending.admit_framework_reserved_commit(&mut self.history, &self.stores.store.content_revision_now(), job, output)
    }

    fn take_reserved_commit_outcome(&mut self) -> Option<Result<InvocationResult, Fault>> {
        self.pending.take_framework_reserved_commit_outcome()
    }

    fn reserved_commit_progress(&self) -> Option<FrameworkReservedCommitProgress> {
        self.pending.framework_reserved_commit_progress()
    }

    async fn handle_action_invocation(&mut self, address: &semio_framework::manifest::ActionAddress, source_args: &mut Option<DslValue>, original_fault: &mut Option<Fault>, active_mode_id: Option<&str>, commit_witness: bool, window_selection: bool, picker_custody: bool, mounted_origin: Option<semio_framework::kernel::MountedUiActionOrigin>, meta: &mut Option<ActionMeta>, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<Option<InvocationResult>,OriginalTurnFailure> {
        if commit_witness { return Err(plugin_sdk_fault("commit witness request has no authenticated native admission").into()); }
        let outcome:Result<Option<InvocationResult>,OriginalTurnFailure>=async{
        if !self.capture_command_host_event_route(meta.as_ref(),cx)?{cx.note_silent_gate(self.lifecycle_ref().shared_command_source_pending_reason().unwrap_or("handle-action-invocation#host-event-route-pending"),None);return Ok(None)}  self.members_ctx().handle_action_invocation(address, source_args, original_fault, active_mode_id, window_selection, picker_custody, mounted_origin, meta, identity, cx).await
        }.await;
        self.lifecycle_ctx().settle_command_lease(&outcome,cx);
        outcome
    }

    async fn handle_response_action(&mut self, action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>, meta:&mut Option<ActionMeta>, identity: &mut EntityIdentityAuthority<'_>, cx: &mut StepContext<'_>) -> Result<Option<InvocationResult>, OriginalTurnFailure> {
        let outcome=match self.original_typed_command.refused_turn(cx){Some(turn)=>turn,None=>{let turn:Result<Option<InvocationResult>,OriginalTurnFailure>=async{
        if !self.capture_command_host_event_route(meta.as_ref(),cx)?{cx.note_silent_gate(self.lifecycle_ref().shared_command_source_pending_reason().unwrap_or("handle-response-action#host-event-route-pending"),None);return Ok(None)}
        if self.original_typing.pending(){match self.command_ctx().capture_original_direct_tool_tag(action,args.as_ref(),meta,identity,cx).await?{None=>{cx.note_silent_gate("handle-response-action#pending-typing-direct-tag-pending",None);return Ok(None)},Some(true)=>{self.command_ctx().original_emission.admit_empty(action,meta,cx)?;cx.note_silent_gate("handle-response-action#pending-typing-tag-settled",None);return Ok(None)},Some(false)=>{}}}
        if self.original_emission.input.is_some()||self.tools.original_emission_admission.is_some()||self.tools.original_emission_receipt.is_some(){
            if self.original_typed_command.pending()&&self.original_typed_command.tool_tag_dispatch==Some(true){cx.with_original_retirement(|cx|self.original_typed_command.close_step(cx))?;cx.note_silent_gate("handle-response-action#typed-command-closing",None);return Ok(None)}
            return self.command_ctx().drive_original_emission(cx).await
        }
        if self.original_typed_command.tool_tag_dispatch==Some(true){self.command_ctx().original_emission.admit_empty(action,meta,cx)?;cx.note_silent_gate("handle-response-action#tool-tag-dispatch-settled",None);return Ok(None)}
        if self.original_typed_command.input_ready()||self.original_typed_command.receipt.is_some()||self.original_typed_command.metadata.is_some(){return self.command_ctx().drive_original_direct_typed_command(meta,identity,cx).await}
        let definition = self.tools.registry.app_command(action).await.ok_or_else(|| plugin_sdk_fault(format!("continuation command '{action}' is not owned by the receiving app")))?;
        validate_ui_dispatch_classification("receiving app", action, definition.semantics.execution.interactive_job)?;
        let kind = definition.kind;
        match self.command_ctx().capture_original_direct_tool_tag(action,args.as_ref(),meta,identity,cx).await?{None=>{cx.note_silent_gate("handle-response-action#direct-tag-pending",None);return Ok(None)},Some(true)=>{self.command_ctx().original_emission.admit_empty(action,meta,cx)?;cx.note_silent_gate("handle-response-action#direct-tag-settled",None);return Ok(None)},Some(false)=>{}}

        if !self.command_ctx().prepare_original_typed_action(action,args,original_fault,cx).await?{cx.note_silent_gate("handle-response-action#typed-action-pending",None);return Ok(None)}
        self.media.require_complete_tool_operation_pipeline(self.original_typed_command.admission.as_ref().unwrap())?;
        let log_generation_before = self.history.log_generation;
        let previous_kind = self.host_events.invocation_kind.replace(kind);
        let result=self.command_ctx().drive_original_direct_typed_command(meta,identity,cx).await;
        self.host_events.invocation_kind = previous_kind;
        let Some(result)=result?else{cx.note_silent_gate("handle-response-action#typed-dispatch-pending",None);return Ok(None)};
        Ok(Some(self.render_ctx().finish_recorded(log_generation_before, action, result).await))
        }.await;self.original_typed_command.settle_refusal(turn)}};
        self.lifecycle_ctx().settle_command_lease(&outcome,cx);
        outcome
    }

    async fn handle_command(&mut self, address: &ManifestCommandAddress, source_args: &mut Option<DslValue>, original_fault: &mut Option<Fault>, active_mode_id: Option<&str>, commit_witness: bool, meta: &mut Option<ActionMeta>, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<Option<InvocationResult>,OriginalTurnFailure> {
        if commit_witness { return Err(plugin_sdk_fault("commit witness request has no authenticated native admission").into()); }
        let outcome:Result<Option<InvocationResult>,OriginalTurnFailure>=async{
        for unit in 0..COMMAND_UNITS_PER_TURN{
            let(progress,work)=(cx.retained_progress(),cx.original_work_units_spent());
            if unit>0{StepLedger::clear_silent_gate()}
            if !self.capture_command_host_event_route(meta.as_ref(),cx)?{cx.note_silent_gate(self.lifecycle_ref().shared_command_source_pending_reason().unwrap_or("handle-command#host-event-route-pending"),None)}
            else{
                let log_generation_before = self.history.log_generation;
                let result = self.command_ctx().dispatch_command(address, source_args, original_fault, active_mode_id, false, meta, identity, cx).await?;
                match result{Some(result)=>return Ok(Some(self.render_ctx().finish_recorded(log_generation_before, &address.command_id, result).await)),None=>cx.note_silent_gate("handle-command#dispatch-pending",None)}
            }
            if cx.is_cancelled()||cx.should_yield()||(cx.retained_progress()==progress&&cx.original_work_units_spent()==work){break}
        }
        Ok(None)
        }.await;
        self.lifecycle_ctx().settle_command_lease(&outcome,cx);
        outcome
    }

    fn original_command_frame_pending(&self)->bool{self.tools.agent_lane_preview.is_some()}

    async fn handle_command_frame(&mut self, command_bytes: &[u8], meta: &ActionMeta, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<Option<InvocationResult>,OriginalTurnFailure> {
        let outcome:Result<Option<InvocationResult>,OriginalTurnFailure>=async{
        for unit in 0..COMMAND_UNITS_PER_TURN{
            let(progress,work)=(cx.retained_progress(),cx.original_work_units_spent());
            if unit>0{StepLedger::clear_silent_gate()}
            if !self.capture_command_host_event_route(Some(meta),cx)?{cx.note_silent_gate(self.lifecycle_ref().shared_command_source_pending_reason().unwrap_or("handle-command-frame#host-event-route-pending"),None)}
            else{
                let log_generation_before = self.history.log_generation;
                let result = self.command_ctx().dispatch_command_frame(command_bytes, meta, identity, cx).await?;
                match result{Some(result)=>return Ok(Some(self.render_ctx().finish_recorded(log_generation_before,"typed-command",result).await)),None=>cx.note_silent_gate("handle-command-frame#preview-pending",None)}
            }
            if cx.is_cancelled()||cx.should_yield()||(cx.retained_progress()==progress&&cx.original_work_units_spent()==work){break}
        }
        Ok(None)
        }.await;
        self.lifecycle_ctx().settle_command_lease(&outcome,cx);
        outcome
    }

    /// 🎯️ The retained intent source donates its original converted arguments and selected metadata to the same declared native command ingress.
    async fn handle_intent_frame(&mut self,intent:&UiIntent,args:&mut Option<DslValue>,original_fault:&mut Option<Fault>,meta:&mut Option<ActionMeta>,origin:Option<semio_framework::kernel::MountedUiActionOrigin>,identity:&mut EntityIdentityAuthority<'_>,cx:&mut StepContext<'_>)->Result<Option<InvocationResult>,OriginalTurnFailure>{
        let outcome=match self.original_typed_command.refused_turn(cx){Some(turn)=>turn,None=>{let turn:Result<Option<InvocationResult>,OriginalTurnFailure>=async{
        if !self.capture_command_host_event_route(meta.as_ref(),cx)?{return Ok(None)}
        if intent.action.version!=1{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"intent action version must match the declared native command producer").into())}
        if self.host_events.resumes.in_flight(){return Ok(None)}
        let mut context=self.command_ctx();
        if context.original_typing.pending(){match context.capture_original_direct_tool_tag(intent.action.name.as_str(),args.as_ref(),meta,identity,cx).await?{None=>return Ok(None),Some(true)=>{context.original_emission.admit_empty(intent.action.name.as_str(),meta,cx)?;return Ok(None)},Some(false)=>{}}}
        if context.original_emission.input.is_some()||context.tools.original_emission_admission.is_some()||context.tools.original_emission_receipt.is_some(){
            if context.original_typed_command.pending()&&context.original_typed_command.tool_tag_dispatch==Some(true){cx.with_original_retirement(|cx|context.original_typed_command.close_step(cx))?;return Ok(None)}
            return context.drive_original_emission(cx).await
        }
        if context.original_typed_command.tool_tag_dispatch==Some(true){context.original_emission.admit_empty(intent.action.name.as_str(),meta,cx)?;return Ok(None)}
        if context.original_typed_command.input_ready()||context.original_typed_command.receipt.is_some()||context.original_typed_command.metadata.is_some(){if !context.original_typed_command.bind_mounted_origin(origin,cx)?{return Ok(None)}return context.drive_original_direct_typed_command(meta,identity,cx).await}
        {
            match context.capture_original_direct_tool_tag(intent.action.name.as_str(),args.as_ref(),meta,identity,cx).await?{None=>return Ok(None),Some(true)=>{context.original_emission.admit_empty(intent.action.name.as_str(),meta,cx)?;return Ok(None)},Some(false)=>{}}

        }
        if !context.prepare_original_typed_action(intent.action.name.as_str(),args,original_fault,cx).await?{return Ok(None)}
        if !context.original_typed_command.bind_mounted_origin(origin,cx)?{return Ok(None)}
        context.drive_original_direct_typed_command(meta,identity,cx).await
        }.await;self.original_typed_command.settle_refusal(turn)}};
        self.lifecycle_ctx().settle_command_lease(&outcome,cx);
        outcome
    }

    /// 🧵️ Validates and queues the task's binary command through the original typed source.
    fn queue_task_resume_command(&mut self, command_bytes: Vec<u8>, meta: &ActionMeta) -> Result<(), Fault> {
        <A::Command as ::protocol::OpBinary>::decode_op(&command_bytes).map_err(|error| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.task-resume-command"), format!("an AsyncTask resolved TaskResolution::Command with bytes that are not this app's typed Command: {error}")))?;
        self.host_events.resumes.push(command_bytes, meta.clone())
    }

    fn take_task_resume_outcome(&mut self) -> Option<Result<InvocationResult, Fault>> { self.host_events.resumes.take_outcome() }

    async fn resume_task_emit(&mut self, artifact_ops: Vec<u8>, config_ops: Vec<u8>, draft_ops: Vec<u8>, meta: &ActionMeta, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<InvocationResult, Fault> { self.members_ctx().resume_task_emit(artifact_ops, config_ops, draft_ops, meta, identity, cx).await }

    async fn take_last_emit_wire(&mut self) -> Option<EmitWire> {
        self.pending.last_emit_wire.take()
    }

    async fn take_pending_presence(&mut self) -> Vec<PresenceUpdate> {
        std::mem::take(&mut self.roster.pending_presence)
    }

    async fn take_pending_transaction_proposal(&mut self) -> Option<TransactionProposalDraft> {
        self.txn.pending_transaction_proposal.take()
    }

    async fn transaction_prepare(&mut self, txn_id: &str, _mutation_id: &str, payload: &[u8], prepared_ops: &[Vec<u8>], prepared_child_ops: &[u8], origin: Option<protocol::MutationOrigin>) -> TransactionPrepareOutcome { self.members_ctx().transaction_prepare(txn_id, _mutation_id, payload, prepared_ops, prepared_child_ops, origin).await }

    async fn transaction_commit(&mut self, txn_id: &str, meta: &ActionMeta, identity: &mut EntityIdentityAuthority<'_>) -> Result<String, Fault> { self.members_ctx().transaction_commit(txn_id, meta, identity).await }

    async fn transaction_rollback(&mut self, txn_id: &str) -> Result<(), Fault> {
        match &self.txn.pending_transaction {
            Some(pending) if pending.txn_id == txn_id => {
                self.txn.pending_transaction = None;
                Ok(())
            }
            _ => Err(Fault::new(FaultOrigin::Plugin, FaultCode::new("transaction.rollback-unknown"), format!("transaction_rollback: no pending transaction matches txn_id {txn_id:?}"))),
        }
    }

    async fn transaction_undo(&mut self, group_id: &str, identity: &mut EntityIdentityAuthority<'_>) -> Result<(), Fault> {
        if !self.child_composition.children.is_empty() {
            self.dispatch_ctx().transaction_group_history("undo", group_id, identity).await?;
            return self.stores.follow_document_edits(identity).await;
        }
        if self.stores.store.tail_group_id().await.as_deref() != Some(group_id) {
            return Err(Fault::new(FaultOrigin::Plugin, FaultCode::new("transaction.undo-foreign-tail"), format!("transaction_undo: this instance's tail edit does not belong to group {group_id:?}")));
        }
        self.stores.store.undo(identity).await.map_err(|error| Fault::new(FaultOrigin::Plugin, FaultCode::new("transaction.undo-failed"), format!("{error:?}")))?;
        self.history.invalidate_cache();
        self.stores.follow_document_edits(identity).await
    }

    async fn transaction_redo(&mut self, group_id: &str, identity: &mut EntityIdentityAuthority<'_>) -> Result<(), Fault> {
        if !self.child_composition.children.is_empty() {
            self.dispatch_ctx().transaction_group_history("redo", group_id, identity).await?;
            return self.stores.follow_document_edits(identity).await;
        }
        match self.stores.store.redo_tail().await {
            Some((_, Some(tail_group))) if tail_group == group_id => {
                self.stores.store.redo(identity).await.map_err(|error| Fault::new(FaultOrigin::Plugin, FaultCode::new("transaction.redo-failed"), format!("{error:?}")))?;
                self.history.invalidate_cache();
                self.stores.follow_document_edits(identity).await
            }
            _ => Err(Fault::new(FaultOrigin::Plugin, FaultCode::new("transaction.redo-foreign-tail"), format!("transaction_redo: this instance's redo-tail edit does not belong to group {group_id:?}"))),
        }
    }

    async fn history_snapshot(&mut self) -> Result<HistoryPatch, Fault> {
        if self.time_travel.history_unavailable() {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new(PURE_HISTORY_UNAVAILABLE_CODE), "this head-only pure evaluation holds no history; use a live instance"));
        }
        self.render_ctx().history_patch(true).await
    }

    async fn hydrate_pure_head(&mut self,head:&[u8],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> { self.members_ctx().hydrate_pure_head(head, cx).await }

    async fn ephemeral_snapshot(&self) -> EphemeralSnapshot { self.ephemeral_snapshot().await }

    fn reserve_presence_ingress(&mut self, seq: u64) -> Result<PresenceRosterAdmission, Fault> {
        let generation = self.roster.peer_roster_admission_generation.checked_add(1).ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.peer-roster-generation"), "peer roster admission generation exhausted"))?;
        let slot = InstanceStores::<A>::peer_roster_slot(generation);
        if self.roster.peer_presence.is_none()
            || self.roster.peer_roster_reservations[slot].is_some()
            || !self.roster.peer_roster_publications.can_insert(generation)
            || !self.roster.peer_roster_outcomes.can_insert(generation)
            || !self.roster.peer_presence_retirements.can_insert(generation)
            || !self.roster.presence_peer_retirements.can_insert(generation)
            || !self.stores.presence_store.peer_retirement_available()
        {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.peer-roster-saturated"), "peer roster ingress, outcome, or retirement authority is saturated before payload decode"));
        }
        self.roster.peer_roster_reservations[slot] = Some((generation, seq));
        self.roster.peer_roster_admission_generation = generation;
        Ok(PresenceRosterAdmission { seq, generation, cancel: self.roster.peer_roster_scope().child_now() })
    }

    fn admit_presence_ingress(&mut self, admission: PresenceRosterAdmission, command: protocol::PresenceCommandCursor, now_ms: i64) { self.roster.admit_presence_ingress(admission, command, now_ms) }

    fn push_presence_ingress(&mut self, generation: u64, page_index: u32, page: FixedCommandPage) -> Result<(), (Fault, FixedCommandPage)> {
        let Some(publication) = self.roster.peer_roster_publications.get_mut(generation) else {
            return Err((Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.peer-roster-owner"), "Presence page targets no retained publication owner"), page));
        };
        publication.push_page(page_index, page)
    }

    fn reject_presence_ingress(&mut self, admission: PresenceRosterAdmission, command: FixedCommandPage, fault: Fault) { self.roster.reject_presence_ingress(admission, command, fault) }

    fn take_presence_outcome(&mut self) -> Option<PresenceRosterOutcome> {
        let generation = self.roster.peer_roster_outcome_generation.checked_add(1)?;
        let outcome = self.roster.peer_roster_outcomes.remove(generation)?;
        self.roster.peer_roster_outcome_generation = generation;
        Some(outcome)
    }

    async fn config_pack(&self) -> Result<ArtifactPackFiles, Fault> {
        store::os_store::text_format::print_document_pack(self.stores.config_store.envelope()).await.map_err(|error| error.into_fault())
    }

    async fn draft_pack(&self) -> Result<ArtifactPackFiles, Fault> {
        store::os_store::text_format::print_document_pack(self.stores.draft_store.envelope()).await.map_err(|error| error.into_fault())
    }

    async fn read_state(&mut self, query: &[u8]) -> Result<Vec<u8>, Fault> {
        let refused = |detail: String| Fault::from(detail);
        let query: DslValue = std::str::from_utf8(query).map_err(|error| refused(error.to_string())).and_then(|text| semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refused(error.to_string())))?;
        let part = query.get("part").and_then(DslValue::as_str).unwrap_or("document");
        if part == "current-byte-references-v1" {
            if !current_byte_reference_query(&query) { return Err(refused("current-byte-references.invalid-query".to_string())); }
            return current_byte_reference_receipt(self.stores.store.content_revision_now(), self.stores.store.generation_now(),
                self.child_composition.document_incarnation, |rows, admit|
                    A::snapshot_byte_references(self.stores.store.snapshot_ref(), rows, admit))
                .ok_or_else(|| refused("current-byte-references.unavailable".to_string()));
        }
        if part == "archive-byte-references-v2" {
            if !archive_member_reference_query(&query) { return Err(refused("archive-byte-references.invalid-query".to_string())); }
            let parent = self.archive_parent_byte_references_v1().await.ok_or_else(|| refused("archive-byte-references.history-unavailable".to_string()))?;
            return self.archive_member_byte_references_v2(&parent).ok_or_else(|| refused("archive-byte-references.members-unavailable".to_string()));
        }
        if part == "archive-byte-references-v1" {
            if !archive_byte_reference_query(&query) { return Err(refused("archive-byte-references.invalid-query".to_string())); }
            return self.archive_parent_byte_references_v1().await.ok_or_else(|| refused("archive-byte-references.history-unavailable".to_string()));
        }
        let at = query.get("at");
        let warm = query.get("warm").is_some();
        let offset = query.get("offset").and_then(DslValue::as_u64);
        let length = query.get("length").and_then(DslValue::as_u64).unwrap_or(protocol::CHUNKED_READ_BYTES);
        let key = format!("{part}|{at:?}|{warm}|{:?}", query.get("through"));
        let revision = match part {
            "config" => self.stores.config_store.generation(),
            "draft" => self.stores.draft_store.generation(),
            _ => self.stores.store.generation(),
        };
        if query.get("release").is_some() {
            self.history.chunked_read = None;
            return Ok(Vec::new());
        }
        if let Some(offset) = offset {
            if let Some(mut held) = self.history.chunked_read.take().filter(|held| held.matches(&key, revision)) {
                let (answer, finished) = held.answer(offset, length);
                if !finished {
                    self.history.chunked_read = Some(held);
                }
                return Ok(answer);
            }
        }
        let json = |value: Result<String, store::VcsError>| value.map_err(|error| error.into_fault());
        let pack = part == "pack";
        let dsl = part == "dsl";
        let print = <A::Snapshot as store::os_store::serialization::ArtifactStoreSnapshot>::reference_snapshot_codec().and_then(|codec| codec.print_dsl);
        let render = |state: &A::Snapshot| if warm { b"null".to_vec() } else if pack { state.encode_pack() } else if dsl { semio_framework_pack_json::to_json_string(&print.map(|print| print(state))).into_bytes() } else { semio_framework_pack_json::to_json_string(state).into_bytes() };
        let answer = match part {
            "document" | "pack" | "dsl" => match at {
                None if pack || dsl => render(self.stores.store.snapshot_ref()),
                None => json(self.stores.store.snapshot_json())?.into_bytes(),
                Some(at) => {
                    if let Some(checkpoint_id) = at.get("checkpointId").and_then(DslValue::as_str) {
                        let envelope = self.stores.store.envelope();
                        let checkpoint = envelope.vcs.checkpoints.iter().find(|checkpoint| checkpoint.id == checkpoint_id).ok_or_else(|| refused(format!("unknown checkpoint {checkpoint_id}")))?;
                        let edit_ids = store::os_store::document_materialize::edit_ids_for_changes(envelope, &checkpoint.change_ids).await;
                        let applied = self.stores.store.applied_edit_ids();
                        let on_line = edit_ids.len() <= applied.len() && applied.iter().zip(&edit_ids).all(|(applied, edit)| applied == edit);
                        let total = edit_ids.len();
                        let through = query.get("through").and_then(DslValue::as_u64).map(|through| (through as usize).min(total));
                        if warm && through.is_none() {
                            total.to_string().into_bytes()
                        } else if on_line {
                            self.stores.store.read_prefix_state(through.unwrap_or(total), render).map_err(|error| error.into_fault())?
                        } else {
                            let key = (checkpoint_id.to_string(), self.stores.store.generation());
                            let (done, from) = match self.history.past_replay.take() {
                                Some(replay) if replay.key == key => (replay.done, Some(replay.state)),
                                _ => (0, None),
                            };
                            let end = through.unwrap_or(total).max(done);
                            let state = store::os_store::document_materialize::advance_document_snapshot(self.stores.store.envelope(), from, &edit_ids[done..end]).await.map_err(|error| error.into_fault())?;
                            let answer = render(&state);
                            self.history.past_replay = Some(Box::new(PastReplay { key, done: end, state }));
                            answer
                        }
                    } else {
                        let length = at.get("editOrdinal").and_then(DslValue::as_u64).ok_or_else(|| refused("at names neither checkpointId nor editOrdinal".to_string()))? as usize;
                        let applied = self.stores.store.applied_edit_ids().len();
                        if length > applied {
                            return Err(refused(format!("editOrdinal {length} exceeds the {applied} applied edits")));
                        }
                        self.stores.store.read_prefix_state(length, render).map_err(|error| error.into_fault())?
                    }
                }
            },
            "revision" if self.time_travel.history_unavailable() => return Err(Fault::new(FaultOrigin::Framework, FaultCode::new(PURE_HISTORY_UNAVAILABLE_CODE), "this head-only pure evaluation holds no history; open the document in a live instance to read its revision")),
            "revision" => {
                let (head, cursor, can_undo, can_redo) = self.render_ctx().history_revision().await?;
                format!("{{\"headEditId\":{},\"cursor\":{cursor},\"canUndo\":{can_undo},\"canRedo\":{can_redo}}}", semio_framework_pack_json::to_json_string(&head)).into_bytes()
            }
            "config" => json(self.stores.config_store.snapshot_json())?.into_bytes(),
            "schema" => semio_framework_pack_json::to_json_string(&description::describe_artifact_v1::<A::Snapshot, A::Mutation>(query.get("kind").and_then(DslValue::as_str).unwrap_or_default(), &self.composed_members())).into_bytes(),
            "draft" => json(self.stores.draft_store.snapshot_json())?.into_bytes(),
            "windowConfigs" => {
                let rows = self.stores.window_config_store.values()?;
                format!("[{}]", rows.into_iter().map(|(window_id, kind_id, value)| format!("{{\"windowId\":{},\"windowKindId\":{},\"value\":{value}}}", semio_framework_pack_json::to_json_string(&window_id), semio_framework_pack_json::to_json_string(&kind_id.to_string()))).collect::<Vec<_>>().join(",")).into_bytes()
            }
            "children" => {
                let rows = self.child_composition.child_documents().await?;
                format!("[{}]", rows.into_iter().map(|(slot, child_id, value)| format!("{{\"slot\":{},\"childId\":{},\"value\":{value}}}", semio_framework_pack_json::to_json_string(&slot), semio_framework_pack_json::to_json_string(&child_id))).collect::<Vec<_>>().join(",")).into_bytes()
            }
            "files" => {
                let (pack, spr) = store::os_store::text_format::print_document_pair_sealed(self.stores.store.envelope(), None).await.map_err(|error| error.into_fault())?;
                protocol::encode_document_files(&pack, &spr)
            }
            "ops" => store::os_store::text_format::print_ops_log(self.stores.store.envelope()).await.map_err(|error| error.into_fault())?.into_bytes(),
            other => return Err(refused(format!("unknown state part {other}"))),
        };
        let Some(offset) = offset else { return Ok(answer) };
        let mut held = Box::new(protocol::ChunkedValue::new(key, revision, answer));
        let (answer, finished) = held.answer(offset, length);
        if !finished {
            self.history.chunked_read = Some(held);
        }
        Ok(answer)
    }

    fn age_chunked_read(&mut self) {
        let stores = &self.stores;
        let lapsed = self.history.chunked_read.as_mut().is_some_and(|held| held.lapses(|key| match key.split('|').next() {
            Some("config") => stores.config_store.generation(),
            Some("draft") => stores.draft_store.generation(),
            _ => stores.store.generation(),
        }));
        if lapsed {
            self.history.chunked_read = None;
        }
    }

    async fn apply_view_ops(&mut self, held: u64, config_ops: Vec<u8>, draft_ops: Vec<u8>, meta: &ActionMeta, identity: &mut EntityIdentityAuthority<'_>) -> Result<(), Fault> { self.members_ctx().apply_view_ops(held, config_ops, draft_ops, meta, identity).await }

    async fn window_config_packs(&self) -> Result<Vec<WindowConfigPack>, Fault> {
        self.stores.window_config_store.packs().await
    }

    fn advance_window_config_load(&mut self, load: &mut semio_plugin_window_config::WindowConfigCommandLoad, entry: &mut protocol::WindowConfigPackEntry, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        load.advance(&mut self.stores.window_config_store, entry, cx)
    }

    async fn load_child_pack(&mut self, slot: &str, child_id: &str, dialect: ArtifactDialect, envelope_pack: &[u8], identity: &mut EntityIdentityAuthority<'_>) -> Result<(), Fault> {
        self.child_composition.open_child(&mut self.stores, slot, child_id, dialect, envelope_pack, identity).await?;
        self.history.invalidate_cache();
        Ok(())
    }

    /// 🔢️ Sorted by `(slot, child_id)`: the map's iteration order is not stable, and a
    /// persisted child list that reshuffles between reads would make every save look like a
    /// change to anything diffing it.
    async fn child_packs(&self) -> Result<Vec<protocol::ChildPackEntry>, Fault> { self.child_composition.child_packs().await }

    async fn child_head_packs(&self) -> Result<Vec<protocol::ChildHeadPackEntry>, Fault> { self.child_composition.child_head_packs().await }

    fn validate_folder_archive_target(&self, document: &str, schema: &str) -> bool {
        !document.is_empty() && A::DOCUMENT_SCHEMA == schema
    }

    fn begin_paged_document_archive_load(
        &mut self, operation: u64,
        archive: &mut Option<protocol::channel::archive_ingress::VerifiedDocumentArchiveParent>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.ingest.document_archive_loads.can_insert(operation) {
            return Err(plugin_sdk_fault("paged archive operation is already live or its registry slot is busy").into());
        }
        let Some(source) = archive.as_ref() else { return Err(plugin_sdk_fault("paged archive admission lost its verified original").into()); };
        if !source.folder_witness_matches(self.document_witness_state()) { return Err(plugin_sdk_fault("paged archive admission has a stale or absent folder witness").into()); }
        let capacity = size_of::<protocol::DocumentArchivePack>();
        let charge = RetainedCloneProgress {
            copied_items: 1, copied_bytes: size_of::<ActiveDocumentArchiveLoad<A::Snapshot, A::Mutation>>() + capacity + self.ingest.archive_witness_invalidation_copy_bytes(),
            retained_capacity_bytes: capacity, ..Default::default()
        };
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 || !charge.fits(cx.retained_grant()) {
            return Ok(false);
        }
        let history = document_archive_history_decoder(source.spr_len()).map_err(|error| plugin_sdk_fault(error.to_string()))?;
        self.ingest.invalidate_strict_archive_witness()?;
        let load = ActiveDocumentArchiveLoad::new_paged(operation, archive.take().expect("checked verified archive pages"), Vec::new(), history);
        self.ingest.document_archive_loads.insert_admitted(operation, load);
        cx.consume_retained(charge)?;
        cx.consume_fuel(1);
        Ok(true)
    }

    fn begin_command_document_archive_load(&mut self,operation:u64,archive:&mut protocol::DocumentArchivePack,pages:&mut protocol::channel::archive_ingress::DocumentArchiveParentPages,admission:&mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.members_ctx().begin_document_archive_load(operation,archive,Some(pages),admission,semio_plugin_document_media::ArchiveLoadIntent::Restore,cx)}
    fn begin_document_archive_load(&mut self,operation:u64,archive:&mut protocol::DocumentArchivePack,admission:&mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.members_ctx().begin_document_archive_load(operation,archive,None,admission,semio_plugin_document_media::ArchiveLoadIntent::Restore,cx)}
    fn replay_coverage_turn(
        &mut self,
        request: protocol::channel::replay_coverage_wire::Command<'_>,
        cx: &mut StepContext<'_>,
    ) -> Result<Option<protocol::channel::replay_coverage_wire::Reply<'static>>, OriginalTurnFailure> {
        self.ingest.replay_coverage_turn(&mut self.stores, &self.child_composition, request, cx)
    }

    fn begin_document_archive_inspection(&mut self,operation:u64,archive:&mut protocol::DocumentArchivePack,pages:Option<&mut protocol::channel::archive_ingress::DocumentArchiveParentPages>,admission:&mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.members_ctx().begin_document_archive_load(operation,archive,pages,admission,semio_plugin_document_media::ArchiveLoadIntent::Inspect,cx)}
    fn begin_document_archive_copy(&mut self, operation: u64, archive: &mut protocol::DocumentArchivePack, pages: Option<&mut protocol::channel::archive_ingress::DocumentArchiveParentPages>, admission: &mut semio_plugin_document_media::OriginalDocumentArchiveAdmission, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.members_ctx().begin_document_archive_load(operation, archive, pages, admission, semio_plugin_document_media::ArchiveLoadIntent::Copy, cx)
    }
    fn begin_document_archive_merge(&mut self,operation:u64,archive:&mut protocol::DocumentArchivePack,admission:&mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.members_ctx().begin_document_archive_load(operation,archive,None,admission,semio_plugin_document_media::ArchiveLoadIntent::Merge,cx)}

    fn document_archive_maintenance_is_runnable(&self, stock: RetainedCloneGrant) -> Result<bool, ValueError> {
        self.ladder_ref().document_archive_maintenance_is_runnable(stock)
    }

    async fn poll_document_archive_load(&mut self, operation: u64, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<protocol::DocumentArchiveLoadStatus, Fault> {
        if self.ingest.document_archive_loads.get(operation).is_some_and(ActiveDocumentArchiveLoad::awaits_merge) {
            self.command_ctx().merge_document_archive(operation, cx).await?;
        }
        let status = |app: &Self| app.ingest.document_archive_status(operation).ok_or_else(|| document_load_fault(DOCUMENT_LOAD_OPERATION_UNKNOWN_CODE, "recursive document archive authority changed before status publication"));
        let seen = status(self)?;
        if matches!(seen.state, protocol::DocumentArchiveLoadState::Pending | protocol::DocumentArchiveLoadState::Running) {
            let live = self.ladder_ref().document_archive_load_is_live();
            let stalled = self.maintenance.archive_stall.observe_poll(cx.now_us(), seen.completed, live);
            self.lifecycle_ctx().expire_archive_stall(cx, stalled);
            return status(self);
        }
        self.maintenance.archive_stall.clear_poll();
        if matches!(seen.state, protocol::DocumentArchiveLoadState::Ready)
            && self.ingest.document_archive_loads.get(operation).is_some_and(|load| !load.is_merge())
        {
            let initialized = match self.render_ctx().initialize_document_interaction(identity, false).await {
                Ok(false) if cx.should_yield() || cx.fuel_remaining() == 0 => return Ok(protocol::DocumentArchiveLoadStatus { state: protocol::DocumentArchiveLoadState::Running, ..seen }),
                Ok(false) => semio_plugin_retained_command_operation::typed_operation::with_turn_identity(cx, async |identity| self.render_ctx().initialize_document_interaction(identity, true).await).await.map_err(|error| error.into_fault()).and_then(|opened| opened),
                opened => opened,
            };
            if let Err(fault) = initialized {
                self.ingest.acknowledge_document_archive_load(operation)?;
                return Err(fault);
            }
        }
        Ok(seen)
    }

    fn cancel_document_archive_load(&mut self, operation: u64) -> Result<(), Fault> { self.ingest.cancel_document_archive_load(operation) }

    fn retire_abandoned_document_archive_load(&mut self, operation: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(active) = self.ingest.document_archive_loads.get(operation) else { return Ok(true); };
        if active.terminal() {
            return self.ladder_ctx().retire_terminal_document_archive_load(operation, cx).map_err(Into::into);
        }
        let committed = active.replacement.and_then(|handle| self.ingest.store_replacement_jobs.get(handle.operation.0).filter(|job| job.operation == handle.operation && job.generation == handle.generation)).is_some_and(|job| job.committed);
        let grant = cx.retained_grant();
        if active.terminal_target.is_none() && !committed {
            let copied_bytes = std::mem::size_of::<Option<semio_plugin_document_media::ActiveDocumentArchiveLoadState>>();
            let demand = RetirementDemand { copy_bytes: copied_bytes, depth: 1, ..Default::default() };
            original_lifecycle_step(cx, grant, demand, |_, _| {
                let requested = self.ingest.request_document_archive_cancel(operation);
                let progress = if requested { RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() } } else { RetainedCloneProgress::default() };
                Ok((PluginLifecycleStep::Progress(progress), false))
            })?;
            return Ok(false);
        }
        self.maintenance_step(cx, grant)?;
        Ok(false)
    }

    fn acknowledge_document_archive_load(&mut self, operation: u64) -> Result<(), Fault> { self.ingest.acknowledge_document_archive_load(operation) }

    fn document_load_archive(&self, files: &ArtifactPackFiles) -> Result<protocol::DocumentArchivePack, Fault> {
        let archive = ::semio_framework_async::poll::resolve_ready(protocol::document_archive_of_pair(files.pack.clone(), files.spr.clone())).map_err(|error| plugin_sdk_fault(error.to_string()))?;
        let Effect::LoadDocument { pack, spr } = self.stores.stamp_load_document_identity(Effect::LoadDocument { pack: archive.parent_pack, spr: archive.parent_spr })? else {
            return Err(plugin_sdk_fault("the identity stamp answered something other than a document load"));
        };
        Ok(protocol::DocumentArchivePack { parent_pack: pack, parent_spr: spr, members: archive.members })
    }

    fn document_incarnation(&self) -> Option<u64> { Some(self.child_composition.document_incarnation) }

    fn document_witness_state(&self) -> Option<(u64, u64)> { Some((self.child_composition.document_incarnation, self.stores.store.generation_now())) }

    fn document_identity(&self) -> Option<String> {
        let id = &self.stores.store.envelope().id;
        (1..=512).contains(&id.chars().count()).then(|| id.clone())
    }

    fn document_base_revision(&self) -> Result<u64, Fault> {
        Ok(u64::from_be_bytes(self.stores.store.content_revision_now()[..8].try_into().expect("revision lane width")))
    }

    async fn document_archive(&self) -> Result<protocol::DocumentArchivePack, Fault> { self.child_composition.document_archive(&self.stores).await }

    async fn load_config_pack(&mut self, files: &ArtifactPackFiles) -> Result<(), Fault> {
        let parsed: store::os_store::text_format::ParsedDocumentText<A::Config, A::ConfigMutation> = store::os_store::text_format::parse_document_pack(&files.pack, &files.spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| error.into_fault())?;
        self.stores.config_store.reset(parsed.into_envelope()).await.map_err(|error| error.into_fault())?;
        self.history.invalidate_cache();
        Ok(())
    }

    async fn dispatch_config_command(&mut self, command_bytes: &mut Vec<u8>, meta: &ActionMeta, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<Option<InvocationResult>, OriginalTurnFailure> {
        let log_generation_before = self.history.log_generation;
        let Some(result)=self.dispatch_ctx().dispatch_config_command_inner(command_bytes,meta,identity,cx).await? else{return Ok(None)};
        Ok(Some(self.render_ctx().finish_recorded(log_generation_before,"configCommand",result).await))
    }

    async fn ingest_operations(&mut self, mutations: &[u8], identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<Vec<protocol::MergeReport>, Fault> {
        let envelopes = protocol::decode_envelopes(mutations).map_err(|error| error.into_fault())?;
        let mut reports = Vec::with_capacity(envelopes.len());
        let generation = self.stores.store.generation();
        let mut refusal = None;
        for envelope in envelopes {
            match self.stores.store.ingest_remote(envelope).await {
                Ok(report) => reports.push(report),
                Err(error) => { refusal = Some(error.into_fault()); break; }
            }
        }
        self.history.invalidate_cache();
        if self.stores.store.generation() != generation {
            self.dispatch_ctx().queue_base_moved();
        }
        match refusal { Some(fault) => Err(fault), None => Ok(reports) }
    }

    async fn ingest_operations_text(&mut self, operations_text: &str, identity: &mut EntityIdentityAuthority<'_>) -> Result<(), Fault> {
        let mut mutations: Vec<A::Mutation> = Vec::new();
        for line in operations_text.lines().map(str::trim).filter(|line| !line.is_empty()) {
            mutations.push(A::Mutation::parse_op(line).map_err(|error| error.into_fault())?);
        }
        if mutations.is_empty() {
            return Ok(());
        }
        self.stores.store.dispatch(ArtifactCommand::Apply { mutations, transaction: None }, identity).await.map_err(|error| error.into_fault())?;
        self.history.invalidate_cache();
        Ok(())
    }

    async fn document_text(&self) -> Result<store::os_store::text_format::ArtifactTextFiles, Fault> {
        let print = <A::Snapshot as store::os_store::serialization::ArtifactStoreSnapshot>::reference_snapshot_codec().and_then(|codec| codec.print_dsl).ok_or_else(|| plugin_sdk_fault("the snapshot owner declares no reference DSL printer"))?;
        store::os_store::text_format::print_document_text_with(self.stores.store.envelope(), print).await.map_err(|error| error.into_fault())
    }

    async fn document_pack(&self) -> Result<ArtifactPackFiles, Fault> {
        store::os_store::text_format::print_document_pack(self.stores.store.envelope()).await.map_err(|error| error.into_fault())
    }

    async fn document_pair(&self) -> Result<(Vec<u8>, Vec<u8>), Fault> {
        store::os_store::text_format::print_document_pair_sealed(self.stores.store.envelope(), None).await.map_err(|error| error.into_fault())
    }

    async fn attach_backbone(&mut self, backbone: store::os_store::backbone::Backbones) -> Result<(), Fault> {
        self.stores.store.attach_backbone(backbone).await.map_err(|error| error.into_fault())?;
        self.history.invalidate_cache();
        Ok(())
    }

    async fn attach_hot_backbone(&mut self, backbone: store::os_store::backbone::Backbones) -> Result<(), Fault> {
        self.stores.store.attach_hot_backbone(backbone).await.map_err(|error| error.into_fault())?;
        self.history.invalidate_cache();
        Ok(())
    }

    async fn tick_backbone(&mut self, _identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<Vec<protocol::MergeReport>, Fault> {
        if let Err(error) = self.stores.store.flush_outbound().await {
            semio_plugin_reactor_app::debug_runtime_line(format_args!("[plugin-runtime] queued announcements wait for the backbone: {error}"));
        }
        let generation = self.stores.store.generation();
        let mut reports = self.stores.store.tick_backbone_reports().await.map_err(|error| error.into_fault())?;
        if self.stores.store.generation() != generation {
            self.dispatch_ctx().queue_base_moved();
        }
        semio_plugin_retained_command_operation::typed_operation::with_turn_identity(cx, async |identity| self.child_composition.follow_derivable_children(&mut self.stores, identity).await).await.map_err(|error| error.into_fault())??;
        let folded_member_lanes = self.child_composition.fold_member_inbound(&mut self.stores, &mut self.history).await?;
        if !reports.is_empty() || folded_member_lanes != 0 {
            self.history.invalidate_cache();
        }
        if !reports.is_empty() {
            reports.extend(self.child_composition.unheld_member_report(&self.stores));
        }
        Ok(reports)
    }

    async fn advance_original_atomic_backbone(
        &mut self, inbox: &mut store::os_store::backbone::atomic_transport::AtomicBackboneInbox,
        original: &mut Option<Vec<u8>>, binding: [u8; 32], cx: &mut StepContext<'_>,
    ) -> Result<Option<protocol::MergeReport>, OriginalTurnFailure> {
        let before = self.stores.store.generation();
        let report = semio_plugin_reactor_app::atomic_document::fold_atomic_inbox(&mut self.stores.store, inbox, original, binding, cx).await?;
        if self.stores.store.generation() != before {
            self.dispatch_ctx().queue_base_moved();
            self.history.invalidate_cache();
        }
        Ok(report)
    }

    fn original_atomic_outbound_pending(&self) -> bool {
        self.stores.store.original_document_outbound_pending()
    }

    fn advance_original_atomic_outbound(
        &mut self, delivery: &mut Option<store::os_store::backbone::atomic_transport::AtomicBackboneDelivery>,
        binding: [u8; 32], cx: &mut StepContext<'_>,
    ) -> Result<(), OriginalTurnFailure> {
        semio_plugin_reactor_app::atomic_document::drive_document_outbox(cx, |effect| self.stores.store.advance_bound_document_outbound(binding, delivery, effect))
    }

    async fn detach_backbone(&mut self) -> Result<(), Fault> {
        self.stores.store.detach_backbone().map_err(|error| error.into_fault())?;
        self.history.invalidate_cache();
        Ok(())
    }

    fn render_demand(&self,body_key:&str,maximum_body_bytes:usize)->Result<RetirementDemand,ValueError>{if self.pending.pending_render_failure.is_some()||self.pending.pending_render_failure_place.is_some()||self.pending.pending_render_compound_place.is_some()||self.pending.pending_render_tree.is_some()||self.pending.pending_render_source.as_ref().is_some_and(|source|source.is_closing()){return self.pending.render_failure_demands(maximum_body_bytes);}if A::uses_render_work(body_key){if let Some(work)=self.pending.pending_render_work.as_ref(){return work.query_demand(|work|A::render_work_demand(work,maximum_body_bytes));}}Ok(Default::default())}
    async fn render(&mut self, body_key: &str, snapshot_override_json: Option<&str>, view_state: &ViewModel,cx:&mut StepContext<'_>) -> Result<Option<()>,OriginalTurnFailure> { self.members_ctx().render(body_key, snapshot_override_json, view_state, cx).await }

    fn original_render_tree_source<'a>(&'a mut self,cx:&mut StepContext<'_>)->Result<&'a mut Option<ComponentTree>,OriginalTurnFailure> { self.pending.original_render_tree_source(cx) }
    fn staged_action_matches(&self,action:&str,body:&str,view:&ViewModel)->bool{view.active_window_kind_id.as_deref().is_some_and(|kind|self.tools.registry.staged_action_matches(kind,action,body))}
    fn render_work_request_owned(&mut self,cx:&StepContext<'_>)->bool{self.render_ctx().render_request_owned(cx)}
    fn receive_render_work_request(&mut self,body_key:&str,request:&mut Option<semio_framework::action_staging::StagedFormRequest>,view:&ViewModel,cx:&mut StepContext<'_>)->Result<Option<()>,OriginalTurnFailure>{self.members_ctx().receive_render_request(body_key,request,view,cx)}
    fn close_render_work_request(&mut self,cx:&mut StepContext<'_>)->Result<Option<bool>,OriginalTurnFailure>{let grant=cx.retained_grant();cx.with_original_retirement(|cx|{self.pending.close_render_failure(cx,grant).map_err(OriginalTurnFailure::from)?;Ok(self.pending.render_failure_terminal_is_empty().then_some(true))})}

    async fn window_engagements(&mut self, view_state: &ViewModel) -> HashMap<String, WindowEngagement> { self.render_ctx().window_engagements(view_state).await }

    async fn window_measures(&mut self, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> { self.render_ctx().window_measures(view_state).await }

    async fn tool_measures(&mut self, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> { self.render_ctx().tool_measures(view_state).await }

    async fn app_catalogue_json(&mut self) -> String {
        A::app_catalogue_json().await
    }

    fn pending_effects_waits_for_document(&self) -> bool { self.ingest.document_blocks_pending_effects() }

    fn input_refusal(&self, verb: &str) -> Option<Fault> { self.ingest.document_loading_refusal(&*self.tools, verb, InstanceExtensions::admitted_while_loading(verb)) }

    async fn pending_effects(&mut self, view: Option<&ViewModel>, cx: &mut StepContext<'_>) -> Result<Option<Vec<Effect>>, OriginalTurnFailure> { self.render_ctx().pending_effects(view, cx).await }

    async fn context_menu(&mut self, request: &ContextMenuRequest, view_state: &ViewModel) -> Vec<ContextMenuItemSpec> { self.render_ctx().context_menu(request, view_state).await }

    async fn produce_media(&mut self, port: &str, owner: &mut semio_os_kernel::io::control::NativeSnapshotEncodeOwner<'_,'_>,cx:&mut StepContext<'_>) -> Result<Option<MediaArtifact>,semio_plugin_decl_app::MediaArtifactOperationFailure> { self.members_ctx().produce_media(port, owner, cx).await }

    fn mounted_download_step(&mut self,operation:u64,generation:u64,offset:u64,length:u32,action:u8,cx:&mut StepContext<'_>)->Result<(Option<(u64,Option<Vec<u8>>,bool)>,bool,bool),OriginalTurnFailure>{
        self.media.mounted_download_step(operation,generation,offset,length,action,cx)
    }

    fn original_media_live_document(&self) -> Option<RawLiveDocument<'_>> {
        Some((&self.stores.store.envelope().id, self.stores.store.content_revision()))
    }

    fn natural_source_capability(&self) -> Option<(semio_plugin_decl_media::original_media::natural_source_gate::NaturalSourceDeclaration<'static>, u32)> {
        semio_plugin_instance_natural_publication::natural_source_capability::<A>()
    }

    fn file_action_capability(&self, action: &str, extension: &str, media_type: &str) -> Option<(semio_plugin_decl_media::original_media::natural_source_gate::NaturalSourceDeclaration<'static>, u32)> {
        semio_plugin_instance_natural_publication::file_action_capability::<A>(action, extension, media_type)
    }

    fn retain_file_action(&mut self, action: Option<(String, Vec<u8>)>) { self.media.natural_action = action; }

    fn holds_file_action(&self) -> bool { self.media.natural_action.is_some() }

    fn natural_source_format_closed(&self) -> bool { self.media.natural_source.is_none() }

    async fn advance_natural_source_format(
        &mut self, source: &mut semio_plugin_decl_media::original_media::natural_source::NaturalFileSourceGuest, cx: &mut StepContext<'_>,
    ) -> Result<(), OriginalTurnFailure> {
        semio_plugin_instance_natural_publication::advance_natural_publication(self, source, cx).await
    }

    fn original_media_format_closed(&self) -> bool {
        self.media.original_picker.is_none()
    }

    fn observe_original_media_commit(&mut self, picker: &mut RawMediaPicker, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.observe_picker_commit_ready(picker, cx)
    }

    async fn advance_original_media_format(
        &mut self, picker: &mut RawMediaPicker, _identity: &mut EntityIdentityAuthority<'_>, view: Option<&ViewModel>, cx: &mut StepContext<'_>,
    ) -> Result<(), OriginalTurnFailure> {
        self.advance_picker_publication(picker, view, cx).await
    }

    fn accepts_original_structured_media(&self,port:&str,schema:&str,media_type:&semio_framework::MediaType)->bool{A::accepts_original_structured_media(port,schema,media_type)}
    fn original_natural_file_media_type(&self,port:&str,format_kind:&str)->Option<semio_framework::MediaType>{
        if let Some(media_type) = A::original_archive_media_type(port, format_kind) { return Some(media_type); }
        if port!=semio_framework::NATURAL_FILE_PORT_ID{return None}
        let codec=resolve_ready(A::natural_file_codec())?;
        if codec.format_kind!=format_kind{return None}
        Some(resolve_ready(A::io()).map_or(semio_framework::MediaType{class:semio_framework::MediaClass::Data,form:semio_framework::MediaForm::Value},|io|io.artifact_media_type))
    }
    fn prepares_original_media_archive(&self, port: &str, media: &Media) -> bool {
        semio_plugin_decl_app::prepares_original_archive_media::<A>(port, media)
    }

    fn begin_original_media_archive(
        &mut self, port: &str, media: &Media,
        receiver: &mut Option<Box<dyn semio_plugin_reactor_app::OriginalMediaArchiveProducer>>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.prepares_original_media_archive(port, media) {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "mounted app did not declare this archive input").into());
        }
        let envelope = self.stores.store.envelope();
        let target = semio_plugin_decl_app::OriginalMediaArchiveTarget {
            document_id: &envelope.id, dialect: A::DIALECT, owner: envelope.owner.as_ref(),
            witness: (self.child_composition.document_incarnation, self.stores.store.generation_now()),
        };
        A::begin_original_archive_media(target, media, receiver, cx)
    }

    fn advance_original_media_archive(
        &self, port: &str, media: &Media, producer: &mut dyn semio_plugin_reactor_app::OriginalMediaArchiveProducer,
        archive: &mut Option<protocol::DocumentArchivePack>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.prepares_original_media_archive(port, media) {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "mounted archive input changed before preparation settled").into());
        }
        let envelope = self.stores.store.envelope();
        let target = semio_plugin_decl_app::OriginalMediaArchiveTarget {
            document_id: &envelope.id, dialect: A::DIALECT, owner: envelope.owner.as_ref(),
            witness: (self.child_composition.document_incarnation, self.stores.store.generation_now()),
        };
        producer.advance(target, media, archive, cx)
    }

    async fn prepare_media_import(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> { self.prepare_media_import(cx).await }
    async fn advance_original_media_import(&mut self, port: &str, media: &mut Option<Media>, meta: &ActionMeta, progress: &mut semio_plugin_reactor_app::OriginalMediaImport, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { self.advance_original_media_import(port, media, meta, progress, cx).await }

    async fn consume_media(&mut self,port:&str,artifact:&mut Option<MediaArtifact>,cx:&mut StepContext<'_>)->Result<Option<MediaConsumption>,semio_plugin_decl_app::MediaArtifactOperationFailure>{self.members_ctx().consume_media(port,artifact,cx).await}

    /// 🎞️ Batch-only adapter. Registered interactive outputs are driven through the same
    /// externally addressable submission API; this loop is not used by UI/workflow entry points.
    async fn export_media(&mut self,port:&str,cx:&mut StepContext<'_>)->Result<Option<Media>,OriginalTurnFailure>{match self.members_ctx().export_media(port,cx).await?{Some(Ok(media))=>Ok(Some(media)),Some(Err(refusal))=>self.media.retain_media_submission_refusal(refusal,cx),None=>Ok(None)}}

    async fn submit_media_export(&mut self,port:&str,receiver:&mut Option<ArtifactMediaExportHandle>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> { self.submit_media_export(port, receiver, cx).await }

    async fn submit_media_export_checked(&mut self,port:&str,expected_parent_document_id:&str,expected_base_revision:u64,checkpoint_id:Option<&str>,variant:u32,window_id:Option<&str>,window_config_generation:Option<u64>,receiver:&mut Option<ArtifactMediaExportHandle>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> { self.submit_media_export_checked(port, expected_parent_document_id, expected_base_revision, checkpoint_id, variant, window_id, window_config_generation, receiver, cx).await }

    async fn poll_media_export(&mut self,handle:semio_plugin_decl_media::ArtifactMediaExportHandleLoan<'_>,receiver:&mut Option<ArtifactMediaExportPoll>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> { self.poll_media_export(handle, receiver, cx).await }

    async fn cancel_media_export(&mut self, handle: &ArtifactMediaExportHandle) -> Result<(), MediaError> {
        self.media.cancel_owned_media_export(handle).await
    }

    async fn retain_media_export_result(&mut self,handle:semio_plugin_decl_media::ArtifactMediaExportHandleLoan<'_>,source:&mut Option<ArtifactMediaExportPoll>,status:&mut Option<semio_plugin_decl_media::ArtifactMediaExportPublishedStatus>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> { self.media.retain_media_export_result(&self.stores, handle, source, status, cx).await }

    async fn take_media_export_chunk(&mut self,handle:semio_plugin_decl_media::ArtifactMediaExportHandleLoan<'_>,receiver:&mut Option<Vec<u8>>,terminal:&mut bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> { self.media.take_media_export_chunk(handle, receiver, terminal, cx).await }

    async fn take_segmented_download_chunk(&mut self, operation_id: u64) -> Result<Option<Vec<u8>>, Fault> { self.media.take_segmented_download_chunk(operation_id).await }

    async fn retire_segmented_download(&mut self, operation_id: u64) -> Result<(), Fault> { self.media.retire_segmented_download(operation_id) }

    async fn import_media(&mut self,port:&str,media:&mut Option<Media>,meta:&ActionMeta,cx:&mut StepContext<'_>)->Result<Option<InvocationResult>,OriginalTurnFailure> { self.import_media(port, media, meta, cx).await }

    async fn media_fingerprint(&mut self, port: &str) -> Result<MediaFingerprint, MediaError> { self.media_fingerprint(port).await }
}


#[cfg(test)]
#[path = "🧪️archive-byte-references.rs"]
mod archive_byte_reference_tests;
