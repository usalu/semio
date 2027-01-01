//! 🎞️ Protocol facade: the single public entry point to the whole `protocol_*` crate family — the
//! binary op-log format layer (`protocol_core/format/history/materialize/io`) plus the command and
//! collaboration semantics layer added by the `INTRODUCE-DB-PROTOCOL-COMMAND-LAYER-AND-VCS-SLIMMING`
//! amendment (`protocol_command/causal/conflict/wire`) — `protocol_crdt` was deleted in favor of
//! `protocol_conflict`'s first-class quarantine/degrade model
//! (`.🧬semio/🦑️repo/🎫️tickets/26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS`).
//! Every downstream crate (`db`, `vcs`, app-layer
//! `#[derive(crate::os_dsl::DslOps)]` consumers) depends on `protocol`, never on the individual sub-crates
//! directly, so this file's re-export surface IS the family's frozen public API. Frozen contracts:
//! `.🧬semio/🦑️repo/🎫️tickets/26/07/27/PROTOCOL-BINARY-OP-LOG-LAYER/contract.md` (`## protocol (facade)` +
//! `### protocol (facade) — additional re-exports`).

//#region 🔖️Modules
#[path = "📏️store-bounds/🦀️.rs"]
mod store_bounds;
pub use store_bounds::{StoreMutationFor, StoreState};
// 📡️ The replication contract itself (frames, envelopes, mutation traits, conflict vocabulary, `.spr` format) lives in
// `🧰️framework/🔨️modules/📡️replication`; the kernel speaks it but no longer owns it. This crate keeps every historical
// `protocol::`/`os_spr::` path working.
pub use protocol::causal;
pub use protocol::payload_reference;
pub use protocol::conflict;
pub use protocol::crypto;
pub use protocol::dictionary;
pub use protocol::format;
pub use protocol::ids;
pub use protocol::scalar;
pub use protocol::wire;

pub use semio_os_channel as channel;
pub use semio_os_channel::portable;
pub use semio_os_channel::{parse_media_export_port, qualify_media_export_port};

// 🎞️ The os authoring half of the command layer (inference, semantics, diff kit, descriptor registry, composite planner).
// It re-exports `protocol::mutation`'s contract from its own file, so `os_spr::command::Mutation` and friends still resolve here.
pub use semio_os_command as command;

// 🧮️ Composite-plan folding and the fold-footprint law, kept apart from the command layer's leaf-facing kit.
pub use semio_os_command::fold;

pub use self::crypto::*;
pub use self::dictionary::*;
pub use self::ids::*;
pub use self::wire::*;

pub use semio_os_history as history;

#[path = "🔌️io/🦀️.rs"]
pub mod io;

#[path = "💎️materialize/🦀️.rs"]
pub mod materialize;

#[cfg(any(test, feature = "protocol-laws"))]
#[path = "🧪️tests/⚖️protocol-laws/🦀️.rs"]
pub mod protocol_laws;
//#endregion 🔖️Modules

//#region 🔖️Reexports
pub use protocol::io::binary::operation_bytes;
pub use protocol::io::{DiffBinary, DiffCodec, DiffText, OpBinary, OpText};
pub use crate::format::{FrameCursor, RecordFrame, RecoveryMode, RecoveryReport, ReverseFrameCursor, SprIdentityRecord, SprWriter, VerificationLevel, WriteOptions};
pub use crate::format::retained::RetainedSprLimits;
pub use crate::history::{
    decode_history, decode_history_observed, encode_history, encode_history_sealed, measure_history_sealed, frontier_delta, compacted_history, history_head, history_head_due, history_head_record, history_head_tail, history_tail, GrowingHistory, parse_ops_text, print_ops_text, AlternativeHead, DecodeOptions, EncodeOptions, FrontierComparison, FrontierSummary, HistoryAppender, HistoryComposition, HistoryConflict, HistoryEdit, HistoryHead, HistorySeal, HistoryLog, HistoryMessage, HistoryOpMeta,
    HistoryEdits, HistoryOpMetas, HistoryOps, HistoryReader, HistoryTransitionRecord, OpPayload, RetainedHistoryDecode, RetainedHistoryOpMetaFault, RetainedHistorySourceStep, RetainedHistoryTurn, RetainedHistoryUninterrupted, HISTORY_HEAD_MAXIMUM_LATER_EDITS, REC_COMPOSITION, REC_HEAD, REC_TRANSITION,
};
#[cfg(not(target_arch = "wasm32"))]
pub use crate::io::{compact, recover_file, CompactOptions, HistoryFile, KeepSnapshots, ResumeState, TailFollower};
pub use crate::materialize::{materialize_with, resolve_plan, BaseBytes, BaseSnapshot, CheckpointPolicy, MaterializePlan, MaterializeReport, MaterializeTarget, SnapshotBodyKind, SnapshotRecord};
pub use protocol::codec::OriginalWireSourceIdentity;
pub use protocol::{ProtocolError, RetainedWireByteSource};
pub use crate::wire::{ProtocolLimits, RecordHasher, SignatureVerifier, Signer};

pub use crate::io::binary::causal::{atomic_group, atomic_hub, VerifiedAtomicEdit, decode_verified_atomic_backbone, decode_verified_atomic_backbone_at_document, decode_document_backbone_envelopes_exact, decode_document_backbone_envelopes_exact_with_limits, decode_envelope, decode_envelopes, decode_frontier, decode_ops_vec, encode_envelope, encode_envelopes, encode_frontier, encode_ops_vec, DocumentBackboneBatchLimitsV1, DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES, DOCUMENT_BACKBONE_BATCH_MAXIMUM_DEPENDENCIES, DOCUMENT_BACKBONE_BATCH_MAXIMUM_ENVELOPES, DOCUMENT_BACKBONE_BATCH_MAXIMUM_TARGET_SEGMENTS, DOCUMENT_BACKBONE_BATCH_MAXIMUM_IDENTIFIER_BYTES, DOCUMENT_BACKBONE_BATCH_MAXIMUM_SCHEMA_BYTES, DOCUMENT_BACKBONE_BATCH_MAXIMUM_PAYLOAD_BYTES, DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES, DOCUMENT_BACKBONE_CUT_BYTES};
pub use crate::causal::{
    frontier_delta as runtime_frontier_delta, mutation_envelope_from_edit, mutation_envelopes_from_edit_since, mutation_ids_for_edit, mutation_id_for_edit_operation, CausalPayload, ArtifactDiff, FrontierComparison as RuntimeFrontierComparison, FrontierSummary as RuntimeFrontierSummary, InsertResult,
    InverseMutation, MutationDag, MutationDagAppliedStep, MutationDagCloseOwner, MutationDagError, MutationDagInsertRejected, MutationDagSeedRejected, MutationEnvelope, MutationTransform, TransformOutcome, DOCUMENT_BACKBONE_PENDING_MAXIMUM_BYTES, DOCUMENT_BACKBONE_PENDING_MAXIMUM_MESSAGES,
};
pub use crate::causal::transition::{
    HistoryTransitionEvents, HistoryTransitionWireCursor, HistoryTransitionBorrowedIdentity, HistoryTransitionCommitView, HistoryTransitionBranchView,HistoryTransitionEditMode,HistoryTransitionEditsView,HistoryTransitionPinSource,HistoryTransitionRepinView, HistoryFoldControl, HistoryFoldJob, HistoryFoldJobStep, fold_history_for_controlled, decode_history_transition_controlled, decode_history_envelope_controlled, copy_history_trunk, copy_history_text, copy_history_text_parts, copy_history_bytes, copy_history_payload, history_envelope_id_controlled,
    decode_history_transition, encode_history_transition, fold_history, fold_history_for, history_transition_envelope, history_transition_from_envelope, history_transition_id, is_history_transition, trunk_alternative_id, ViewerHead, HistoryShape, HistoryTransitionKind, FoldAlternative, FoldChange, FoldCheckpoint, FoldEdit, HistoryFold, HistoryTransition,
    Author, TransitionCheckpoint, TransitionPin, EffectiveSupersession, InputReplacement, HistoryLoad, HistoryLoadHeader, peek_history_load, HistoryInputDrafts, SupersededInput, TransitionSupersede, MemberEvent, split_member_event, join_member_event, HISTORY_MEMBERS_TAG, MEMBER_PARTS_MAXIMUM, HISTORY_TRANSITION_SCHEMA, SUPERSEDE_PAYLOAD_MAX_BYTES, SUPERSEDE_SCOPE_MAX_BYTES,
};
pub use crate::channel::{decode_document_files, encode_document_files, ChunkedReadJoin, ChunkedReadRefusal, ChunkedValue, CHUNKED_READ_BYTES, CHUNKED_READ_IDLE_COMMANDS, CHUNKED_READ_TOTAL_MAX_BYTES};
pub use crate::channel::{
    admit_guest_channel_version, CHANNEL_MISMATCH_CODE, app_frame_reply_prefix, AppFrameReplyPrefix, decode_app_frame, decode_document_archive_bytes, document_archive_of_pair, encode_app_command, encode_app_frame, encode_document_archive_bytes, encode_local_interaction_query_frame_into, encode_local_interaction_query_frame_ref_into, AppCommand, AppFrame, AppEmitFrameView, AppEmitFrameWireCursor, AppEmitFrameWireProgress, ChildHeadPackEntry, ChildPackEntry, DecodedAppCommandOwner, DocumentArchiveArtifactRef,
    AppDocumentIdentity, DocumentArchiveLoadHost, DocumentArchiveLoadOutcome, DocumentArchiveLoadRefusal, DocumentArchiveLoadState, DocumentArchiveLoadStatus, DocumentArchiveLoadStep, DocumentArchiveOwnerRef, DocumentArchivePack, document_archive_extent, record_document_archive_extent, grow_document_archive_extent, limit_document_archive_extent, document_archive_full_percent, admit_document_archive_growth, MediaExportHandleWire, MediaExportStateWire, OwnedDocumentMemberPackEntry, PagedAppCommandDecodeCursor, PresenceCommandCursor, WindowConfigPackEntry, CHANNEL_VERSION, DOCUMENT_ARCHIVE_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS,
};
pub use crate::command::{
    RetainedMutation, RetainedMutationPreparation, RetainedMutationLeaf, RetainedMutationLeafPreparation, RetainedMutationOwner, RetainedMutationCloseContext, RetainedFieldPreparation,    RetainedFieldChange, RetainedRecordChange, RetainedRecordChangeField, RetainedRecordFieldChange, RetainedRecordChangeOwner, boxed_record_field, RetainedByteSpan, RetainedKeyLookup, RetainedKeyedRow, RetainedKeyMatch, RetainedRowPatch, RetainedRowPatchFields, RetainedPatchSource, RetainedDiagnosticSpec, RetainedDiagnosticTarget, RetainedDiagnosticPreparation, RetainedDiagnosticList, RetainedDiagnosticPart, TextReadView, RetainedMutationDecisionStep, RetainedMutationInverseStep, RetainedMutationDecision, RetainedDiff, RetainedDiffFragment, RetainedRowPatchApply, RetainedDiffApply, RetainedDiffOwner, RetainedDiffAdmission, RetainedDiffPreflightAdvance, RetainedDiffPreflightStep, retained_diff_birth_demand, begin_retained_diff, preflight_retained_diff_into, recover_preflight_retained_diff_into, commit_retained_diff, retained_mutation_birth_demand, begin_retained_mutation, decide_retained_mutation_into, recover_decide_retained_mutation_into, inverse_retained_mutation_into, recover_inverse_retained_mutation_into, retained_mutation_demand_fits,
};
pub use crate::command::{
    apply_diff_cold, apply_diff_cold_into, indexed_apply, is_approved_verb, mutation_descriptor, mutation_input_schema_failures, mutation_label_failures, mutation_payload_round_trip_failures,
    named_apply, outcome_code_level, plan_of,
    register_mutation_descriptor, register_mutation_descriptors, str_eq, validate_mutation_leaf_descriptor, validate_mutation_leaf_descriptor_roster, validate_mutation_leaf_descriptor_roster_uniqueness, validate_mutation_leaf_source, worst_level,
    ColdMutation, ColdMutationDiff, ColdDiffAlgebra, ColdMutationKind, ColdCompositeMutationKind, ApplyCapability, PreparedField, CollectionDiff, CommandOutcome, CompositeMutationKind, DiffAlgebra, DiffRegions, Edit, ForeignStep, ForeignStepSource, ForeignTarget, Identified, IndexedTripleDiff, Inference, InferenceFieldSpec, InferenceChildren, InferenceSpec, inference_child, ItemPatch, Mutation,
    MutationApplyError, MutationApplyResult, MutationComposition, MutationDescriptor, MutationDescriptorError, MutationDescriptorRegistry, MutationDiff, MutationDiffParticipation, MutationDomainOperation, MutationEvent, MutationInvertibility,
    MutationKind, MutationLanguageSurface, MutationLeaf, MutationLeafDescriptor, MutationLeafDescriptorRosterValidationError, MutationLeafDescriptorValidationError, MutationLeafSourceScope, MutationLeafSourceValidationError, MutationMessage,
    MutationMeta, MutationOrigin, MutationOutcome, MutationOutcomeClass, MutationOwnerLayout, MutationSourceProvenance, CompiledMutationInputDefinitions, CompiledMutationInputError, MutationUpcaster, NamedTripleDiff, OutcomeCode, Patchable, PlanError, PlanStep, Planner, SemanticDescriptor,
    SemanticMutation, TouchedPaths, TransactionRef, ValidatedMutationLeafSourceScope, APPLY_OUTCOME_CODE_PREFIX, APPROVED_VERBS, MAX_PLAN_DEPTH, OUTCOME_CODES,
};
#[cfg(any(test, feature = "mutation-testing"))]
pub use crate::command::mutation_fixture_ops;
pub use protocol::{hold_for_step, mutation_step, take_held, MutationAdmission, MutationMessageLedgerRetirement, MutationStep};
pub use crate::conflict::{Conflict, ConflictId, ConflictKind, ConflictResolution, ConflictStatus, DispatchReport, EditMessages, MergeReport, MutationReplayOutcome, ReplayReport};
pub use crate::wire::{
    borrow_presence_metadata, BorrowedPresenceMetadata, BorrowedPresenceInteraction, BorrowedPresenceDomain, BorrowedPresenceStrings, decode_client_frame, decode_presence_peer, decode_server_frame, encode_client_frame, encode_presence_peer, encode_server_frame, AckStage, ApplyOutcome, BlobAddress, BlobEncoding, BlobReply, BlobRequest, BLOB_BYTES_MAXIMUM, BLOB_GET_MAXIMUM, BLOB_MISSING_REFUSAL_CODE, BLOB_QUERY_MAXIMUM, Bootstrap, ClientFrame, Lane, PresencePeer, PresenceToolRun, PresenceToolRunState, PresenceUi, PresenceViewKind, PresenceWindowView, PRESENCE_PEER_WIRE_LIMITS_V1,
    ServerFrame,
};
pub use crate::wire::LOCAL_ACTOR_ID;
pub use protocol::actor_person;
pub use protocol::{BlobReference, ByteReference, ImageReference, StoredReference, ENVELOPE_REFERENCES_MAXIMUM_BYTES};
pub use {crate::wire::read_f64, crate::wire::read_str, crate::wire::read_varint_u64, crate::wire::write_f64, crate::wire::write_str, crate::wire::write_varint_u64, crate::wire::ActorId, crate::wire::ArtifactId, crate::wire::ArtifactVersion, crate::wire::HybridLogicalTimestamp, crate::wire::MergePolicy, crate::wire::MutationId, crate::wire::PayloadHash, crate::wire::SchemaId, crate::wire::SchemaVersion, crate::wire::UndoPolicy};
use semio_framework_schema_state::StateClass;
//#endregion 🔖️Reexports

//#region 🔖️Compile
/// 🎬️ Ops text -> `.spr` binary, the bidirectional law `protocol_cli compile`/`decompile` exercise.
pub async fn compile_ops(ops: &str, options: &EncodeOptions) -> Result<Vec<u8>, ProtocolError> {
    encode_history(&parse_ops_text(ops)?, options).await
}

/// 🎬️ `.spr` binary -> ops text, the inverse of `compile_ops`.
pub async fn decompile_ops(bytes: &[u8], options: &DecodeOptions) -> Result<String, ProtocolError> {
    print_ops_text(&decode_history(bytes, options).await?)
}
//#endregion 🔖️Compile

//#region 🔖️Sync
/// 🔗️ Zero-copy: one contiguous borrowed byte span of whole record frames covering an edit-ordinal
/// range — itself a valid record stream, shippable as-is in a binary backbone/semio_hub frame.
pub struct RecordSlice<'a> {
    pub bytes: &'a [u8],
    pub first_edit_ordinal: u64,
    pub last_edit_ordinal: u64,
    pub count: u64,
}

/// 🔗️ Extracts the minimal contiguous byte span (over the file's trusted, recovered prefix) that
/// starts at the first `REC_EDIT` frame with ordinal `ordinals.start` and ends right after the
/// `REC_EDIT` frame with ordinal `ordinals.end - 1`. Any non-edit frames physically interleaved
/// between those two edits (dictionary deltas, commits, ...) are included verbatim since the
/// result must stay a byte-exact, re-parseable record stream; frames strictly before the first
/// target edit (e.g. an earlier dictionary base) are NOT included — a recipient shipping a slice
/// over the wire is assumed to already hold that earlier context (this crate's own choice, the
/// contract leaves exact slice bounds unspecified).
pub async fn extract_range<'a>(protocol_bytes: &'a [u8], ordinals: std::ops::Range<u64>) -> Result<RecordSlice<'a>, ProtocolError> {
    if ordinals.start >= ordinals.end {
        return Err(ProtocolError::Malformed { what: "extract_range ordinals", offset: 0, detail: "range must be non-empty (start < end)".to_string() });
    }
    let recovery = crate::format::recover(&protocol_bytes, &ProtocolLimits::default(), RecoveryMode::LastCommit).await?;
    let trusted = &protocol_bytes[..recovery.bytes_recovered as usize];

    let mut cursor = FrameCursor::new(trusted, crate::format::HEADER_SIZE as u64).await;
    let mut ordinal = 0u64;
    let mut start_offset: Option<u64> = None;
    let mut end_offset: Option<u64> = None;
    while let Some(frame) = cursor.next_frame().await? {
        if frame.kind == crate::REC_EDIT {
            if start_offset.is_none() && ordinal >= ordinals.start {
                start_offset = Some(frame.offset);
            }
            if ordinal == ordinals.end - 1 {
                end_offset = Some(frame.offset + frame.frame_len().await);
                break;
            }
            ordinal += 1;
        }
    }

    let (start, end) = match (start_offset, end_offset) {
        (Some(s), Some(e)) => (s, e),
        _ => return Err(ProtocolError::Malformed { what: "extract_range ordinals", offset: 0, detail: format!("requested range {}..{} exceeds the file's {ordinal} recovered edits", ordinals.start, ordinals.end) }),
    };
    Ok(RecordSlice { bytes: &trusted[start as usize..end as usize], first_edit_ordinal: ordinals.start, last_edit_ordinal: ordinals.end - 1, count: ordinals.end - ordinals.start })
}

/// 🔐️ Content-integrity check for a `RecordSlice`'s bytes against a caller-supplied expected digest.
///
/// 🎯️ Design choice: the contract does not pin an exact algorithm for a slice-level chain (the
/// commit-chain algorithm in `protocol_format` is rooted in a specific prior commit's
/// `chain_hash`, which a mid-stream `RecordSlice` does not carry). This crate reuses that same
/// `digest_i = blake3(full frame bytes)` primitive, folding every frame's digest in the slice into
/// one `blake3(digest_1 || .. || digest_k)` value — i.e. the same shape as a commit's chain_hash,
/// but rooted at nothing (no `chain_{n-1}` prefix) since a slice is deliberately position-agnostic.
/// A caller (e.g. a semio_hub relaying a `RecordSlice`) computes this once at the source and ships the
/// digest alongside the bytes; the receiver calls `verify_slice` to detect any in-transit tamper.
pub async fn verify_slice(slice: &[u8], expected_chain: &[u8; 32]) -> Result<(), ProtocolError> {
    let computed = slice_content_chain(slice).await?;
    if &computed == expected_chain {
        Ok(())
    } else {
        Err(ProtocolError::Malformed { what: "record slice chain", offset: 0, detail: "computed content chain does not match expected_chain".to_string() })
    }
}

/// 🔐️ Shared by `verify_slice` and this crate's own tests: folds every frame's `blake3(full frame
/// bytes)` digest in `slice` into one combined digest, in frame order.
async fn slice_content_chain(slice: &[u8]) -> Result<[u8; 32], ProtocolError> {
    let hasher = crate::format::Blake3Hasher;
    let mut cursor = FrameCursor::new(slice, 0).await;
    let mut concat = Vec::new();
    while let Some(frame) = cursor.next_frame().await? {
        let frame_bytes = &slice[frame.offset as usize..(frame.offset + frame.frame_len().await) as usize];
        concat.extend_from_slice(&hasher.hash(frame_bytes));
    }
    Ok(hasher.hash(&concat))
}

/// 🧭️ Decodes just enough of a `.spr` file (trusted prefix + a full `HistoryLog` decode and fold) to
/// report its current sync-relevant frontier: document identity, the latest edit, every folded
/// alternative's head, and the commit chain's current tip.
///
/// 🎯️ Design choice: `AlternativeHead.checkpoint_id` is the LAST id of the folded alternative's
/// checkpoint chain; its `head_edit_ordinal` is the highest edit ordinal reachable through that
/// checkpoint's changes. An alternative with no checkpoints, or a document with no edits, reports
/// ordinal `0` / an empty edit id (matching a fresh `HistoryAppender::begin`).
pub async fn content_frontier(protocol_bytes: &[u8]) -> Result<FrontierSummary, ProtocolError> {
    let decode_options = DecodeOptions::default();
    let log = decode_history(protocol_bytes, &decode_options).await?;
    let fold = log.fold()?;
    let recovery = crate::format::recover(&protocol_bytes, &decode_options.limits, RecoveryMode::LastCommit).await?;

    let (head_edit_ordinal, head_edit_id) = match log.edits.last() {
        Some(edit) => ((log.edits.len() - 1) as u64, edit.id.clone()),
        None => (0, String::new()),
    };

    let chain_hash = if recovery.last_commit_seq == 0 {
        crate::format::Blake3Hasher.hash(&protocol_bytes[..crate::format::HEADER_SIZE])
    } else {
        let mut cursor = FrameCursor::new(protocol_bytes, recovery.last_commit_offset).await;
        let frame = cursor.next_frame().await?.ok_or_else(|| ProtocolError::Malformed { what: "commit frame", offset: recovery.last_commit_offset, detail: "expected a commit frame at the recovered offset".to_string() })?;
        crate::format::parse_commit_payload(frame.payload().await)?.chain_hash
    };

    let ordinal_of: std::collections::HashMap<&str, u64> = log.edits.iter().enumerate().map(|(ordinal, edit)| (edit.id.as_str(), ordinal as u64)).collect();
    let alternatives = fold.lines().map(|(id, checkpoint_ids)| alternative_head(&fold, &ordinal_of, id, checkpoint_ids)).collect();

    Ok(FrontierSummary { document_id: log.doc_id, head_edit_ordinal, head_edit_id, alternatives, last_commit_seq: recovery.last_commit_seq, chain_hash })
}

/// 🧭️ See `content_frontier`'s design-choice note for the derivation this implements.
fn alternative_head(fold: &HistoryFold, ordinal_of: &std::collections::HashMap<&str, u64>, alternative_id: &str, checkpoint_ids: &[String]) -> AlternativeHead {
    let checkpoint_id = checkpoint_ids.last().cloned().unwrap_or_default();
    let head_edit_ordinal = fold
        .checkpoints
        .iter()
        .find(|checkpoint| checkpoint.id == checkpoint_id)
        .map_or(0, |checkpoint| {
            checkpoint.change_ids.iter().filter_map(|change_id| fold.changes.iter().find(|change| &change.id == change_id)).flat_map(|change| change.edit_ids.iter()).filter_map(|edit_id| ordinal_of.get(edit_id.as_str()).copied()).max().unwrap_or(0)
        });
    AlternativeHead { alternative_id: alternative_id.to_string(), checkpoint_id, head_edit_ordinal }
}
//#endregion 🔖️Sync

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
