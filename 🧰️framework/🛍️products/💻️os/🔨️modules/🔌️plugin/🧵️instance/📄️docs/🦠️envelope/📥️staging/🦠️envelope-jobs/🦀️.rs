//! 🦠️ The envelope job component of `instance-docs`: envelope ingress and decode, store replacement and document archive loads.
use crate::{projection_mount::ProjectionMount, projection_owner::ProjectionState};
use semio_plugin_document_media::{ArtifactEnvelopeDecodeRefusal, ActiveArtifactEnvelopeDecode, ActiveArtifactEnvelopeIngress, ActiveArtifactStoreReplacement, ActiveDocumentArchiveLoad};
use semio_plugin_document_media::media_export::ActiveMediaExport;
#[cfg(any(test, feature = "artifact-app-testing"))]
use std::sync::Arc;
use semio_plugin_decl_app::{ArtifactApp, document_load_fault, DOCUMENT_LOAD_BUSY_CODE, DOCUMENT_LOAD_HISTORY_INVALID_CODE};
use semio_plugin_document_media::document_archive_history_decoder;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_framework_value::RetainedCloneProgress;
use semio_plugin_decl_media::ArtifactDownloadOutput;
use semio_plugin_ownership::bounded_ownership::{ArtifactFixedRegistry, DOCUMENT_ARCHIVE_LOAD_SLOTS};
use semio_plugin_store_lifecycle::store_lifecycle::{ArtifactOwnedDisposer, ArtifactSnapshotCloseRetention};
use pack::snapshot::ArtifactPack;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_plugin_decl_emission::Emit;
use semio_framework::FaultFrom;
use semio_plugin_job::reserved_jobs::FrameworkReservedCommitPermit;
use std::future::Future;
use std::mem::ManuallyDrop;
use store::{MemberFactory, Mutation, SpaceMember};
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_child::SnapshotReadReturnPump;
use semio_ui_contract::*;

/// 🦠️ Envelope jobs: envelope ingress and decode, store replacement and document archive loads.
#[derive(Debug,PartialEq,Eq)]
pub struct StrictArchiveWitness { pub(crate) operation:u64, pub(crate) epoch:u64, pub(crate) incarnation:u64, pub(crate) generation:u64, pub(crate) revision:[u8;32], pub(crate) children:u64 }

impl StrictArchiveWitness {
 /// 🪪️ Distinguishes successive archive admissions within this instance; validity still requires the live getter.
 pub fn issuance_epoch(&self)->u64{self.epoch}
 pub(crate) fn matches(&self,epoch:u64,incarnation:u64,generation:u64,revision:[u8;32],children:u64,scope:bool)->bool{scope&&self.epoch==epoch&&self.incarnation==incarnation&&self.generation==generation&&self.revision==revision&&self.children==children}
 pub(crate) fn may_issue(inspect:bool,ready:bool,epoch:u64,current_epoch:u64,frontier:(u64,[u8;32]),current:(u64,[u8;32]))->bool{inspect&&ready&&epoch==current_epoch&&frontier==current}
}
#[cfg(test)]
mod strict_witness_tests{
 use super::*;
 #[test]fn neutral_lifecycle(){let cases:semio_framework_value::serde_json::Value=semio_framework_value::serde_json::from_str(include_str!("strict-witness.json")).unwrap();let w=StrictArchiveWitness{operation:1,epoch:2,incarnation:3,generation:4,revision:[5;32],children:6};for c in cases.as_array().unwrap(){let b=|name:&str|c[name].as_bool().unwrap();let issue=StrictArchiveWitness::may_issue(b("inspect"),b("ready"),w.epoch,if b("same_epoch"){2}else{7},(4,[5;32]),(4,[5;32]));let live=w.matches(if b("same_epoch"){2}else{7},if b("same_incarnation"){3}else{7},if b("same_generation"){4}else{7},if b("same_revision"){[5;32]}else{[7;32]},if b("same_children"){6}else{7},b("same_scope"));assert_eq!(issue&&live,b("valid"),"{}",c["id"]);}}
}

pub struct EnvelopeJobs<A: ArtifactApp, M: SpaceMember + MemberFactory> {
    pub(crate) inspection_epoch:u64,
    pub(crate) strict_archive_witness:Option<StrictArchiveWitness>,
    pub(crate) replay_ingress:Option<crate::replay_ingress::ReplayIngress>,
    pub(crate) replay_ingress_generation:u64,
    pub(crate) replay_probe:Option<store::OwnedParentReplayProbe<A::Snapshot,A::Mutation>>,
    pub envelope_ingress: ArtifactFixedRegistry<ActiveArtifactEnvelopeIngress>,
    pub envelope_decode_jobs: ArtifactFixedRegistry<ActiveArtifactEnvelopeDecode<A::Snapshot, A::Mutation>>,
    /// 🧭️ The causes of the latest retired faulted decodes, keyed by exact operation and generation: the decode owner leaves its registry once terminal-empty, and its refusal must outlive it until the load's consumer reads it.
    pub envelope_decode_refusals: [Option<(u64, u64, ArtifactEnvelopeDecodeRefusal)>; 4],
    pub store_replacement_jobs: ArtifactFixedRegistry<ActiveArtifactStoreReplacement<A::Snapshot, A::Mutation, M>>,
    pub local_member_genesis: Option<store::os_store::member_open::LocalMemberGenesisLauncher<A::Snapshot, M::Open>>,
    /// 📥️ This instance's open file-import runs: every chunked pick is reassembled here, so an app's import
    /// action only ever decodes a whole file (`semio_framework::kernel::ImportStaging`).
    pub import_staging: semio_framework::kernel::ImportStaging,
    pub document_archive_loads: ArtifactFixedRegistry<ActiveDocumentArchiveLoad<A::Snapshot, A::Mutation>>,
    pub envelope_field_decoders: store::os_store::owned_schema_decode::ArtifactEnvelopeRegistryOwner<store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecoderRegistry<A::Snapshot, A::Mutation>>,
    pub envelope_field_decoder_retirements: ArtifactFixedRegistry<store::os_store::owned_schema_decode::ArtifactEnvelopeReturnedFieldDecoder<A::Snapshot, A::Mutation>>,
    pub envelope_completed_records: store::os_store::owned_schema_decode::ArtifactEnvelopeRegistryOwner<store::os_store::owned_schema_decode::ArtifactEnvelopeCompletedRecordRegistry<A::Snapshot, A::Mutation>>,
    pub envelope_completed_record_retirements: ArtifactFixedRegistry<Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeCompletedRecord<A::Snapshot, A::Mutation>>>,
    pub document_snapshot_read_returns: SnapshotReadReturnPump,
    /// 📸️ The poll's one read per frontier.
    pub poll_snapshot_read: Option<store::os_store::snapshot_read::FrontierRead<A::Snapshot>>,
    pub(crate) projection: ProjectionState<A::Snapshot>,
    pub projection_mount_owner: Option<Box<ProjectionMount>>,
}

impl<A: ArtifactApp, M: SpaceMember + MemberFactory + 'static> EnvelopeJobs<A, M> {
    pub fn archive_witness_invalidation_copy_bytes(&self)->usize{std::mem::size_of::<u64>()+std::mem::size_of::<Option<StrictArchiveWitness>>()}
    /// 🛑️ Invalidates any inspection loan when a different original archive is admitted.
    pub fn invalidate_strict_archive_witness(&mut self)->Result<(),semio_framework_value::ValueError>{self.inspection_epoch=self.inspection_epoch.checked_add(1).ok_or_else(||semio_framework_value::ValueError::invariant("archive inspection epoch exhausted"))?;self.strict_archive_witness=None;Ok(())}
    /// 🎟️ Transfers the bounded archive into its operation registry with its exact byte backing.
    pub fn begin_document_archive_load(
        &mut self, operation: u64, archive: &mut protocol::DocumentArchivePack,
        mut pages: Option<&mut protocol::channel::archive_ingress::DocumentArchiveParentPages>,
        admission: &mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,
        intent: semio_plugin_document_media::ArchiveLoadIntent, picker_authority: Option<(semio_framework_job::OperationId,u64,[u8;32],semio_framework_job::OriginalSourceBinding,(u64,u64))>, cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let merge = intent == semio_plugin_document_media::ArchiveLoadIntent::Merge;
        if let Some((mount,id,_,source,_))=picker_authority { if intent != semio_plugin_document_media::ArchiveLoadIntent::Restore||pages.is_some()||mount.0!=operation||id!=operation||!source.matches(cx){return Err(plugin_sdk_fault("archive picker authority changed at admission").into())} }
        let completed = admission.completed();
        if !completed && !self.document_archive_loads.can_insert(operation) {
            return Err(document_load_fault(DOCUMENT_LOAD_BUSY_CODE, "document archive operation identity is already live or its fixed slot is occupied").into());
        }
        let ready = match pages.as_deref_mut() {
            Some(parent) => {
                if merge {
                    return Err(plugin_sdk_fault("paged archive admission requires a load operation").into());
                }
                admission.validate_paged_step(operation, parent, archive, cx)?
            }
            None => admission.validate_step(operation, archive, cx)?,
        };
        if completed {
            return if self.document_archive_loads.get(operation).is_some_and(|entry| entry.intent == intent && entry.picker_authority == picker_authority.map(|(mount,id,revision,source,_)|(mount,id,revision,source)) && entry.mounted_archive == picker_authority) {
                Ok(true)
            } else {
                Err(plugin_sdk_fault("completed archive admission lost its actual registry recipient").into())
            };
        }
        if !ready { return Ok(false); }
        let next_epoch=self.inspection_epoch.checked_add(1).ok_or_else(||plugin_sdk_fault("archive inspection epoch exhausted"))?;
        let capacity=std::mem::size_of::<protocol::DocumentArchivePack>();let bytes=std::mem::size_of::<ActiveDocumentArchiveLoad<A::Snapshot,A::Mutation>>()+std::mem::size_of::<u64>()+std::mem::size_of::<Option<StrictArchiveWitness>>()+capacity+std::mem::size_of::<u64>()+if pages.is_some(){std::mem::size_of::<protocol::channel::archive_ingress::DocumentArchiveParentPages>()}else{0};
        let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items<2||grant.maximum_copy_bytes<bytes+std::mem::size_of_val(admission)||grant.maximum_capacity_bytes<capacity||grant.maximum_release_bytes<capacity||grant.maximum_depth<2||cx.fuel_remaining()<2{return Ok(false)}
        if let Some(parent) = pages {
            return admission.transfer_command_step(operation, parent, archive,
                |spr_len| document_archive_history_decoder(spr_len)
                    .map_err(|error| document_load_fault(DOCUMENT_LOAD_HISTORY_INVALID_CODE,error.to_string()).into()),
                cx, |cx| {
                    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:capacity,..Default::default()})?;cx.consume_fuel(1);Ok(())
                }, |mut active: ActiveDocumentArchiveLoad<A::Snapshot,A::Mutation>| {
                    active.intent = intent;active.inspection_epoch=next_epoch;self.inspection_epoch=next_epoch;self.strict_archive_witness=None;
                    self.document_archive_loads.insert_admitted(operation,active);
                });
        }
        admission.transfer_step(cx,|cx|{
            let history = document_archive_history_decoder(archive.parent_spr.len())
                .map_err(|error| document_load_fault(DOCUMENT_LOAD_HISTORY_INVALID_CODE,error.to_string()))?;
            let mut active = ActiveDocumentArchiveLoad::new(operation,std::mem::take(archive),history);
            active.intent = intent;active.inspection_epoch=next_epoch;self.inspection_epoch=next_epoch;self.strict_archive_witness=None;
            active.picker_authority = picker_authority.map(|(mount,id,revision,source,_)|(mount,id,revision,source));
            active.mounted_archive = picker_authority;
            self.document_archive_loads.insert_admitted(operation,active);
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:capacity,..Default::default()})?;cx.consume_fuel(1);Ok(())
        })
    }
    /// 🧭️ Keeps the cause of one retired faulted decode in the slot its operation id selects.
    pub fn note_envelope_decode_refusal(&mut self, operation: u64, generation: u64, refusal: ArtifactEnvelopeDecodeRefusal) {
        self.envelope_decode_refusals[(operation % 4) as usize] = Some((operation, generation, refusal));
    }

    /// 🧭️ The kept cause of the exact retired decode, if it faulted.
    pub fn envelope_decode_refusal(&self, operation: u64, generation: u64) -> Option<ArtifactEnvelopeDecodeRefusal> {
        self.envelope_decode_refusals[(operation % 4) as usize].filter(|(op, generation_kept, _)| *op == operation && *generation_kept == generation).map(|(_, _, refusal)| refusal)
    }

    /// 📏️ Quotes the component frame and fixed registries while preserving the separately admitted decoder issuers.
    pub fn birth_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{semio_plugin_ownership::bounded_ownership::original_component_birth::<Self>(&[semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.envelope_ingress,64)?,semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.envelope_decode_jobs,64)?,semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.store_replacement_jobs,64)?,semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.envelope_field_decoder_retirements,64)?,semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.envelope_completed_record_retirements,64)?,semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.document_archive_loads,DOCUMENT_ARCHIVE_LOAD_SLOTS)?])}

    /// 🪸️ Builds the component from the parts the composer constructs first; every other field starts at its construction value.
    pub fn new() -> Self {Self::from_original(store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecoderRegistry::new(),store::os_store::owned_schema_decode::ArtifactEnvelopeCompletedRecordRegistry::new())}

    /// 🧷️ Retains the actual admitted decoder and completion issuers during native component construction.
    pub fn from_original(field_decoders:std::sync::Arc<store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecoderRegistry<A::Snapshot,A::Mutation>>,completed_records:std::sync::Arc<store::os_store::owned_schema_decode::ArtifactEnvelopeCompletedRecordRegistry<A::Snapshot,A::Mutation>>)->Self{Self::from_original_with_backing(field_decoders,completed_records,true)}
    /// 🪹️ Cleanup keeps the original decode issuers without unused ingress backing.
    pub fn from_original_with_backing(field_decoders:std::sync::Arc<store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecoderRegistry<A::Snapshot,A::Mutation>>,completed_records:std::sync::Arc<store::os_store::owned_schema_decode::ArtifactEnvelopeCompletedRecordRegistry<A::Snapshot,A::Mutation>>,backing:bool)->Self{
        Self {
            inspection_epoch:0,strict_archive_witness:None,replay_ingress:None,replay_ingress_generation:0,replay_probe:None,
            envelope_ingress: if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)},
            envelope_decode_jobs: if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)},
            envelope_decode_refusals: [None; 4],
            store_replacement_jobs: if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)},
            local_member_genesis: None,
            import_staging: semio_framework::kernel::ImportStaging::default(),
            document_archive_loads: if backing{ArtifactFixedRegistry::with_slots(DOCUMENT_ARCHIVE_LOAD_SLOTS)}else{ArtifactFixedRegistry::unallocated(DOCUMENT_ARCHIVE_LOAD_SLOTS)},
            envelope_field_decoders: store::os_store::owned_schema_decode::ArtifactEnvelopeRegistryOwner::from_original(field_decoders),
            envelope_field_decoder_retirements: if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)},
            envelope_completed_records: store::os_store::owned_schema_decode::ArtifactEnvelopeRegistryOwner::from_original(completed_records),
            envelope_completed_record_retirements: if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)},
            document_snapshot_read_returns: SnapshotReadReturnPump::new(),
            poll_snapshot_read: None,
            projection: ProjectionState::new(),
            projection_mount_owner: None,
        }
    }

    pub fn acknowledge_document_archive_load(&mut self, operation: u64) -> Result<(), semio_framework::Fault> {
        let active = self.document_archive_loads.get(operation).ok_or_else(|| semio_plugin_decl_app::document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_OPERATION_UNKNOWN_CODE, "unknown recursive document archive operation"))?;
        if active.stranded && !active.terminal() {
            return Ok(());
        }
        if !active.terminal() {
            return Err(semio_plugin_decl_app::document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_FAILED_CODE, "recursive document archive operation cannot be acknowledged before terminal status"));
        }
        if !active.inputs_are_empty() {
            return Err(semio_plugin_decl_app::document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_FAILED_CODE, "terminal recursive document archive operation still owns retained input"));
        }
        let mut active = self.document_archive_loads.remove(operation).ok_or_else(|| semio_plugin_decl_app::document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_OPERATION_UNKNOWN_CODE, "terminal recursive document archive authority changed before acknowledgement"))?;
        drop(std::mem::take(&mut active.fault));
        drop(active);
        Ok(())
    }

    /// 📊️ The status of one load, counting the records its awaited store replacement decoded so far: the replacement's own steps are what run through the long phase after the fold, and the load itself only observes them between its turns.
    pub fn document_archive_status(&self, operation: u64) -> Option<protocol::DocumentArchiveLoadStatus> {
        let load = self.document_archive_loads.get(operation)?;
        let live = load.replacement.and_then(|handle| self.store_replacement_jobs.get(handle.operation.0).filter(|job| job.operation == handle.operation && job.generation == handle.generation)).map_or(0, |job| job.decoded);
        Some(load.status_with_decoded(live))
    }

    /// 🛑️ Cancels one running whole-document load together with the store replacement it awaits, in this one step, so no
    /// maintenance unit can commit the candidate between the request and the load's own next turn. `false` when the load is
    /// not running or its replacement already committed: the document is then the new one and the load ends ready.
    pub fn request_document_archive_cancel(&mut self, operation: u64) -> bool {
        let Some(active) = self.document_archive_loads.get_mut(operation) else { return false };
        if !matches!(active.state, semio_plugin_document_media::ActiveDocumentArchiveLoadState::Pending | semio_plugin_document_media::ActiveDocumentArchiveLoadState::Running) {
            return false;
        }
        if let Some(handle) = active.replacement {
            let replacement = self.store_replacement_jobs.get(handle.operation.0).filter(|job| job.operation == handle.operation && job.generation == handle.generation);
            if replacement.is_some_and(|job| job.committed) {
                return false;
            }
            if let Some(job) = replacement {
                job.request_cancel();
            }
        }
        active.request_terminal(semio_plugin_document_media::ActiveDocumentArchiveLoadState::Cancelled);
        true
    }

    pub fn cancel_document_archive_load(&mut self, operation: u64) -> Result<(), semio_framework::Fault> {
        let state = self.document_archive_loads.get(operation).ok_or_else(|| semio_plugin_decl_app::document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_OPERATION_UNKNOWN_CODE, "unknown recursive document archive operation"))?.state;
        match state {
            semio_plugin_document_media::ActiveDocumentArchiveLoadState::Pending | semio_plugin_document_media::ActiveDocumentArchiveLoadState::Running => {
                if self.request_document_archive_cancel(operation) { Ok(()) } else { Err(semio_plugin_decl_app::document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_FAILED_CODE, "recursive document archive replacement already committed and cannot be cancelled")) }
            }
            semio_plugin_document_media::ActiveDocumentArchiveLoadState::Cancelled => Ok(()),
            semio_plugin_document_media::ActiveDocumentArchiveLoadState::Ready | semio_plugin_document_media::ActiveDocumentArchiveLoadState::Fault => Err(semio_plugin_decl_app::document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_OPERATION_UNKNOWN_CODE, "terminal recursive document archive operation cannot be cancelled")),
        }
    }
}
