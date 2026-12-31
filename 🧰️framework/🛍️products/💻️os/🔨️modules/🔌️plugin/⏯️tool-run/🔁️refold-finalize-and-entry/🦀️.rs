//! 🔁️ Refold, finalize and entry of the tool run ledger: the refold, settings values and finalize phases and the per-run entry with its progress, trace and publication operations. See [`super`].

use super::*;
use semio_framework::Fault;
use semio_framework::FaultOrigin;
use semio_framework::FaultCode;
use semio_os_kernel::DslValue;
use std::collections::BTreeSet;
use semio_framework_value::retirement::arc_custody::original::{SharedOriginalRelease, SharedOriginalStorage};

/// 📸️ Keeps the last published checkpoint visible while the next one arrives in funded slices.
#[derive(Default)]
pub struct ToolRunCheckpoint {
    published: Vec<u8>,
    incoming: Vec<u8>,
    visible: bool,
    operation: Option<u64>,
    page: usize,
    offset: usize,
}

semio_framework_value::artifact_retire_struct!(ToolRunCheckpoint{published,incoming,visible,operation,page,offset});

impl ToolRunCheckpoint {
    pub fn as_deref(&self) -> Option<&[u8]> {
        self.visible.then_some(self.published.as_slice())
    }

    pub fn clear(&mut self) {
        self.visible = false;
        self.operation = None;
    }

    pub fn receive(&mut self, operation: u64, source: &semio_framework_job_payload::RetainedJobPayload, received: &mut bool, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        use semio_plugin_tool_run_operations::paid;
        let header = size_of::<Self>();
        let demand = RetirementDemand { copy_bytes: header, depth: 1, ..Default::default() };
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: header, ..Default::default() };
        if self.operation != Some(operation) {
            paid(cx, demand, |_| {
                self.incoming.clear();
                self.page = 0;
                self.offset = 0;
                self.operation = Some(operation);
                Ok(receipt)
            })?;
        } else if self.incoming.capacity() < source.len() {
            let old = self.incoming.capacity();
            let reserve = RetirementDemand { capacity_bytes: source.len(), release_bytes: old, ..demand };
            paid(cx, reserve, |_| {
                self.incoming.try_reserve_exact(source.len() - self.incoming.len()).map_err(|_| ValueError::invariant("checkpoint buffer reservation failed"))?;
                Ok(RetainedCloneProgress { retained_capacity_bytes: self.incoming.capacity(), released_bytes: old, ..receipt })
            })?;
        } else if let Some(page) = source.page(self.page) {
            let available = cx.retained_grant().maximum_copy_bytes.saturating_sub(header);
            let count = (page.len() - self.offset).min(available);
            if count == 0 && self.offset < page.len() { return Ok(()) }
            let copy = RetirementDemand { copy_bytes: header + count, ..demand };
            paid(cx, copy, |_| {
                self.incoming.extend_from_slice(&page[self.offset..self.offset + count]);
                self.offset += count;
                if self.offset == page.len() { self.page += 1; self.offset = 0; }
                Ok(RetainedCloneProgress { copied_bytes: copy.copy_bytes, ..receipt })
            })?;
        } else {
            let publish = RetirementDemand { copy_bytes: header + size_of::<bool>(), ..demand };
            paid(cx, publish, |_| {
                std::mem::swap(&mut self.published, &mut self.incoming);
                self.visible = true;
                self.operation = None;
                *received = true;
                Ok(RetainedCloneProgress { copied_bytes: publish.copy_bytes, ..receipt })
            })?;
        }
        Ok(())
    }
}

/// 🗂️ Updates the mounted attempt keys and recent rows for one consumed trace operation.
#[doc(hidden)]
pub fn record_tool_run_trace_op(keys:&ToolRunTraceKeys,recent:&mut std::collections::VecDeque<u64>,op:ToolRunTraceOp){
    match op{
        ToolRunTraceOp::Upsert{key,..}=>{
            keys.observe(key);
            recent.retain(|existing|*existing!=key);
            if recent.len()==TOOL_RUN_PANEL_TRACE_ROWS{recent.pop_front();}
            recent.push_back(key);
        }
        ToolRunTraceOp::Clear=>recent.clear(),
        ToolRunTraceOp::Retire{key}=>recent.retain(|existing|*existing!=key),
    }
}

/// 🗑️ Cold disposal of one original alias: aliases only drop their count, the last owner returns its value.
fn dispose_cold<T: Send + Sync + 'static>(storage: SharedOriginalStorage<T>) {
    if let SharedOriginalRelease::Original(mut owner) = storage.retire() {
        if owner.take_value().is_none() {
            owner.abandon();
        }
    }
}

//#region 🔖️Ledger
/// 🔁️ A bounded refold of the provisional ops from `base`. `boundary` is whether the job reached a point where
/// the refolded overlay is whole: a retract refold waits for the job's next checkpoint, completion or close,
/// so a retract followed by re-appends spread over several ticks never renders a half re-appended overlay —
/// the previous overlay stays rendered until then.
pub struct ToolRunRefold<P> {
    pub running: Option<P>,
    pub cursor: usize,
    pub boundary: bool,
}

/// 🚦️ Where one refold turn left the overlay.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolRunRefoldTurn {
    Pending,
    AwaitingBoundary,
    Swapped,
}

/// 🎚️ The values a run's declared settings reads named when last observed: config pointers, then per declared
/// window kind the `(window id, values)` of every partition it reads.
#[doc(hidden)]
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetireOwned)]
pub struct ToolRunSettingsValues {
    pub config: Vec<Option<DslValue>>,
    pub window_config: Vec<(String, String, Vec<Option<DslValue>>)>,
}

#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolRunFinalizePhase {
    Pending,
    Revalidating,
    Publishing,
    Closing,
}

/// 💾️ How far the finalize publication has come: the encoded operation bytes it saves, the operations it folds and the bytes done of its total.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToolRunSaving {
    pub payload: u64,
    pub operations: u64,
    pub completed: u64,
    pub total: u64,
}

#[doc(hidden)]
pub struct ToolRunFinalize<A: ArtifactApp> {
    pub phase: ToolRunFinalizePhase,
    pub publication: Option<store::os_store::one_item_publication::ArtifactStoreBatchPublication<A::Snapshot, A::Mutation>>,
    pub ingress: ToolRunPublicationIngress,
    pub rejected: bool,
    pub restart_for_child_inputs: bool,
    pub retracted: u32,
    pub published: bool,
    /// ⌛️ Driver turns this accept has spent waiting, bounded by `TOOL_RUN_ACCEPT_WAIT_TURNS_MAX`.
    pub waited: u32,
}

pub(crate) fn tool_run_abort_publishing(published: bool, phase: Option<store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase>) -> bool {
    published || phase.is_some_and(|phase| !matches!(phase, store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::Preparing | store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::PreparingCursor | store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::PreflightingCommit))
}

#[doc(hidden)]
pub struct ToolRunEntry<A: ArtifactApp> {
    pub retired_next:Option<Box<ToolRunEntry<A>>>,
    pub native:crate::original_native_tick::OriginalToolRunNativeState,
    pub operations:semio_plugin_tool_run_operations::OriginalToolRunOperations<A::Snapshot,A::Mutation>,
    pub tool_id: String,
    pub actor: semio_framework_value::SharedUtf8,
    pub definition: ToolRunDefinition,
    pub slot: ToolRunSlot,
    pub identity: ToolRunIdentity,
    pub base: Arc<A::Snapshot>,
    pub base_generation: u64,
    pub child_inputs: Option<(u64, [u8; 32])>,
    pub restarting_child_inputs: bool,
    pub settings_generation: (u64, u64),
    pub settings_values: ToolRunSettingsValues,
    pub window: Option<(String, String)>,
    pub window_bodies: Vec<String>,
    pub payload: Option<SharedOriginalStorage<Vec<u8>>>,
    pub trace_keys: ToolRunTraceKeys,
    pub provisional: Vec<A::Mutation>,
    pub saving: Option<ToolRunSaving>,
    pub entity_marks: Vec<(u32, u64)>,
    pub entities: SharedOriginalStorage<BTreeSet<u64>>,
    pub overlay: Arc<A::Snapshot>,
    pub refold: Option<ToolRunRefold<A::Snapshot>>,
    pub trace: ToolRunTraceStore,
    pub recent_trace: std::collections::VecDeque<u64>,
    /// 🗒️ The records the panel lists, kept once the preview itself is released.
    pub kept_trace: Vec<(u64, semio_framework_tool_run::ToolRunTraceRecord)>,
    pub stage: u16,
    pub completed: u64,
    pub total: Option<u64>,
    pub counters: Vec<ToolRunCounter>,
    pub steps: ToolRunStepRing,
    pub step_sequence: u64,
    pub sequence: u64,
    pub conflicts: u32,
    pub rate_origin: Option<(u64, u64)>,
    pub units_per_second: f32,
    pub job: Option<ToolRunJobSlot<A::Config,A::Snapshot,A::Mutation>>,
    pub checkpoint: ToolRunCheckpoint,
    pub pending_step: bool,
    pub step_start: u64,
    /// ✊️ The provisional revisions whose open leaves the run job received; `None` for a job not told yet.
    pub held: Option<[u64; 3]>,
    /// 🖐️ Whether the leaves last delivered were not empty.
    pub holding: bool,
    /// 🔄️ Whether the job answered that it restates, so a tick still in flight belongs to the restatement.
    pub restate: bool,
    pub finalize: Option<ToolRunFinalize<A>>,
    pub announced: Option<(ToolRunState, u64, String)>,
    pub port: ToolRunJobPort,
    /// ♻️ Snapshot aliases this run let go (a replaced base or overlay, a superseded fold result), owed to the store's
    /// alias retirement ([`ToolRunLedger::retire_step`]); never dropped plainly.
    pub displaced: Vec<Arc<A::Snapshot>>,
    /// 🧩️ The owned member a member run edits (`ToolRunDefinition::member`); `None` for a run on the document's store.
    pub member: Option<ToolRunMemberRun>,
}

fn merge_framework_steps(native: &mut ToolRunStepRing, framework: &ToolRunStepRing) {
    let mut sequence = native.iter().map(|step| step.sequence).max().unwrap_or(0);
    if sequence.checked_add(framework.len() as u64).is_none() {
        for (index, step) in native.original_steps_mut().iter_mut().enumerate() {
            step.sequence = index as u64 + 1;
        }
        sequence = native.len() as u64;
    }
    for step in framework.iter() {
        sequence += 1;
        let mut step = step.clone();
        step.sequence = sequence;
        native.push(step);
    }
}

impl<A: ArtifactApp> ToolRunEntry<A> {
    /// 🪆️ Whether the provisional result still belongs to the live child content root.
    pub fn child_inputs_current(&self, generation: u64) -> bool {
        !self.restarting_child_inputs && self.child_inputs.is_none_or(|(captured, _)| captured == generation)
    }

    /// 🛑️ Whether this run's publication has passed its cancellable boundary.
    pub fn abort_publishing(&self) -> bool {
        self.finalize.as_ref().is_some_and(|finalize| tool_run_abort_publishing(finalize.published, finalize.publication.as_ref().map(|publication| publication.phase())))
    }
    /// 🛣️ The lane this run occupies: the mutating lane, or its tool on its starting window when read-only.
    pub fn lane(&self) -> ToolRunLane {
        ToolRunLane { mutating: self.definition.mutating, tool_id: self.tool_id.clone(), window_id: if self.definition.mutating { None } else { self.window.as_ref().map(|(window_id, _)| window_id.clone()) } }
    }

    pub fn view(&self) -> ToolRunView {
        ToolRunView { tool_id: self.tool_id.clone(), identity: self.identity, state: self.slot.state, provisional_entities: self.entities.alias(), progress: self.progress(), payload: self.payload.as_ref().map(SharedOriginalStorage::alias) }
    }

    /// 💾️ Saved and total bytes while the run is finalizing its result.
    pub fn saving_bytes(&self) -> Option<(u64, u64)> {
        self.saving.filter(|saving| self.slot.state == ToolRunState::Finalizing && saving.total != 0).map(|saving| (saving.completed, saving.total))
    }

    pub fn progress(&self) -> semio_framework_tool_run::ToolRunProgress {
        let mut progress = self.job_progress();
        if let Some((completed, total)) = self.saving_bytes() {
            progress.completed = completed;
            progress.total = Some(total);
        }
        progress
    }

    /// 🗄️ Adopts the job's last received progress, so a run whose job is gone still shows where it stopped and why.
    pub fn keep_job_progress(&mut self) {
        let progress = self.job_progress();
        self.stage = progress.stage;
        self.completed = progress.completed;
        self.total = progress.total;
        self.counters = progress.counters;
        self.step_sequence = progress.steps.newest().map_or(self.step_sequence, |step| step.sequence.max(self.step_sequence));
        self.steps = progress.steps;
    }

    fn job_progress(&self) -> semio_framework_tool_run::ToolRunProgress {
        if let Some(view) = self.native.borrowed_view(self.identity, self.slot.state) {
            let mut progress = view.progress.clone();
            progress.identity = view.identity;
            progress.state = view.state;
            progress.conflicts = self.conflicts.max(progress.conflicts);
            merge_framework_steps(&mut progress.steps, &self.steps);
            return progress;
        }
        semio_framework_tool_run::ToolRunProgress {
            identity: self.identity,
            sequence: self.sequence,
            state: self.slot.state,
            stage: self.stage,
            completed: self.completed,
            total: self.total,
            counters: self.counters.clone(),
            units_per_second: self.units_per_second,
            conflicts: self.conflicts,
            steps: self.steps.clone(),
        }
    }

    /// 🛬️ Whether the resident run job's provisional ops are still behind what it was last told.
    pub fn owes_restate(&self) -> bool {
        self.job.as_ref().is_some_and(|job| job.purpose == ToolRunJobPurpose::Run && job.is_retargetable() && (job.restating() || self.restate && !job.at_tick_boundary()))
    }

    /// 🔄️ Remembers that the job answered the last hook by restating.
    pub fn note_restatement(&mut self) {
        self.restate |= self.job.as_ref().is_some_and(ToolRunJobSlot::restating);
    }

    /// ✊️ Whether the resident run job can be told the open leaves of the provisional `revisions` now.
    pub fn owes_held(&self, revisions: [u64; 3]) -> bool {
        matches!(self.slot.state, ToolRunState::Running | ToolRunState::Paused | ToolRunState::Complete) && self.held != Some(revisions) && self.job.as_ref().is_some_and(|job| job.purpose == ToolRunJobPurpose::Run && job.is_retargetable() && job.at_tick_boundary())
    }

    /// 🏃️ Whether a driver turn has work for this run; a job waiting on its port is not work.
    pub fn has_pending_work(&self) -> bool {
        let stepping = self.job.is_none() || !self.port.is_waiting();
        self.restarting_child_inputs || self.port.has_effects()
            || self.refold_is_work()
            || !self.displaced.is_empty()
            || self.member.as_ref().is_some_and(ToolRunMemberRun::is_work)
            || match self.slot.state {
                ToolRunState::Running => stepping || self.job.as_ref().is_some_and(|job| job.outcome().is_some()),
                ToolRunState::Starting | ToolRunState::Finalizing | ToolRunState::Aborting => true,
                ToolRunState::Paused => (self.pending_step || self.owes_restate()) && stepping || self.job.as_ref().is_some_and(|job| job.outcome().is_some()),
                ToolRunState::Complete => false,
                _ => self.job.is_some(),
            }
    }

    pub fn framework_step(&mut self, kind: ToolRunStepKind, reason: u16, args: &[ToolRunStepArg]) {
        self.step_sequence = self.step_sequence.saturating_add(1);
        self.steps.push(ToolRunStep { sequence: self.step_sequence, kind, stage: self.stage, reason, subject: None, repeat: 1, args: args.to_vec() });
    }

    pub fn begin_refold(&mut self, boundary: bool) {
        self.operations.rebase();
        if let Some(running) = self.refold.replace(ToolRunRefold { running: None, cursor: 0, boundary }).and_then(|refold| refold.running) {
            self.displaced.push(Arc::new(running));
        }
    }

    /// ♻️ Replaces the overlay, owing the previous one to the store's alias retirement.
    pub fn replace_overlay(&mut self, overlay: Arc<A::Snapshot>) {
        let previous = std::mem::replace(&mut self.overlay, overlay);
        self.displaced.push(previous);
    }

    /// ♻️ Replaces the base, owing the previous one to the store's alias retirement.
    pub fn replace_base(&mut self, base: Arc<A::Snapshot>) {
        let previous = std::mem::replace(&mut self.base, base);
        self.displaced.push(previous);
    }

    /// 🏁️ The job reached a point where the refolded overlay is whole.
    pub fn settle_refold(&mut self) {
        if let Some(refold) = self.refold.as_mut() {
            refold.boundary = true;
        }
    }

    fn refold_is_work(&self) -> bool {
        self.refold.as_ref().is_some_and(|refold| refold.boundary || refold.cursor < self.provisional.len())
    }

    pub fn rebind(&mut self) {
        self.identity.generation = self.slot.generation;
        self.trace.rebind(self.identity);
    }

    /// 🫧️ Replaces the shared entity set; the previous alias retires and a sole owner is released cold.
    pub fn replace_entities(&mut self, next: BTreeSet<u64>) {
        dispose_cold(std::mem::replace(&mut self.entities, SharedOriginalStorage::from_cold(next)));
    }

    /// 🪣️ Replaces the shared payload; the previous alias retires and a sole owner is released cold.
    pub fn replace_payload(&mut self, next: Option<Vec<u8>>) {
        if let Some(old) = std::mem::replace(&mut self.payload, next.map(SharedOriginalStorage::from_cold)) {
            dispose_cold(old);
        }
    }

    fn rebuild_entities(&mut self) {
        let length = self.provisional.len() as u32;
        self.entity_marks.retain(|(end, _)| *end <= length);
        let next = self.entity_marks.iter().map(|(_, entity)| *entity).collect();
        self.replace_entities(next);
    }

    #[cfg(any(test, feature = "artifact-app-testing"))]
    fn fold_one(snapshot: &A::Snapshot, op: &A::Mutation) -> Option<A::Snapshot> where A::Snapshot:Clone,A::Mutation:protocol::ColdMutation<A::Snapshot> {
        let outcome = op.diff(snapshot);
        if !outcome.is_applicable(protocol::MergePolicy::default()) {
            return None;
        }
        protocol::apply_diff_cold(outcome.diff(), snapshot).ok()
    }

    /// 🔁️ Folds provisional ops from `base` until the wall deadline; the overlay is replaced once every op is
    /// folded and the refold reached its boundary.
    #[cfg(test)]
    pub fn refold_turn(&mut self, deadline_us: u64) -> ToolRunRefoldTurn where A::Snapshot:Clone,A::Mutation:protocol::ColdMutation<A::Snapshot> {
        let Some(mut refold) = self.refold.take() else { return ToolRunRefoldTurn::Swapped };
        while refold.cursor < self.provisional.len() {
            let source = refold.running.as_ref().unwrap_or(&self.base);
            match Self::fold_one(source, &self.provisional[refold.cursor]) {
                Some(next) => {
                    if let Some(previous) = refold.running.replace(next) {
                        self.displaced.push(Arc::new(previous));
                    }
                }
                None => self.conflicts = self.conflicts.saturating_add(1),
            }
            refold.cursor += 1;
            if refold.cursor % TOOL_RUN_REFOLD_CHECK_OPS == 0 && semio_framework_job::default_now_us().is_none_or(|now| now >= deadline_us) {
                self.refold = Some(refold);
                return ToolRunRefoldTurn::Pending;
            }
        }
        if !refold.boundary {
            self.refold = Some(refold);
            return ToolRunRefoldTurn::AwaitingBoundary;
        }
        let overlay = refold.running.map_or_else(|| Arc::clone(&self.base), Arc::new);
        self.replace_overlay(overlay);
        ToolRunRefoldTurn::Swapped
    }

    /// 🧬️ Applies one tick of the current identity: retract, append (O(k) fold), entities, steps, progress, trace.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn apply_tick(&mut self, mut tick: ToolRunTick, discarded: &mut Vec<A::Mutation>) -> Result<ToolRunTickReceipt, Fault> where A::Snapshot:Clone,A::Mutation:protocol::ColdMutation<A::Snapshot> {
        let mut receipt = ToolRunTickReceipt::default();
        if tick.identity.id != self.identity.id || tick.identity.generation != self.identity.generation {
            receipt.stale = true;
            return Ok(receipt);
        }
        if let Some(payload) = tick.payload.take() {
            self.replace_payload(Some(payload));
        }
        self.sequence = self.sequence.max(tick.sequence);
        if let Some(member) = self.member.as_mut() {
            if let Some(retract) = tick.retract_to.map(|length| length as usize).filter(|length| *length < member.ops.len()) {
                receipt.retracted = (member.ops.len() - retract) as u32;
                member.ops.truncate(retract);
                member.rebase = true;
            }
            let room = (TOOL_RUN_MEMBER_OPS_MAX as usize).saturating_sub(member.ops.len());
            receipt.capped = tick.append_ops.len() > room;
            receipt.appended = tick.append_ops.len().min(room) as u32;
            member.ops.extend(tick.append_ops.drain(..).take(room));
            let length = member.ops.len() as u32;
            self.entity_marks.retain(|(end, _)| *end <= length);
            self.rebuild_entities();
        } else if let Some(retract) = tick.retract_to.map(|length| length as usize).filter(|length| *length < self.provisional.len()) {
            receipt.retracted = (self.provisional.len() - retract) as u32;
            discarded.extend(self.provisional.drain(retract..));
            self.rebuild_entities();
            self.begin_refold(false);
        }
        let mut appended = Vec::with_capacity(tick.append_ops.len());
        for bytes in &tick.append_ops {
            if self.provisional.len() + appended.len() >= TOOL_RUN_PROVISIONAL_OPS_MAX as usize {
                receipt.capped = true;
                break;
            }
            appended.push(<A::Mutation as ::protocol::OpBinary>::decode_op(bytes).map_err(|error| error.into_fault())?);
        }
        if self.refold.is_none() && !appended.is_empty() {
            let mut running: Option<A::Snapshot> = None;
            for op in &appended {
                match Self::fold_one(running.as_ref().unwrap_or(&self.overlay), op) {
                    Some(next) => {
                        if let Some(previous) = running.replace(next) {
                            self.displaced.push(Arc::new(previous));
                        }
                    }
                    None => self.conflicts = self.conflicts.saturating_add(1),
                }
            }
            if let Some(running) = running {
                self.replace_overlay(Arc::new(running));
            }
        }
        receipt.appended += appended.len() as u32;
        self.provisional.extend(appended);
        let end = self.member.as_ref().map_or(self.provisional.len(), |member| member.ops.len()) as u32;
        if !tick.append_entities.is_empty() {
            let mut next = (*self.entities).clone();
            for entity in tick.append_entities {
                self.entity_marks.push((end, entity));
                next.insert(entity);
            }
            self.replace_entities(next);
        }
        for mut step in tick.steps {
            self.step_sequence = self.step_sequence.saturating_add(1);
            step.sequence = self.step_sequence;
            self.steps.push(step);
        }
        if let Some(progress) = tick.progress {
            self.stage = progress.stage;
            self.total = progress.total;
            self.completed = progress.total.map_or(progress.completed, |total| progress.completed.min(total));
            self.counters = progress.counters;
        }
        for page in &tick.trace {
            let applied = self.trace.apply_page(page).map_err(|rejection| Fault::new(FaultOrigin::Framework, FaultCode::new(rejection.code()), "tool run trace page does not belong to the current run generation"))?;
            receipt.evicted = receipt.evicted.saturating_add(applied.evicted);
            receipt.capped |= applied.overflowed > 0;
            for op in &page.ops {
                record_tool_run_trace_op(&self.trace_keys,&mut self.recent_trace,*op);
            }
        }
        if receipt.evicted > 0 {
            self.framework_step(ToolRunStepKind::Warning, TOOL_RUN_REASON_TRACE_TRUNCATED, &[ToolRunStepArg::Unsigned(u64::from(receipt.evicted))]);
        }
        if receipt.capped {
            let cap = if self.member.is_some() { TOOL_RUN_MEMBER_OPS_MAX } else { TOOL_RUN_PROVISIONAL_OPS_MAX };
            self.framework_step(ToolRunStepKind::Warning, TOOL_RUN_REASON_PROVISIONAL_CAP, &[ToolRunStepArg::Unsigned(u64::from(cap))]);
        }
        let now = semio_framework_job::default_now_us().unwrap_or(0);
        match self.rate_origin {
            None => self.rate_origin = Some((now, self.completed)),
            Some((origin_us, origin_completed)) if now > origin_us => self.units_per_second = self.completed.saturating_sub(origin_completed) as f32 * 1_000_000.0 / (now - origin_us) as f32,
            Some(_) => {}
        }
        Ok(receipt)
    }
}
//#endregion 🔖️Ledger

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod checkpoint_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️step-merge/🦀️.rs"]
mod step_merge_tests;
