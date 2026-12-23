//! 📥️ Items of `store` that belong to `os-store-codec-factory` (PLAN-OS-KERNEL-CRATES.md, Appendix C): lifted out of `🏪️store/🦀️.rs`.
use std::ops::ControlFlow;
use semio_os_store_text_io::text_format::{current_history_head, parse_decoded_document_spr_headed, PairProgress, PairStage};
use semio_os_store_text_io::ArtifactStoreSnapshot as _;
use semio_framework_value::retained_clone::RetainedCloneStep;
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_framework_value::ValueError;
use semio_os_spr::ActorId;
use semio_os_spr::{Mutation, OpBinary, OpText};
use serde::Deserialize;
use semio_os_store_engine_owners::DocumentStoreOwners;
use semio_os_store_engine_owners::close_unscheduled_catalog;
use semio_os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority;
use semio_os_vcs::VcsError;
use semio_os_store_space_schema::ArtifactCursor;
//#region 🔖️EphemeralLanes

use semio_os_store_ephemeral::*;
use semio_os_io::sqlite_snapshot_operations::ArtifactSqliteSnapshotOperations;
use semio_os_store_text_io::{ArtifactCodec, ArtifactCodecReference, ArtifactNativeSnapshotIdentity, ArtifactPackFiles, ArtifactSqliteSnapshotHost};
#[cfg(not(target_arch = "wasm32"))]
use semio_os_store_text_io::ArtifactCodecApplyFuture;
#[cfg(target_arch = "wasm32")]
use semio_os_store_text_io::ArtifactCodecApplyFuture;
use semio_os_store_owned_schema_decode::artifact_retirement_self_grant;
use pack::snapshot::{ArtifactDsl,ArtifactPack};
use semio_os_store_text_io::ArtifactStoreSnapshot;
use semio_os_store_codec_registry::canonical_check_in_line;
#[path="🏠️owners/🦀️.rs"]
mod codec_owners;
pub use codec_owners::{ArtifactCodecOwnerSource,BoundedArtifactCodecOwners,SharedSemanticArtifactCodecOwners,codec_document_owners};
use semio_os_store_text_io::text_format::{ArtifactTextFiles, ParsedDocumentText, parse_document_pack, parse_document_text, print_document_pack, print_document_text, print_edit_lines};
use semio_os_store_text_io::text_format::project_envelope_history;
use semio_os_store_ledger::edit_from_operation_envelope_cold;
use semio_os_store_canonical_json::ArtifactCanonicalJsonTree;
use semio_os_store_one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES;
use semio_os_store_initialization_runtime::native_publication_producer::ArtifactSnapshotPublication;
//#region 🔖️Backbone
//#region 🔖️Backbone
use semio_os_store_backbone as backbone;
use semio_os_store_engine::{AtomicStoreReceive, lifted_store::ArtifactStore};
//#region 🔖️Authority
//#region 🔖️EphemeralLanes
//#region 🔖️Text
//#region 🔖️Pack
//#region 🔖️CodecRegistry
//#region 🔖️CodecRegistry
//#region 🗃️BoundedArtifactStoreOwners

/// 🧬️ Registers native identity and authored binary metadata without inventing whole-value semantic capabilities.
pub fn native_artifact_codec<P>(schema:impl Into<String>)->ArtifactCodec
where P:pack::snapshot::ArtifactPackMetadata+ArtifactStoreSnapshot+'static,
{
    ArtifactCodec{schema:schema.into(),extension:P::EXTENSION,native_identity:ArtifactNativeSnapshotIdentity::typed::<P>(),snapshot_sqlite:P::sqlite_snapshot_codec(),pack_schema_hash:P::native_pack_schema_hash().unwrap_or([0;32]),reference:None,original_query:None}
}

/// 🪶️ Constructs a document kind's codec with a required, actual relational snapshot implementation, over
/// [`bare_artifact_codec`]. One call per document kind registers it (`register_document_codec_for_app`).
pub fn artifact_codec<P, Mutation>(schema: impl Into<String>) -> ArtifactCodec
where
    P: Clone + PartialEq + ToValue + FromValue + ArtifactDsl + ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + ArtifactSqliteSnapshotHost + semio_framework_value::retirement::RetireOwned + Sync,
    Mutation: Clone + semio_os_spr::ColdMutation<P> + self::Mutation<P> + PartialEq + ToValue + FromValue + OpText + OpBinary + semio_framework_value::retirement::RetireOwned + Sync + ArtifactCanonicalJsonTree + pack::OpBinaryReceiving,
{
    let mut codec = bare_artifact_codec::<P, Mutation>(schema);
    codec.snapshot_sqlite = Some(P::sqlite_codec());
    codec
}

/// 📦️ Constructs a native document codec from its owner's declared capabilities. The engine monomorphizes the erased
/// table's bridge functions for `(P, Mutation)` here — each a zero-sized `fn` item coerced to a bare `fn` pointer —
/// because they parse, print, reduce and replay through `ArtifactStore`; the table itself stays engine-free vocabulary.
///
/// 🚫️async: E4 fn-pointer erasure-table thunks — every bridge goes into an `ArtifactCodec` `fn` slot (unnameable if
/// `async fn`), so each wraps its real async body in `Box::pin` per R1(ii).
pub fn bare_artifact_codec<P, Mutation>(schema: impl Into<String>) -> ArtifactCodec
where
    P: Clone + PartialEq + ToValue + FromValue + ArtifactDsl + ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_framework_value::retirement::RetireOwned + Sync,
    Mutation: Clone + semio_os_spr::ColdMutation<P> + self::Mutation<P> + PartialEq + ToValue + FromValue + OpText + OpBinary + semio_framework_value::retirement::RetireOwned + Sync + ArtifactCanonicalJsonTree + pack::OpBinaryReceiving,
{
    bare_artifact_codec_with_owners::<P, Mutation, BoundedArtifactCodecOwners>(schema)
}

/// 🧬️ Selects one original publication/replay owner source for every native reduction store.
pub fn bare_artifact_codec_with_owners<P, Mutation, Source>(schema: impl Into<String>) -> ArtifactCodec
where
    P: Clone + PartialEq + ToValue + FromValue + ArtifactDsl + ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_framework_value::retirement::RetireOwned + Sync,
    Mutation: Clone + semio_os_spr::ColdMutation<P> + self::Mutation<P> + PartialEq + ToValue + FromValue + OpText + OpBinary + semio_framework_value::retirement::RetireOwned + Sync + ArtifactCanonicalJsonTree + pack::OpBinaryReceiving,
    Source: ArtifactCodecOwnerSource<P,Mutation>+Send+Sync+'static,
{
    /// 🕰️`'static`, not `'a`. These items are coerced to `for<'a> fn(..) -> ..` pointers, so a
    /// `P: 'a` bound would have to hold for EVERY lifetime — which is `'static` by another name,
    /// and which the compiler cannot infer from the bound as written ("one type is more general
    /// than the other"). The enclosing `bare_artifact_codec<P, Mutation>` already requires `'static` of both, so
    /// saying it here costs nothing and lets the coercion succeed.
    fn compile_dsl_impl<'a, P, Mutation>(dsl: &'a str, ops: &'a str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(ArtifactPackFiles, String), VcsError>> + Send + 'a>>
    where
        P: Clone + ArtifactDsl + ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + Send + Sync + 'static + FromValue,
        Mutation: OpText + OpBinary + self::Mutation<P> + Send + Sync + 'static + Clone + semio_os_spr::ColdMutation<P>,
    {
        Box::pin(async move {
            let parsed: ParsedDocumentText<P, Mutation> = parse_document_text(dsl, ops, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| VcsError::Deserialize(error.to_string()))?;
            let envelope = parsed.into_envelope();
            let pack_files = print_document_pack(&envelope).await;
            let dsl_mirror = envelope.vcs.genesis.facts().snapshot().print_dsl();
            envelope.retire_unadopted();
            Ok((pack_files?, dsl_mirror))
        })
    }

    /// 🕰️`'static`, not `'a`. These items are coerced to `for<'a> fn(..) -> ..` pointers, so a
    /// `P: 'a` bound would have to hold for EVERY lifetime — which is `'static` by another name,
    /// and which the compiler cannot infer from the bound as written ("one type is more general
    /// than the other"). The enclosing `bare_artifact_codec<P, Mutation>` already requires `'static` of both, so
    /// saying it here costs nothing and lets the coercion succeed.
    fn print_mirror_impl<'a, P, Mutation>(pack: &'a [u8], spr: &'a [u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<ArtifactTextFiles, VcsError>> + Send + 'a>>
    where
        P: Clone + ArtifactDsl + ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + Send + Sync + 'static + FromValue,
        Mutation: OpText + OpBinary + self::Mutation<P> + Send + Sync + 'static + Clone + semio_os_spr::ColdMutation<P>,
    {
        Box::pin(async move {
            let parsed: ParsedDocumentText<P, Mutation> = parse_document_pack(pack, spr, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| VcsError::Deserialize(error.to_string()))?;
            let envelope = parsed.into_envelope();
            let mirror = print_document_text(&envelope).await;
            envelope.retire_unadopted();
            mirror
        })
    }

    /// 🎯️ `encode_ops_vec(&[])` is a NON-empty framed header, not a zero-length byte
    /// slice — the empty-batch fast path must key off the DECODED mutation count, or an
    /// empty gesture builds a store, hits `EmptyApply`, and (before TC5) aborted in Drop.
    ///
    /// 🛂️ The throwaway reduction store gets the framework's own bounded owner
    /// catalogue. `ArtifactStore::new` installs NONE, and an uninstalled store cannot
    /// retire: the close cursor below answers `artifact store has no owner-supplied
    /// bounded disposer` for the first nonempty batch through a LINKED Rust codec —
    /// the path stdio and gis take on a hub. The guest twin
    /// (`plugin_runtime::artifact_app_apply_ops`) installs the APP's own catalogue
    /// there, which this thunk has no app type to ask for; the framework catalogue is
    /// the exact equivalent for a store that lives only for one reduction (ticket
    /// 26/09/18 slices TC3e §7d, TC4 §2).
    ///
    /// 🗄️ Never `?` while `store` is live: `ArtifactStore`'s Drop asserts a terminal
    /// shallow shell, so an early return here aborts the process instead of reporting the
    /// fault. Capture every fallible step as a value, run the close cursor, forget the
    /// store, THEN propagate — the guest twin does the same (ticket 26/09/18 TC3e/TC5).
    fn apply_ops_binary_impl<'a, 'b, P, Mutation, Source>(pack: &'a [u8], spr: &'a [u8], ops_vec: &'a [u8], identity: &'a mut EntityIdentityAuthority<'b>) -> ArtifactCodecApplyFuture<'a>
    where
        P: Clone + FromValue + ToValue + ArtifactDsl + ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_framework_value::retirement::RetireOwned + Sync,
        Mutation: Clone + semio_os_spr::ColdMutation<P> + ToValue + FromValue + OpText + OpBinary + self::Mutation<P> + semio_framework_value::retirement::RetireOwned + Sync + ArtifactCanonicalJsonTree + pack::OpBinaryReceiving,
        Source: ArtifactCodecOwnerSource<P,Mutation>+Send+Sync+'static,
        {
        Box::pin(async move {
            let mutations: Vec<Mutation> = if ops_vec.is_empty() {
                Vec::new()
            } else {
                let op_blobs = semio_os_spr::decode_ops_vec(ops_vec).map_err(|error| VcsError::Deserialize(error.to_string()))?;
                let mut decoded = Vec::with_capacity(op_blobs.len());
                for bytes in &op_blobs {
                    decoded.push(Mutation::decode_op(bytes).map_err(|error| VcsError::Deserialize(error.to_string()))?);
                }
                decoded
            };
            if mutations.is_empty() {
                if pack.is_empty() && spr.is_empty() {
                    return Ok((Vec::new(), Vec::new(), String::new()));
                }
                let parsed = parse_document_pack::<P, Mutation>(pack, spr, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| VcsError::Deserialize(error.to_string()))?;
                let envelope = parsed.into_envelope();
                let printed = print_document_pack(&envelope).await;
                envelope.retire_unadopted();
                let files = printed?;
                return Ok((files.pack, files.spr, files.ops));
            }
            let (mut store, installed) = if pack.is_empty() && spr.is_empty() {
                return Err(VcsError::Deserialize("apply_ops_binary: lane has no pack+spr baseline".into()));
            } else {
                let parsed = parse_document_pack::<P, Mutation>(pack, spr, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| VcsError::Deserialize(error.to_string()))?;
                let mut envelope = parsed.into_envelope();
                let (applied, redo) = match &envelope.cursor {
                    Some(cursor) => (cursor.applied_edit_ids.clone(), cursor.redo_edit_ids.clone()),
                    None => (envelope.vcs.edits.iter().map(|edit| edit.id.clone()).collect(), semio_os_vcs::HistoryPageStack::new()),
                };
                envelope.cursor = Some(ArtifactCursor::new(applied, redo, envelope.cursor.as_ref().and_then(|cursor| cursor.checkpoint_id.clone())));
                let owners = match codec_document_owners::<P,Mutation,Source>() { Ok(owners)=>owners, Err(error)=>{envelope.retire_unadopted();return Err(VcsError::ValidationFailed(error.into_message()))} };
                let mut store = match ArtifactStore::new::<semio_os_store_initialization_runtime::native_publication_producer::ArtifactSnapshotPublication>(envelope, ActorId(semio_os_spr::LOCAL_ACTOR_ID.into())).await {Ok(store)=>store,Err(error)=>{close_unscheduled_catalog(owners);return Err(error)}};
                let installed = store.install_document_store_owners_exact(owners).map_err(|(error, owners)| { close_unscheduled_catalog(owners); VcsError::ValidationFailed(error.into_message()) });
                (store, installed)
            };
            let applied = match installed {
                Ok(()) => store.dispatch_apply_exact(mutations, identity).await,
                Err(error) => Err(error),
            };
            let printed = match &applied {
                Ok(_) => store.snapshot_pack().await,
                Err(_) => Err(VcsError::ValidationFailed("artifact codec apply skipped print after a failed reduction".into())),
            };
            let closed = close_codec_reduction_store(store);
            applied?;
            closed?;
            let files = printed?;
            Ok((files.pack, files.spr, files.ops))
        })
    }

    fn replay_envelopes_impl<'a, P, Mutation, Source>(pack: &'a [u8], spr: &'a [u8], envelopes: &'a [u8]) -> ArtifactCodecApplyFuture<'a>
    where
        P: Clone + FromValue + ToValue + ArtifactDsl + ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_framework_value::retirement::RetireOwned + Sync,
        Mutation: semio_os_spr::ColdMutation<P> + Clone + ToValue + FromValue + OpText + OpBinary + self::Mutation<P> + semio_framework_value::retirement::RetireOwned + Sync + ArtifactCanonicalJsonTree + pack::OpBinaryReceiving,
        Source: ArtifactCodecOwnerSource<P,Mutation>+Send+Sync+'static,
        {
        Box::pin(async move {
            let files = replay_envelopes_onto_pair::<P, Mutation>(pack, spr, envelopes, codec_document_owners::<P,Mutation,Source>).await?;
            Ok((files.pack, files.spr, files.ops))
        })
    }

    fn edit_text_from_envelope_impl<'a, P, Mutation>(envelope: &'a semio_os_spr::MutationEnvelope) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, VcsError>> + 'a>>
    where
        Mutation: semio_os_spr::ColdMutation<P> + OpText + OpBinary + pack::OpBinaryReceiving,
    {
        Box::pin(async move {
            let edit = edit_from_operation_envelope_cold::<Mutation>(envelope).await?;
            print_edit_lines(&edit).await
        })
    }

    ArtifactCodec {
        original_query: None,
        schema: schema.into(),
        extension: P::EXTENSION,
        native_identity: ArtifactNativeSnapshotIdentity::typed::<P>(),
        snapshot_sqlite: P::sqlite_snapshot_codec(),
        pack_schema_hash: <P as pack::snapshot::ArtifactPackMetadata>::native_pack_schema_hash().unwrap_or([0; 32]),
        reference:Some(ArtifactCodecReference{
        compile_dsl: compile_dsl_impl::<P, Mutation>,
        print_mirror: print_mirror_impl::<P, Mutation>,
        edit_text_from_envelope: edit_text_from_envelope_impl::<P, Mutation>,
        apply_ops_binary: apply_ops_binary_impl::<P, Mutation, Source>,
        replay_envelopes: replay_envelopes_impl::<P, Mutation, Source>,
        }),
    }
}

/// 🧺️ Close-cursor step ceiling for the throwaway store `ArtifactCodec::apply_ops_binary` builds.
/// Every `Pending` step releases at least one retained item, and a codec's store is bounded by one
/// parsed document pack, so this is a liveness ceiling rather than a work budget.
pub const ARTIFACT_CODEC_APPLY_CLOSE_MAXIMUM_STEPS: usize = 1 << 20;

/// 🧺️ Runs a throwaway reduction store's close cursor to exact terminal emptiness and forgets the
/// shell, so no codec thunk can reach `ArtifactStore`'s asserting `Drop` with a live owner. Shared by
/// [`ArtifactCodec::apply_ops_binary`] and [`replay_envelopes_onto_pair`].
pub fn close_codec_reduction_store<P, Mutation>(mut store: ArtifactStore<P, Mutation>) -> Result<(), VcsError>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    let mut closed = Err(VcsError::ValidationFailed("artifact codec store did not reach terminal emptiness within its bounded close budget".into()));
    for _ in 0..ARTIFACT_CODEC_APPLY_CLOSE_MAXIMUM_STEPS {
        let step = store.close_owned_demands(ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES).and_then(|demand| store.close_owned_step_cold(artifact_retirement_self_grant(demand, ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES)));
        match step {
            Ok(RetainedCloneStep::Complete(_)) => {
                closed = if store.close_owned_terminal_is_empty() { Ok(()) } else { Err(VcsError::ValidationFailed("artifact codec store reported close completion without terminal emptiness".into())) };
                break;
            }
            Ok(RetainedCloneStep::Progress(_)) => continue,
            Err(error) => {
                closed = Err(VcsError::ValidationFailed(error.into_message()));
                break;
            }
        }
    }
    let drop_ready = store.log.envelope_detached
        && store.live.current_detached
        && store.wire.backbone.is_none()
        && store.log.dag.terminal_is_empty()
        && store.log.applied_edit_ids.is_empty()
        && store.log.redo_edit_ids.is_empty()
        && store.log.current_checkpoint_id.is_none()
        && store.log.local_actor_id.0.is_empty()
        && store.cursor.revision_accumulator.applied.is_empty()
        && store.cursor.revision_accumulator.redo.is_empty()
        && store.cursor.revision_accumulator.mutation_positions.is_empty()
        && store.cursor.revision_accumulator.indexed_edits.is_empty()
        && store.cursor.revision_accumulator.unit_flags.is_empty()
        && store.live.tail_undo_cache.is_none()
        && store.owners.snapshot_read_leases.terminal_is_empty()
        && store.owners.displaced_retirements.terminal_is_empty()
        && store.owners.owned_disposer.is_none()
        && store.owners.owned_disposer_terminal
        && store.replay.pending_report.is_idle()
        && store.wire.durable_group_root.is_none();
    std::mem::forget(store);
    closed?;
    if drop_ready { Ok(()) } else { Err(VcsError::ValidationFailed("artifact codec store close left a live shallow-shell owner".into())) }
}

/// 📦 Opens a trusted Check In ledger without losing an authored edit's boundary.
fn decode_check_in_replay(
    bytes: &[u8], document: &str,
) -> Result<Vec<semio_os_spr::atomic_hub::CheckpointReplayGroup>, VcsError> {
    use semio_os_spr::atomic_hub::{CheckpointReplayGroup, decode_checkpoint_replay};
    if let Some(commits) = decode_checkpoint_replay(bytes, document).map_err(|error| VcsError::Deserialize(error.into()))? {
        return Ok(commits);
    }
    let rows = semio_os_spr::decode_envelopes(bytes).map_err(|error| VcsError::Deserialize(error.to_string()))?;
    if rows.iter().any(|row| row.transaction.as_ref().is_some_and(|tx| semio_os_spr::atomic_group::is_atomic_backbone_tool(&tx.tool))) {
        return Err(VcsError::Deserialize("Check In original media requires its entire authored edit".into()));
    }
    Ok(vec![CheckpointReplayGroup::Ordinary(rows)])
}

async fn fold_check_in_replay<P, M>(
    store: &mut ArtifactStore<P, M>, commits: Vec<semio_os_spr::atomic_hub::CheckpointReplayGroup>,
) -> Result<(), VcsError>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>,
{
    use semio_os_spr::atomic_hub::CheckpointReplayGroup;
    for commit in commits {
        match commit {
            CheckpointReplayGroup::Ordinary(rows) => {
                for row in rows {
                    check_in_report(store.ingest_remote(row).await?)?;
                }
            }
            CheckpointReplayGroup::Original(edit) => {
                match store.ingest_original_atomic(&edit).await? {
                    AtomicStoreReceive::Finished(report) => check_in_report(report)?,
                    AtomicStoreReceive::AwaitingDependencies => return Err(VcsError::ValidationFailed(
                        "Check In authored edit is waiting on an unknown dependency".into(),
                    )),
                }
            }
        }
    }
    Ok(())
}

fn check_in_report(report: semio_os_spr::MergeReport) -> Result<(), VcsError> {
    if report.accepted && report.conflict.is_none() { return Ok(()); }
    Err(VcsError::ValidationFailed("replay-envelopes quarantined a ledger envelope as a conflict".into()))
}

/// 🌿️ A live store over one authoritative pair with its whole event log, so what it prints next extends that history instead
/// of starting a new one. A history that names no dialect is opened as `dialect`. `observe` hears every history record,
/// decoded edit and replay slice before the replica is seeded and cancels the open by breaking; seeding is one step.
pub async fn store_from_pair<P, Mutation>(pack: &[u8], spr: &[u8], actor: ActorId, owners: impl FnOnce() -> Result<DocumentStoreOwners<P, Mutation>, ValueError>, dialect: Option<semio_framework_artifact_reference::ArtifactDialect>, observe: &mut impl FnMut(PairProgress) -> ControlFlow<()>) -> Result<ArtifactStore<P, Mutation>, VcsError>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    let refused = || VcsError::ValidationFailed("opening the pair was cancelled".into());
    let ControlFlow::Continue(history) = semio_os_spr::decode_history_observed(spr, &semio_os_spr::DecodeOptions::default(), &mut |done, total| observe(PairProgress { stage: PairStage::History, done, total })).await.map_err(|error| VcsError::Deserialize(error.to_string()))? else {
        return Err(refused());
    };
    let head = current_history_head(spr).await;
    let ControlFlow::Continue((parsed, settled)) = parse_decoded_document_spr_headed::<P, Mutation, ()>(pack, history, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer, observe, head).await.map_err(|error| VcsError::Deserialize(error.to_string()))? else {
        return Err(refused());
    };
    let snapshot = settled.then(|| parsed.snapshot.clone());
    let mut envelope = parsed.into_envelope();
    if snapshot.is_none() {
        project_envelope_history(&mut envelope)?;
    }
    envelope.dialect = envelope.dialect.take().or(dialect);
    let (applied, redo) = match &envelope.cursor {
        Some(cursor) => (cursor.applied_edit_ids.clone(), cursor.redo_edit_ids.clone()),
        None => (envelope.vcs.edits.iter().map(|edit| edit.id.clone()).collect(), semio_os_vcs::HistoryPageStack::new()),
    };
    envelope.cursor = Some(ArtifactCursor::new(applied, redo, envelope.cursor.as_ref().and_then(|cursor| cursor.checkpoint_id.clone())));
    if observe(PairProgress { stage: PairStage::Seeding, done: 0, total: 1 }).is_break() {
        envelope.retire_unadopted();
        return Err(refused());
    }
    let owners = match owners() {Ok(owners)=>owners,Err(error)=>{envelope.retire_unadopted();return Err(VcsError::ValidationFailed(error.into_message()))}};
    let opened = match snapshot {
        Some(snapshot) => ArtifactStore::open_settled::<semio_os_store_initialization_runtime::native_publication_producer::ArtifactSnapshotPublication>(envelope, snapshot, actor).await,
        None => ArtifactStore::new::<semio_os_store_initialization_runtime::native_publication_producer::ArtifactSnapshotPublication>(envelope, actor).await,
    };
    let mut store = match opened {Ok(store)=>store,Err(error)=>{close_unscheduled_catalog(owners);return Err(error)}};
    store.install_document_store_owners_exact(owners).map_err(|(error, owners)| { close_unscheduled_catalog(owners); VcsError::ValidationFailed(error.into_message()) })?;
    Ok(store)
}

/// 📜️ Folds an authoritative ledger stream onto one authoritative pair through
/// the replica's ordinary merge ([`ArtifactStore::ingest_remote`]) or one authenticated authored edit:
/// causal order, history transitions (undo/redo/checkpoint), edit identity and conflict quarantine are
/// exactly a replica's, so the printed pair is the one any client holding that ledger prefix holds.
/// A quarantined conflict or an envelope left waiting on an unknown dependency refuses the fold, and a
/// raw-mutation apply (`apply_ops_binary`) is never a substitute: it mints new edit ids and drops every
/// transition. A ledger that changed effective inputs is judged once, as the history it folds to
/// ([`ArtifactStore::refuse_blocking_history`]) — never at the intermediate states its envelopes pass through, so a later
/// supersession heals an earlier one. This is how a hub materializes a Check In from its own ledger.
///
/// See `🌎️hub/🗿️artifact-authority/📌️check-in` and `db::artifact_ledger_tail`.
pub async fn replay_envelopes_onto_pair<P, Mutation>(pack: &[u8], spr: &[u8], envelopes: &[u8], owners: impl FnOnce() -> Result<DocumentStoreOwners<P, Mutation>, ValueError>) -> Result<ArtifactPackFiles, VcsError>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    if pack.is_empty() || spr.is_empty() {
        return Err(VcsError::Deserialize("replay-envelopes has no pack+spr baseline".into()));
    }
    let parsed = parse_document_pack::<P, Mutation>(pack, spr, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| VcsError::Deserialize(error.to_string()))?;
    let mut envelope = parsed.into_envelope();
    let _canonical_line = canonical_check_in_line(&envelope.id);
    let commits = match decode_check_in_replay(envelopes, &envelope.id) {
        Ok(commits) => commits,
        Err(error) => {
            envelope.retire_unadopted();
            return Err(error);
        }
    };
    envelope.active_alternative_id = None;
    envelope.viewer_checkpoint_id = None;
    project_envelope_history(&mut envelope)?;
    let (applied, redo) = match &envelope.cursor {
        Some(cursor) => (cursor.applied_edit_ids.clone(), cursor.redo_edit_ids.clone()),
        None => (envelope.vcs.edits.iter().map(|edit| edit.id.clone()).collect(), semio_os_vcs::HistoryPageStack::new()),
    };
    envelope.cursor = Some(ArtifactCursor::new(applied, redo, envelope.cursor.as_ref().and_then(|cursor| cursor.checkpoint_id.clone())));
    let owners = match owners() {Ok(owners)=>owners,Err(error)=>{envelope.retire_unadopted();return Err(VcsError::ValidationFailed(error.into_message()))}};
    let mut store = match ArtifactStore::new::<semio_os_store_initialization_runtime::native_publication_producer::ArtifactSnapshotPublication>(envelope, ActorId(semio_os_spr::LOCAL_ACTOR_ID.into())).await {Ok(store)=>store,Err(error)=>{close_unscheduled_catalog(owners);return Err(error)}};
    let baseline = store.supersessions().clone();
    let mut folded = store.install_document_store_owners_exact(owners).map_err(|(error, owners)| { close_unscheduled_catalog(owners); VcsError::ValidationFailed(error.into_message()) });
    if folded.is_ok() {
        folded = fold_check_in_replay(&mut store, commits).await;
    }
    if folded.is_ok() && !store.log.dag.pending_is_empty() {
        folded = Err(VcsError::ValidationFailed("replay-envelopes left a ledger envelope waiting on an unknown dependency".into()));
    }
    if folded.is_ok() && *store.supersessions() != baseline {
        folded = store.refuse_blocking_history();
    }
    let printed = match &folded {
        Ok(()) => store.snapshot_pack().await,
        Err(_) => Err(VcsError::ValidationFailed("replay-envelopes skipped print after a refused fold".into())),
    };
    let closed = close_codec_reduction_store(store);
    folded?;
    closed?;
    printed
}
//#endregion 🗃️BoundedArtifactStoreOwners
//#endregion 🔖️CodecRegistry
//#endregion 🔖️CodecRegistry
//#endregion 🔖️Pack
//#endregion 🔖️Text
//#endregion 🔖️EphemeralLanes
//#endregion 🔖️Authority

//#endregion 🔖️Backbone
//#endregion 🔖️Backbone
//#endregion 🔖️EphemeralLanes

#[cfg(test)]
#[path="../../🧪️native-registration/🦀️.rs"]
mod native_registration_tests;
