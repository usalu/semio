//! 🗃️ Document load of the mounted artifact instance: the pure head hydration and the start of a document archive load. See [`super`].

use super::*;

/// 🪪️ Stamps an omitted dialect with the app's dialect, which child restoration requires.
pub(super) fn loaded_with_app_dialect<A: ArtifactApp>(mut envelope: ArtifactEnvelope<A::Snapshot, A::Mutation>) -> ArtifactEnvelope<A::Snapshot, A::Mutation> {
    if envelope.dialect.is_none() {
        envelope.dialect = Some(A::DIALECT.into());
    }
    envelope
}

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> MembersCtx<'ctx, A, M, X> {
    /// 🫥️ A pure command's head is the HEAD snapshot without history (design §20.8, `📓️api-stepped-document-load.md` §4):
    /// it hydrates in O(snapshot) — no history fold — and marks the document head-only, so history verbs and queries answer
    /// `pure.history-unavailable`. An empty head keeps the live document.
    pub async fn hydrate_pure_head(&mut self,head:&[u8],cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if head.is_empty() {
            return Ok(true);
        }
        if self.pending.pending_document_window_admission.as_ref().is_some_and(|admission|admission.committed){return self.pending.close_document_window_admission(cx, false).map(|step|matches!(step,PluginLifecycleStep::Complete(_))).map_err(Into::into)}
        let next_incarnation=self.child_composition.next_document_incarnation().ok_or_else(||plugin_sdk_fault("document incarnation exhausted"))?;
        if !self.tools.admit_document_window_reset(&mut self.pending, cx)?{return Ok(false)}
        let head = <A::Snapshot as ArtifactPack>::decode_pack(head).map_err(|error| plugin_sdk_fault(format!("the pure head snapshot does not decode: {error:?}")))?;
        let id = self.stores.store.envelope().id.clone();
        let envelope = create_document_envelope::<A::Snapshot, A::Mutation>(A::DOCUMENT_SCHEMA, &id, head, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        let mut window_reset=Some(self.ladder_ref().prepare_document_window_reset()?);
        let actor = self.stores.store.local_actor_id().clone();
        let incarnation=&mut self.child_composition.document_incarnation;
        self.stores.store.reset_with_root_commit(loaded_with_app_dialect::<A>(envelope),||*incarnation=next_incarnation).await.map_err(|error| error.into_fault())?;
        self.pending.commit_document_window_reset(&mut self.stores, &mut self.history, &mut window_reset, self.tools.tool_cancellations.scope_generation(), cx)?;
        assert_eq!(self.stores.store.local_actor_id(), &actor, "pure head retains its opened actor");
        self.history.invalidate_cache();
        self.history.retire_displaced_document_rows();
        self.time_travel.set_history_unavailable(true);
        Ok(false)
    }

    /// 🎟️ Transfers the bounded archive into its operation registry with its exact byte backing.
    pub fn begin_document_archive_load(
        &mut self, operation: u64, archive: &mut protocol::DocumentArchivePack,
        pages: Option<&mut protocol::channel::archive_ingress::DocumentArchiveParentPages>,
        admission: &mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,
        merge: bool, cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.ingest.begin_document_archive_load(operation, archive, pages, admission, merge, None, cx)
    }

}

/// 🗃️ Prints the parent pack and the child members of one generation-fenced document archive export.
pub async fn document_archive<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static>(stores: &InstanceStores<A>, child_composition: &semio_plugin_instance_children::children_components::ChildComposition<M>) -> Result<protocol::DocumentArchivePack, Fault> {
    let parent_generation = stores.store.generation_now();
    let child_generation = child_composition.child_content_generation;
    let parent = store::os_store::text_format::print_document_pack(stores.store.envelope()).await.map_err(|error| error.into_fault())?;
    let members = child_composition.archive_member_entries().await?;
    if stores.store.generation_now() != parent_generation || child_composition.child_content_generation != child_generation {
        return Err(document_load_fault(DOCUMENT_LOAD_CHANGED_CODE, "document archive authority changed during generation-fenced export"));
    }
    Ok(protocol::DocumentArchivePack { parent_pack: parent.pack, parent_spr: parent.spr, members })
}
