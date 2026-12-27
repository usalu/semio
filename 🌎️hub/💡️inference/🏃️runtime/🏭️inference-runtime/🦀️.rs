//! 🏭️ HubInferenceRuntimeV1: the hub inference authority and its frozen-identity helpers.

use super::*;
use semio_hub_inference_runtime_contract::{InferenceCatalogAuthorityV1, DOCUMENT_GATE_CAPACITY, GisMapApprovalCommitErrorV1, GisMapApprovalCommitRequestV1, GisMapApprovalCommitterV1, GisMapApprovalCommitterFamilyV1, GisMapApprovalCheckpointPublisherV1, GisMapApprovalIngressAuthorityV1, GisMapApprovalOutcomeV1, GisMapApprovalUndoCommitReceiptV1, GisMapApprovalUndoCommitRequestV1, GisMapPreparedUndoCommandV1, InferenceMapBaseV1, InferenceRunAdmissionPauseV1, InferenceOperationAdmissionV1, InferenceProposalV1, InferenceRouteErrorV1, InferenceRunKeyV1, RetainedInferenceRunSupervisorV1, RetainedInferenceRunV1, WORK_UNIT_LIMIT, approval_actor, approval_mutation_id, approval_stamp_v1, document_key, fresh_now_ms, gis_map_storage_refusal, inference_budget};

/// 🏠️ Process-lifetime inference owners shared by every catalogue-bound view.
pub struct HubInferenceProcessOwnerV1 {
    ledger: Arc<InferenceJobLedgerV1>,
    supervisor: Arc<RetainedInferenceRunSupervisorV1>,
    document_gates: Arc<Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>>,
    family: Option<Arc<dyn GisMapApprovalCommitterFamilyV1>>,
    #[cfg(feature = "integration-fixtures")]
    checkpoint_test_gate: Arc<Mutex<Option<Arc<InferenceCheckpointTestGateV1>>>>,
}

impl HubInferenceProcessOwnerV1 {
    /// 🏭️ Owns one ledger, supervisor and retained committer family for the process.
    pub fn new(family: Arc<dyn GisMapApprovalCommitterFamilyV1>) -> Arc<Self> {
        Arc::new(Self { ledger: family.ledger(), supervisor: Arc::new(RetainedInferenceRunSupervisorV1::new()), document_gates: Arc::new(Mutex::new(HashMap::new())), family: Some(family), #[cfg(feature = "integration-fixtures")] checkpoint_test_gate: Arc::new(Mutex::new(None)) })
    }

    /// 🧹️ Reaps completed runs before attempting a bounded admission pause.
    pub async fn reap_finished_runs(&self) -> Result<(), InferenceRouteErrorV1> { self.supervisor.reap_finished_operations().await }

    /// 🧹️ Retires idle retained documents before claiming the catalog publication fence.
    pub async fn drain_idle_documents(&self, current: &HubInferenceRuntimeV1, catalog: Arc<dyn InferenceCatalogAuthorityV1>) -> Result<(), GisMapApprovalCommitErrorV1> {
        if !std::ptr::eq(self, current.owner.as_ref()) || !catalog.matches_binding(current.binding.as_ref()) { return Err(GisMapApprovalCommitErrorV1::Conflict); }
        tokio::time::timeout(std::time::Duration::from_secs(2), current.committer.drain_idle(catalog)).await.map_err(|_| GisMapApprovalCommitErrorV1::Unavailable)?
    }

    /// ⏸️ Pauses new runs when the supervisor has no retained operation. This alone does not establish durable or committer quiescence.
    pub fn try_pause_runs(&self) -> Result<Option<InferenceRunAdmissionPauseV1>, InferenceRouteErrorV1> { self.supervisor.try_pause_runs() }

    /// 🛑️ Pauses run admission and proves the retained family and durable ledger are quiescent.
    /// 🔒️ Call only while holding the current catalog's exclusive publication fence.
    pub fn try_park(&self) -> Result<Option<InferenceRunAdmissionPauseV1>, GisMapApprovalCommitErrorV1> {
        let Some(pause) = self.try_pause_runs().map_err(|_| GisMapApprovalCommitErrorV1::Storage)? else { return Ok(None) };
        let family = self.family.as_ref().ok_or(GisMapApprovalCommitErrorV1::Unavailable)?;
        if !family.try_quiescent()? { return Ok(None); }
        Ok(Some(pause))
    }

    /// ▶️ Resumes a committed pause only after its replacement catalog is current.
    pub fn resume_runs(&self) -> Result<bool, InferenceRouteErrorV1> { self.supervisor.resume_runs() }

    /// ▶️ Ensures runs can be admitted before publishing a replacement under the catalog writer fence.
    pub fn ensure_runs_open(&self) -> Result<bool, InferenceRouteErrorV1> { self.supervisor.ensure_runs_open() }

    /// ⏸️ Reports whether this owner holds a committed run-admission park.
    pub fn runs_are_parked(&self) -> bool { self.supervisor.runs_are_parked() }

    /// 🧬️ Binds a fresh catalogue generation without duplicating process-owned state.
    pub fn bind(self: &Arc<Self>, binding: Arc<VerifiedGisMapArtifactBindingV1>, publisher: Arc<dyn GisMapApprovalCheckpointPublisherV1>, proposals: Arc<dyn MapInferenceProposalBindingV1>) -> Result<HubInferenceRuntimeV1, GisMapApprovalCommitErrorV1> {
        let committer = self.family.as_ref().ok_or(GisMapApprovalCommitErrorV1::Unavailable)?.bind(publisher);
        Ok(HubInferenceRuntimeV1::with_owner(self.clone(), binding, committer, proposals))
    }

    /// 🔚️ Finishes an unused candidate owner without reading its durable ledger or invoking a publisher.
    /// 🔒️ Call only after publication stops and the current catalog has never contained this owner.
    pub fn close_unpublished(&self) -> Result<bool, GisMapApprovalCommitErrorV1> {
        self.supervisor.finish_unpublished().map_err(|_| GisMapApprovalCommitErrorV1::Storage)
    }

    /// 🔚️ Finishes an already parked, quiescent owner without using a retired publisher.
    /// 🔒️ Call only after publication has stopped and the authoritative current catalog has no GIS runtime.
    pub fn close_parked(&self) -> Result<bool, GisMapApprovalCommitErrorV1> {
        let family = self.family.as_ref().ok_or(GisMapApprovalCommitErrorV1::Unavailable)?;
        if !family.try_quiescent()? { return Ok(false); }
        self.supervisor.finish_parked().map_err(|_| GisMapApprovalCommitErrorV1::Storage)
    }

    /// 🧹️ Stops all process-owned workers and joins the one retained committer family.
    pub async fn close(&self, current: &HubInferenceRuntimeV1, catalog: Arc<dyn InferenceCatalogAuthorityV1>) -> Result<(), GisMapApprovalCommitErrorV1> {
        if !std::ptr::eq(self, current.owner.as_ref()) || !catalog.matches_binding(current.binding.as_ref()) { return Err(GisMapApprovalCommitErrorV1::Conflict); }
        self.supervisor.signal_and_join_operations().await.map_err(|error| gis_map_storage_refusal(&error))?;
        current.committer.close(catalog).await
    }
}

/// 🏃️ The hub's only inference authority: frozen binding, ledger, gates, retained cancellation.
pub struct HubInferenceRuntimeV1 {
    pub binding: Arc<VerifiedGisMapArtifactBindingV1>,
    pub ledger: Arc<InferenceJobLedgerV1>,
    owner: Arc<HubInferenceProcessOwnerV1>,
    supervisor: Arc<RetainedInferenceRunSupervisorV1>,
    document_gates: Arc<Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>>,
    pub(super) committer: Arc<dyn GisMapApprovalCommitterV1>,
    pub(super) proposals: Arc<dyn MapInferenceProposalBindingV1>,
    #[cfg(feature = "integration-fixtures")]
    pub(super) checkpoint_test_gate: Arc<Mutex<Option<Arc<InferenceCheckpointTestGateV1>>>>,
}

impl HubInferenceRuntimeV1 {
    /// 🧊️ Binds one process-lifetime runtime to an already-verified GIS Map selection and the registered proposal binding.
    pub fn new(binding: Arc<VerifiedGisMapArtifactBindingV1>, ledger: Arc<InferenceJobLedgerV1>, committer: Arc<dyn GisMapApprovalCommitterV1>, proposals: Arc<dyn MapInferenceProposalBindingV1>) -> Self {
        let owner = Arc::new(HubInferenceProcessOwnerV1 { ledger, supervisor: Arc::new(RetainedInferenceRunSupervisorV1::new()), document_gates: Arc::new(Mutex::new(HashMap::new())), family: None, #[cfg(feature = "integration-fixtures")] checkpoint_test_gate: Arc::new(Mutex::new(None)) });
        Self::with_owner(owner, binding, committer, proposals)
    }

    fn with_owner(owner: Arc<HubInferenceProcessOwnerV1>, binding: Arc<VerifiedGisMapArtifactBindingV1>, committer: Arc<dyn GisMapApprovalCommitterV1>, proposals: Arc<dyn MapInferenceProposalBindingV1>) -> Self {
        Self { binding, ledger: owner.ledger.clone(), supervisor: owner.supervisor.clone(), document_gates: owner.document_gates.clone(), #[cfg(feature = "integration-fixtures")] checkpoint_test_gate: owner.checkpoint_test_gate.clone(), owner, committer, proposals }
    }

    /// 🧪️ Borrows the fixed owner for fixture shutdown.
    #[cfg(feature = "integration-fixtures")]
    pub fn process_owner(&self) -> &Arc<HubInferenceProcessOwnerV1> { &self.owner }

    pub fn binding(&self) -> &Arc<VerifiedGisMapArtifactBindingV1> {
        &self.binding
    }

    pub fn ledger(&self) -> &Arc<InferenceJobLedgerV1> {
        &self.ledger
    }

    pub(super) fn committer(&self) -> &Arc<dyn GisMapApprovalCommitterV1> {
        &self.committer
    }

    pub fn proposals(&self) -> &Arc<dyn MapInferenceProposalBindingV1> {
        &self.proposals
    }

    /// 🧪️ Installs one exact pause at the real native codec checkpoint for physical race laws.
    #[cfg(feature = "integration-fixtures")]
    pub fn install_checkpoint_test_gate(&self, gate: Arc<InferenceCheckpointTestGateV1>) -> Result<(), InferenceRouteErrorV1> {
        let mut selected = self.checkpoint_test_gate.lock().map_err(|_| InferenceRouteErrorV1::Storage)?;
        if selected.is_some() {
            return Err(InferenceRouteErrorV1::Conflict);
        }
        *selected = Some(gate);
        Ok(())
    }

    /// 🧪️ Reaps finished workers and returns the exact retained task count.
    #[cfg(feature = "integration-fixtures")]
    pub async fn retained_operation_count_for_test(&self) -> Result<usize, InferenceRouteErrorV1> {
        self.reap_finished_operations().await?;
        self.supervisor.operations.lock().map(|operations| operations.len()).map_err(|_| InferenceRouteErrorV1::Storage)
    }

    /// 🚧️ Returns the one per-`DocumentScope` async gate every checked phase serializes on.
    pub fn document_gate(&self, scope: &DocumentScope) -> Result<Arc<tokio::sync::Mutex<()>>, InferenceRouteErrorV1> {
        let key = document_key(scope);
        let mut gates = self.document_gates.lock().map_err(|_| InferenceRouteErrorV1::Storage)?;
        if let Some(gate) = gates.get(&key) {
            return Ok(gate.clone());
        }
        if gates.len() >= DOCUMENT_GATE_CAPACITY {
            gates.retain(|_, gate| Arc::strong_count(gate) > 1);
        }
        if gates.len() >= DOCUMENT_GATE_CAPACITY {
            return Err(InferenceRouteErrorV1::Capacity);
        }
        let gate = Arc::new(tokio::sync::Mutex::new(()));
        gates.insert(key, gate.clone());
        Ok(gate)
    }

    pub(super) async fn reap_finished_operations(&self) -> Result<(), InferenceRouteErrorV1> {
        self.supervisor.reap_finished_operations().await
    }

    pub(super) fn install_operation<F, Fut>(&self, receipt: &semio_hub_inference_ledger::InferenceLedgerJobRowV1, identity: &InferenceIdentityV1, now_ms: u64, control: Arc<InferenceOperationControlV1>, task: F) -> Result<InferenceOperationAdmissionV1, InferenceRouteErrorV1>
    where
        F: FnOnce(semio_hub_inference_ledger::InferenceRunClaimV1, oneshot::Receiver<()>, OwnedSemaphorePermit) -> Fut,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let mut operations = self.supervisor.operations.lock().map_err(|_| InferenceRouteErrorV1::Storage)?;
        if let Some(operation) = operations.get(&receipt.job_id) {
            return if operation.key.same_run(&receipt.job_id, &receipt.identity_digest) { Ok(InferenceOperationAdmissionV1::Existing) } else { Err(InferenceRouteErrorV1::Conflict) };
        }
        if self.supervisor.closing.load(Ordering::Acquire) || self.supervisor.runs_paused() {
            return Err(InferenceRouteErrorV1::Unavailable);
        }
        let permit = self.supervisor.capacity.clone().try_acquire_owned().map_err(|_| InferenceRouteErrorV1::Capacity)?;
        let Some(claim) = self.ledger.start(&receipt.job_id, identity, now_ms)? else {
            return Ok(InferenceOperationAdmissionV1::Unclaimed);
        };
        let key = InferenceRunKeyV1 { job_id: receipt.job_id.clone(), identity_digest: receipt.identity_digest.clone(), run_epoch: claim.run_epoch };
        let (start, ready) = oneshot::channel();
        let handle = tokio::spawn(task(claim, ready, permit));
        operations.insert(receipt.job_id.clone(), RetainedInferenceRunV1 { key, control, task: handle });
        Ok(InferenceOperationAdmissionV1::Installed(start))
    }

    /// 🛑️ Interrupts only the exact retained claim already authenticated by its private identity.
    pub(super) fn interrupt_operation(&self, job_id: &str, identity_digest: &str) -> Result<(), InferenceRouteErrorV1> {
        self.supervisor.interrupt_operation(job_id, identity_digest)
    }

    pub(super) fn fresh_now_ms(&self) -> Result<u64, InferenceRouteErrorV1> {
        fresh_now_ms()
    }

    /// 🔍️ Rejects any drift between the frozen job identity and the current server-materialized base.
    pub fn compare_frozen(&self, identity: &InferenceIdentityV1, scope: &DocumentScope, base: &InferenceMapBaseV1) -> Result<(), InferenceRouteErrorV1> {
        compare_frozen_identity(&self.binding.identity(), identity, scope, base)
    }

    /// 🧮️ Runs the frozen native GIS service under the claim's control and derives its sole proposal.
    pub fn infer(
        &self,
        identity: &InferenceIdentityV1,
        job_id: &str,
        base: &InferenceMapBaseV1,
        control: &InferenceOperationControlV1,
        checkpoint: &mut dyn FnMut(u64, u64) -> Result<(), InferenceRouteErrorV1>,
    ) -> Result<InferenceProposalV1, InferenceRouteErrorV1> {
        let _ = identity;
        let mut failure: Option<InferenceRouteErrorV1> = None;
        let run = self.proposals.infer(base.pack.as_slice(), job_id, &inference_budget(), &mut |completed| {
            if let Err(error) = control.checkpoint(completed) {
                failure = Some(error.into());
                return Err(semio_plugin::ArtifactInferenceExecutionError::new("hub.inference.interrupted", "bounded inference interrupted"));
            }
            if let Err(error) = checkpoint(completed, WORK_UNIT_LIMIT) {
                failure = Some(error);
                return Err(semio_plugin::ArtifactInferenceExecutionError::new("hub.inference.interrupted", "bounded inference interrupted"));
            }
            Ok(())
        });
        let run = match run {
            Ok(run) => run,
            Err(MapBindingRefusalV1::Execution) => return Err(failure.unwrap_or(InferenceRouteErrorV1::Invalid)),
            Err(refusal) => return Err(refusal.into()),
        };
        let proposal = InferencePrivateBytesV1::new(run.proposal, PROPOSAL_MAX_BYTES)?;
        let proposal_hash = sha256(proposal.as_slice());
        Ok(InferenceProposalV1 { result: InferencePrivateBytesV1::new(run.result, RESULT_MAX_BYTES)?, proposal, proposal_hash })
    }

    /// ✍️ Rebuilds the sole `CreateRegion` and its inverse server-side and stamps one canonical envelope.
    pub fn server_stamped_command(&self, identity: &InferenceIdentityV1, job_id: &str, base: &InferenceMapBaseV1, proposal_hash: &str, document_clock: Option<protocol::HybridLogicalTimestamp>, now_ms: u64) -> Result<InferencePrivateBytesV1, InferenceRouteErrorV1> {
        let effect = self.proposals.approval_effect(base.pack.as_slice(), job_id, &inference_budget())?;
        if sha256(&effect.forward) != proposal_hash {
            return Err(InferenceRouteErrorV1::Conflict);
        }
        let mutation_id = approval_mutation_id(job_id, proposal_hash);
        let scope = DocumentScope::new(identity.space_id.clone(), identity.document_id.clone());
        let bytes = encode_server_stamped_command_v1(&CanonicalInferenceCommandPartsV1 {
            mutation_id: &mutation_id,
            document_id: &document_key(&scope),
            actor: &approval_actor(identity),
            diff_schema: GIS_DOCUMENT_SCHEMA,
            diff_payload: &effect.forward,
            inverse_schema: GIS_DOCUMENT_SCHEMA,
            inverse_payload: &effect.inverse,
            timestamp: approval_stamp_v1(document_clock, now_ms),
        })?;
        Ok(InferencePrivateBytesV1::new(bytes, semio_hub_inference::command::COMMAND_MAX_BYTES)?)
    }

    /// ↩️ Rebuilds the original fixed-three work and stamps only its exact typed inverse.
    pub(super) fn server_stamped_undo_command(&self, target: &semio_hub_inference_ledger::GisMapApprovalUndoTargetV1, idempotency_key: &str, base: &InferenceMapBaseV1, document_clock: Option<protocol::HybridLogicalTimestamp>, now_ms: u64) -> Result<GisMapPreparedUndoCommandV1, InferenceRouteErrorV1> {
        if sha256(target.original_command.as_slice()) != target.original_command_hash {
            return Err(InferenceRouteErrorV1::Conflict);
        }
        let original = CanonicalInferenceCommandV1::decode(target.original_command.as_slice()).map_err(|_| InferenceRouteErrorV1::Conflict)?;
        let effect = self.proposals.undo_effect(base.pack.as_slice(), original.inverse_payload(), &target.original_job_id)?;
        let original_forward = effect.original_forward;
        let original_inverse = effect.original_inverse;
        let actor = format!("user:{}#session:{}", target.user_id, target.session_id);
        if target.original_mutation_id != approval_mutation_id(&target.original_job_id, &sha256(&original_forward))
            || !original.matches_fixed_three_parent(&target.original_mutation_id, &document_key(&target.scope), &actor, &original_forward, &original_inverse)
        {
            return Err(InferenceRouteErrorV1::Conflict);
        }
        let diff = effect.forward;
        let inverse = effect.inverse;
        let operation_id = sha256(format!("semio.hub.gis-map-approval-undo-operation/v1\0{}\0{idempotency_key}", target.target_id).as_bytes())[..32].to_owned();
        let proposal_hash = sha256(&diff);
        let mutation_id = approval_mutation_id(&operation_id, &proposal_hash);
        let bytes = encode_server_stamped_command_v1(&CanonicalInferenceCommandPartsV1 {
            mutation_id: &mutation_id,
            document_id: &document_key(&target.scope),
            actor: &actor,
            diff_schema: GIS_DOCUMENT_SCHEMA,
            diff_payload: &diff,
            inverse_schema: GIS_DOCUMENT_SCHEMA,
            inverse_payload: &inverse,
            timestamp: approval_stamp_v1(document_clock, now_ms),
        })?;
        let command_hash = sha256(&bytes);
        Ok(GisMapPreparedUndoCommandV1 { operation_id, proposal_hash, mutation_id, command_hash, command: InferencePrivateBytesV1::new(bytes, semio_hub_inference::command::COMMAND_MAX_BYTES)? })
    }

    /// 🧾️ Hands the prepared envelope to the composition transaction and reconciles only its witness.
    pub async fn commit_approval(
        &self,
        identity: &InferenceIdentityV1,
        job_id: &str,
        proposal_hash: &str,
        command: &InferencePrivateBytesV1,
        base: &InferenceMapBaseV1,
        deadline_ms: u64,
        now_ms: u64,
        document_write: Arc<tokio::sync::Mutex<()>>,
        ingress: Arc<dyn GisMapApprovalIngressAuthorityV1>,
    ) -> Result<GisMapApprovalOutcomeV1, InferenceRouteErrorV1> {
        commit_prepared_approval(&self.committer, self.proposals.as_ref(), identity, job_id, proposal_hash, command, base, deadline_ms, now_ms, document_write, ingress).await
    }

    pub(super) async fn commit_undo(
        &self,
        target: &semio_hub_inference_ledger::GisMapApprovalUndoTargetV1,
        idempotency_key: &str,
        prepared: &GisMapPreparedUndoCommandV1,
        base: &InferenceMapBaseV1,
        deadline_ms: u64,
        now_ms: u64,
        document_write: Arc<tokio::sync::Mutex<()>>,
        ingress: Arc<dyn GisMapApprovalIngressAuthorityV1>,
    ) -> Result<GisMapApprovalUndoCommitReceiptV1, InferenceRouteErrorV1> {
        let composed_children = base.composed_children(self.proposals.as_ref())?;
        let actor = format!("user:{}#session:{}", target.user_id, target.session_id);
        self.committer
            .undo(GisMapApprovalUndoCommitRequestV1 {
                composed_children: &composed_children,
                scope: &target.scope,
                actor: &actor,
                target,
                idempotency_key,
                mutation_id: &prepared.mutation_id,
                command_hash: &prepared.command_hash,
                operation_id: &prepared.operation_id,
                proposal_hash: &prepared.proposal_hash,
                command: prepared.command.as_slice(),
                base,
                deadline_ms,
                now_ms,
                document_write,
                ingress,
            })
            .await
            .map_err(|error| match error {
                GisMapApprovalCommitErrorV1::Unavailable => InferenceRouteErrorV1::CommitUnavailable,
                GisMapApprovalCommitErrorV1::Rejected => InferenceRouteErrorV1::Denied,
                GisMapApprovalCommitErrorV1::Conflict => InferenceRouteErrorV1::Conflict,
                GisMapApprovalCommitErrorV1::Capacity => InferenceRouteErrorV1::Capacity,
                GisMapApprovalCommitErrorV1::Storage => InferenceRouteErrorV1::Storage,
            })
    }
}

/// 🔍️ Compares one frozen binding plus scope, document, frontier and base-pack digest, exactly.
pub fn compare_frozen_identity(frozen: &semio_hub_inference::schema::InferenceBindingIdentityV1, identity: &InferenceIdentityV1, scope: &DocumentScope, base: &InferenceMapBaseV1) -> Result<(), InferenceRouteErrorV1> {
    if identity.binding != *frozen {
        return Err(InferenceRouteErrorV1::Conflict);
    }
    identity.validate()?;
    if identity.space_id != scope.space_id
        || identity.document_id != scope.document_id
        || identity.descriptor_digest != base.descriptor_digest
        || identity.head_ordinal != base.frontier.head_edit_ordinal
        || identity.head_edit_id != base.frontier.head_edit_id
        || identity.last_commit_seq != base.frontier.last_commit_seq
        || identity.input_hash != base.digest()
    {
        return Err(InferenceRouteErrorV1::Conflict);
    }
    Ok(())
}

/// 🧾️ Publishes one prepared envelope and reconciles the outbox only against its real WAL witness.
#[allow(clippy::too_many_arguments)]
pub async fn commit_prepared_approval(
    committer: &Arc<dyn GisMapApprovalCommitterV1>,
    proposals: &dyn MapInferenceProposalBindingV1,
    identity: &InferenceIdentityV1,
    job_id: &str,
    proposal_hash: &str,
    command: &InferencePrivateBytesV1,
    base: &InferenceMapBaseV1,
    deadline_ms: u64,
    now_ms: u64,
    document_write: Arc<tokio::sync::Mutex<()>>,
    ingress: Arc<dyn GisMapApprovalIngressAuthorityV1>,
) -> Result<GisMapApprovalOutcomeV1, InferenceRouteErrorV1> {
    let scope = DocumentScope::new(identity.space_id.clone(), identity.document_id.clone());
    if ingress.scope() != &scope || ingress.user_id() != identity.user_id || ingress.session_id() != identity.session_id || ingress.authorization_generation() != identity.authorization_generation {
        return Err(InferenceRouteErrorV1::Denied);
    }
    let composed_children = base.composed_children(proposals)?;
    if composed_children.as_slice() != proposals.commit_members() {
        return Err(InferenceRouteErrorV1::CommitUnavailable);
    }
    let receipt = committer
        .commit(GisMapApprovalCommitRequestV1 {
            composed_children: &composed_children,
            scope: &scope,
            actor: &approval_actor(identity),
            mutation_id: &approval_mutation_id(job_id, proposal_hash),
            command_hash: &sha256(command.as_slice()),
            job_id,
            proposal_hash,
            command: command.as_slice(),
            base,
            base_frontier: &base.frontier,
            deadline_ms,
            now_ms,
            document_write,
            ingress,
        })
        .await
        .map_err(|error| match error {
            GisMapApprovalCommitErrorV1::Unavailable => InferenceRouteErrorV1::CommitUnavailable,
            GisMapApprovalCommitErrorV1::Rejected => InferenceRouteErrorV1::Denied,
            GisMapApprovalCommitErrorV1::Conflict => InferenceRouteErrorV1::Conflict,
            GisMapApprovalCommitErrorV1::Capacity => InferenceRouteErrorV1::Capacity,
            GisMapApprovalCommitErrorV1::Storage => InferenceRouteErrorV1::Storage,
        })?;
    Ok(GisMapApprovalOutcomeV1 { applied: receipt.applied, undo: receipt.undo })
}

/// 🔒️ The private input and authorities retained until the blocking worker is joined.
pub(super) struct RetainedInferenceRunOwnerV1 {
    pub(super) runtime: Arc<HubInferenceRuntimeV1>,
    pub(super) catalog: Arc<dyn InferenceCatalogAuthorityV1>,
    pub(super) directory: Arc<semio_hub_directory_dispatch::HubDirectories>,
    pub(super) rebootstrap: Arc<semio_hub_lag_rebootstrap::VerifiedRebootstrapSource>,
    pub(super) gate: Arc<tokio::sync::Mutex<()>>,
    pub(super) scope: DocumentScope,
    pub(super) identity: InferenceIdentityV1,
    pub(super) job_id: String,
    pub(super) expires_at_ms: u64,
    pub(super) claim: semio_hub_inference_ledger::InferenceRunClaimV1,
    pub(super) base: InferenceMapBaseV1,
    pub(super) control: Arc<InferenceOperationControlV1>,
    pub(super) _permit: OwnedSemaphorePermit,
}
