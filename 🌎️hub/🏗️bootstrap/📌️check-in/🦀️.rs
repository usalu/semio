//! 📌️ `check_in` — checkpoint publication and document check-in.
//!
//! Carved out of `🏗️bootstrap/🦀️.rs`; mounted from its root with `#[path]`.

use axum::body::Bytes;
use axum::extract::{OriginalUri, Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use directory::os_directory;
use directory::os_directory::{ArtifactFrontier, ArtifactHash, DocumentCheckInPhaseV1, DocumentCheckInRefusalV1, DocumentCheckInStatusV1, DocumentCheckInV1, EditedArtifactFrontierV1, DirectoryActor, DirectoryActorKind, DocumentDescriptor, DocumentOpenPlanErrorCodeV1, PublishedArtifactCheckpoint};
use directory::os_directory::io::binary::descriptor_digest::descriptor_digest_v1;
use futures::{SinkExt, StreamExt};
use protocol::{MutationEnvelope, ServerFrame};
use semio_framework_async_slots::ShardedMap;
use semio_framework_hash::Sha256;
use semio_framework_trace::record::{TraceLevel, TraceOutcome, TraceRecord};
use semio_hub_artifact_authority::chunk_cas::{ArtifactChunkBlobStore, ArtifactChunkCasStorage};
use semio_hub_artifact_creation::ArtifactCreationCommitAuthorityV1;
use semio_hub_artifact_checkin::{check_in_refusal_of_authority_error, CheckInMaterialization, DocumentCheckInAdmission, DocumentCheckInJob, DocumentCheckInKey, ReplayingArtifactAuthority, DOCUMENT_CHECK_IN_STALL_BOUND_MS};
use semio_hub_artifact_authority::{AuthorityError, AuthorityLimits, CheckpointPublicationOrchestrator, OperationContext, VerifiedCheckpointPublisher};
use directory::os_directory::access_policy::DirectoryAccessActionV1;
use semio_hub_directory_contract::model::{CheckpointPublicationClaimV1, CheckpointPublicationCompletionV1, CheckpointPublicationDispositionV1, NewCheckpointPublicationClaimV1};
use directory::os_directory::DocumentScope;
use semio_hub_directory::DocumentDirectory;
use semio_hub_directory_service::HubVerifiedCheckpointPublisher;
use semio_hub_directory_contract::{IdentityVerificationControl, LocalBootstrapTransport};
use semio_hub_inference_runtime_contract::GisMapApprovalIngressAuthorityV1;
use semio_hub_lag_rebootstrap::{RebootstrapContext, RebootstrapError, RebootstrapTransferControl, REBOOTSTRAP_DEADLINE_MS};
use std::sync::{Arc, Weak, atomic::AtomicBool};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::broadcast;
use semio_hub_runtime::support::now_ms;
use semio_hub_runtime::presence::{db_artifact_id, db_core_document_id};
use semio_hub_state::HubState;
use semio_hub_ledgers::socket_grants::{SocketAudienceV1, SocketSubjectV1, SocketBindingValidityV1};
use semio_hub_session_routes::guard::access_permits_in_space;
use semio_hub_ledgers::access_grants::socket_issue_bearer;
use semio_hub_session_routes::access_grants::authenticate_document_credential;
use semio_hub_session_routes::directory_commands::resolve_bearer_user;
use db::storage::PayloadStorage as _;
use server::storage::SessionStore as _;
use semio_hub_route_models::check_in::{CheckInClaimGuardV1, CheckInEndV1, AuthorityPairControlV1, check_in_ledger_point, check_in_refusal_of_ledger_error, check_in_status_response, ledger_artifact_frontier};

#[path = "📥️ordinary/🦀️.rs"]
mod ordinary;

//#region 🔖️Rest
//#region 📌️CheckIn

/// 🔒️ Publishes a Check In candidate only while the author still writes, the descriptor is the one it
/// was materialized against, and the active checkpoint is still its parent; completes the durable
/// claim in the same directory transaction as the checkpoint event.
struct FencedCheckInPublisherV1 {
    state: HubState,
    subject: SocketSubjectV1,
    audience: SocketAudienceV1,
    scope: DocumentScope,
    descriptor: DocumentDescriptor,
    parent: PublishedArtifactCheckpoint,
    completion: CheckpointPublicationCompletionV1,
}

impl FencedCheckInPublisherV1 {
    pub(crate) fn changed() -> AuthorityError {
        AuthorityError::Publication("check-in authority changed".into())
    }

    async fn authority_is_current(&self) -> Result<bool, AuthorityError> {
        if self.subject.revalidate(self.state.directory.as_ref(), &self.audience, now_ms()).await != SocketBindingValidityV1::Active {
            return Ok(false);
        }
        let descriptor = self.state.directory.get_document_descriptor(&self.scope).await.map_err(|_| Self::changed())?;
        let current = self.state.directory.get_active_artifact_checkpoint(&self.scope).await.map_err(|_| Self::changed())?;
        Ok(descriptor.as_ref() == Some(&self.descriptor) && current.as_ref().map(|checkpoint| checkpoint.checkpoint_id) == Some(self.parent.checkpoint_id))
    }
}

impl VerifiedCheckpointPublisher for FencedCheckInPublisherV1 {
    async fn reserve(&self, plan: &semio_hub_artifact_authority::chunk_cas::ArtifactCasOwnershipPlanV1, context: &OperationContext<'_>) -> Result<semio_hub_artifact_authority::chunk_cas::ArtifactCasReservation, AuthorityError> {
        context.checkpoint()?;
        if !self.authority_is_current().await? {
            return Err(Self::changed());
        }
        HubVerifiedCheckpointPublisher::new(self.state.directory_service.clone(), self.state.artifact_cas.clone(), "system:check-in").reserve(plan, context).await
    }

    async fn publish_reserved(&self, checkpoint: &os_directory::ArtifactCheckpoint, reservation: &semio_hub_artifact_authority::chunk_cas::ArtifactCasReservation, context: &OperationContext<'_>) -> Result<(), AuthorityError> {
        context.checkpoint()?;
        let authorization = tokio::time::timeout(std::time::Duration::from_secs(2), self.state.socket_binding_gates.share_record(&self.subject, &self.audience)).await.map_err(|_| Self::changed())?;
        let document_write = tokio::time::timeout(std::time::Duration::from_secs(2), self.state.socket_binding_gates.document_write(&self.scope).lock_owned()).await.map_err(|_| Self::changed())?;
        context.checkpoint()?;
        if !self.authority_is_current().await? || checkpoint.scope != self.scope || checkpoint.parent_checkpoint_id != Some(self.parent.checkpoint_id) {
            return Err(Self::changed());
        }
        let mut completion = self.completion.clone();
        completion.checkpoint_id = checkpoint.checkpoint_id;
        completion.completed_at = i64::try_from(context.now_ms()).map_err(|_| Self::changed())?;
        let result = self
            .state
            .directory_service
            .publish_reserved_artifact_checkpoint_and_complete_checkpoint_publication(DirectoryActor { kind: DirectoryActorKind::System, id: "system:check-in".into() }, checkpoint.clone(), reservation.clone(), completion, context.now_ms())
            .await
            .map(|_| ())
            .map_err(|_| AuthorityError::Publication("check-in completion failed".into()));
        drop(document_write);
        drop(authorization);
        result
    }
}

/// 📌️ Runs one admitted Check In to its terminal status: read the active checkpoint and its pair,
/// read the committed ledger from its baseline to the named head, fold it through the package codec,
/// and publish the result behind the author/descriptor/active-checkpoint fence. A monitor revalidates
/// the author every 50 ms and revokes the job the moment write access is lost.
/// 📌️ Tallies one committed batch for the checkpoint policy and, when it reaches the policy, starts the policy Check In
/// of the document on behalf of `subject` in the background.
pub(crate) fn observe_checkpoint_policy(state: &HubState, scope: &DocumentScope, subject: &SocketSubjectV1, handle: &db::ArtifactHandle, envelopes: &[MutationEnvelope]) {
    let payload_bytes = envelopes.iter().map(|envelope| (envelope.diff.payload.len() + envelope.inverse.payload.len()) as u64).sum();
    if state.checkpoint_policy.observe(scope, envelopes.len() as u64, payload_bytes, state.readiness.features.checkpoint_policy) {
        tokio::spawn(run_policy_check_in(state.clone(), subject.clone(), scope.clone(), handle.clone()));
    }
}

/// 📌️ The checkpoint policy's Check In: `subject` — the author whose batch reached the policy, still allowed to check
/// in — checks `scope` in at its committed head through the ordinary claim, fold and fenced publication; answers the
/// job's terminal status (`None` when it could not start: no author session, no head, a claim of the same head exists).
pub async fn run_policy_check_in(state: HubState, subject: SocketSubjectV1, scope: DocumentScope, handle: db::ArtifactHandle) -> Option<DocumentCheckInStatusV1> {
    let status = start_policy_check_in(&state, subject, &scope, &handle).await;
    state.checkpoint_policy.finish(&scope);
    status
}

async fn start_policy_check_in(state: &HubState, subject: SocketSubjectV1, scope: &DocumentScope, handle: &db::ArtifactHandle) -> Option<DocumentCheckInStatusV1> {
    let SocketSubjectV1::Session { user_id, .. } = &subject else { return None };
    let user_id = user_id.clone();
    if state.artifact_authority.is_none() || !access_permits_in_space(state, &subject.access_roles(), DirectoryAccessActionV1::DocumentCheckIn, &scope.space_id).await {
        return None;
    }
    let snapshot = handle.checkpoint_publication_snapshot().await.ok()?;
    let head = directory::os_directory::io::binary::artifact_hash::encode_edited_artifact_frontier_v1(&ledger_artifact_frontier(scope, &snapshot)?)?;
    let request_id = os_directory::io::binary::artifact_hash::hex_lower(&Sha256::digest(format!("checkpoint-policy\0{}\0{}\0{}", scope.space_id, scope.document_id, head.head_edit_ordinal).as_bytes()))[..32].to_string();
    let request = DocumentCheckInV1 { schema: os_directory::DOCUMENT_CHECK_IN_SCHEMA_V1.into(), request_id: request_id.clone(), head };
    let source = request.canonical_json()?;
    let command_sha256 = os_directory::io::binary::artifact_hash::hex_lower(&Sha256::digest(source.as_bytes()));
    let key = DocumentCheckInKey { user_id: user_id.clone(), space_id: scope.space_id.clone(), document_id: scope.document_id.clone(), request_id: request_id.clone() };
    let DocumentCheckInAdmission::Owner(job) = state.check_ins.admit(key.clone(), &command_sha256) else { return None };
    let claim = NewCheckpointPublicationClaimV1 { actor_user_id: user_id.clone(), correlation_id: request_id.clone(), command_sha256: command_sha256.clone(), claimed_at: now_ms() };
    if !matches!(state.directory_service.claim_or_read_checkpoint_publication(&claim).await, Ok(CheckpointPublicationClaimV1::Claimed(_))) {
        state.check_ins.forget(&key);
        return None;
    }
    let guard = CheckInClaimGuardV1 { service: state.directory_service.clone(), actor_user_id: user_id, correlation_id: request_id, command_sha256, complete: false };
    let policy = state.readiness.features.checkpoint_policy;
    let mut record = TraceRecord::new("server.document.check-in", TraceOutcome::Started);
    record.level = TraceLevel::Info;
    record.principal = Some(subject.trace_principal());
    record.space = Some(scope.space_id.clone());
    record.artifact = Some(scope.document_id.clone());
    record.detail = Some(format!("checkpoint-policy head={} edits={} payloadBytes={}", request.head.head_edit_ordinal, policy.edits, policy.payload_bytes));
    state.tracer.emit(record);
    run_document_check_in(state.clone(), subject, scope.clone(), request, job.clone(), guard).await;
    Some(job.status())
}

async fn run_document_check_in(state: HubState, subject: SocketSubjectV1, scope: DocumentScope, request: DocumentCheckInV1, job: Arc<DocumentCheckInJob>, mut claim: CheckInClaimGuardV1) {
    let audience = SocketAudienceV1::Document(scope.clone());
    let monitor = tokio::spawn({
        let state = state.clone();
        let subject = subject.clone();
        let audience = audience.clone();
        let job = job.clone();
        async move {
            while !job.is_terminal() {
                if subject.revalidate(state.directory.as_ref(), &audience, now_ms()).await != SocketBindingValidityV1::Active {
                    job.revoke();
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
        }
    });
    let span = state.span("server.document.check-in").principal(subject.trace_principal()).space(scope.space_id.clone()).artifact(scope.document_id.clone());
    let outcome = materialize_and_publish_check_in(&state, &subject, &audience, &scope, &request, &job, &claim).await;
    let mut end_cause = None;
    match outcome {
        Ok((checkpoint_id, parent_checkpoint_id, baseline)) => {
            claim.complete = checkpoint_id != parent_checkpoint_id;
            if !claim.complete {
                claim.release().await;
            }
            job.finish_ready(checkpoint_id, parent_checkpoint_id, baseline);
        }
        Err(CheckInEndV1 { refusal: Some(refusal), cause }) => {
            claim.release().await;
            job.finish_refused(refusal);
            end_cause = cause;
        }
        Err(CheckInEndV1 { refusal: None, cause }) => {
            claim.release().await;
            job.finish_cancelled();
            end_cause = cause;
        }
    }
    monitor.abort();
    let status = job.status();
    match (status.phase, status.refusal) {
        (DocumentCheckInPhaseV1::Ready, _) => span.ok(),
        (DocumentCheckInPhaseV1::Cancelled, _) => span.cancelled("cancelled"),
        (_, refusal) => {
            let code = match refusal {
                Some(DocumentCheckInRefusalV1::UnknownHead) => "unknown-head",
                Some(DocumentCheckInRefusalV1::StaleHead) => "stale-head",
                Some(DocumentCheckInRefusalV1::ActiveCheckpointChanged) => "active-checkpoint-changed",
                Some(DocumentCheckInRefusalV1::LedgerNotReplayable) => "ledger-not-replayable",
                Some(DocumentCheckInRefusalV1::CodecRefused) => "codec-refused",
                Some(DocumentCheckInRefusalV1::AuthorityChanged) => "authority-changed",
                Some(DocumentCheckInRefusalV1::Unavailable) | None => "unavailable",
            };
            span.refused(&end_cause.map_or_else(|| code.to_string(), |cause| format!("{code}: {cause}")));
        }
    }
}

async fn materialize_and_publish_check_in(
    state: &HubState,
    subject: &SocketSubjectV1,
    audience: &SocketAudienceV1,
    scope: &DocumentScope,
    request: &DocumentCheckInV1,
    job: &Arc<DocumentCheckInJob>,
    claim: &CheckInClaimGuardV1,
) -> Result<(ArtifactHash, ArtifactHash, EditedArtifactFrontierV1), CheckInEndV1> {
    let refuse = |error: AuthorityError| CheckInEndV1 { refusal: check_in_refusal_of_authority_error(&error), cause: Some(error.to_string()) };
    let context = OperationContext::stall_bounded(DOCUMENT_CHECK_IN_STALL_BOUND_MS, AuthorityLimits::maximum(), job.as_ref()).map_err(refuse)?;
    job.advance(DocumentCheckInPhaseV1::Materializing, 0);
    if state.artifact_authority.is_none() { return Err(Some(DocumentCheckInRefusalV1::Unavailable).into()) }
    let head = directory::os_directory::io::binary::artifact_hash::decode_edited_artifact_frontier_v1(&request.head).ok_or(Some(DocumentCheckInRefusalV1::UnknownHead))?;
    let descriptor = match state.directory.get_document_descriptor(scope).await {
        Ok(Some(descriptor)) => descriptor,
        Ok(None) => return Err(Some(DocumentCheckInRefusalV1::AuthorityChanged).into()),
        Err(_) => return Err(Some(DocumentCheckInRefusalV1::Unavailable).into()),
    };
    let current = match state.directory.get_active_artifact_checkpoint(scope).await {
        Ok(Some(current)) => current,
        Ok(None) | Err(_) => return Err(Some(DocumentCheckInRefusalV1::Unavailable).into()),
    };
    let baseline = &current.baseline_frontier;
    if head == *baseline {
        let parent = current.parent_checkpoint_id.ok_or(Some(DocumentCheckInRefusalV1::Unavailable))?;
        return Ok((current.checkpoint_id, parent, request.head.clone()));
    }
    if head.head_edit_ordinal < baseline.head_edit_ordinal || head.last_commit_seq < baseline.last_commit_seq {
        return Err(Some(DocumentCheckInRefusalV1::StaleHead).into());
    }
    if head.head_edit_ordinal == baseline.head_edit_ordinal || head.last_commit_seq == baseline.last_commit_seq {
        return Err(Some(DocumentCheckInRefusalV1::UnknownHead).into());
    }
    let candidate = materialize_check_in_candidate(state, scope, &descriptor, &current, &head, job.cancellation(), &context, |units| job.advance(DocumentCheckInPhaseV1::Materializing, units)).await?;
    #[cfg(test)]
    if let Some(gate) = state.live_gate.as_ref().filter(|gate| gate.check_in_pause_enabled.load(std::sync::atomic::Ordering::Acquire)) {
        gate.check_in_admitted.add_permits(1);
        gate.check_in_release.acquire().await.expect("check-in test release").forget();
    }
    context.checkpoint().map_err(refuse)?;
    let publisher = FencedCheckInPublisherV1 {
        state: state.clone(),
        subject: subject.clone(),
        audience: audience.clone(),
        scope: scope.clone(),
        descriptor,
        parent: current.clone(),
        completion: CheckpointPublicationCompletionV1 { actor_user_id: claim.actor_user_id.clone(), correlation_id: claim.correlation_id.clone(), command_sha256: claim.command_sha256.clone(), checkpoint_id: ArtifactHash([0; 32]), completed_at: 0 },
    };
    let published = match CheckpointPublicationOrchestrator::new(ArtifactChunkBlobStore::new(state.artifact_cas.clone()), publisher).publish_candidate(candidate, &context).await {
        Ok(published) => published,
        Err(_) if subject.revalidate(state.directory.as_ref(), audience, now_ms()).await != SocketBindingValidityV1::Active => return Err(Some(DocumentCheckInRefusalV1::AuthorityChanged).into()),
        Err(error) => return Err(refuse(error)),
    };
    Ok((published.checkpoint.checkpoint_id, current.checkpoint_id, request.head.clone()))
}

/// 🧬️ Replays the selected durable checkpoint and committed ledger into the exact candidate.
async fn materialize_check_in_candidate(
    state: &HubState,
    scope: &DocumentScope,
    descriptor: &DocumentDescriptor,
    current: &PublishedArtifactCheckpoint,
    head: &ArtifactFrontier,
    cancellation: Arc<AtomicBool>,
    context: &OperationContext<'_>,
    materializing: impl Fn(u64) + Send,
) -> Result<semio_hub_artifact_authority::CheckpointCandidate, CheckInEndV1> {
    let refuse = |error: AuthorityError| CheckInEndV1 { refusal: check_in_refusal_of_authority_error(&error), cause: Some(error.to_string()) };
    let authority = state.artifact_authority.as_ref().ok_or(Some(DocumentCheckInRefusalV1::Unavailable))?;
    let baseline = &current.baseline_frontier;
    context.checkpoint().map_err(refuse)?;
    let pair_control = AuthorityPairControlV1(context.control);
    let pair_context = RebootstrapContext::new(pair_read_deadline(context), &pair_control);
    let active = match state.rebootstrap.active_pair(scope, &pair_context).await {
        Ok(active) => active,
        Err(RebootstrapError::Cancelled) => return Err(None.into()),
        Err(_) => return Err(Some(DocumentCheckInRefusalV1::Unavailable).into()),
    };
    if active.selection.active_checkpoint_id != current.checkpoint_id {
        return Err(Some(DocumentCheckInRefusalV1::ActiveCheckpointChanged).into());
    }
    materializing(1);
    let storage = state.db.storage().await;
    let wal = storage.wal().await;
    let max_payload_bytes = usize::try_from(context.limits().max_operation_bytes).map_err(|_| refuse(AuthorityError::ResourceLimit("operation byte")))?;
    let commits = match db::document::artifact_ledger_tail(&wal, &db_core_document_id(&db_artifact_id(scope)), &check_in_ledger_point(baseline), &check_in_ledger_point(head), Some(max_payload_bytes), cancellation).await {
        Ok(commits) => commits,
        Err(_) if context.is_cancelled() => return Err(None.into()),
        Err(db::DbError::LimitExceeded("ledger tail payload bytes")) => return Err(refuse(AuthorityError::ResourceLimit("operation byte"))),
        Err(error) => return Err(CheckInEndV1 { refusal: check_in_refusal_of_ledger_error(&error), cause: Some(error.to_string()) }),
    };
    drop(wal);
    drop(storage);
    let envelopes = if commits.iter().any(|commit| commit.original_edit.is_some()) {
        let mut commits = commits;
        for commit in &mut commits {
            for row in &mut commit.envelopes {
                row.document_id = protocol::ArtifactId(scope.document_id.as_str().to_owned());
            }
        }
        directory::os_spr::atomic_hub::encode_checkpoint_replay(
            commits.iter().map(|commit| (commit.original_edit.as_ref(), commit.envelopes.as_slice()))
        ).map_err(|error| CheckInEndV1 { refusal: Some(DocumentCheckInRefusalV1::CodecRefused), cause: Some(error.into()) })?
    } else {
        let count = commits.iter().map(|commit| commit.envelopes.len()).sum();
        ordinary::encode_flattened(
            commits.into_iter().map(|commit| commit.envelopes),
            count,
            |output, count| directory::os_spr::write_varint_u64(output, count as u64),
            directory::os_spr::encode_envelope,
            || context.checkpoint().map_err(refuse),
            semio_framework_async::yield_once,
        ).await?
    };
    materializing(2);
    let candidate = authority
        .materialize_check_in(
            CheckInMaterialization { descriptor: descriptor.clone(), scope: scope.clone(), parent_checkpoint_id: current.checkpoint_id, base_pair: active.pair, head: head.clone(), envelopes },
            context,
        )
        .await
        .map_err(refuse)?;
    Ok(candidate)
}

fn pair_read_deadline(context: &OperationContext<'_>) -> u64 {
    let transfer = context.now_ms().saturating_add(REBOOTSTRAP_DEADLINE_MS);
    transfer.min(context.deadline_ms().unwrap_or(transfer))
}

fn original_frontier_matches(scope: &DocumentScope, expected: &ArtifactFrontier, actual: Option<&ArtifactFrontier>, genesis: bool) -> bool {
    expected.document_id == scope.document_id && (actual == Some(expected) || (genesis && expected.is_genesis_for(scope)))
}

pub(crate) struct SessionOriginalBinding {
    live: Weak<semio_hub_ledgers::socket_grants::SocketLiveLeaseV1>,
    scope: DocumentScope,
    descriptor: DocumentDescriptor,
    checkpoint: ArtifactHash,
    frontier: ArtifactFrontier,
    operation: u64,
    capture: bool,
}

fn original_query_identity_matches(actor: &str, link: &str, operation: u64, current_actor: &str, current_link: &str, current_operation: u64) -> bool {
    !actor.is_empty() && actor.len() <= 4096 && !link.is_empty() && link.len() <= 256 && actor == current_actor && link == current_link && operation == current_operation
}

struct SessionOriginalQueryLease {
    binding: SessionOriginalBinding,
    actor: Arc<str>,
    link: Arc<str>,
    authority_taken: bool,
}

/// 🔐️ Owns the live Hub gates until the authenticated actor enters the exact native Source.
struct SessionOriginalQueryAuthority {
    live: Weak<semio_hub_ledgers::socket_grants::SocketLiveLeaseV1>,
    actor: Arc<str>,
    link: Arc<str>,
    source: Option<(semio_framework_job::OriginalSourceBinding, u64)>,
    gates: Option<SessionOriginalGates>,
}

struct SessionOriginalQuerySource<'a> {
    authority: &'a SessionOriginalQueryAuthority,
    source: semio_framework_job::OriginalSourceBinding,
    epoch: u64,
}

impl SessionOriginalQueryAuthority {
    fn admit_host_lease(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Box<dyn semio_plugin_interpreter_imports::OriginalHostLease>>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::RetainedCloneProgress;
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.gates.is_none() { return Err(original_query_source_refusal().into()); }
        let epoch = cx.original_source_epoch().ok_or_else(original_query_source_refusal)?;
        let source = semio_framework_job::OriginalSourceBinding::borrow(cx);
        if let Some((bound, epoch)) = self.source {
            let authority = SessionOriginalQuerySource { authority: self, source: bound, epoch };
            let output = semio_plugin_interpreter_imports::OriginalQueryHostLease::admit(&authority, cx)?;
            if output.is_some() { self.gates.take(); }
            return Ok(output);
        }
        let grant = cx.retained_grant();
        let copy = std::mem::size_of_val(&self.source);
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0
            || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy
        {
            return Ok(None);
        }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
        cx.consume_fuel(1);
        self.source = Some((source, epoch));
        Ok(None)
    }
}

impl semio_plugin_interpreter_imports::OriginalQueryActorAuthority for SessionOriginalQuerySource<'_> {
    fn actor<'a>(&'a self, cx: &semio_framework_job::StepContext<'_>) -> Result<&'a str, semio_framework_job::OriginalTurnFailure> {
        let live = self.authority.live.upgrade().ok_or_else(original_query_source_refusal)?;
        if !original_query_source_matches(self.source, self.epoch, cx, &self.authority.actor, &live.record.actor_id, &self.authority.link, self.source.operation().0)
        { return Err(original_query_source_refusal().into()) }
        Ok(&self.authority.actor)
    }
}

fn original_query_source_matches(source: semio_framework_job::OriginalSourceBinding, epoch: u64, cx: &semio_framework_job::StepContext<'_>, actor: &str, live_actor: &str, link: &str, operation: u64) -> bool {
    source.matches(cx) && !cx.is_cancelled() && cx.original_source_epoch().is_some_and(|current| current >= epoch)
        && original_query_identity_matches(actor, link, operation, live_actor, link, cx.operation().0)
}

fn original_query_source_refusal() -> semio_framework_value::ValueError {
    semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "original query Source or live session changed")
}

impl SessionOriginalQueryLease {
    async fn source_authority(&mut self, state: &HubState, context: &OperationContext<'_>) -> Result<SessionOriginalQueryAuthority, AuthorityError> {
        if self.authority_taken { return Err(original_authority_changed()); }
        let gates = self.binding.revalidate(state, context).await?;
        self.authority_taken = true;
        Ok(SessionOriginalQueryAuthority {
            live: self.binding.live.clone(),
            actor: Arc::clone(&self.actor),
            link: Arc::clone(&self.link),
            source: None,
            gates: Some(gates),
        })
    }

    async fn finish(self, link: &str, state: &HubState, context: &OperationContext<'_>) -> Result<(SessionOriginalBinding, SessionOriginalGates), AuthorityError> {
        let gates = self.binding.revalidate(state, context).await?;
        let live = self.binding.live.upgrade().ok_or_else(original_authority_changed)?;
        if !original_query_identity_matches(&self.actor, &self.link, self.binding.operation, &live.record.actor_id, link, context.serial()) { return Err(original_authority_changed()); }
        Ok((self.binding, gates))
    }
}

struct SessionOriginalGates {
    _document: tokio::sync::OwnedMutexGuard<()>,
    _bindings: Vec<semio_hub_ledgers::socket_grants::SocketBindingGuardV1>,
}

fn original_authority_changed() -> AuthorityError {
    AuthorityError::Publication("document original authority changed".into())
}

impl SessionOriginalBinding {
    async fn revalidate(&self, state: &HubState, context: &OperationContext<'_>) -> Result<SessionOriginalGates, AuthorityError> {
        if self.operation != context.serial() { return Err(original_authority_changed()); }
        context.checkpoint()?;
        let gates = self.current_gates(state).await?;
        context.checkpoint()?;
        Ok(gates)
    }

    pub(crate) async fn check(&self, state: &HubState, context: &OperationContext<'_>) -> Result<(), AuthorityError> {
        self.revalidate(state, context).await.map(drop)
    }

    pub(crate) async fn publish<T>(&self, state: &HubState, send: impl std::future::Future<Output = T>) -> Result<T, AuthorityError> {
        let _gates = self.current_gates(state).await?;
        Ok(send.await)
    }

    /// 🔒️ Rechecks this binding under the exact already-held parent writer; it never reacquires the mutex.
    pub(crate) async fn check_with_member_guard(&self, state: &HubState, guard: &crate::document_socket::member_query::MemberQueryFrontierGuard<'_>, context: &OperationContext<'_>) -> Result<(), AuthorityError> {
        if self.capture || self.operation != context.serial() || !guard.owns_state(state) || guard.scope() != &self.scope { return Err(original_authority_changed()); }
        let live = self.live.upgrade().ok_or_else(original_authority_changed)?;
        if !guard.owns_live(&live) { return Err(original_authority_changed()); }
        let plan = live.record.document_plan.as_deref().ok_or_else(original_authority_changed)?;
        let catalog = state.openable_catalog.as_ref().ok_or_else(original_authority_changed)?;
        if !plan.grant.write || plan.scope != self.scope || plan.descriptor != self.descriptor || catalog.generation_id() != plan.catalog.generation_id { return Err(original_authority_changed()); }
        context.checkpoint()?;
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(2);
        if !guard.is_current(deadline).await { return Err(original_authority_changed()); }
        self.verify_current_with_writer(state).await?;
        if !guard.is_current(deadline).await { return Err(original_authority_changed()); }
        context.checkpoint()
    }

    async fn verify_current_with_writer(&self, state: &HubState) -> Result<(), AuthorityError> {
        let descriptor = state.directory.get_document_descriptor(&self.scope).await.map_err(|_| original_authority_changed())?;
        let checkpoint = state.directory.get_active_artifact_checkpoint(&self.scope).await.map_err(|_| original_authority_changed())?;
        if descriptor.as_ref() != Some(&self.descriptor) || checkpoint.as_ref().map(|row| row.checkpoint_id) != Some(self.checkpoint) {
            return Err(original_authority_changed());
        }
        let handle = state.ensure_document(&db_artifact_id(&self.scope)).await.map_err(|_| original_authority_changed())?;
        let snapshot = handle.checkpoint_publication_snapshot().await.map_err(|_| original_authority_changed())?;
        let head = ledger_artifact_frontier(&self.scope, &snapshot);
        let genesis = self.frontier.is_genesis_for(&self.scope) && snapshot.head_edit_id.is_none()
            && snapshot.frontier.head_seq == 0 && snapshot.frontier.commit_seq == 0 && snapshot.frontier.chain_hash == [0; 32];
        if !original_frontier_matches(&self.scope, &self.frontier, head.as_ref(), genesis) {
            return Err(AuthorityError::InvalidFrontier);
        }
        Ok(())
    }

    async fn current_gates(&self, state: &HubState) -> Result<SessionOriginalGates, AuthorityError> {
        let live = self.live.upgrade().ok_or_else(original_authority_changed)?;
        let bindings = crate::socket_grants::socket_live_authority(state, &live.record, &live.id)
            .await.map_err(|_| original_authority_changed())?;
        if self.capture {
            let subject = &live.record.subject;
            let roles = subject.access_roles();
            if !matches!(subject, SocketSubjectV1::Session { .. })
                || !access_permits_in_space(state, &roles, DirectoryAccessActionV1::DocumentWrite, &self.scope.space_id).await
                || !access_permits_in_space(state, &roles, DirectoryAccessActionV1::BlobWrite, &self.scope.space_id).await
            {
                return Err(original_authority_changed());
            }
        }
        drop(live);
        let document = tokio::time::timeout(std::time::Duration::from_secs(2), state.socket_binding_gates.document_write(&self.scope).lock_owned())
            .await.map_err(|_| original_authority_changed())?;
        self.verify_current_with_writer(state).await?;
        Ok(SessionOriginalGates { _bindings: bindings, _document: document })
    }
}

/// 🧷️ A typed original result held under the live session and document publication gates.
pub(crate) struct SessionOriginalProof {
    pub result: Option<directory::os_store::serialization::ArtifactOriginalQueryResult>,
    pub binding: Arc<SessionOriginalBinding>,
    gates: SessionOriginalGates,
}

/// 📦️ The exact opened payload associated with one live document session and frontier.
pub(crate) struct SessionOriginalSource {
    binding: Arc<SessionOriginalBinding>,
    source: db::storage::DbIoPayloadSource,
}

impl SessionOriginalProof {
    pub(crate) async fn open_payload(self, state: &HubState, context: &OperationContext<'_>, mut progress: impl FnMut(u64, u64)) -> Result<Option<SessionOriginalSource>, AuthorityError> {
        use directory::os_store::serialization::ArtifactOriginalQueryResult;
        let Self { result, binding, gates } = self;
        if binding.operation != context.serial() { return Err(original_authority_changed()); }
        context.checkpoint()?;
        let Some(ArtifactOriginalQueryResult::Available(hash)) = result else { return Ok(None); };
        drop(gates);
        let address = db::ContentHash(hash);
        let mut source = state.db.storage().await.payload().await.open_payload_source(&address).await
            .map_err(|_| AuthorityError::Publication("document original payload is unavailable".into()))?;
        let admitted = async {
            context.checkpoint()?;
            if source.length() > context.limits().max_operation_bytes {
                return Err(AuthorityError::ResourceLimit("original payload bytes"));
            }
            let length = source.length();
            let verified = semio_hub_ledgers::pair_blobs::verify_db_io_payload_source(&address, &mut source, context.limits().max_operation_bytes, |verified| {
                context.checkpoint().map_err(|error| db::DbError::Unavailable(error.to_string()))?;
                progress(verified, length);
                Ok(())
            }).await;
            context.checkpoint()?;
            verified.map_err(|_| AuthorityError::BlobIntegrity("document original source digest"))?;
            drop(binding.revalidate(state, context).await?);
            Ok(())
        }.await;
        if let Err(error) = admitted {
            db::storage::close_db_io_payload_source(source).await
                .map_err(|close| AuthorityError::Store(format!("original payload release failed after {error}: {close}")))?;
            return Err(error);
        }
        Ok(Some(SessionOriginalSource { binding, source }))
    }
}

impl SessionOriginalSource {
    pub(crate) fn length(&self) -> u64 {
        self.source.length()
    }

    pub(crate) async fn read_page(&mut self, state: &HubState, offset: u64, length: u32, context: &OperationContext<'_>) -> Result<db::storage::DbIoPages, AuthorityError> {
        drop(self.binding.revalidate(state, context).await?);
        let mut pages = db::storage::read_db_io_payload_source(&mut self.source, offset, length).await
            .map_err(|_| AuthorityError::Publication("document original page is unavailable".into()))?;
        if let Err(error) = self.binding.revalidate(state, context).await {
            while !pages.terminal_is_empty() {
                pages.close_step().map_err(|close| AuthorityError::Store(format!("original page release failed after {error}: {close}")))?;
                semio_framework_async::yield_once().await;
            }
            return Err(error);
        }
        Ok(pages)
    }

    pub(crate) async fn close(self) -> Result<(), db::DbError> {
        db::storage::close_db_io_payload_source(self.source).await
    }
}

async fn bind_session_original(
    state: &HubState,
    live: Weak<semio_hub_ledgers::socket_grants::SocketLiveLeaseV1>,
    expected: &ArtifactFrontier,
    capture: bool,
    query_link: Option<&str>,
    context: &OperationContext<'_>,
) -> Result<(SessionOriginalBinding, PublishedArtifactCheckpoint, Option<Arc<str>>), AuthorityError> {
    let lease = live.upgrade().ok_or_else(original_authority_changed)?;
    let SocketAudienceV1::Document(scope) = &lease.record.audience else { return Err(original_authority_changed()); };
    if expected.document_id != scope.document_id { return Err(AuthorityError::InvalidFrontier); }
    let scope = scope.clone();
    context.checkpoint()?;
    drop(crate::socket_grants::socket_live_authority(state, &lease.record, &lease.id).await.map_err(|_| original_authority_changed())?);
    drop(lease);
    let descriptor = state.directory.get_document_descriptor(&scope).await.map_err(|_| original_authority_changed())?.ok_or_else(original_authority_changed)?;
    let current = state.directory.get_active_artifact_checkpoint(&scope).await.map_err(|_| original_authority_changed())?.ok_or_else(original_authority_changed)?;
    let binding = SessionOriginalBinding { live, scope, descriptor, checkpoint: current.checkpoint_id, frontier: expected.clone(), operation: context.serial(), capture };
    let gates = binding.revalidate(state, context).await?;
    let actor = if let Some(link) = query_link {
        let live = binding.live.upgrade().ok_or_else(original_authority_changed)?;
        let actor = &live.record.actor_id;
        if !original_query_identity_matches(actor, link, binding.operation, actor, link, context.serial()) { return Err(original_authority_changed()); }
        Some(Arc::from(actor.as_str()))
    } else { None };
    drop(gates);
    Ok((binding, current, actor))
}

/// 📥️ Admits a new original only for a current authenticated document writer.
pub(crate) async fn admit_session_original_capture(
    state: &HubState,
    live: Weak<semio_hub_ledgers::socket_grants::SocketLiveLeaseV1>,
    expected: &ArtifactFrontier,
    context: &OperationContext<'_>,
) -> Result<Arc<SessionOriginalBinding>, AuthorityError> {
    let (binding, _, _) = bind_session_original(state, live, expected, true, None, context).await?;
    Ok(Arc::new(binding))
}

async fn bound_committed_pair(state: &HubState, binding: &SessionOriginalBinding, current: &PublishedArtifactCheckpoint, cancellation: Arc<AtomicBool>, context: &OperationContext<'_>) -> Result<semio_hub_artifact_authority::ArtifactPair, AuthorityError> {
    let expected = &binding.frontier;
    let scope = &binding.scope;
    let changed = original_authority_changed;
    let pair = if expected == &current.baseline_frontier {
        let control = AuthorityPairControlV1(context.control);
        let pair_context = RebootstrapContext::new(pair_read_deadline(context), &control);
        let active = state.rebootstrap.active_pair(scope, &pair_context).await;
        context.checkpoint()?;
        let active = active.map_err(|_| changed())?;
        if active.selection.active_checkpoint_id != current.checkpoint_id { return Err(changed()); }
        active.pair
    } else {
        if expected.head_edit_ordinal <= current.baseline_frontier.head_edit_ordinal || expected.last_commit_seq <= current.baseline_frontier.last_commit_seq { return Err(changed()); }
        let candidate = materialize_check_in_candidate(state, scope, &binding.descriptor, &current, expected, cancellation, context, |_| {}).await;
        context.checkpoint()?;
        let candidate = candidate.map_err(|_| changed())?;
        if candidate.checkpoint.scope != *scope || candidate.checkpoint.baseline_frontier != *expected || candidate.checkpoint.parent_checkpoint_id != Some(current.checkpoint_id) { return Err(changed()); }
        candidate.pair
    };
    Ok(pair)
}

/// 🔒️ A server-materialized committed baseline retained with the exact live parent writer.
pub(crate) struct GuardedParentBase<'a> {
    guard: crate::document_socket::member_query::MemberQueryFrontierGuard<'a>,
    binding: SessionOriginalBinding,
    pair: Option<semio_hub_artifact_authority::ArtifactPair>,
}
impl<'a> GuardedParentBase<'a> {
    /// 📍️ Borrows the retained parent writer and actor frontier.
    pub(crate) fn guard(&self) -> &crate::document_socket::member_query::MemberQueryFrontierGuard<'a> { &self.guard }
    /// 📦️ Moves the exact committed baseline once while this owner keeps the writer.
    pub(crate) fn take_pair(&mut self) -> Option<semio_hub_artifact_authority::ArtifactPair> { self.pair.take() }
    /// 🔄️ Rechecks the same binding and parent writer before a later handoff.
    pub(crate) async fn recheck(&self, state: &HubState, context: &OperationContext<'_>) -> Result<(), AuthorityError> { self.binding.check_with_member_guard(state, &self.guard, context).await }
}

/// 📥️ Captures a server-owned baseline, then acquires and rechecks the exact parent writer before lending it.
pub(crate) async fn prepare_guarded_parent_base<'a>(state: &'a HubState, live: &'a Arc<semio_hub_ledgers::socket_grants::SocketLiveLeaseV1>, handle: &'a db::ArtifactHandle, expected: &ArtifactFrontier, cancellation: Arc<AtomicBool>, context: &OperationContext<'_>) -> Result<GuardedParentBase<'a>, AuthorityError> {
    let (binding, current, _) = bind_session_original(state, Arc::downgrade(live), expected, false, None, context).await?;
    let pair = bound_committed_pair(state, &binding, &current, cancellation, context).await?;
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(2);
    let guard = crate::document_socket::member_query::MemberQueryFrontierGuard::acquire(state, live, handle, deadline).await.ok_or_else(original_authority_changed)?;
    binding.check_with_member_guard(state, &guard, context).await?;
    Ok(GuardedParentBase { guard, binding, pair: Some(pair) })
}

/// 🔎️ Resolves one link from the actual current replay candidate of a live document socket.
pub(crate) async fn query_session_original(
    state: &HubState,
    live: Weak<semio_hub_ledgers::socket_grants::SocketLiveLeaseV1>,
    expected: &ArtifactFrontier,
    link: &str,
    cancellation: Arc<AtomicBool>,
    context: &OperationContext<'_>,
) -> Result<SessionOriginalProof, AuthorityError> {
    use semio_hub_artifact_authority::{TrustedArtifactCatalog, TrustedArtifactIdentity};
    let changed = original_authority_changed;
    if link.is_empty() || link.len() > 256 { return Err(changed()); }
    let (binding, current, actor) = bind_session_original(state, live, expected, false, Some(link), context).await?;
    let mut lease = SessionOriginalQueryLease { binding, actor: actor.ok_or_else(original_authority_changed)?, link: Arc::from(link), authority_taken: false };
    let binding = &lease.binding;
    let scope = &binding.scope;
    let pair = bound_committed_pair(state, binding, &current, cancellation, context).await?;
    let catalog = state.verified_catalog.as_ref().ok_or_else(changed)?;
    let codec = catalog.resolve(&TrustedArtifactIdentity::from_descriptor(&binding.descriptor)).await?;
    let result = if codec.requires_protected_original_query() {
        let prepared = codec.prepare_protected_original_query(pair, &scope.document_id, link, context).await?;
        let mut authority = lease.source_authority(state, context).await?;
        prepared.run(context, move |cx| authority.admit_host_lease(cx)).await?
    } else {
        codec.query_original(pair, &scope.document_id, link, context).await?
    };
    context.checkpoint()?;
    let (binding, gates) = lease.finish(link, state, context).await?;
    Ok(SessionOriginalProof { result, binding: Arc::new(binding), gates })
}

/// 🔐️ The author of one document write: a current space author's session, never a share and never a
/// spectator. `401` for no credential, `403` for a member who may not write.
pub async fn check_in_author(state: &HubState, scope: &DocumentScope, headers: &HeaderMap) -> Result<(SocketSubjectV1, String), StatusCode> {
    let bearer = socket_issue_bearer(headers)?;
    let subject = match authenticate_document_credential(state, scope, &bearer).await {
        Ok((subject, _)) => subject,
        Err(DocumentOpenPlanErrorCodeV1::DeadlineExceeded) => return Err(StatusCode::SERVICE_UNAVAILABLE),
        Err(_) if resolve_bearer_user(state, Some(&bearer)).await.is_some() => return Err(StatusCode::FORBIDDEN),
        Err(_) => return Err(StatusCode::UNAUTHORIZED),
    };
    if !access_permits_in_space(state, &subject.access_roles(), DirectoryAccessActionV1::DocumentCheckIn, &scope.space_id).await {
        return Err(StatusCode::FORBIDDEN);
    }
    let SocketSubjectV1::Session { user_id, .. } = &subject else { return Err(StatusCode::FORBIDDEN) };
    let user_id = user_id.clone();
    Ok((subject, user_id))
}

/// 📌️ `POST /spaces/{space_id}/documents/{document_id}/check-ins` — Check In. The author names
/// one committed head of this document's ledger; the hub materializes the checkpoint from its own
/// log and makes it active. Answers the job's status (`202` while it runs, `200` once terminal); a
/// retry of the same request answers the same job, or after a restart the same durable checkpoint.
pub async fn post_document_check_in(Path((space_id, document_id)): Path<(String, String)>, OriginalUri(uri): OriginalUri, headers: HeaderMap, State(state): State<HubState>, body: Bytes) -> Response {
    if uri.query().is_some() || headers.get_all(axum::http::header::CONTENT_TYPE).iter().count() != 1 || headers.get(axum::http::header::CONTENT_TYPE).and_then(|value| value.to_str().ok()) != Some("application/json") {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let Some(source) = std::str::from_utf8(&body).ok() else { return StatusCode::BAD_REQUEST.into_response() };
    let Some(request) = DocumentCheckInV1::parse_canonical_json(source) else { return StatusCode::BAD_REQUEST.into_response() };
    if request.head.document_id != document_id {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let scope = DocumentScope::new(space_id, document_id);
    let (subject, user_id) = match check_in_author(&state, &scope, &headers).await {
        Ok(author) => author,
        Err(status) => return status.into_response(),
    };
    if state.artifact_authority.is_none() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    let command_sha256 = os_directory::io::binary::artifact_hash::hex_lower(&Sha256::digest(source.as_bytes()));
    let key = DocumentCheckInKey { user_id: user_id.clone(), space_id: scope.space_id.clone(), document_id: scope.document_id.clone(), request_id: request.request_id.clone() };
    let job = match state.check_ins.admit(key.clone(), &command_sha256) {
        DocumentCheckInAdmission::Owner(job) => job,
        DocumentCheckInAdmission::Existing(job) => return check_in_status_response(job.status()),
        DocumentCheckInAdmission::Conflict => return StatusCode::CONFLICT.into_response(),
        DocumentCheckInAdmission::Unavailable => return StatusCode::SERVICE_UNAVAILABLE.into_response(),
    };
    let claim = NewCheckpointPublicationClaimV1 { actor_user_id: user_id.clone(), correlation_id: request.request_id.clone(), command_sha256: command_sha256.clone(), claimed_at: now_ms() };
    match state.directory_service.claim_or_read_checkpoint_publication(&claim).await {
        Ok(CheckpointPublicationClaimV1::Claimed(_)) => {}
        Ok(CheckpointPublicationClaimV1::Existing(record)) if record.disposition == CheckpointPublicationDispositionV1::Completed => {
            let completed = match record.checkpoint_id {
                Some(checkpoint_id) => state.directory.get_artifact_checkpoint(&scope, checkpoint_id).await.ok().flatten(),
                None => None,
            };
            match completed.and_then(|checkpoint| Some((checkpoint.checkpoint_id, checkpoint.parent_checkpoint_id?, directory::os_directory::io::binary::artifact_hash::encode_edited_artifact_frontier_v1(&checkpoint.baseline_frontier)?))) {
                Some((checkpoint_id, parent, baseline)) if baseline == request.head => job.finish_ready(checkpoint_id, parent, baseline),
                _ => {
                    state.check_ins.forget(&key);
                    return StatusCode::CONFLICT.into_response();
                }
            }
            return check_in_status_response(job.status());
        }
        Ok(_) => {
            state.check_ins.forget(&key);
            return StatusCode::CONFLICT.into_response();
        }
        Err(_) => {
            state.check_ins.forget(&key);
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    }
    let guard = CheckInClaimGuardV1 { service: state.directory_service.clone(), actor_user_id: user_id, correlation_id: request.request_id.clone(), command_sha256, complete: false };
    let accepted = job.status();
    tokio::spawn(run_document_check_in(state.clone(), subject, scope, request, job, guard));
    check_in_status_response(accepted)
}

/// 📣️ `GET /spaces/{space_id}/documents/{document_id}/check-ins/{request_id}` — one of the
/// caller's own Check Ins; another author's request id is indistinguishable from an unknown one.
pub async fn get_document_check_in(Path((space_id, document_id, request_id)): Path<(String, String, String)>, OriginalUri(uri): OriginalUri, headers: HeaderMap, State(state): State<HubState>) -> Response {
    if uri.query().is_some() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let scope = DocumentScope::new(space_id, document_id);
    let (_, user_id) = match check_in_author(&state, &scope, &headers).await {
        Ok(author) => author,
        Err(status) => return status.into_response(),
    };
    match state.check_ins.get(&DocumentCheckInKey { user_id, space_id: scope.space_id, document_id: scope.document_id, request_id }) {
        Some(job) => check_in_status_response(job.status()),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// 🛑️ `POST /spaces/{space_id}/documents/{document_id}/check-ins/{request_id}/cancel` — stops
/// the caller's own Check In at its next checkpoint; a published checkpoint is never withdrawn.
pub async fn post_document_check_in_cancel(Path((space_id, document_id, request_id)): Path<(String, String, String)>, OriginalUri(uri): OriginalUri, headers: HeaderMap, State(state): State<HubState>, body: Bytes) -> Response {
    if uri.query().is_some() || !body.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let scope = DocumentScope::new(space_id, document_id);
    let (_, user_id) = match check_in_author(&state, &scope, &headers).await {
        Ok(author) => author,
        Err(status) => return status.into_response(),
    };
    match state.check_ins.get(&DocumentCheckInKey { user_id, space_id: scope.space_id, document_id: scope.document_id, request_id }) {
        Some(job) => {
            job.cancel();
            check_in_status_response(job.status())
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
//#endregion 📌️CheckIn
//#endregion 🔖️Rest

#[cfg(test)]
mod original_frontier_tests {
    use super::*;
    fn frontier(value: &serde_json::Value) -> ArtifactFrontier {
        ArtifactFrontier { document_id: value["document"].as_str().unwrap().into(), head_edit_ordinal: value["ordinal"].as_u64().unwrap(), head_edit_id: value["edit"].as_str().unwrap().into(), last_commit_seq: value["commit"].as_u64().unwrap(), chain_hash: ArtifactHash([value["hash"].as_u64().unwrap() as u8; 32]) }
    }
    #[test]
    fn original_requires_exact_live_frontier() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("original-frontier.json")).unwrap();
        let scope = DocumentScope::new("space", "doc");
        for row in cases["cases"].as_array().unwrap() {
            let expected = frontier(&row["expected"]);
            let actual = (!row["actual"].is_null()).then(|| frontier(&row["actual"]));
            assert_eq!(original_frontier_matches(&scope, &expected, actual.as_ref(), row["genesis"].as_bool().unwrap()), row["allowed"].as_bool().unwrap(), "{}", row["name"]);
        }
    }
    #[test]
    fn original_query_requires_exact_issued_actor_link_and_operation() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("original-query-lease.json")).unwrap();
        for row in cases["cases"].as_array().unwrap() {
            assert_eq!(original_query_identity_matches(row["actor"].as_str().unwrap(), row["link"].as_str().unwrap(), row["operation"].as_u64().unwrap(), row["currentActor"].as_str().unwrap(), row["currentLink"].as_str().unwrap(), row["currentOperation"].as_u64().unwrap()), row["allowed"].as_bool().unwrap(), "{}", row["name"]);
        }
    }

    #[test]
    fn query_actor_fence_requires_the_same_original_source_and_live_actor() {
        use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalSourceBinding};
        use semio_framework_value::RetainedCloneGrant;
        fn clock() -> Option<u64> { Some(1000) }
        let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 8 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(941), Generation(3), grant, clock, 100000, 100000);
        let mut foreign = OriginalJobFixtureCaller::admit(OperationId(941), Generation(3), grant, clock, 100000, 100000);
        let source = caller.turn(grant, |cx| { cx.bind_original_source_epoch(2)?; Ok(OriginalSourceBinding::borrow(cx)) }).unwrap();
        caller.turn(grant, |cx| { cx.bind_original_source_epoch(3)?; assert!(original_query_source_matches(source, 2, cx, "actor", "actor", "link", 941)); assert!(!original_query_source_matches(source, 2, cx, "actor", "other", "link", 941)); assert!(!original_query_source_matches(source, 2, cx, "actor", "actor", "link", 942)); Ok(()) }).unwrap();
        foreign.turn(grant, |cx| { cx.bind_original_source_epoch(3)?; assert!(!original_query_source_matches(source, 2, cx, "actor", "actor", "link", 941)); Ok(()) }).unwrap();
        caller.cancel().cancel_now();
        caller.turn(grant, |cx| { cx.bind_original_source_epoch(4)?; assert!(!original_query_source_matches(source, 2, cx, "actor", "actor", "link", 941)); Ok(()) }).unwrap();
        caller.retire(grant); foreign.retire(grant);
    }

}
