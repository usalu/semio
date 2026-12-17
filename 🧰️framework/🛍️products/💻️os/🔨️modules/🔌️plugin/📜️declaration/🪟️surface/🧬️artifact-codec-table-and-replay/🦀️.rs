//! 🧬️ Artifact codec table and replay: the server minted document id check, the genesis pair, the pair snapshot, op application, envelope replay and the version one codec table. See [`super`].

use super::*;

fn project_child_read<'a, T>(read: &'a store::os_store::snapshot_read::SnapshotRead<T>, issuer_matches: bool, current: &'a T, generation: u64, revision: [u8; 32], project: impl FnOnce(&'a T) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'a>, Fault>) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'a>, Fault> {
    if !issuer_matches || !read.commit_authority_matches(generation, revision) { return Err(plugin_sdk_fault("snapshot read issuer or authority is stale")) }
    let snapshot = read.try_get().ok_or_else(|| plugin_sdk_fault("snapshot read alias is absent"))?;
    if !std::ptr::eq(snapshot, current) { return Err(plugin_sdk_fault("snapshot read differs from the current Store root")) }
    let projection = project(snapshot)?;
    if !read.commit_authority_matches(generation, revision) { return Err(plugin_sdk_fault("snapshot read authority changed during projection")) }
    Ok(projection)
}

/// 🌳️ Projects the actual typed Store lease against its current root, generation and revision.
/// The caller retains the read, revalidates before publication, and returns it to its original Store retirement pump.
pub fn artifact_app_child_projection<'a, A: ArtifactApp>(store: &'a ArtifactStore<A::Snapshot, A::Mutation>, read: &'a store::os_store::snapshot_read::SnapshotRead<A::Snapshot>) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'a>, Fault> {
    let generation = store.cursor.generation(&store.wire);
    let revision = store.cursor.content_revision(&store.wire);
    project_child_read(read, store.owners.snapshot_read_leases.owns_read(read), store.snapshot_ref(), generation, revision, A::child_restore_projection)
}


/// 🧭️ Lends a typed child projection only from the named live parent and its original read issuer.
/// The caller must separately authenticate the parent and revalidate the committed DB frontier under its write gate.
pub fn artifact_app_child_projection_for_parent<'a, A: ArtifactApp>(store: &'a ArtifactStore<A::Snapshot, A::Mutation>, read: &'a store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, parent_id: &str) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'a>, Fault> {
    if parent_id.is_empty() || parent_id.len() > 256 || store.log.envelope_detached || store.log.envelope.id != parent_id || store.log.envelope.schema != A::DOCUMENT_SCHEMA {
        return Err(plugin_sdk_fault("child projection parent identity or schema mismatch"));
    }
    let generation = store.cursor.generation(&store.wire);
    let revision = store.cursor.content_revision(&store.wire);
    let projection = artifact_app_child_projection::<A>(store, read)?;
    if store.log.envelope_detached || store.log.envelope.id != parent_id || store.log.envelope.schema != A::DOCUMENT_SCHEMA
        || store.cursor.generation(&store.wire) != generation || store.cursor.content_revision(&store.wire) != revision
        || !store.owners.snapshot_read_leases.owns_read(read) || !read.commit_authority_matches(generation, revision)
        || !read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, store.snapshot_ref()))
    {
        return Err(plugin_sdk_fault("child projection parent source changed during read"));
    }
    Ok(projection)
}

/// 🎟️ Projects the exact named Store read through the app's explicitly funded producer.
/// The caller still binds the authenticated parent and committed DB frontier under its write gate.
pub fn artifact_app_child_projection_for_parent_paid<'a, A: ArtifactApp>(store: &'a ArtifactStore<A::Snapshot, A::Mutation>, read: &'a store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, parent_id: &str, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<semio_framework_composition_admission::ChildRestoreProjection<'a>>, semio_framework_value::ValueError> {
    use semio_framework_value::{RetainedWorkOutcome, ValueError, ValueRefusalKind};
    let start = effect.performed_work();
    *progress = semio_framework_value::RetainedCloneProgress::default();
    let result = (|| {
        if parent_id.is_empty() || parent_id.len() > 256 || A::DOCUMENT_SCHEMA.len() > 256 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child projection parent identity is invalid")) }
        let identity_work = (2 * (parent_id.len() + A::DOCUMENT_SCHEMA.len()) + 16) as u64;
        if effect.remaining_work_units()? < identity_work { return Ok(None) }
        if !effect.performed(identity_work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "child projection source check exceeded work")) }
        let generation = store.cursor.generation(&store.wire);
        let revision = store.cursor.content_revision(&store.wire);
        let valid = || !store.log.envelope_detached && store.log.envelope.id == parent_id && store.log.envelope.schema == A::DOCUMENT_SCHEMA
            && store.cursor.generation(&store.wire) == generation && store.cursor.content_revision(&store.wire) == revision
            && store.owners.snapshot_read_leases.owns_read(read) && read.commit_authority_matches(generation, revision)
            && read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, store.snapshot_ref()));
        if !valid() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child projection parent source is stale or foreign")) }
        let snapshot = read.try_get().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "child projection source is absent"))?;
        let before = effect.performed_work();
        let produced = A::child_restore_projection_paid(snapshot, effect, progress);
        let quote = A::child_restore_projection_paid_demand().map_or(0, |demand| demand.copy_bytes);
        if progress.copied_items > 1 || progress.copied_bytes > quote || progress.copied_bytes > effect.grant().maximum_copy_bytes || progress.retained_capacity_bytes != 0 || progress.released_bytes != 0 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child projection copy receipt exceeds its declared grant")) }
        if produced.work != effect.performed_work().saturating_sub(before) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child projection producer changed its work receipt")) }
        let projection = produced.result?;
        if !valid() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child projection parent source changed during production")) }
        Ok(projection)
    })();
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
}

/// 🔐️ Revalidates one inline row against its captured Store generation and revision before handoff.
/// The caller binds those values at copy time, keeps its commit fence and revalidates the committed frontier.
pub fn artifact_app_child_row_matches<A: ArtifactApp>(store: &ArtifactStore<A::Snapshot, A::Mutation>, read: &store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, generation: u64, revision: [u8; 32], index: usize, row: &crate::InlineChildRow) -> Result<bool, Fault> {
    if store.cursor.generation(&store.wire) != generation || store.cursor.content_revision(&store.wire) != revision {
        return Err(plugin_sdk_fault("child row Store generation or revision is stale"));
    }
    let projection = artifact_app_child_projection::<A>(store, read)?;
    let matches = row.matches_projection(&projection, index);
    if store.cursor.generation(&store.wire) != generation || store.cursor.content_revision(&store.wire) != revision
        || !store.owners.snapshot_read_leases.owns_read(read) || !read.commit_authority_matches(generation, revision)
        || !read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, store.snapshot_ref()))
    {
        return Err(plugin_sdk_fault("snapshot read authority changed during child row comparison"));
    }
    Ok(matches)
}

/// 🔐️ Revalidates one copied row against the named parent, exact issuer and captured Store revision.
/// The caller still holds its authenticated parent write gate and rechecks the committed DB frontier.
pub fn artifact_app_child_row_matches_for_parent<A: ArtifactApp>(store: &ArtifactStore<A::Snapshot, A::Mutation>, read: &store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, parent_id: &str, generation: u64, revision: [u8; 32], index: usize, row: &crate::InlineChildRow) -> Result<bool, Fault> {
    if parent_id.is_empty() || parent_id.len() > 256 || store.log.envelope_detached || store.log.envelope.id != parent_id || store.log.envelope.schema != A::DOCUMENT_SCHEMA {
        return Err(plugin_sdk_fault("child row parent identity or schema mismatch"));
    }
    let matches = artifact_app_child_row_matches::<A>(store, read, generation, revision, index, row)?;
    if store.log.envelope_detached || store.log.envelope.id != parent_id || store.log.envelope.schema != A::DOCUMENT_SCHEMA {
        return Err(plugin_sdk_fault("child row parent source changed during comparison"));
    }
    Ok(matches)
}

/// 🪪️ Accepts only one server-minted nonzero lowercase artifact identity.
fn is_server_minted_artifact_document_id_v1(document_id: &str) -> bool {
    let Some(suffix) = document_id.strip_prefix("artifact-") else { return false };
    suffix.len() == 32 && suffix.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) && suffix.bytes().any(|byte| byte != b'0')
}

/// 🪡️ Builds one app-owned initial pair at a server-minted identity while preserving an exact
/// empty history and cursor. This is the single producer behind `world actor`'s `codec.genesis`
/// export, so every plugin gets creation authority from the one implementation rather than from
/// a per-package native factory the host has to link (ticket 26/09/18 slice TC3b).
pub async fn artifact_app_genesis_pair<A: ArtifactApp>(document_id: &str) -> Result<store::os_store::serialization::ArtifactPackFiles, store::VcsError> {
    let dialect: ArtifactDialect = A::DIALECT.into();
    if !is_server_minted_artifact_document_id_v1(document_id) {
        return Err(store::VcsError::ValidationFailed("artifact genesis identity is not a server-minted artifact id".into()));
    }
    let codec=<A::Snapshot as store::os_store::serialization::ArtifactStoreSnapshot>::reference_snapshot_codec().ok_or_else(||store::VcsError::NativeEncoding(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"native genesis requires the original retained constructor")))?;
    let birth=A::reference_birth().ok_or_else(||store::VcsError::NativeEncoding(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"genesis requires its explicit reference producer or retained native source")))?;
    let snapshot=birth().map_err(|fault|store::VcsError::ValidationFailed(format!("{}: {}",fault.code.0,fault.message)))?;
    let mut envelope = create_document_envelope::<A::Snapshot,A::Mutation>(A::DOCUMENT_SCHEMA,document_id,snapshot,None,&codec).into_owners();
    envelope.dialect = Some(dialect.clone());
    let zero_cursor = envelope.cursor.as_ref().is_some_and(|cursor| cursor.applied_edit_ids.is_empty() && cursor.redo_edit_ids.is_empty() && cursor.checkpoint_id.is_none());
    if envelope.id != document_id
        || envelope.dialect.as_ref() != Some(&dialect)
        || !envelope.vcs.edits.is_empty()
        || !envelope.vcs.changes.is_empty()
        || !envelope.vcs.checkpoints.is_empty()
        || !envelope.vcs.alternatives.is_empty()
        || !zero_cursor
    {
        ArtifactEnvelope::from_owners(envelope).retire_unadopted();
        return Err(store::VcsError::ValidationFailed("artifact genesis produced nonzero history".into()));
    }
    let printed = store::os_store::text_format::print_document_pack(&envelope).await;
    ArtifactEnvelope::from_owners(envelope).retire_unadopted();
    printed
}

/// 🧩️ Applies one `os_spr::encode_ops_vec` batch to an app-owned pair — the guest half of
/// `world actor`'s `codec.apply-ops` export, structurally the same reduction
/// `store::os_store::serialization::ArtifactCodec::apply_ops_binary` performs for a natively linked codec.
/// 🔭️ The LIVE snapshot of one artifact `pack`/`spr` pair, without loading it into any
/// instance and without leaving a history shell behind. This is how a READER — an inference
/// computing over the artifact its caller named, never an editor — gets the document it was
/// asked about: the pair is the authoritative one, `parse_document_pack` replays it exactly as
/// a document archive load folds it, and `into_snapshot` retires the envelope through the store's own
/// bounded path instead of dropping it (a bare drop aborts the process — every terminal shell
/// under `ArtifactEnvelope` asserts its owners were retired first).
pub async fn artifact_pair_snapshot<P, Mutation>(pack: &[u8], spr: &[u8]) -> Result<P, store::VcsError>
where
    P: ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + store::StoreState,
    Mutation: store::StoreMutationFor<P>,
{
    if pack.is_empty() || spr.is_empty() {
        return Err(store::VcsError::Deserialize("artifact pair carries no pack+spr baseline".into()));
    }
    let parsed: store::os_store::text_format::ParsedDocumentText<P, Mutation> = store::os_store::text_format::parse_document_pack(pack, spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| store::VcsError::Deserialize(error.to_string()))?;
    Ok(parsed.into_snapshot())
}

/// 🎟️ Refuses borrowed codec sources before decode until an original retained reduction recipient exists.
pub async fn artifact_app_apply_ops<A: ArtifactApp>(_pack: &[u8], _spr: &[u8], _ops: &[u8], _identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<store::os_store::serialization::ArtifactPackFiles, store::VcsError> {
    Err(store::VcsError::NativeEncoding(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"codec requires an original retained reduction operation")))
}

/// 📜️ Preserves the typed blocking history fault at the codec boundary.
pub fn replay_envelopes_fault(error: store::VcsError) -> Fault {
    match error {
        store::VcsError::Rejected { messages, .. } => {
            let blocking: Vec<String> = messages.iter().filter(|message| protocol::MergePolicy::Normal.rejects(message.level)).take(8).map(|message| format!("{}: {}", message.code.0, message.message)).collect();
            Fault::new(FaultOrigin::Framework, FaultCode::new("history.ledger-not-replayable"), format!("the ledger does not replay under the check-in policy ({} blocking message(s)): {}", messages.len(), blocking.join("; ")))
        }
        other => other.into_fault(),
    }
}

/// 🎟️ Refuses the borrowed ledger before parsing or an unfunded catalog construction.
pub async fn artifact_app_replay_envelopes<A: ArtifactApp>(_pack: &[u8], _spr: &[u8], _envelopes: &[u8]) -> Result<store::os_store::serialization::ArtifactPackFiles, store::VcsError> {
    Err(store::VcsError::NativeEncoding(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"codec requires an original retained reduction operation")))
}

/// 🧬️ The future one `codec` answer of an [`ArtifactCodecTableV1`] resolves to.
pub type ArtifactCodecFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, Fault>> + 'a>>;

/// 🧬️ One registered app's `world actor` `codec` answers as plain functions of its type, recorded when the app
/// is registered. Every answer is a pure function of the app's TYPE — its snapshot record shape, its initial
/// snapshot and dialect, its owner catalogue — never of a constructed instance, so a `codec` call reads this
/// table and constructs no app: no store around an initial snapshot, no action registry, no window owners,
/// nothing to drain and close afterwards.
#[derive(Clone, Copy)]
pub struct ArtifactCodecTableV1 {
    /// 🧬️ Structural fingerprint of the app's snapshot record shape — the same 32 bytes
    /// `store::os_store::serialization::ArtifactCodec::pack_schema_hash` carries, read off `Snapshot::record_spec()`. `None` when the
    /// snapshot is a hand-written `ArtifactPack` with no `RecordSpec`, exactly as the native codec table reports
    /// `[0; 32]` for that case.
    /// 🚫️async: E4 fn-pointer slot
    pub pack_schema_hash: fn() -> Option<[u8; 32]>,
    /// 🌱️ The canonical empty document of the app's kind at `document_id`: its initial snapshot, its own
    /// dialect, and an exactly zero history (no edits, changes, checkpoints or alternatives, and an empty cursor).
    /// 🚫️async: E4 fn-pointer slot
    pub genesis: for<'a> fn(&'a str) -> ArtifactCodecFuture<'a, store::os_store::serialization::ArtifactPackFiles>,
    /// 📥️ `(pack, spr) -> (dsl, ops)` mirror of a pair of the app's kind — the pair-validation fence of a host
    /// whose codec it does not link.
    /// 🚫️async: E4 fn-pointer slot
    pub print_mirror: for<'a> fn(&'a [u8], &'a [u8]) -> ArtifactCodecFuture<'a, store::os_store::text_format::ArtifactTextFiles>,
    /// 🧩️ Applies one `os_spr::encode_ops_vec` batch to a pair of the app's kind and returns the next pair.
    /// 🚫️async: E4 fn-pointer slot
    pub apply_ops: for<'a, 'b> fn(&'a [u8], &'a [u8], &'a [u8], &'a mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'b>) -> ArtifactCodecFuture<'a, store::os_store::serialization::ArtifactPackFiles>,
    /// 📜️ Folds one `os_spr::encode_envelopes` ledger stream onto a pair of the app's kind through the replica
    /// merge gate (`store::replay_envelopes_onto_pair`).
    /// 🚫️async: E4 fn-pointer slot
    pub replay_envelopes: for<'a> fn(&'a [u8], &'a [u8], &'a [u8]) -> ArtifactCodecFuture<'a, store::os_store::serialization::ArtifactPackFiles>,
}

/// 🧬️ The [`ArtifactCodecTableV1`] of every app built on `A`.
pub fn artifact_codec_table<A: ArtifactApp>() -> ArtifactCodecTableV1 {
    fn pack_schema_hash<A: ArtifactApp>() -> Option<[u8; 32]> {
        <A::Snapshot as pack::snapshot::ArtifactPackMetadata>::native_pack_schema_hash()
    }
    fn genesis<A: ArtifactApp>(document_id: &str) -> ArtifactCodecFuture<'_, store::os_store::serialization::ArtifactPackFiles> {
        Box::pin(async move { artifact_app_genesis_pair::<A>(document_id).await.map_err(|error| error.into_fault()) })
    }
    fn print_mirror<'a, A: ArtifactApp>(pack: &'a [u8], spr: &'a [u8]) -> ArtifactCodecFuture<'a, store::os_store::text_format::ArtifactTextFiles> {
        Box::pin(async move {
            let parsed: store::os_store::text_format::ParsedDocumentText<A::Snapshot, A::Mutation> = store::os_store::text_format::parse_document_pack(pack, spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| store::VcsError::Deserialize(error.to_string()).into_fault())?;
            let envelope = parsed.into_envelope();
            let print = <A::Snapshot as store::os_store::serialization::ArtifactStoreSnapshot>::reference_snapshot_codec().and_then(|codec| codec.print_dsl).ok_or_else(|| store::VcsError::ValidationFailed("the snapshot owner declares no reference DSL printer".into()));
            let mirror = match print { Ok(print) => store::os_store::text_format::print_document_text_with(&envelope, print).await, Err(error) => Err(error) };
            envelope.retire_unadopted();
            mirror.map_err(store::VcsError::into_fault)
        })
    }
    fn apply_ops<'a, 'b, A: ArtifactApp>(pack: &'a [u8], spr: &'a [u8], ops: &'a [u8], identity: &'a mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'b>) -> ArtifactCodecFuture<'a, store::os_store::serialization::ArtifactPackFiles> {
        Box::pin(async move { artifact_app_apply_ops::<A>(pack, spr, ops, identity).await.map_err(|error| error.into_fault()) })
    }
    fn replay_envelopes<'a, A: ArtifactApp>(pack: &'a [u8], spr: &'a [u8], envelopes: &'a [u8]) -> ArtifactCodecFuture<'a, store::os_store::serialization::ArtifactPackFiles> {
        Box::pin(async move { artifact_app_replay_envelopes::<A>(pack, spr, envelopes).await.map_err(replay_envelopes_fault) })
    }
    ArtifactCodecTableV1 { pack_schema_hash: pack_schema_hash::<A>, genesis: genesis::<A>, print_mirror: print_mirror::<A>, apply_ops: apply_ops::<A>, replay_envelopes: replay_envelopes::<A> }
}

#[cfg(test)]
mod child_read_tests {
    use super::*;
    use semio_framework_schema_composition::{ArtifactCompositionFields, ChildRefFields, ChildRefVisitor, ChildSlotSelection, ChildSlotSpec};
    use store::SnapshotReadRegistryHandle;
    use store::os_store::snapshot_read::SnapshotRead;
    use std::sync::Arc;

    #[derive(Debug)]
    struct Parent;
    impl ArtifactCompositionFields for Parent {
        fn child_slots() -> &'static [ChildSlotSpec] {
            &[ChildSlotSpec { name: "members", selection: ChildSlotSelection::ArtifactKind("s.test.member"), many: true }]
        }
        fn visit_child_refs<'a, V: ChildRefVisitor<'a>>(&'a self, visitor: &mut V) -> Result<(), V::Error> {
            visitor.step()?;
            visitor.child("members", ChildRefFields { child_id: "child", artifact_id: "artifact", artifact_kind: "s.test.member", standard: "v1", subset: "all" })
        }
    }

    #[test]
    fn typed_projection_borrows_the_exact_current_lease() {
        let registry = SnapshotReadRegistryHandle::new();
        let owner = Arc::new(Parent);
        let foreign_registry = SnapshotReadRegistryHandle::new();
        assert!(foreign_registry.publish_authority(7, [9; 32]));
        assert!(registry.publish_authority(7, [9; 32]));
        let lease = registry.try_issue(owner.clone()).unwrap();
        let current = owner.clone();
        let foreign = Arc::new(Parent);
        let read = SnapshotRead::new_captured(owner, lease, 7, [9; 32]);
        fn project(parent: &Parent) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
            semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(parent).map_err(|_| plugin_sdk_fault("invalid fixture"))
        }
        assert!(project_child_read(&read, read.belongs_to(&foreign_registry), current.as_ref(), 7, [9; 32], project).is_err());
        assert!(project_child_read(&read, read.belongs_to(&registry), foreign.as_ref(), 7, [9; 32], project).is_err());
        assert!(project_child_read(&read, read.belongs_to(&registry), current.as_ref(), 8, [9; 32], project).is_err());
        assert!(project_child_read(&read, read.belongs_to(&registry), current.as_ref(), 7, [8; 32], project).is_err());
        let projection = project_child_read(&read, read.belongs_to(&registry), current.as_ref(), 7, [9; 32], project).unwrap();
        let (slot, fields) = projection.get(0).unwrap();
        assert_eq!((slot, fields.child_id, fields.artifact_id, fields.artifact_kind, fields.standard, fields.subset), ("members", "child", "artifact", "s.test.member", "v1", "all"));
        drop(projection);
        assert!(registry.publish_authority(7, [10; 32]));
        assert!(project_child_read(&read, read.belongs_to(&registry), current.as_ref(), 7, [9; 32], project).is_err());
        drop(read.into_erased().into_typed::<Parent>(&registry).ok().unwrap());
        assert!(registry.terminal_is_empty());
    }
}
