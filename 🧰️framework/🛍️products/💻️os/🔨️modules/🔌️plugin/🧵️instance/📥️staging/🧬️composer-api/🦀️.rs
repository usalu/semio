//! 🧬 Public readers and delegated operations on the mounted instance.
use semio_plugin_decl_app::ArtifactApp;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_plugin_document_media::{ArtifactEnvelopeDecodeOperationHandle, ArtifactEnvelopeDecodeOperationPoll};
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use store::{ArtifactStore, MemberFactory, Mutation, ReferenceSpaceMember};
use semio_plugin_operation::original_catalog_constructor::{ArtifactStoreConstructorKind, ArtifactStoreConstructorPhase};
use semio_plugin_decl_views::child_view::ChildContentView;
use semio_plugin_child::{ChildMemberRegistrationError, OwnedDocumentMemberIngress};
use semio_plugin_decl_emission::Emit;
use semio_framework::{Fault, FaultFrom, ViewModel};
use semio_plugin_job::reserved_jobs::FrameworkReservedCommitProgress;
use std::future::Future;
use semio_plugin_instance_extension::InstanceExtension;
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_plugin_operation::ToolCancellationHandle;
use crate::VcsArtifactApp;
use semio_framework_job::{Generation, OperationId, StepContext};
use semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure;
use semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority;
use store::os_store::owned_schema_decode::{ArtifactEnvelopeDecodePage, OwnedSchemaDecodePages};
use semio_plugin_window_transient::window_transient::WindowTransientSnapshot;
use semio_ui_contract::*;

pub use semio_plugin_instance_children::children_query_frame::OwnedChildQueryFrame;

#[path = "📖️root-read.rs"]
mod root_read;
pub use root_read::{MountedMemberReadSlot, OwnedMemberRead, OwnedMemberReadBirth, OwnedRootRead};

pub use semio_plugin_instance_children::children_paged_query::OwnedPagedChildQuery;

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> VcsArtifactApp<A, M> {
    /// 📷️ Copies persisted state for structural inspection.
    pub fn snapshot(&self) -> Result<A::Snapshot, Fault> {
        Ok(self.stores.snapshot_ref().clone())
    }

    /// 📸️ Borrows the current persisted state.
    pub fn snapshot_ref(&self) -> &A::Snapshot {
        self.stores.snapshot_ref()
    }

    /// 🎟️ Projects one caller-retained read from this instance's exact Store using its app's Original producer.
    /// The caller retains and retires the read and separately binds the authenticated parent and committed frontier.
    pub fn child_projection_for_parent_paid<'a>(&'a self, read: &'a store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, parent_id: &str, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<semio_plugin_decl_surface::ChildRestoreProjection<'a>>, semio_framework_value::ValueError> {
        semio_plugin_decl_surface::artifact_app_child_projection_for_parent_paid::<A>(&self.stores.store, read, parent_id, effect, progress)
    }

    /// 🌱️ Creates a preborn owner for a paged typed query.
    pub fn paged_child_query(&self) -> OwnedPagedChildQuery { OwnedPagedChildQuery::empty() }

    /// 🎟️ Admits at most one row page under the same Original caller and actual allocation receipt.
    pub fn admit_paged_child_query_page(&self, owner: &mut OwnedPagedChildQuery, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        semio_plugin_instance_children::children_paged_query::admit_paged_child_query_page(owner, cx)
    }

    /// 🌱️ Creates a preborn owner for one typed query frame.
    pub fn child_query_frame<'a>(&self) -> OwnedChildQueryFrame<'a> { OwnedChildQueryFrame::empty() }

    /// 🎟️ Admits one resident scoped frame under the initiating Original caller.
    pub fn admit_child_query_frame<'a>(&self, cx: &mut StepContext<'_>, owner: &mut OwnedChildQueryFrame<'a>) -> Result<semio_framework_job::OriginalConstructionStatus, semio_framework_job::OriginalTurnFailure> {
        owner.admit(cx)
    }

    /// 📍️ Runs the actor query in its resident frame under the same Original caller.
    pub fn child_row_with_owned_frame_paid<'a>(&self, read: &'a store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, parent_id: &str, index: usize, owner: &mut OwnedChildQueryFrame<'a>, output: &mut semio_plugin_decl_surface::InlineChildRowSlot, cx: &mut StepContext<'_>) -> Result<Option<semio_plugin_decl_surface::ChildRowQueryStep>, semio_framework_job::OriginalTurnFailure> {
        let frame = owner.frame_mut(cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(None) }
        let grant = cx.retained_grant();
        let mut progress = RetainedCloneProgress::default();
        let Some((turn, _)) = cx.with_original_effect(grant, |_, effect| self.child_row_for_parent_paid(read, parent_id, index, frame, output, effect, &mut progress))? else { return Ok(None) };
        cx.consume_retained(progress)?;
        Ok(Some(turn.result?))
    }

    /// 🧵️ Copies one row from this exact retained Store read under the caller's Original effect.
    /// A later host handoff must revalidate the session and committed frontier while retaining its write gate.
    pub fn child_row_for_parent_paid<'a>(&self, read: &'a store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, parent_id: &str, index: usize, frame: &mut semio_plugin_decl_surface::ChildRestoreProjection<'a>, output: &mut semio_plugin_decl_surface::InlineChildRowSlot, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<semio_plugin_decl_surface::ChildRowQueryStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedWorkOutcome, ValueError, ValueRefusalKind};
        use semio_plugin_decl_surface::ChildRowQueryStep;
        let start = effect.performed_work();
        *progress = semio_framework_value::RetainedCloneProgress::default();
        let result = (|| {
            if !output.terminal_is_empty() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query output is occupied")) }
            let root = &*self.stores.store;
            let generation = root.cursor.generation(&root.wire);
            let revision = root.cursor.content_revision(&root.wire);
            let projection_demand = A::child_restore_projection_paid_demand().ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "app did not quote a child projection"))?;
            if parent_id.is_empty() || parent_id.len() > 256 || A::DOCUMENT_SCHEMA.len() > 256 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query parent identity is invalid")) }
            let source_work = (4 * (parent_id.len() + A::DOCUMENT_SCHEMA.len()) + 32) as u64;
            if effect.remaining_work_units()? < source_work { return Ok(ChildRowQueryStep::Pending) }
            if !effect.performed(source_work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "child query source check exceeded work")) }
            let valid = || !root.log.envelope_detached && root.log.envelope.id == parent_id && root.log.envelope.schema == A::DOCUMENT_SCHEMA
                && root.cursor.generation(&root.wire) == generation && root.cursor.content_revision(&root.wire) == revision
                && root.owners.snapshot_read_leases.owns_read(read) && read.commit_authority_matches(generation, revision)
                && read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, root.snapshot_ref()));
            if !valid() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query source is stale or foreign")) }
            let snapshot = read.try_get().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "child query read is absent"))?;
            let before = effect.performed_work();
            let selected = A::child_restore_row_scoped(snapshot, index, frame, effect, progress);
            if selected.work != effect.performed_work().saturating_sub(before) || progress.copied_items > 1 || progress.copied_bytes > projection_demand.copy_bytes || progress.copied_bytes > effect.grant().maximum_copy_bytes || progress.retained_capacity_bytes != 0 || progress.released_bytes != 0 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "scoped child query receipt exceeds its grant")) }
            if !valid() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query source changed during projection")) }
            let Some(row) = selected.result? else { return Ok(ChildRowQueryStep::Pending) };
            let Some((slot, fields)) = row else { return Ok(ChildRowQueryStep::End) };
            let copied = semio_plugin_decl_surface::copy_child_row_fields_paid(slot, fields, projection_demand.copy_bytes, output, effect, progress);
            let step = copied.result?;
            if step == ChildRowQueryStep::Ready {
                if root.log.envelope_detached || root.log.envelope.id != parent_id || root.log.envelope.schema != A::DOCUMENT_SCHEMA
                    || root.cursor.generation(&root.wire) != generation || root.cursor.content_revision(&root.wire) != revision
                    || !root.owners.snapshot_read_leases.owns_read(read) || !read.commit_authority_matches(generation, revision)
                    || !read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, root.snapshot_ref()))
                { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query source changed before handoff")) }
                output.publish_staged()?;
                progress.copied_bytes += 1;
            }
            Ok(step)
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
    }

    /// 📍️ Pins the root on the first paid turn, then queries its admitted pages under the same Original caller.
    pub fn child_row_with_paged_query_paid(&self, read: &store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, parent_id: &str, index: usize, owner: &mut OwnedPagedChildQuery, output: &mut semio_plugin_decl_surface::InlineChildRowSlot, cx: &mut StepContext<'_>) -> Result<Option<semio_plugin_decl_surface::ChildRowQueryStep>, semio_framework_job::OriginalTurnFailure> {
        semio_plugin_instance_children::children_paged_query::child_row_with_paged_query_paid::<A>(&self.stores.store, read, parent_id, index, owner, output, cx)
    }

    /// 🧪️ Reads the store revision observed by rendering and admitted commands.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn test_document_revision(&self) -> [u8; 32] {
        self.stores.test_document_revision()
    }

    /// 🧪️ Parent identity required by pending reads.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn fixture_original_document_identity(&self) -> &str {
        &self.stores.store.envelope().id
    }

    /// 🧪️ Original revision, generation and base required by pending reads.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn fixture_original_render_operation(&self) -> semio_plugin_decl_views::AppRenderOperationContext {
        self.tools.live_render_operation(&self.mounted_policy, &self.stores)
    }

    /// 🔗️ Borrows the current backbone descriptor.
    pub fn backbone_ref(&self) -> Option<&store::os_store::store_schema::ArtifactBackboneRef> {
        self.stores.backbone_ref()
    }

    /// 🕹️ Joins persisted local interaction and ephemeral hover for presence assembly.
    pub async fn interaction_state(&self) -> protocol::InteractionState {
        self.interaction.interaction_state(&self.stores).await
    }

    pub fn take_constructor_receipt(&mut self)->Option<(ArtifactStoreConstructorKind,ArtifactStoreConstructorPhase,RetainedCloneGrant,RetainedCloneProgress)> {
        self.constructor.take_constructor_receipt()
    }

    pub fn store_constructor_is_pending(&self)->bool {
        self.constructor.store_constructor_is_pending()
    }

    pub fn artifact_generation_now(&self) -> Generation {
        self.stores.artifact_generation_now()
    }

    /// 🫧️ Reads the immutable projection of one live window.
    pub fn window_transient_snapshot(&mut self, view_state: &ViewModel) -> Result<Option<WindowTransientSnapshot>, Fault> {
        self.stores.window_transient_snapshot(view_state)
    }

    pub fn window_transient_generation(&mut self, view_state: &ViewModel) -> Result<Option<u64>, Fault> {
        self.stores.window_transient_generation(view_state)
    }

    pub async fn window_config_generation(&mut self, view_state: &ViewModel) -> Result<Option<u64>, Fault> {
        self.stores.window_config_generation(view_state).await
    }

    pub fn tool_cancellation_handle(&self) -> &ToolCancellationHandle {
        self.tools.tool_cancellation_handle()
    }

    /// 📊️ Reads progress of the first reserved commit.
    pub fn framework_reserved_commit_progress(&self) -> Option<FrameworkReservedCommitProgress> {
        self.pending.framework_reserved_commit_progress()
    }

    /// 🎟️ Reserves exact page and byte limits before constructing envelope input.
    pub fn begin_artifact_envelope_ingress(&mut self, maximum_pages: usize, maximum_bytes: usize) -> Result<ArtifactEnvelopeDecodeOperationHandle, Fault> {
        self.ingest.begin_artifact_envelope_ingress(&mut self.stores, maximum_pages, maximum_bytes)
    }

    /// 🔎️ Checks ingress and byte allowance before a page copy.
    pub fn preflight_artifact_envelope_ingress_page(&self, handle: ArtifactEnvelopeDecodeOperationHandle, page_bytes: usize) -> Result<(), Fault> {
        self.ingest.preflight_artifact_envelope_ingress_page(&self.stores, handle, page_bytes)
    }

    /// 📨️ Constructs a page only after its original ingress accepts the extent.
    pub fn construct_and_admit_artifact_envelope_ingress_page<Build>(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle, page_bytes: usize, build: Build) -> Result<(), Fault>
    where
        Build: FnOnce() -> ArtifactEnvelopeDecodePage, {
        self.ingest.construct_and_admit_artifact_envelope_ingress_page(&mut self.stores, handle, page_bytes, build)
    }

    /// 📥️ Donates an exact fixed page or returns it unchanged with its refusal.
    #[expect(clippy::result_large_err, reason = "Refusal returns the original fixed-capacity input so its caller can retry or retire that exact owner without an extra allocation.")]
    pub fn admit_artifact_envelope_ingress_page(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle, page: ArtifactEnvelopeDecodePage) -> Result<(), (Fault, ArtifactEnvelopeDecodePage)> {
        self.ingest.admit_artifact_envelope_ingress_page(&mut self.stores, handle, page)
    }

    /// 🔒️ Seals the original pages; saturation retains them for retry.
    pub fn seal_artifact_envelope_ingress(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle,cx:&mut StepContext<'_>) -> Result<bool, Fault> {
        self.ingest.seal_artifact_envelope_ingress(&mut self.stores, handle, cx)
    }

    /// 🔄️ Preserves decoder output until its initializer accepts the handoff.
    pub fn advance_artifact_envelope_load(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle,cx:&mut StepContext<'_>) -> Result<ArtifactEnvelopeDecodeOperationPoll, PluginLifecycleFailure> {
        self.ingest.advance_artifact_envelope_load(&mut self.stores, &mut self.child_composition, handle, cx)
    }

    pub fn cancel_artifact_envelope_load(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle) -> Result<(), Fault> {
        self.ingest.cancel_artifact_envelope_load(handle)
    }

    /// 📦️ Returns the original pages unchanged if admission fails.
    pub fn submit_artifact_envelope_decode(
        &mut self,
        operation: OperationId,
        generation: Generation,
        pages: OwnedSchemaDecodePages,
        cx:&mut StepContext<'_>,
    ) -> Result<ArtifactEnvelopeDecodeOperationHandle, OwnedSchemaDecodePages> {
        self.ingest.submit_artifact_envelope_decode(operation, generation, pages, cx)
    }

    pub fn poll_artifact_envelope_decode(&self, handle: ArtifactEnvelopeDecodeOperationHandle) -> ArtifactEnvelopeDecodeOperationPoll {
        self.ingest.poll_artifact_envelope_decode(handle)
    }

    /// 🧹️ Tests worker terminal emptiness for the live handle.
    pub fn artifact_envelope_decode_worker_owners_are_terminal(&self, handle: ArtifactEnvelopeDecodeOperationHandle) -> bool {
        self.ingest.artifact_envelope_decode_worker_owners_are_terminal(handle)
    }

    /// 📤️ Publishes a generation-checked record with retry on backpressure.
    pub fn try_publish_artifact_envelope_decode(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle, target: &mut dyn store::os_store::owned_schema_decode::ArtifactEnvelopeCompletedRecordTarget<A::Snapshot, A::Mutation>) -> Result<bool, Fault> {
        self.ingest.try_publish_artifact_envelope_decode(&mut self.stores, handle, target)
    }

    pub fn cancel_artifact_envelope_decode(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle) -> Result<(), Fault> {
        self.ingest.cancel_artifact_envelope_decode(handle)
    }

    /// 🏗️ Transfers the decoded envelope; refusal retains its original completed slot.
    pub fn try_begin_artifact_store_replacement(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle,cx:&mut StepContext<'_>) -> Result<bool, PluginLifecycleFailure> {
        self.ingest.try_begin_artifact_store_replacement(&mut self.stores, &mut self.child_composition, handle, cx)
    }

    /// 🌳️ Reserves members after closing the parent initializer.
    pub fn try_begin_owned_document_members(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle, expected: usize, expires_at_us: u64) -> Result<bool, Fault> {
        self.ingest.try_begin_owned_document_members(handle, expected, expires_at_us)
    }

    /// 🧳️ Donates a member request into its admitted ordinal.
    #[expect(clippy::result_large_err, reason = "Rejected admission returns the exact retained member request and identity owner unchanged.")]
    pub fn admit_owned_document_member(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle, ingress: OwnedDocumentMemberIngress) -> Result<(), (Fault, OwnedDocumentMemberIngress)> {
        self.ingest.admit_owned_document_member(handle, ingress)
    }

    /// 🔏️ Freezes the admitted ordinals before opening members.
    pub fn seal_owned_document_members(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle) -> Result<(), Fault> {
        self.ingest.seal_owned_document_members(handle)
    }

    pub fn poll_artifact_store_replacement(&self, handle: ArtifactEnvelopeDecodeOperationHandle) -> ArtifactEnvelopeDecodeOperationPoll {
        self.ingest.poll_artifact_store_replacement(handle)
    }

    /// 🧭️ Reads the exact replacement refusal before acknowledgment retires its evidence.
    pub fn artifact_store_replacement_refusal(&self, handle: ArtifactEnvelopeDecodeOperationHandle) -> Option<Fault> {
        self.ingest.artifact_store_replacement_refusal(handle)
    }

    pub fn acknowledge_artifact_store_replacement(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle) -> Result<bool, Fault> {
        self.ingest.acknowledge_artifact_store_replacement(handle)
    }

    pub fn cancel_artifact_store_replacement(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle) -> Result<(), Fault> {
        self.ingest.cancel_artifact_store_replacement(handle)
    }

    /// 🎰️ Counts live typed-operation and segmented-output slots.
    pub fn live_typed_operation_slots(&self) -> usize {
        self.media.live_typed_operation_slots(&self.pending, &self.tools)
    }

    /// 🕸️ Publishes the snapshot's child references into the ownership graph.
    pub async fn sync_composition_graph(&mut self) -> Result<(), Fault>
    where
        A::Snapshot: store::ArtifactRefs, {
        self.child_composition.sync_composition_graph(&mut self.stores).await
    }

    /// 🌱️ Restores a member with its graph, map and snapshot.
    pub async fn open_child(&mut self, slot: impl Into<String>, child_id: impl Into<String>, dialect: ArtifactDialect, envelope_pack: &[u8], identity: &mut EntityIdentityAuthority<'_>) -> Result<(), Fault> {
        self.child_composition.open_child(&mut self.stores, slot, child_id, dialect, envelope_pack, identity).await
    }

    /// 🔍️ Borrows an adopted or created child by slot and identity.
    pub async fn child_store(&self, slot: &str, child_id: &str) -> Option<&M> {
        self.child_composition.child_store(slot, child_id).await
    }

    /// 🪴️ Registers member ownership before group dispatch.
    pub async fn register_child(&mut self, slot: impl Into<String>, child_id: impl Into<String>, dialect: ArtifactDialect, mut member: M, identity: &mut EntityIdentityAuthority<'_>) -> Result<(), ChildMemberRegistrationError<M>> {
        self.child_composition.register_child(&mut self.stores, slot, child_id, dialect, member, identity).await
    }
}

//#region 🔖️Driver
impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> VcsArtifactApp<A, M> {
    /// 🎛️ Reads app and window config generations for publication laws.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn config_generations(&self, window_kind_id: &str, window_id: &str) -> (u64, Option<u64>) {
        self.stores.config_generations(window_kind_id, window_id)
    }

    /// 🧾️ Reads edit transaction references in log order for history laws.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn edit_transactions(&self) -> Vec<Option<protocol::TransactionRef>> {
        self.stores.edit_transactions()
    }
}
//#endregion 🔖️Driver

impl<A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+'static> VcsArtifactApp<A,M>{
 #[cfg(any(test,feature="artifact-app-testing"))]
 pub fn test_parent_store_mut(&mut self)->&mut store::ArtifactStore<A::Snapshot,A::Mutation> {
        self.stores.test_parent_store_mut()
    }

 #[cfg(any(test,feature="artifact-app-testing"))]
 pub fn test_child_content_view(&self)->ChildContentView {
        self.child_composition.test_child_content_view()
    }

 #[cfg(any(test,feature="artifact-app-testing"))]
 pub fn test_child_member_mut(&mut self,key:&(String,String))->Option<&mut M> {
        self.child_composition.test_child_member_mut(key)
    }

 #[cfg(any(test,feature="artifact-app-testing"))]
 pub async fn test_publish_child_content(&mut self,slot:&str,child_id:&str)->Result<(),Fault> {
        self.child_composition.test_publish_child_content(slot, child_id).await
    }
}

