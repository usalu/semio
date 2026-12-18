//! 🧾️ Typed operation results of the mounted artifact instance: the public tool contracts, the acknowledgement of a result page and the terminal completion with its history patch. See [`super`].

use super::*;

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> MembersCtx<'ctx, A, M, X> {
    /// 🪟️ Admits a selection ACK only to the exact live instance operation.
    pub fn enqueue_selection_ack_request(&mut self,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64,cx:&mut StepContext<'_>)->Result<Option<bool>,OriginalTurnFailure>{
        if self.tools.live_runtime_instance_id!=Some(token.receiver){return Ok(None)}
        match self.tools.tool_operations.get_mut(token.operation){Some(operation)=>operation.enqueue_selection_ack_request(token,birth,origin,request_id,cx),None=>Ok(None)}
    }
    /// 🔎️ Observes one exact selection ACK receipt on its live operation.
    pub fn selection_ack_receipt_settled(&mut self,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64)->Option<bool>{
        if self.tools.live_runtime_instance_id!=Some(token.receiver){return None}
        self.tools.tool_operations.get(token.operation)?.selection_ack_receipt_settled(token,birth,origin,request_id)
    }
    /// ♻️ Returns the exact settled selection ACK to its operation.
    pub fn release_selection_ack(&mut self,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.tools.live_runtime_instance_id!=Some(token.receiver){return Ok(false)}
        match self.tools.tool_operations.get_mut(token.operation){Some(operation)=>operation.release_selection_ack(token,birth,origin,request_id,cx),None=>Ok(false)}
    }

    pub fn enqueue_witness_ack_request(&mut self, token: TypedOperationResultToken, birth: u64, request_id: u64, cx: &mut StepContext<'_>) -> Result<Option<bool>, OriginalTurnFailure> {
        if self.tools.live_runtime_instance_id != Some(token.receiver) { return Ok(None); }
        match self.tools.tool_operations.get_mut(token.operation) {
            Some(operation) => operation.enqueue_witness_ack_request(token, birth, request_id, cx),
            None => Ok(None),
        }
    }

    pub fn witness_ack_receipt_settled(&mut self, token: TypedOperationResultToken, birth: u64, request_id: u64) -> Option<bool> {
        if self.tools.live_runtime_instance_id != Some(token.receiver) { return None; }
        self.tools.tool_operations.get(token.operation)?.witness_ack_receipt_settled(token, birth, request_id)
    }

    pub fn enqueue_witness_ack_release(&mut self, token: TypedOperationResultToken, birth: u64, request_id: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.tools.live_runtime_instance_id != Some(token.receiver) { return Ok(false); }
        match self.tools.tool_operations.get_mut(token.operation) {
            Some(operation) => operation.enqueue_witness_ack_release(token, birth, request_id, cx),
            None => Ok(false),
        }
    }

    /// 🛑️ Enqueues abandonment only on the matching live instance operation.
    pub fn request_witness_abandon(&mut self, receiver:u32, operation:u64, generation:u64, cx:&mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.tools.live_runtime_instance_id != Some(receiver) { return Ok(false); }
        match self.tools.tool_operations.get_mut(operation) { Some(owner) => owner.enqueue_witness_abandon(receiver,operation,generation,cx), None => Ok(false) }
    }

    /// 🏁️ Observes the matching operation's abandonment receipt.
    pub fn witness_abandon_ready(&mut self, receiver:u32, operation:u64, generation:u64) -> Option<bool> {
        if self.tools.live_runtime_instance_id != Some(receiver) { return None; }
        let owner=self.tools.tool_operations.get(operation)?;
        if owner.admission_generation != generation { return None; }
        Some(owner.witness_abandon_ready())
    }

    /// ✅️ Releases the matching operation's abandonment receipt.
    pub fn acknowledge_witness_abandon(&mut self, receiver:u32, operation:u64, generation:u64, cx:&mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.tools.live_runtime_instance_id != Some(receiver) { return Ok(false); }
        match self.tools.tool_operations.get_mut(operation) { Some(owner) => owner.acknowledge_witness_abandon(receiver,operation,generation,cx), None => Ok(false) }
    }

    pub fn acknowledge_typed_operation_result(&mut self, token: TypedOperationResultToken) -> Result<bool, Fault> {
        if token.receiver != self.tools.live_runtime_instance_id.unwrap_or(u32::MAX) {
            return Ok(false);
        }
        let download_ack = self.tools.tool_operations.get(token.operation).and_then(|operation| operation.result_page.as_ref().map(|page| (operation, page))).is_some_and(|(operation, page)| {
            page.token == token
                && page.lane == TypedOperationResultLane::Download
                && operation.stage == MountedTypedCommandFullOperationStage::AwaitingAck
                && matches!(operation.publication.as_ref(), Some(ArtifactToolCompletionValue::Download(Ok(_), _)))
        });
        if download_ack && (!self.media.segmented_downloads.can_insert(token.operation) || !self.media.segmented_closures.can_insert(token.operation) || self.tools.typed_completion_outbox.items.len() >= self.tools.typed_completion_outbox.capacity) {
            return Ok(false);
        }
        let Some(operation) = self.tools.tool_operations.get_mut(token.operation) else { return Ok(false) };
        let presented = operation.terminal_publication();
        let accepted = operation.acknowledge_result_page(token)?;
        if accepted {
            if let Some((owner, slot @ None)) = self.media.reserved_terminal.as_mut() {
                if *owner == token.operation { *slot = presented }
            }
        }
        if !accepted || !download_ack {
            return Ok(accepted);
        }
        let publication = operation.publication.take().ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.segmented-download-owner"), "download ACK lost its exact retained publication owner"))?;
        let ArtifactToolCompletionValue::Download(Ok(download), ephemeral) = publication else {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.segmented-download-owner"), "download ACK resolved a non-download retained publication owner"));
        };
        if !ephemeral.presence.is_empty() || !ephemeral.transient.is_empty() {
            operation.publication = Some(ArtifactToolCompletionValue::Download(Ok(download), ephemeral));
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.segmented-download-ephemeral"), "download ACK preceded retained ephemeral publication"));
        }
        self.media.segmented_downloads.insert_admitted(token.operation, download);
        let _ = self.tools.typed_completion_outbox.push(semio_plugin_job::TypedOperationCompletionWitness { operation: token.operation, ui_scope: UiDirtyScope::Full });
        Ok(true)
    }

    /// 🧾️ ticket 26/09/02/PUZZLE-3D-END-TO-END wave B21: the dirty set is only authoritative AFTER the
    /// backfill. A typed operation publishes its edit through
    /// [`Self::publish_mounted_typed_operation_unit`], which stages a batched `Edit` and never calls
    /// `record_command` — that edit reaches the command log exclusively through
    /// [`Self::backfill_command_log`], which runs inside [`Self::refresh_cache`], which
    /// [`Self::history_patch`] runs FIRST. Reading `history_dirty_sequences` before that backfill
    /// therefore answered "nothing dirty" on the very call whose publication had just landed, so the
    /// terminal completion carried `history_patch: None` and the row surfaced on whatever later call
    /// happened to refresh the cache — the one-command lag measured in the browser on wasm #47
    /// (`📓️2026-09-12-wave-B19-mutation-lane-regression.md` §3).
    ///
    /// 🧾️ Lane-less rows (a View, a Mutation that emitted nothing) join this patch. Retirement
    /// still records them, but only after this function has already read `history_dirty_sequences`.
    ///
    /// 🧹️ A whole-document replacement (an import) leaves the displaced document's command rows to prune. The prune is paced one bounded step per call, never awaited here: the synchronous exchange drives this future with `resolve_ready`, and a prune that yielded to an executor trapped the guest on the first import completion. The witness stays queued while rows are pending, and the outbox being non-empty keeps the host driving the operation.
    pub async fn take_typed_operation_completion(&mut self) -> Result<Option<TypedOperationCompletion>, Fault> {
        if self.tools.typed_completion_outbox.items.is_empty() { return Ok(None) }
        if self.history.command_prune_requested() || self.history.pending_command_prune.is_some() {
            self.history.advance_command_prune_step(&mut *self.stores, self.mounted_policy.maintenance, false)?;
            return Ok(None);
        }
        let Some(witness) = self.tools.typed_completion_outbox.pop() else { return Ok(None) };
        self.tools.record_settled_typed_operation_command(&mut self.history, &mut self.host_events, witness.operation);
        self.as_render().refresh_cache().await?;
        let history_patch = if self.history.history_dirty_sequences.is_empty() { None } else { Some(self.as_render().history_patch(false).await?) };
        let revision = self.stores.store.content_revision_now();
        Ok(Some(TypedOperationCompletion { operation: witness.operation, revision: u64::from_be_bytes(revision[..8].try_into().expect("revision lane width")), ui_scope: witness.ui_scope, history_patch }))
    }
}
