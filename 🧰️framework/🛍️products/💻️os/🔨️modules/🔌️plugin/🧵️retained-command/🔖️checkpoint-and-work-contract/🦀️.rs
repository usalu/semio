//! 🔖️ Checkpoint and work contract of the retained command: the checkpoint size caps and codec, the reducer and extent types, the work step, inputs and retained capacity, the command work trait and its bounded implementation. See [`super`].

use super::*;

//#region 🔖️Work
pub const ARTIFACT_COMMAND_CHECKPOINT_MAXIMUM_BYTES: usize = 512;

pub const ARTIFACT_COMMAND_CHECKPOINT_HEADER_BYTES: usize = 48;

/// 🧯️ The longest reducer fault detail one job fault carries — the app's own code and message, clipped
/// to a single fault page so a runaway message narrows the report instead of losing it.
pub const ARTIFACT_COMMAND_FAULT_DETAIL_MAXIMUM_BYTES: usize = 480;

const ARTIFACT_COMMAND_CHECKPOINT_MAGIC: [u8; 4] = *b"ARC1";

#[derive(Clone, Copy)]
pub struct ArtifactCommandCheckpoint<'a> {
    pub work_phase: bool,
    pub raw_page_cursor: u64,
    pub raw_bytes: u64,
    pub work_progress: u64,
    pub context_digest: u64,
    pub workspace_identity: u64,
    pub work: &'a [u8],
}

pub fn encode_artifact_command_checkpoint(checkpoint: ArtifactCommandCheckpoint<'_>, target: &mut [u8]) -> Result<usize, Fault> {
    let length = ARTIFACT_COMMAND_CHECKPOINT_HEADER_BYTES.checked_add(checkpoint.work.len()).ok_or_else(|| Fault::from("retained-command-checkpoint-length-overflow"))?;
    if length > target.len() {
        return Err(Fault::from("retained-command-checkpoint-capacity"));
    }
    target[..length].fill(0);
    target[..4].copy_from_slice(&ARTIFACT_COMMAND_CHECKPOINT_MAGIC);
    target[4] = 3;
    target[5] = u8::from(checkpoint.work_phase);
    target[8..16].copy_from_slice(&checkpoint.raw_page_cursor.to_le_bytes());
    target[16..24].copy_from_slice(&checkpoint.raw_bytes.to_le_bytes());
    target[24..32].copy_from_slice(&checkpoint.work_progress.to_le_bytes());
    target[32..40].copy_from_slice(&checkpoint.context_digest.to_le_bytes());
    target[40..48].copy_from_slice(&checkpoint.workspace_identity.to_le_bytes());
    target[ARTIFACT_COMMAND_CHECKPOINT_HEADER_BYTES..length].copy_from_slice(checkpoint.work);
    Ok(length)
}

pub fn decode_artifact_command_checkpoint(bytes: &[u8], maximum_raw_bytes: usize, input_pages: usize, input_bytes: usize, current_context_digest: u64, current_workspace_identity: u64) -> Result<ArtifactCommandCheckpoint<'_>, Fault> {
    if bytes.len() < ARTIFACT_COMMAND_CHECKPOINT_HEADER_BYTES || bytes[..4] != ARTIFACT_COMMAND_CHECKPOINT_MAGIC || bytes[4] != 3 || bytes[6] != 0 || bytes[7] != 0 {
        return Err(Fault::from("retained-command-checkpoint-invalid"));
    }
    let work_phase = match bytes[5] {
        0 => false,
        1 => true,
        _ => return Err(Fault::from("retained-command-checkpoint-phase-invalid")),
    };
    let raw_page_cursor = u64::from_le_bytes(bytes[8..16].try_into().map_err(|_| Fault::from("retained-command-checkpoint-cursor-invalid"))?);
    let raw_bytes = u64::from_le_bytes(bytes[16..24].try_into().map_err(|_| Fault::from("retained-command-checkpoint-raw-invalid"))?);
    let work_progress = u64::from_le_bytes(bytes[24..32].try_into().map_err(|_| Fault::from("retained-command-checkpoint-progress-invalid"))?);
    let context_digest = u64::from_le_bytes(bytes[32..40].try_into().map_err(|_| Fault::from("retained-command-checkpoint-context-invalid"))?);
    let workspace_identity = u64::from_le_bytes(bytes[40..48].try_into().map_err(|_| Fault::from("retained-command-checkpoint-workspace-invalid"))?);
    if raw_page_cursor > input_pages as u64 || raw_bytes > input_bytes as u64 || raw_bytes > maximum_raw_bytes as u64 {
        return Err(Fault::from("retained-command-checkpoint-extent-invalid"));
    }
    if context_digest != current_context_digest {
        return Err(Fault::from("retained-command-checkpoint-context-mismatch"));
    }
    if workspace_identity != current_workspace_identity {
        return Err(Fault::from("retained-command-checkpoint-workspace-mismatch"));
    }
    Ok(ArtifactCommandCheckpoint { work_phase, raw_page_cursor, raw_bytes, work_progress, context_digest, workspace_identity, work: &bytes[ARTIFACT_COMMAND_CHECKPOINT_HEADER_BYTES..] })
}

pub type ArtifactCommandReducer<A> = fn(
    &<A as ArtifactApp>::Command,
    &<A as ArtifactApp>::Snapshot,
    &<A as ArtifactApp>::Config,
    &HistoryView,
    &protocol::InteractionState,
    &InteractionHoverState,
    Option<&ArtifactOwnedToolJobContext<A>>,
    &AppOperationContext,
) -> Result<Emit<<A as ArtifactApp>::Mutation, <A as ArtifactApp>::ConfigMutation, <A as ArtifactApp>::DraftMutation>, Fault>;

/// 🛑️ A bounded reducer that can observe its original job cancellation.
pub type ControlledArtifactCommandReducer<A> = fn(
    &<A as ArtifactApp>::Command,
    &<A as ArtifactApp>::Snapshot,
    &<A as ArtifactApp>::Config,
    &HistoryView,
    &protocol::InteractionState,
    &InteractionHoverState,
    Option<&ArtifactOwnedToolJobContext<A>>,
    &AppOperationContext,
    &mut dyn FnMut() -> bool,
) -> Result<Emit<<A as ArtifactApp>::Mutation, <A as ArtifactApp>::ConfigMutation, <A as ArtifactApp>::DraftMutation>, Fault>;

pub type ArtifactCommandExtent<A> = fn(&<A as ArtifactApp>::Command, &<A as ArtifactApp>::Snapshot, &protocol::InteractionState) -> Option<usize>;

/// 🌱️ Restricted per-turn access to the mounted original genesis completion.
pub struct ArtifactGenesisPublication<'a,A:ArtifactApp>{completion:&'a semio_plugin_decl_app::tool_contract::ArtifactToolCompletion<A>,published:bool}
impl<'a,A:ArtifactApp> ArtifactGenesisPublication<'a,A>{
 #[doc(hidden)]
 pub fn for_mounted(completion:&'a semio_plugin_decl_app::tool_contract::ArtifactToolCompletion<A>)->Self{Self{completion,published:false}}
 /// 📤️ Transfers a previously admitted genesis under its original operation and generation.
 pub fn publish(&mut self,source:&mut Option<store::os_vcs::io::binary::genesis::AdmittedArtifactGenesis<A::Snapshot>>,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{if cx.fuel_remaining()==0{return Ok(false)}self.completion.complete_genesis_original(source,&mut self.published,cx)}
 #[doc(hidden)]
 pub fn published(&self)->bool{self.published}
}

pub enum ArtifactCommandWorkStep<A: ArtifactApp> {
    Pending { stage: &'static str, preview: &'static [u8] },
    Replay { stage: &'static str, preview: &'static [u8] },
    Progress { stage: &'static str, preview: &'static [u8] },
    Complete(Emit<A::Mutation, A::ConfigMutation, A::DraftMutation>),
    CompleteGenesis,
    CompleteDownload {download:ArtifactDownloadOutput,ephemeral:EphemeralEmit<A>},
    CompleteWithEphemeral { emit: Emit<A::Mutation, A::ConfigMutation, A::DraftMutation>, ephemeral: EphemeralEmit<A> },
}

/// 🧾️ Immutable command roots and authority observed by one retained work step.
pub struct ArtifactCommandInputs<'a, A: ArtifactApp> {
    pub command: &'a A::Command,
    pub snapshot: &'a A::Snapshot,
    pub snapshot_owner: Option<&'a Arc<A::Snapshot>>,
    pub snapshot_read: ArtifactCommandSnapshotRead<'a,A::Snapshot>,
    pub config: &'a A::Config,
    pub history: &'a HistoryView,
    pub interaction: &'a protocol::InteractionState,
    pub hover: &'a InteractionHoverState,
    pub context: Option<&'a ArtifactOwnedToolJobContext<A>>,
    pub operation: &'a AppOperationContext,
}

/// 🧮️ The ONE quantity a retained route declares, in the store's OWN unit: staged edit ROWS.
///
/// A route used to spell that quantity three times and in two different units — the store footprint
/// its preflight declared (rows, via [`store::os_store::one_item::ArtifactStoreOneItemFootprint`]), the extent its work
/// answered [`ArtifactRetainedCommandPhase::Preflight`] with (items), and the `maximum_work_items`
/// its payload carried (items) — so nothing could compare them and the three drifted freely. They
/// are one declaration now: `work_items()` IS the preflight ceiling, `rows(1)` IS the footprint one
/// point-invertible durable item derives (`ArtifactStoreOneItemFootprint::for_leaf`), and `rows_for_items(n)` IS what an
/// `extent` returns. Every comparison the
/// runtime makes — preflight's `extent <= maximum_work_items`, `ArtifactStore::fold_batch_item`'s
/// `forwards.len() + inverse.len() <= footprint.work_items` — therefore measures the same thing
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArtifactRetainedWorkCapacity {
    pub invertible_items: usize,
}

impl ArtifactRetainedWorkCapacity {
    /// 🧾️ Declares a route that folds at most `invertible_items` point-invertible durable items.
    pub const fn for_invertible_items(invertible_items: usize) -> Self {
        Self { invertible_items }
    }

    pub const fn invertible_items(self) -> usize {
        self.invertible_items
    }

    /// 🧺️ Staged edit rows `items` point-invertible durable items fold — one forward row each plus
    /// the one row each `Mutation::inverse` yields.
    pub const fn rows(self, items: usize) -> usize {
        items.saturating_mul(store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS)
    }

    /// 🧾️ The preflight ceiling this route's payload carries as `maximum_work_items`.
    pub const fn work_items(self) -> usize {
        self.rows(self.invertible_items)
    }

    /// 🧮️ The extent an `ArtifactCommandWork` answers for a gesture of `items` durable items, or
    /// `None` once the route's own declared capacity is exceeded.
    pub const fn rows_for_items(self, items: usize) -> Option<usize> {
        let rows = self.rows(items);
        if self.admits(rows) {
            Some(rows)
        } else {
            None
        }
    }

    pub const fn admits(self, extent: usize) -> bool {
        extent != 0 && extent <= self.work_items()
    }
}

pub trait ArtifactCommandWork<A: ArtifactApp>: Send {
    fn tool_id(&self) -> &'static str;
    /// 📬️ Indicates whether published work has source ownership left to settle.
    fn needs_after_publish(&self) -> bool { false }
    /// 🧾️ Settles published work under the original caller's grant.
    fn after_publish(&mut self, _cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { Ok(true) }
    /// 📨️ Receives original owned command fields under the initiating caller before immutable work views begin.
    fn receive_original_command(&mut self,_command:&mut A::Command,_cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{Ok(true)}
    /// 🎒️ Receives the genuine immutable captured context issuer before command inputs begin.
    fn receive_original_context(&mut self,_context:&ArtifactOwnedContextHandle<A>,_cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{Ok(true)}
    /// 📤️ Transfers the actual producer output root under this same original command turn before immutable work views begin.
    fn receive_original_output_chunks(&mut self,_chunks:&mut Option<semio_plugin_decl_media::ArtifactOutputChunks>,_cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{Ok(true)}
    /// 📐️ Opts into retained native decoding while the job keeps custody of the immutable original wire.
    fn original_wire_demands(&self,_wire:&[u8],_maximum_copy_bytes:usize)->Result<Option<RetirementDemand>,ValueError>{Ok(None)}
    /// 🛬️ Produces one actual command under the original caller without a cold codec fallback.
    fn receive_original_wire(&mut self,_wire:&[u8],_cx:&mut StepContext<'_>)->Result<Option<A::Command>,semio_framework_job::OriginalTurnFailure>{Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"retained native command wire receiver is undeclared").into())}
    /// 🧷️ Keeps original wire backing alive until the source-owned receiving frontier closes.
    fn retains_original_wire(&self)->bool{false}
    /// 🧰 Stable identity of the factory-provided mutable workspace retained by this job.
    fn workspace_identity(&self) -> u64 {
        0
    }
    fn extent(&self, command: &A::Command, snapshot: &A::Snapshot, interaction: &protocol::InteractionState, context: Option<&ArtifactOwnedToolJobContext<A>>) -> Option<usize>;
    /// 🚪️ Quotes the normal-work entry demand the host checks against the caller's remaining retained grant before calling [`Self::step`]; a work that declares nothing needs its entry item and one nesting level, and its actual effects are held to the grant by their receipts.
    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, A>, _maximum_copy_bytes: usize) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand { depth: 1, ..Default::default() })
    }
    /// 🎟️ Quotes the next work turn against its initiating caller’s current grant.
    fn admitted_work_demands(&self, input: &ArtifactCommandInputs<'_, A>, cx: &StepContext<'_>) -> Result<RetirementDemand, ValueError> {
        self.work_demands(input, cx.retained_grant().maximum_copy_bytes)
    }
    /// 🎟️ Quotes one indivisible retained work turn when ordinary physical demand is insufficient.
    fn admitted_work_turn_demand(
        &self, _input: &ArtifactCommandInputs<'_, A>, _cx: &StepContext<'_>,
    ) -> Result<Option<(semio_framework_job::OriginalConstructionDemand, u64)>, ValueError> {
        Ok(None)
    }
    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, _cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure>;
    /// 🛠️ Lends the original producer's mounted instance owner during a work turn.
    fn step_with_instance_owner(
        &mut self,
        input: &ArtifactCommandInputs<'_, A>,
        _owner: Option<&semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle>,
        cx: &mut StepContext<'_>,
    ) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
        self.step(input, cx)
    }
    /// 🌱️ Lends the exact mounted genesis publication lane for this original work turn.
    fn step_with_publication(&mut self,input:&ArtifactCommandInputs<'_,A>,owner:Option<&semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle>,_publication:Option<&mut ArtifactGenesisPublication<'_,A>>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<A>,semio_framework_job::OriginalTurnFailure>{self.step_with_instance_owner(input,owner,cx)}
    fn checkpoint_byte(&self, _index: usize) -> Option<u8> { None }
    fn restore(&mut self, checkpoint: &[u8]) -> Result<(), Fault> {
        if checkpoint.is_empty() {
            Ok(())
        } else {
            Err(Fault::from("retained-command-work-checkpoint-unsupported"))
        }
    }
    /// 📐️ The bytes of the finished work's own frame, which closing the command releases.
    fn terminal_frame_release_bytes(&self)->Option<usize>{Some(std::mem::size_of_val(self))}
    /// 🧩️ Lends a completed transient preview from this work after a nonterminal step.
    /// The same immutable extent must remain available until the driver's next mutable work turn.
    fn preview_payload(&self) -> Option<&[u8]> { None }
    /// 📣️ Whether this work reports phase previews to the host.
    fn reports_progress(&self) -> bool {
        true
    }
    /// 📸️ Whether the driver's periodic checkpoints can publish this work's state.
    fn publishes_checkpoints(&self) -> bool { self.reports_progress() }
    fn begin_close(&mut self) {}
    fn close_step(&mut self, _cx:&mut StepContext<'_>) -> Result<InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure> {
        Ok(InteractiveJobCloseStep::Complete{progress:RetainedCloneProgress::default()})
    }
    /// 🧹️ Lends the mounted owner while settling retained work during close.
    fn close_step_with_instance_owner(&mut self, _owner: Option<&semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        self.close_step(cx)
    }
    fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{self.close_demand_without_owner()}
    fn next_close_capacity_byte_demand(&self,_maximum_copy_bytes:usize)->Result<usize,ValueError>{self.close_demand_without_owner()}
    fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{self.close_demand_without_owner()}
    fn next_close_depth_demand(&self)->Result<usize,ValueError>{self.close_demand_without_owner()}
    fn close_demand_without_owner(&self)->Result<usize,ValueError>{if self.terminal_is_empty(){Ok(0)}else{Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"artifact command retained close demand is undeclared"))}}
    fn terminal_is_empty(&self) -> bool {
        true
    }
}

/// 📦️ An already boxed work answers every work method through its own vtable, so factories that choose their work dynamically still enter the admitted producers.
impl<A: ArtifactApp> ArtifactCommandWork<A> for Box<dyn ArtifactCommandWork<A>> {
    fn tool_id(&self) -> &'static str { (**self).tool_id() }
    fn needs_after_publish(&self) -> bool { (**self).needs_after_publish() }
    fn after_publish(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { (**self).after_publish(cx) }
    fn receive_original_command(&mut self,command:&mut A::Command,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{(**self).receive_original_command(command,cx)}
    fn receive_original_context(&mut self,context:&ArtifactOwnedContextHandle<A>,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{(**self).receive_original_context(context,cx)}
    fn receive_original_output_chunks(&mut self, chunks: &mut Option<semio_plugin_decl_media::ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { (**self).receive_original_output_chunks(chunks, cx) }
    fn original_wire_demands(&self, wire: &[u8], maximum_copy_bytes: usize) -> Result<Option<RetirementDemand>, ValueError> { (**self).original_wire_demands(wire, maximum_copy_bytes) }
    fn receive_original_wire(&mut self, wire: &[u8], cx: &mut StepContext<'_>) -> Result<Option<A::Command>, semio_framework_job::OriginalTurnFailure> { (**self).receive_original_wire(wire, cx) }
    fn retains_original_wire(&self) -> bool { (**self).retains_original_wire() }
    fn workspace_identity(&self) -> u64 { (**self).workspace_identity() }
    fn extent(&self, command: &A::Command, snapshot: &A::Snapshot, interaction: &protocol::InteractionState, context: Option<&ArtifactOwnedToolJobContext<A>>) -> Option<usize> { (**self).extent(command, snapshot, interaction, context) }
    fn work_demands(&self, input: &ArtifactCommandInputs<'_, A>, maximum_copy_bytes: usize) -> Result<RetirementDemand, ValueError> { (**self).work_demands(input, maximum_copy_bytes) }
    fn admitted_work_demands(&self, input: &ArtifactCommandInputs<'_, A>, cx: &StepContext<'_>) -> Result<RetirementDemand, ValueError> { (**self).admitted_work_demands(input, cx) }
    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> { (**self).step(input, cx) }
    fn step_with_instance_owner(&mut self, input: &ArtifactCommandInputs<'_, A>, owner: Option<&semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
        (**self).step_with_instance_owner(input, owner, cx)
    }
    fn step_with_publication(&mut self,input:&ArtifactCommandInputs<'_,A>,owner:Option<&semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle>,publication:Option<&mut ArtifactGenesisPublication<'_,A>>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<A>,semio_framework_job::OriginalTurnFailure>{(**self).step_with_publication(input,owner,publication,cx)}
    fn checkpoint_byte(&self, index: usize) -> Option<u8> { (**self).checkpoint_byte(index) }
    fn restore(&mut self, checkpoint: &[u8]) -> Result<(), Fault> { (**self).restore(checkpoint) }
    fn terminal_frame_release_bytes(&self)->Option<usize>{(**self).terminal_frame_release_bytes()}
    fn reports_progress(&self) -> bool { (**self).reports_progress() }
    fn publishes_checkpoints(&self) -> bool { (**self).publishes_checkpoints() }
    fn begin_close(&mut self) { (**self).begin_close() }
    fn close_step(&mut self, cx:&mut StepContext<'_>) -> Result<InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure> { (**self).close_step(cx) }
    fn close_step_with_instance_owner(&mut self, owner: Option<&semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> { (**self).close_step_with_instance_owner(owner, cx) }
    fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{(**self).next_close_copy_byte_demand()}
    fn next_close_capacity_byte_demand(&self,maximum_copy_bytes:usize)->Result<usize,ValueError>{(**self).next_close_capacity_byte_demand(maximum_copy_bytes)}
    fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{(**self).next_close_release_byte_demand()}
    fn next_close_depth_demand(&self)->Result<usize,ValueError>{(**self).next_close_depth_demand()}
    fn close_demand_without_owner(&self)->Result<usize,ValueError>{(**self).close_demand_without_owner()}
    fn terminal_is_empty(&self) -> bool { (**self).terminal_is_empty() }
}

pub struct BoundedArtifactCommandWork<A: ArtifactApp> {
    pub tool_id: &'static str,
    pub reducer: Option<ArtifactCommandReducer<A>>,
    controlled: Option<ControlledArtifactCommandReducer<A>>,
    pub extent: ArtifactCommandExtent<A>,
    pub consumed: bool,
    require_current_snapshot: bool,
}

impl<A: ArtifactApp> BoundedArtifactCommandWork<A> {
    pub fn new(tool_id: &'static str, reducer: ArtifactCommandReducer<A>, extent: ArtifactCommandExtent<A>) -> Self {
        Self { tool_id, reducer: Some(reducer), controlled: None, extent, consumed: false, require_current_snapshot: false }
    }

    /// 🛑️ Builds bounded work whose reducer observes the original cancellation token.
    pub fn new_controlled(tool_id: &'static str, reducer: ControlledArtifactCommandReducer<A>, extent: ArtifactCommandExtent<A>) -> Self {
        Self { tool_id, reducer: None, controlled: Some(reducer), extent, consumed: false, require_current_snapshot: false }
    }

    /// 🔐️ Fences reducer side effects to the exact original Store snapshot.
    pub fn requiring_current_snapshot(mut self) -> Self {
        self.require_current_snapshot = true;
        self
    }
}

impl<A: ArtifactApp> ArtifactCommandWork<A> for BoundedArtifactCommandWork<A> {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &A::Command, snapshot: &A::Snapshot, interaction: &protocol::InteractionState, _context: Option<&ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        (self.extent)(command, snapshot, interaction)
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, A>, _maximum_copy_bytes: usize) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand { depth: 1, ..Default::default() })
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn reports_progress(&self) -> bool {
        false
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
        if self.require_current_snapshot {
            if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "snapshot-authority", preview: &[] });
            }
            cx.consume_fuel(1);
            input.snapshot_read.validate_current(input.snapshot, cx)?;
        }
        if cx.is_cancelled() { return Ok(ArtifactCommandWorkStep::Pending { stage: "bounded-cancelled", preview: &[] }); }
        if self.consumed { return Err(Fault::from("retained-command-bounded-work-repeated").into()); }
        self.consumed = true;
        let ArtifactCommandInputs { snapshot_owner: _, snapshot_read: _, command, snapshot, config, history, interaction, hover, context, operation } = *input;
        let original = if let Some(reducer) = self.controlled {
            let mut active = || !cx.is_cancelled();
            reducer(command, snapshot, config, history, interaction, hover, context, operation, &mut active)
        } else {
            (self.reducer.expect("bounded reducer is present"))(command, snapshot, config, history, interaction, hover, context, operation)
        };
        if cx.is_cancelled() { return Ok(ArtifactCommandWorkStep::Pending { stage: "bounded-cancelled", preview: &[] }); }
        original.map(ArtifactCommandWorkStep::Complete).map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}
//#endregion 🔖️Work

