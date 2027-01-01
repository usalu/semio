//! 📒️ Driver and ledger of the tool run ledger: the tick receipt, the driver, the ledger with its trace window and the ledger operations over the selected run. See [`super`].

use super::*;
#[path="../♻️retirement/📒️entry/🦀️.rs"]
mod original_entry_retirement;
use original_entry_retirement::ToolRunEntryRetirement;
use semio_framework::kernel::UiDirtyScope;
use std::collections::BTreeSet;
use semio_os_kernel::os_store::ArtifactStore;
use semio_framework::Fault;
use semio_plugin_decl_views::child_view::ChildContentView;

//#region 🔖️Ledger
/// 📬️ What one applied tick changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToolRunTickReceipt {
    pub stale: bool,
    pub appended: u32,
    pub retracted: u32,
    pub evicted: u32,
    pub capped: bool,
}

/// 🧭️ Driver watch state and turn budget (§3.3): settings publications the store generations cannot see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolRunDriver {
    pub turn_wall_us: u64,
    pub window_config_publications: u64,
}

impl Default for ToolRunDriver {
    fn default() -> Self {
        Self { turn_wall_us: TOOL_RUN_TURN_WALL_US, window_config_publications: 0 }
    }
}

/// 🗄️ The tool runs of one document instance for its local actor (§2.2 invariant 5): at most one non-terminal
/// mutating run, and concurrent read-only runs, one per tool and window ([`ToolRunLane`]); plus the owners still
/// retiring.
///
/// 🎯️ The ledger operates on one *selected* run. Outside its own calls the selection is the primary run — the
/// non-terminal mutating run, else the most recent one — so the single-run accessors (`state`, `slot`, `view`, …)
/// answer for it; [`ToolRunLedger::select_run`] addresses another.
pub struct ToolRunLedger<A: ArtifactApp> {
    retiring_entries:Option<Box<ToolRunEntry<A>>>,
    retirement_refused:bool,
    entry_retirement:Option<Box<ToolRunEntryRetirement<A>>>,
    pub next_run: u64,
    pub driver_cursor: usize,
    pub entries: Vec<Box<ToolRunEntry<A>>>,
    pub selected: Option<usize>,
    pub driver: ToolRunDriver,
    pub retired_jobs: Vec<ToolRunJobSlot<A::Config,A::Snapshot,A::Mutation>>,
    pub retired_publications: Vec<store::os_store::one_item_publication::ArtifactStoreBatchPublication<A::Snapshot, A::Mutation>>,
    /// ♻️ Snapshot aliases owed to the store's alias retirement, and the one being retired now.
    pub retired_snapshots: Vec<Arc<A::Snapshot>>,
    pub snapshot_retirement: Option<Box<dyn store::ErasedSnapshotRetirement>>,
    pending_snapshot_alias: Option<Arc<A::Snapshot>>,
    pending_discarded: Option<A::Mutation>,
    pub discarded: Vec<A::Mutation>,
    /// 🧩️ Member runs that left their slot, whose typed owners and composed reads still retire against their member store.
    pub retired_members: Vec<ToolRunMemberRun>,
    pub closing: bool,
    pub trace_windows: BTreeMap<String, ToolRunTraceWindow>,
    pub ui_dirty: bool,
    pub document_dirty: bool,
    pub original_receipt: Option<(RetainedCloneGrant,RetainedCloneProgress)>,
    /// 🫗️ Previews no window draws any more, released a portion a turn beside whatever the runs do.
    pub released_traces: [Option<semio_framework_tool_run::ToolRunTraceStore>; TOOL_RUN_RELEASING_TRACES],
}

/// 🪟️ One scene window the trace lane was delivered to: its body key and what its renderer last echoed.
pub struct ToolRunTraceWindow {
    pub body_key: String,
    pub echoed: Option<ToolRunTraceCursor>,
    pub answered: bool,
    stalls: u8,
}

impl<A: ArtifactApp> Default for ToolRunLedger<A> {
    fn default() -> Self {
        Self {
            retiring_entries:None,entry_retirement:None,retirement_refused:false,
            next_run: 1,
            driver_cursor: 0,
            entries: Vec::new(),
            selected: None,
            driver: ToolRunDriver::default(),
            retired_jobs: Vec::new(),
            retired_publications: Vec::new(),
            retired_snapshots: Vec::new(),
            snapshot_retirement: None,
            pending_snapshot_alias: None,
            pending_discarded: None,
            discarded: Vec::new(),
            retired_members: Vec::new(),
            closing: false,
            trace_windows: BTreeMap::new(),
            ui_dirty: false,
            document_dirty: false,
            original_receipt: None,
            released_traces: Default::default(),
        }
    }
}

/// 🧾️ Joins posted effects into the uncollected receipt and widens its slot to cover them: the credit quoted before a turn's effects can be smaller than what the context admitted while they ran, and posted effects are never refused.
fn cover_receipt(held:Option<(RetainedCloneGrant,RetainedCloneProgress)>,grant:RetainedCloneGrant,progress:RetainedCloneProgress)->Result<(RetainedCloneGrant,RetainedCloneProgress),Fault>{
    let (slot,posted)=held.unwrap_or_default();
    let total=posted.checked_add(progress).map_err(FaultFrom::into_fault)?;
    Ok((RetainedCloneGrant{maximum_items:slot.maximum_items.max(grant.maximum_items).max(total.copied_items),maximum_copy_bytes:slot.maximum_copy_bytes.max(grant.maximum_copy_bytes).max(total.copied_bytes),maximum_capacity_bytes:slot.maximum_capacity_bytes.max(grant.maximum_capacity_bytes).max(total.retained_capacity_bytes),maximum_release_bytes:slot.maximum_release_bytes.max(grant.maximum_release_bytes).max(total.released_bytes),maximum_depth:slot.maximum_depth.max(grant.maximum_depth).max(1)},total))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

impl<A: ArtifactApp> ToolRunLedger<A> {
    /// 📐️ Reports real retained owner layouts for mounted construction regressions.
    #[cfg(any(test,feature="artifact-app-testing"))]
    pub fn original_owner_layout()->[(&'static str,usize);11]{[("ledger",size_of::<Self>()),("entry",size_of::<ToolRunEntry<A>>()),("entry_retirement",size_of::<ToolRunEntryRetirement<A>>()),("operations",size_of::<semio_plugin_tool_run_operations::OriginalToolRunOperations<A::Snapshot,A::Mutation>>()),("native",size_of::<crate::original_native_tick::OriginalToolRunNativeState>()),("finalize",size_of::<ToolRunFinalize<A>>()),("driver",size_of::<ToolRunDriver>()),("presentation",size_of::<semio_framework_tool_run_presentation::slot::ToolRunPresentationSlot>()),("presentation_update",size_of::<semio_framework_tool_run_presentation::update::ToolRunPresentationUpdate>()),("presentation_seed",size_of::<semio_framework_tool_run_presentation::seed::ToolRunPresentationSeed>()),("tick_cursor",size_of::<semio_framework_tool_run_tick_wire::tick_receive::ToolRunTickNativeCursor>())]}

    /// 🎟️ A retained original receipt stops the next publication callback until transport collects it.
    pub fn has_original_receipt(&self)->bool{self.original_receipt.is_some()}
    /// 🧾️ Transfers the actual caller grant and actual currencies without inventing another operation.
    pub fn take_original_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.original_receipt.take()}
    /// ⚖️ Whether the uncollected receipt fits the credit still open this turn; a larger one waits for its collector.
    pub fn original_receipt_fits(&self,open:RetainedCloneGrant)->bool{self.original_receipt.is_some_and(|(_,progress)|progress.fits(open))}
    pub fn retain_original_receipt(&mut self,grant:RetainedCloneGrant,progress:RetainedCloneProgress)->Result<(),Fault>{
        if progress==RetainedCloneProgress::default(){return Ok(());}
        self.original_receipt=Some(cover_receipt(self.original_receipt,grant,progress)?);Ok(())
    }
    /// 🫗️ Moves the preview of every published run out of its entry, keeping the records its panel lists. A run whose
    /// preview finds no free place keeps it until one is free.
    pub fn detach_released_traces(&mut self) {
        for entry in self.entries.iter_mut() {
            if !(entry.definition.mutating && entry.slot.state == ToolRunState::Finalized) || entry.trace.is_empty() {
                continue;
            }
            let Some(place) = self.released_traces.iter_mut().find(|place| place.is_none()) else { return };
            entry.kept_trace = entry.recent_trace.iter().filter_map(|key| entry.trace.record(*key).map(|record| (*key, *record))).collect();
            *place = Some(std::mem::replace(&mut entry.trace, semio_framework_tool_run::ToolRunTraceStore::new(entry.identity)));
        }
    }

    /// 🫗️ One portion of one detached preview: as much as the turn's grant and [`TOOL_RUN_TRACE_RELEASE_WALL_US`] allow,
    /// paid as one receipt. `None` when nothing is detached.
    pub fn release_trace_portion(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<RetainedCloneStep>, semio_framework_job::OriginalTurnFailure> {
        let Some(place) = self.released_traces.iter_mut().find(|place| place.is_some()) else { return Ok(None) };
        let grant = cx.retained_grant();
        if cx.should_yield() || grant.maximum_items == 0 {
            return Ok(Some(RetainedCloneStep::Progress(Default::default())));
        }
        let until = cx.now_us().map(|now| now.saturating_add(TOOL_RUN_TRACE_RELEASE_WALL_US));
        let trace = place.as_mut().expect("the found place holds a preview");
        let Some((portion, performed)) = cx.with_original_effect(grant, |cx, effect| trace.release_portion(effect, &mut || until.is_some_and(|until| cx.now_us().is_some_and(|now| now < until))))? else {
            return Ok(Some(RetainedCloneStep::Progress(Default::default())));
        };
        let mut progress = portion?;
        if trace.release_demand()? == RetirementDemand::default() {
            *place = None;
            progress.copied_items = 1;
        }
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX).max(progress.copied_items as u64));
        cx.consume_retained(progress)?;
        Ok(Some(RetainedCloneStep::Progress(progress)))
    }

    /// 👑️ The primary run: the non-terminal mutating run, else the most recent run.
    fn primary_index(&self) -> Option<usize> {
        self.entries.iter().position(|entry| entry.definition.mutating && !entry.slot.state.is_terminal()).or_else(|| self.entries.iter().enumerate().max_by_key(|(_, entry)| entry.slot.run).map(|(index, _)| index))
    }

    /// 🎫️ Captures the live mutating parent identity for a retained child publication.
    pub fn child_publication_parent(&self) -> Option<ToolRunIdentity> {
        self.child_publication_parent_context().map(|(_, parent)| parent)
    }

    /// 🧭️ Borrows the active mutating tool ID alongside its exact publication identity.
    pub fn child_publication_parent_context(&self) -> Option<(&str, ToolRunIdentity)> {
        let entry = self.primary_index().map(|index| &self.entries[index])?;
        (entry.definition.mutating
            && entry.identity.id.run == entry.slot.run
            && entry.identity.generation == entry.slot.generation
            && matches!(entry.slot.state, ToolRunState::Starting | ToolRunState::Running | ToolRunState::Paused | ToolRunState::Complete))
            .then_some((entry.tool_id.as_str(), entry.identity))
    }

    /// 📬️ Wakes the same live run once for its committed child, retaining no receipt payload.
    pub fn wake_published_child(&self, fence: Option<semio_plugin_decl_app::ChildPublicationFence>, published: (u64,[u8;32]), current: (u64,[u8;32]), settled: &mut bool, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(semio_plugin_decl_app::ChildPublicationFence::Live((instance, run, generation, base, _))) = fence else { return Ok(true) };
        if *settled { return Ok(true) }
        cx.with_original_retirement(|cx| {
            let fuel = u64::from(self.entries.len().max(1).ilog2()) + 2;
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() };
            if cx.fuel_remaining() < fuel || !progress.fits(cx.retained_grant()) || cx.retained_grant().maximum_depth == 0 { return Ok(false) }
            cx.consume_retained(progress)?;
            cx.consume_fuel(fuel);
            *settled = true;
            if let Ok(index) = self.entries.binary_search_by_key(&run, |entry| entry.slot.run) {
                let entry = &self.entries[index];
                let identity = entry.identity;
                if current == published && entry.definition.mutating && identity.id.app_instance_id == instance && identity.id.run == run && entry.slot.generation == identity.generation && ((identity.generation == generation && identity.base_revision == base) || (identity.generation == generation.wrapping_add(1) && identity.base_revision == published.1)) && matches!(entry.slot.state, ToolRunState::Starting | ToolRunState::Running | ToolRunState::Paused | ToolRunState::Complete) { entry.port.wake(); }
            }
            Ok(true)
        })
    }

    /// 🔒️ Checks the exact parent again before a retained child publishes.
    pub fn child_publication_parent_is_current(&self, parent: ToolRunIdentity) -> bool {
        self.child_publication_parent() == Some(parent)
    }

    /// ↩️ Whether the primary run holds a pending edit that `undo`, `redo` and Escape cancel instead of stepping the history: a
    /// mutating run that a restart rebuilds and that is not yet finalizing.
    pub fn holds_pending_edit(&self) -> bool {
        self.primary_index().is_some_and(|index| {
            let entry = &self.entries[index];
            entry.definition.mutating
                && entry.definition.reconfigure == semio_framework_tool_run::ToolRunReconfigurePolicy::Restart
                && matches!(entry.slot.state, ToolRunState::Starting | ToolRunState::Running | ToolRunState::Paused | ToolRunState::Complete)
        })
    }

    /// ⛔️ Aborts the pending edit [`Self::holds_pending_edit`] names; `false` when there is none.
    pub fn cancel_pending_edit(&mut self) -> bool {
        if !self.holds_pending_edit() {
            return false;
        }
        self.select_primary();
        let Some(slot) = self.slot() else { return false };
        let cancelled = matches!(self.apply_event(semio_framework_tool_run::ToolRunEvent::Abort { run: slot.run, generation: slot.generation, publishing: false }), Ok(semio_framework_tool_run::ToolRunEffect::CloseJob));
        if cancelled {
            self.close_current_job();
        }
        cancelled
    }

    /// 👑️ Selects the primary run.
    pub fn select_primary(&mut self) {
        self.selected = self.primary_index();
    }

    /// 🎯️ Selects run `run`; `false` (and no selection) when this instance holds no such run.
    pub fn select_run(&mut self, run: u64) -> bool {
        self.selected = self.entries.iter().position(|entry| entry.slot.run == run);
        self.selected.is_some()
    }

    /// 🗂️ Every run this instance holds, oldest first.
    pub fn views(&self) -> Vec<ToolRunView> {
        self.entries.iter().map(|entry| entry.view()).collect()
    }

    /// 🪟️ The run a window renders: the most recent read-only run started from `window_id`, else the primary run.
    /// 🪟️ Fixed original reads stay borrowed from the selected entry's immutable native presentation.
    pub fn original_view_for(&self,window_id:Option<&str>,child_generation:u64)->Option<semio_framework_tool_run_presentation::ToolRunView<'_>>{
        let index=self.window_index(window_id).or_else(||self.primary_index())?;
        let entry=&self.entries[index];
        if !entry.child_inputs_current(child_generation) { return None; }
        entry.native.borrowed_view(entry.identity,entry.slot.state)
    }

    /// 📸️ One paid strong alias retains the exact original presentation for an owned command context.
    pub fn capture_original_view_for(&self,window_id:Option<&str>,child_generation:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<semio_framework_tool_run_presentation::ToolRunCapturedView>,ValueError>{
        let Some(index)=self.window_index(window_id).or_else(||self.primary_index())else{return Ok(None)};let entry=&self.entries[index];
        if !entry.child_inputs_current(child_generation) { return Ok(None); }
        let Some((captured,performed))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|entry.native.capture(entry.identity,entry.slot.state,effect))?else{return Ok(None)};
        if let Some((capture,receipt))=captured?{cx.consume_retained(receipt)?;cx.consume_fuel(1u64.max(u64::try_from(performed).unwrap_or(u64::MAX)));Ok(Some(capture))}else{Ok(None)}
    }

    pub fn view_for(&self, window_id: Option<&str>) -> Option<ToolRunView> {
        self.window_index(window_id).or_else(|| self.primary_index()).map(|index| self.entries[index].view())
    }

    pub fn poll_view_for(&self,window_id:Option<&str>)->Option<semio_plugin_decl_views::tool_run_contract::ToolRunPollView<'_>>{self.window_index(window_id).or_else(||self.primary_index()).map(|index|{let entry=&self.entries[index];semio_plugin_decl_views::tool_run_contract::ToolRunPollView{tool_id:&entry.tool_id,identity:entry.identity,state:entry.slot.state}})}

    fn window_index(&self, window_id: Option<&str>) -> Option<usize> {
        let window_id = window_id?;
        self.entries.iter().enumerate().filter(|(_, entry)| !entry.definition.mutating && entry.window.as_ref().is_some_and(|(id, _)| id == window_id)).max_by_key(|(_, entry)| entry.slot.run).map(|(index, _)| index)
    }

    pub fn state(&self) -> Option<ToolRunState> {
        selected_entry!(self).map(|entry| entry.slot.state)
    }

    pub fn slot(&self) -> Option<ToolRunSlot> {
        selected_entry!(self).map(|entry| entry.slot)
    }

    pub fn identity(&self) -> Option<ToolRunIdentity> {
        selected_entry!(self).map(|entry| entry.identity)
    }

    pub fn tool_id(&self) -> Option<&str> {
        selected_entry!(self).map(|entry| entry.tool_id.as_str())
    }

    /// 📮️ The port every job of the selected run shares with its app instance.
    pub fn port(&self) -> Option<&ToolRunJobPort> {
        selected_entry!(self).map(|entry| &entry.port)
    }

    pub fn provisional(&self) -> &[A::Mutation] {
        selected_entry!(self).map_or(&[], |entry| entry.provisional.as_slice())
    }

    pub fn provisional_entities(&self) -> Option<&BTreeSet<u64>> {
        selected_entry!(self).map(|entry| &*entry.entities)
    }

    pub fn steps(&self) -> Option<&ToolRunStepRing> {
        selected_entry!(self).map(|entry| &entry.steps)
    }

    pub fn trace(&self) -> Option<&ToolRunTraceStore> {
        selected_entry!(self).map(|entry| &entry.trace)
    }

    pub fn conflicts(&self) -> u32 {
        selected_entry!(self).map_or(0, |entry| entry.conflicts)
    }

    pub fn is_refolding(&self) -> bool {
        selected_entry!(self).is_some_and(|entry| entry.refold.is_some())
    }

    /// 📸️ The current run's last `StepOutcome::CheckpointReady` state, the one a rebuilt job continues from.
    pub fn checkpoint(&self) -> Option<&[u8]> {
        selected_entry!(self)?.checkpoint.as_deref()
    }

    /// 🔑️ The trace key allocator every job of the current run shares.
    pub fn trace_keys(&self) -> Option<&ToolRunTraceKeys> {
        selected_entry!(self).map(|entry| &entry.trace_keys)
    }

    /// 🏷️ `(provisional length at the end of the appending tick, entity)` per provisional entity, in append order.
    pub fn entity_marks(&self) -> &[(u32, u64)] {
        selected_entry!(self).map_or(&[], |entry| entry.entity_marks.as_slice())
    }

    /// 🪟️ `(window instance id, window kind id)` the current run was started from.
    pub fn window(&self) -> Option<(&str, &str)> {
        selected_entry!(self)?.window.as_ref().map(|(window_id, window_kind_id)| (window_id.as_str(), window_kind_id.as_str()))
    }

    /// 📊️ Progress snapshot derived from the ledger (§2.3); the step ring is the framework's own.
    pub fn progress(&self) -> Option<semio_framework_tool_run::ToolRunProgress> {
        selected_entry!(self).map(ToolRunEntry::progress)
    }

    /// 🪞️ The document a renderer reads: the mutating run's overlay while it holds provisional state, else `committed`.
    /// Read-only runs author no provisional edit, so their overlays never compose.
    pub fn overlay_or<'a>(&'a self, committed: &'a Arc<A::Snapshot>, child_generation: u64) -> &'a Arc<A::Snapshot> {
        match self.entries.iter().find(|entry| entry.definition.mutating && !entry.slot.state.is_terminal()) {
            Some(entry) if matches!(entry.slot.state, ToolRunState::Starting | ToolRunState::Running | ToolRunState::Paused | ToolRunState::Complete | ToolRunState::Finalizing) && entry.child_inputs_current(child_generation) && !Arc::ptr_eq(&entry.overlay, &entry.base) => &entry.overlay,
            _ => committed,
        }
    }

    /// 🧩️ The composed children a renderer reads (§20.15): the mutating member run's composed read while it holds provisional
    /// state, else `live`. The parent document is untouched by a member run, so [`Self::overlay_or`] answers `committed`.
    pub fn children_or<'a>(&'a self, live: &'a ChildContentView) -> &'a ChildContentView {
        match self.entries.iter().find(|entry| entry.definition.mutating && !entry.slot.state.is_terminal()) {
            Some(entry) if matches!(entry.slot.state, ToolRunState::Starting | ToolRunState::Running | ToolRunState::Paused | ToolRunState::Complete | ToolRunState::Finalizing) => entry.member.as_ref().and_then(|member| member.children.as_ref()).unwrap_or(live),
            _ => live,
        }
    }

    /// 🧩️ The `(slot, child id)` of the member the selected run edits, `None` for a run on the document's own store.
    pub fn member(&self) -> Option<(&str, &str)> {
        selected_entry!(self)?.member.as_ref().map(|member| (member.slot.as_str(), member.child_id.as_str()))
    }

    /// 🧩️ The selected member run's provisional ops (that member's `OpBinary` ops); empty for a document run.
    pub fn member_ops(&self) -> &[Vec<u8>] {
        selected_entry!(self).and_then(|entry| entry.member.as_ref()).map_or(&[], |member| member.ops.as_slice())
    }

    pub fn view(&self) -> Option<ToolRunView> {
        selected_entry!(self).map(ToolRunEntry::view)
    }

    /// ⏪️ Whether a non-terminal mutating run holds provisional state on this instance: history editing cannot open then.
    pub fn holds_mutating_run(&self) -> bool {
        self.entries.iter().any(|entry| entry.definition.mutating && !entry.slot.state.is_terminal())
    }

    /// 🧊️ `freeze` rebase policy: local artifact emits fail with `toolRun.busy` while a freezing run is non-terminal.
    pub fn freezes_local_emits(&self) -> bool {
        self.entries.iter().any(|entry| entry.definition.rebase == ToolRunRebasePolicy::Freeze && !entry.slot.state.is_terminal())
    }

    /// 🏃️ Whether a driver turn has work: any run's stepping job, refold, close, finalize or port effects, or cold
    /// retirement. A job waiting on its port is not work.
    pub fn has_pending_work(&self) -> bool {
        self.released_traces.iter().any(Option::is_some)||self.entries.iter().any(|entry|entry.definition.mutating&&entry.slot.state==ToolRunState::Finalized&&!entry.trace.is_empty())||self.retiring_entries.is_some()||self.entry_retirement.is_some()||self.entries.iter().any(|entry|entry.native.close_requested())||!self.retired_jobs.is_empty()
            || !self.retired_publications.is_empty()
            || !self.retired_snapshots.is_empty()
            || self.snapshot_retirement.is_some()
            || self.pending_snapshot_alias.is_some()
            || self.pending_discarded.is_some()
            || !self.discarded.is_empty()
            || !self.retired_members.is_empty()
            || self.entries.iter().any(|entry| entry.has_pending_work())
    }

    /// 🧬️ Applies one decoded tick to the current run (the driver's per-tick O(k) overlay append);
    /// ticks of another run or generation are stale no-ops.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn apply_tick(&mut self, tick: ToolRunTick) -> Result<ToolRunTickReceipt, Fault> where A::Snapshot:Clone,A::Mutation:protocol::ColdMutation<A::Snapshot> {
        let Some(entry) = selected_entry_mut!(self) else { return Ok(ToolRunTickReceipt { stale: true, ..ToolRunTickReceipt::default() }) };
        entry.apply_tick(tick, &mut self.discarded)
    }

    /// 🪟️ A window-config publication happened; the driver treats it as a settings change.
    pub fn note_window_config_published(&mut self) {
        self.driver.window_config_publications = self.driver.window_config_publications.wrapping_add(1);
    }

    /// 👥️ Ephemeral-shared presence summary (§3.4), `completed ≤ total` by construction.
    pub fn presence(&self) -> Option<protocol::PresenceToolRun> {
        let entry = &self.entries[self.primary_index()?];
        let (stage, completed, total) = entry.native.borrowed_view(entry.identity, entry.slot.state)
            .map_or((entry.stage, entry.completed, entry.total), |view| {
                (view.progress.stage, view.progress.completed, view.progress.total)
            });
        let (completed, total) = entry.saving_bytes().map_or((completed, total), |(completed, total)| (completed, Some(total)));
        Some(protocol::PresenceToolRun {
            tool_id: entry.tool_id.clone(),
            state: protocol::PresenceToolRunState::from_wire_name(entry.slot.state.as_str())?,
            stage,
            completed: total.map_or(completed, |limit| completed.min(limit)),
            total,
        })
    }

    /// 👻️ What a window holding `cursor` receives of `entry`'s trace: the pages after it, or one clear once the run's published
    /// result shows in its place ([`semio_framework_tool_run::tool_run_shows_trace`]). The records stay for the panel until
    /// the run is dismissed.
    fn entry_trace_delta(entry: &ToolRunEntry<A>, cursor: Option<ToolRunTraceCursor>, byte_budget: usize) -> Option<ToolRunTraceDelta> {
        if semio_framework_tool_run::tool_run_shows_trace(entry.slot.state, entry.definition.mutating, entry.finalize.as_ref().is_some_and(|finalize| finalize.published)) {
            return Some(entry.trace.delta_after(cursor, byte_budget));
        }
        cursor.is_none_or(|cursor| cursor.page > 0).then(|| ToolRunTraceDelta { identity: entry.identity, clear: true, next: 0, pages: Vec::new() })
    }

    /// 📼️ Base64url (unpadded) `ToolRunTraceDelta` after `cursor`, for the scene lane `toolRunTrace` (§3.2).
    ///
    /// - A cursor of another run or generation, or none, gets `clear` plus the resend of the live log.
    /// - A caught-up cursor gets `None`, so an idle run costs nothing.
    /// - Without a run (dismissed or retired), a renderer still holding pages (`page > 0`) gets one empty
    ///   `clear` delta; `page == 0` already means an empty layer.
    pub fn trace_delta(&self, cursor: Option<ToolRunTraceCursor>, byte_budget: usize) -> Option<String> {
        let index = cursor.and_then(|cursor| self.entries.iter().position(|entry| entry.slot.run == cursor.run)).or_else(|| self.primary_index());
        let delta = match index.map(|index| &self.entries[index]) {
            Some(entry) => Self::entry_trace_delta(entry, cursor, byte_budget)?,
            None => {
                let cursor = cursor.filter(|cursor| cursor.page > 0)?;
                ToolRunTraceDelta { identity: ToolRunIdentity { id: ToolRunId { app_instance_id: 0, run: cursor.run }, generation: cursor.generation, base_revision: [0; 32] }, clear: true, next: 0, pages: Vec::new() }
            }
        };
        tool_run_trace_lane_text(&delta)
    }

    /// 🪟️ The lane text scene window `window_id` (body `body_key`) receives for its echoed `cursor`, and the
    /// bookkeeping that keeps a delivery backlog moving: pages left after the byte budget mark the ledger
    /// UI-dirty until the renderer's cursor stands still for `TOOL_RUN_TRACE_STALL_REFRESHES` refreshes.
    pub fn trace_lane(&mut self, window_id: &str, body_key: &str, cursor: Option<ToolRunTraceCursor>, byte_budget: usize) -> Option<String> {
        let Some(entry) = self.window_index(Some(window_id)).or_else(|| self.primary_index()).map(|index| &self.entries[index]) else {
            self.trace_windows.remove(window_id);
            return self.trace_delta(cursor, byte_budget);
        };
        let delta = Self::entry_trace_delta(entry, cursor, byte_budget);
        let backlog = delta.as_ref().is_some_and(|delta| delta.next < entry.trace.next_page() && !(delta.clear && delta.pages.is_empty()));
        let window = self.trace_windows.entry(window_id.to_string()).or_insert_with(|| ToolRunTraceWindow { body_key: body_key.to_string(), echoed: None, answered: false, stalls: 0 });
        if window.body_key != body_key {
            window.body_key = body_key.to_string();
        }
        window.stalls = if window.answered && window.echoed == cursor { window.stalls.saturating_add(1) } else { 0 };
        window.echoed = cursor;
        window.answered = true;
        if backlog && window.stalls < TOOL_RUN_TRACE_STALL_REFRESHES {
            self.ui_dirty = true;
        }
        tool_run_trace_lane_text(&delta?)
    }

    /// 🧹️ Forgets scene windows that closed or stopped hosting a scene surface.
    pub fn retain_trace_windows(&mut self, live: impl Fn(&str) -> bool) {
        self.trace_windows.retain(|window_id, _| live(window_id));
    }

    /// 🎯️ The minimal UI scope a run change dirties: the ToolRun panel body, the body of every scene window its trace
    /// lane rides in and the body of every window kind the run declares it renders in (`ToolRunDefinition::windows`) —
    /// never unrelated windows or panels.
    pub fn dirty_scope(&self) -> UiDirtyScope {
        let mut window_bodies: Vec<String> = self.trace_windows.values().map(|window| window.body_key.clone()).chain(self.entries.iter().flat_map(|entry| entry.window_bodies.iter().cloned())).collect();
        window_bodies.sort_unstable();
        window_bodies.dedup();
        UiDirtyScope::Partial { window_bodies, panel_bodies: vec![FRAMEWORK_TOOL_RUN_BODY_KEY.to_string()], utilities: false, tools: false, engagements: false, measures: false, labels: false }
    }

    /// 🚩️ Whether a run change still owes the host a dirty scope.
    pub fn is_ui_dirty(&self) -> bool {
        self.ui_dirty || self.document_dirty
    }

    pub fn apply_event(&mut self, event: ToolRunEvent) -> Result<ToolRunEffect, ToolRunRejection> {
        let transition = ToolRunMachine::apply(self.slot(), event)?;
        if transition.slot.is_none()&&selected_entry!(self).and_then(|entry|entry.finalize.as_ref()).is_some_and(|finalize|!finalize.ingress.terminal_is_empty()||finalize.publication.is_some()){return Err(ToolRunRejection::Busy);}
        match (self.selected, transition.slot) {
            (Some(index), Some(slot)) => {
                let entry = &mut self.entries[index];
                let generation_changed = entry.slot.generation != slot.generation;
                entry.slot = slot;
                if generation_changed {
                    entry.rebind();
                }
            }
            (Some(index), None) => {
                let entry = self.entries.remove(index);
                self.retire_entry(entry);
                self.select_primary();
            }
            (None, _) => {}
        }
        Ok(transition.effect)
    }

    /// ♻️ Links the same original entry frames without allocating a separate retirement queue.
    pub fn retire_entry(&mut self,mut entry:Box<ToolRunEntry<A>>){entry.retired_next=self.retiring_entries.take();self.retiring_entries=Some(entry);}

    pub fn retire_owners(&mut self, job: Option<ToolRunJobSlot<A::Config,A::Snapshot,A::Mutation>>, mut provisional: Vec<A::Mutation>, finalize: Option<ToolRunFinalize<A>>) {
        assert!(finalize.as_ref().is_none_or(|finalize|finalize.ingress.terminal_is_empty()),"original ToolRun ingress remains in its entry until granted closure");
        if let Some(mut job) = job {
            job.begin_close();
            self.retired_jobs.push(job);
        }
        self.discarded.append(&mut provisional);
        if let Some(publication) = finalize.and_then(|finalize| finalize.publication) {
            self.retired_publications.push(publication);
        }
    }

    pub fn close_current_job(&mut self) {
        let Some(entry) = selected_entry_mut!(self) else { return };
        entry.settle_refold();
        if entry.native.has_pending_tick(){entry.native.request_close();}
        if let Some(mut job) = entry.job.take() {
            job.begin_close();
            self.retired_jobs.push(job);
        }
    }

    /// 🎯️ Hands the current job the entry's identity through `retarget`; a job that is not retargetable, or
    /// declines, is closed so the driver rebuilds it from its checkpoint.
    pub fn retarget_current_job(&mut self, retarget: impl FnOnce(&mut dyn ToolRunRetargetableJob<A::Config, A::Snapshot, A::Mutation>, ToolRunIdentity) -> bool) {
        let Some(entry) = selected_entry_mut!(self) else { return };
        let identity = entry.identity;
        let Some(slot) = entry.job.as_mut() else { return };
        if slot.retargetable().is_some_and(|job| retarget(job, identity)) {
            slot.generation = semio_framework_job::Generation(u64::from(identity.generation));
            entry.port.wake();
        } else {
            self.close_current_job();
        }
    }

    /// 🪢️ Hands a resident job the current identity and base; any other job is closed and rebuilt.
    pub fn rebind_current_job(&mut self) {
        let Some(base) = selected_entry!(self).map(|entry| Arc::clone(&entry.base)) else { return };
        self.retarget_current_job(|job, identity| {
            job.rebind(identity, base);
            true
        });
        if let Some(entry) = selected_entry_mut!(self) {
            entry.note_restatement();
        }
    }

    /// 🧹️ Throws the run's provisional work away, payload included: an abort, a fault, a rebase-restart
    /// or a reconfigure-restart invalidates the run's whole intermediate result, so the windows that
    /// read `ToolRunView::payload` must stop showing it.
    pub fn discard_provisional(&mut self) {
        self.release_provisional(false);
    }

    /// 🧹️ Releases the provisional ops a COMPLETED finalize has already published, keeping the run's
    /// `payload`. The payload is not provisional work — it is the run's own result (§2.3: "the latest
    /// intermediate result of the run … the run's windows read it back through
    /// `ToolRunView::payload`"), and a `mutating: false` run publishes nothing else at all, so clearing
    /// it on finalize is what made a finished read-only run's windows revert to their pre-run render the
    /// instant it reached `Finalized`. It is cleared on a genuine discard and when the entry retires.
    pub fn release_provisional(&mut self, keep_payload: bool) {
        let Some(entry) = selected_entry_mut!(self) else { return };
        self.discarded.append(&mut entry.provisional);
        entry.entity_marks.clear();
        entry.replace_entities(BTreeSet::new());
        if let Some(running) = entry.refold.take().and_then(|refold| refold.running) {
            entry.displaced.push(Arc::new(running));
        }
        let overlay = Arc::clone(&entry.base);
        entry.replace_overlay(overlay);
        entry.checkpoint.clear();
        if let Some(member) = entry.member.as_mut() {
            member.release();
        }
        if !keep_payload {
            entry.native.request_close();
            entry.replace_payload(None);
        }
    }

    /// 🧹️ Advances the owners that outlived their slot by one bounded unit; `None` when nothing is retiring.
    pub fn retirement_demands(&self,store:&ArtifactStore<A::Snapshot,A::Mutation>,body:usize)->Result<RetirementDemand,ValueError>{
        if self.closing{if let Some(trace)=self.released_traces.iter().flatten().next(){let demand=trace.release_demand()?;return Ok(if demand==RetirementDemand::default(){RetirementDemand{copy_bytes:size_of::<Option<semio_framework_tool_run::ToolRunTraceStore>>(),depth:1,..Default::default()}}else{demand});}}
        if let Some(entry)=self.entry_retirement.as_ref(){return if entry.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<ToolRunEntryRetirement<A>>>>(),release_bytes:size_of::<ToolRunEntryRetirement<A>>(),depth:1,..Default::default()})}else{entry.demand(store,body)}}
        if self.retiring_entries.is_some()||self.closing&&!self.entries.is_empty(){return Ok(ToolRunEntryRetirement::<A>::capture_demand())}
        if let Some(entry)=self.entries.iter().find(|entry|entry.native.close_requested()){return entry.native.next_close_demands(body)}
        if let Some(job)=self.retired_jobs.last(){
            if job.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<ToolRunJobSlot<A::Config,A::Snapshot,A::Mutation>>(),release_bytes:job.scaffold_release_bytes(),depth:1,..Default::default()});}
            return job.next_demands(body);
        }
        if let Some(publication)=self.retired_publications.last(){
            if publication.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<store::os_store::one_item_publication::ArtifactStoreBatchPublication<A::Snapshot,A::Mutation>>(),depth:1,..Default::default()});}
            let mut demand=publication.retirement_demands(body)?;demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"tool publication close depth overflow"))?;return Ok(demand);
        }
        if self.snapshot_retirement.is_some(){return tool_erased_retirement_demand(&self.snapshot_retirement,body);}
        if self.pending_snapshot_alias.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<Arc<A::Snapshot>>>(),capacity_bytes:semio_framework_value::factory::FactorySharedRetirement::<A::Snapshot>::constructor_capacity_bytes(),depth:2,..Default::default()});}
        if self.pending_discarded.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<A::Mutation>>(),capacity_bytes:store.owned_mutation_retirement_birth_bytes()?,depth:2,..Default::default()});}
        if !self.retired_snapshots.is_empty()||self.entries.iter().any(|entry|!entry.displaced.is_empty()){return Ok(RetirementDemand{copy_bytes:2*size_of::<Option<Arc<A::Snapshot>>>(),depth:1,..Default::default()});}
        if !self.discarded.is_empty(){return Ok(RetirementDemand{copy_bytes:2*size_of::<Option<A::Mutation>>(),depth:1,..Default::default()});}
        if let Some((key,window))=self.trace_windows.iter().next(){return Ok(RetirementDemand{copy_bytes:size_of::<(String,ToolRunTraceWindow)>(),release_bytes:key.capacity().saturating_add(window.body_key.capacity()),depth:1,..Default::default()});}
        macro_rules! ledger_quote {($field:ident)=>{if let Some(demand)=ledger_empty_backing_demand(&self.$field)?{return Ok(demand);}};}
        ledger_quote!(entries);ledger_quote!(retired_jobs);ledger_quote!(retired_publications);ledger_quote!(retired_snapshots);ledger_quote!(discarded);ledger_quote!(retired_members);
        if !self.retired_members.is_empty()||!self.trace_windows.is_empty(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original tool member and trace metadata retain their granted retirement authority"));}
        Ok(Default::default())
    }
    pub fn retire_step(&mut self,store:&mut ArtifactStore<A::Snapshot,A::Mutation>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<RetainedCloneStep>,semio_framework_job::OriginalTurnFailure>{
        let grant=cx.retained_grant();if cx.should_yield(){return Ok(Some(RetainedCloneStep::Progress(Default::default())))}
        if self.has_original_receipt(){return Ok(Some(RetainedCloneStep::Progress(Default::default())));}
        if self.closing{if let Some(step)=self.release_trace_portion(cx)?{return Ok(Some(step));}}
        if grant.maximum_items==0{return Ok(Some(RetainedCloneStep::Progress(Default::default())));}
        let demand=self.retirement_demands(store,grant.maximum_copy_bytes)?;if demand==RetirementDemand::default(){return Ok(None)}
        if let semio_framework_job::TurnVerdict::Failed(refusal)=semio_framework_job::turn_verdict(demand,cx.original_turn_ceiling().0,0){
            if self.retirement_refused&&!self.closing{return Ok(None);}
            self.retirement_refused=true;return Err(refusal.fault("tool run retirement").into());
        }
        if !tool_grant_funds(grant,demand){return Ok(Some(RetainedCloneStep::Progress(Default::default())));}
        if let Some(entry)=self.entry_retirement.as_mut(){
            if !entry.terminal_is_empty(){return entry.step(store,cx).map(Some)}
            let step=retired(cx,demand,|_|->Result<RetainedCloneStep,ValueError>{self.entry_retirement=None;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))})?;return Ok(Some(RetainedCloneStep::Progress(step.progress())))
        }
        if self.retiring_entries.is_some()||self.closing&&!self.entries.is_empty(){
            let step=retired(cx,demand,|_|->Result<RetainedCloneStep,ValueError>{
                let original=if let Some(mut entry)=self.retiring_entries.take(){self.retiring_entries=entry.retired_next.take();entry}else{self.entries.pop().unwrap()};
                let mut original=original;
                if !original.trace.is_empty(){if let Some(place)=self.released_traces.iter_mut().find(|place|place.is_none()){*place=Some(std::mem::replace(&mut original.trace,semio_framework_tool_run::ToolRunTraceStore::new(original.identity)));}}
                self.entry_retirement=Some(ToolRunEntryRetirement::capture(original));
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,released_bytes:demand.release_bytes,..Default::default()}))
            })?;return Ok(Some(RetainedCloneStep::Progress(step.progress())))
        }
        if let Some(entry)=self.entries.iter_mut().find(|entry|entry.native.close_requested()){let step=entry.native.close_with(cx,demand)?;return Ok(Some(RetainedCloneStep::Progress(step.progress())))}
        if let Some(job)=self.retired_jobs.last_mut(){
            if job.terminal_is_empty(){let released_bytes=job.scaffold_release_bytes();let step=retired(cx,demand,|_|->Result<RetainedCloneStep,ValueError>{drop(self.retired_jobs.pop());Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes,..Default::default()}))})?;return Ok(Some(RetainedCloneStep::Progress(step.progress())));}
            return job.close_step(cx).map(Some);
        }
        if self.terminal_is_empty(){return Ok(None)}
        if self.retired_publications.is_empty()&&self.snapshot_retirement.is_none()&&self.pending_snapshot_alias.is_some(){
            let step=semio_plugin_ownership::bounded_ownership::plugin_effect_turn(cx,|effect|store.retire_snapshot_alias(&mut self.pending_snapshot_alias,effect).map(|result|RetainedCloneStep::Progress(match result{Some((owner,progress))=>{self.snapshot_retirement=Some(owner);progress},None=>Default::default()})))?;
            return Ok(Some(RetainedCloneStep::Progress(step.progress())))
        }
        if self.retired_publications.is_empty()&&self.snapshot_retirement.is_none()&&self.pending_discarded.is_some(){
            let step=semio_plugin_ownership::bounded_ownership::plugin_effect_turn(cx,|effect|store.retire_owned_mutation(&mut self.pending_discarded,effect).map(|result|RetainedCloneStep::Progress(match result{Some((owner,progress))=>{self.snapshot_retirement=Some(owner);progress},None=>Default::default()})))?;
            return Ok(Some(RetainedCloneStep::Progress(step.progress())))
        }
        let step=retired(cx,demand,|effect|->Result<RetainedCloneStep,semio_framework_value::RetirementPollExit>{let grant=effect.grant();
        if let Some(publication)=self.retired_publications.last_mut(){
            if publication.terminal_is_empty(){drop(self.retired_publications.pop());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
            publication.begin_close();return publication.close_step(effect);
        }
        if self.snapshot_retirement.is_some(){return Ok(close_tool_erased_retirement(&mut self.snapshot_retirement,effect)?);}
        let alias=self.retired_snapshots.pop().or_else(||self.entries.iter_mut().find(|entry|!entry.displaced.is_empty()).and_then(|entry|entry.displaced.pop()));
        if let Some(alias)=alias{self.pending_snapshot_alias=Some(alias);return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
        if let Some(operation)=self.discarded.pop(){self.pending_discarded=Some(operation);return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
        if let Some((key,window))=self.trace_windows.pop_first(){let released_bytes=key.capacity().saturating_add(window.body_key.capacity());drop((key,window));return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes,..Default::default()}));}
        macro_rules! ledger_release {($field:ident)=>{if let Some(step)=close_ledger_backing(&mut self.$field,grant)?{return Ok(step);}};}
        ledger_release!(entries);ledger_release!(retired_jobs);ledger_release!(retired_publications);ledger_release!(retired_snapshots);ledger_release!(discarded);ledger_release!(retired_members);
        if !self.retired_members.is_empty()||!self.trace_windows.is_empty(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original tool metadata retains its granted retirement authority").into());}
        Ok(RetainedCloneStep::Complete(Default::default()))
        })?;Ok(Some(RetainedCloneStep::Progress(step.progress())))
    }

    /// 🚪️ Document close, instance retirement or reload: same as abort, ephemeral state vanishes (§2.2).
    pub fn begin_close(&mut self) {
        if self.closing {
            return;
        }
        self.closing = true;
        self.selected = None;
    }

    /// 🧹️ One bounded close unit of every retiring owner.
    pub fn close_step(&mut self,store:&mut ArtifactStore<A::Snapshot,A::Mutation>,cx:&mut semio_framework_job::StepContext<'_>)->Result<RetainedCloneStep,semio_framework_job::OriginalTurnFailure>{
        if !self.closing{return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"tool run close requires granted entry cancellation before cleanup").into());}
        Ok(self.retire_step(store,cx)?.unwrap_or(RetainedCloneStep::Complete(Default::default())))
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.released_traces.iter().all(Option::is_none)&&self.retiring_entries.is_none()&&self.entry_retirement.is_none()&&ledger_backing_is_empty(&self.entries)&&ledger_backing_is_empty(&self.retired_jobs)&&ledger_backing_is_empty(&self.retired_publications)&&ledger_backing_is_empty(&self.retired_snapshots)&&ledger_backing_is_empty(&self.discarded)&&ledger_backing_is_empty(&self.retired_members)&&self.snapshot_retirement.is_none()&&self.pending_snapshot_alias.is_none()&&self.pending_discarded.is_none()&&self.trace_windows.is_empty()&&!self.has_original_receipt()
    }
}
//#endregion 🔖️Ledger
