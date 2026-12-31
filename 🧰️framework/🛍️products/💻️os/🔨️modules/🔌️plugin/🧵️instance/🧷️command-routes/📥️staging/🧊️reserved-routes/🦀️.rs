//! 🏊️ Staged `reserved-routes` members of the `instance-commands` use cases, as methods of the borrowed bundle (WP7 of the instance family).
//!
//! 🧊️ Framework-reserved routes: the history, clipboard and shared host routes and their commit units.
use semio_framework::{ActionKind, Fault, FaultCode, FaultFrom, FaultOrigin, NOTE_SHELL_COMMAND_ACTION_ID, REVERT_TO_COMMAND_ACTION_ID, SET_HISTORY_COMMAND_FILTER_ACTION_ID};
use semio_plugin_decl_emission::{ActionMeta, Emit};
use semio_plugin_decl_app::ArtifactApp;
use store::os_store::store_schema::{ArtifactCommand, HistoryLane};
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_plugin_job::reserved_jobs::{CLIPBOARD_ACTION_IDS, FrameworkReservedCommit, FrameworkReservedCommitPermit, FrameworkReservedCommitStage, HISTORY_ACTION_IDS, PendingFrameworkReserved, encode_framework_reserved_job_input};
use semio_framework::kernel::{Effect, FRAMEWORK_RESERVED_JOB_KIND, InvocationResult, UiDirtyScope};
use crate::command_bundle::CommandCtx;
use semio_framework_value::DslValue;
use semio_ui_layout::layout::FRAMEWORK_HISTORY_BODY_KEY;
use semio_plugin_retained_command::reserved_route_capacity_lift::FRAMEWORK_RESERVED_ROUTE_CAPACITY;
use std::future::Future;

/// 🪜️ Most units one turn runs of the commit at the head of the queue; the grant and the fuel of the turn stop it earlier.
pub const FRAMEWORK_RESERVED_COMMIT_UNITS_PER_TURN: usize = 256;
use std::collections::HashSet;
use semio_plugin_decl_views::history_view::{HistoryCommandFilter, InverseAction, ShellHistoryReplay};

enum FrameworkHistoryRouteOutcome{Complete(InvocationResult),Pins{changed:bool}}

/// 🙅️ The history notice code of an `undo` or `redo` that found no step of this actor: an undo while the document still holds applied edits names their other author.
#[doc(hidden)]
pub fn history_step_refusal(redo: bool, edits_applied: bool) -> &'static str {
    match (redo, edits_applied) {
        (true, _) => "history.nothing-to-redo",
        (false, true) => "history.undo-of-another-author",
        (false, false) => "history.nothing-to-undo",
    }
}

/// 🚦️ The typed refusal code of a checkout that cannot run yet, in the order the store would refuse it: an open tool recording, a busy durable writer (a running analysis), a history step that still replays; `None` once checkout may run. Never a silent drop: the shell shows the code's EN and DE notice.
#[doc(hidden)]
pub fn checkout_wait_refusal(transaction_open: bool, writer_busy: bool, local_step_pending: bool) -> Option<&'static str> {
    if transaction_open {
        Some("history.checkout-waits-for-transaction")
    } else if writer_busy {
        Some("history.checkout-waits-for-writer")
    } else if local_step_pending {
        Some("history.checkout-waits-for-replay")
    } else {
        None
    }
}
use semio_plugin_interaction::interaction_topology::{INLINE_INTERACTION_MAX_DECODED_ITEMS, INLINE_INTERACTION_MAX_OUTPUT_BYTES, INTERACTION_ACTION_IDS};
use semio_plugin_instance_extension::InstanceExtension;
use store::{MemberFactory, Mutation, ReferenceSpaceMember, SpaceMember};
use semio_plugin_decl_views::child_view::MemberKey;
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_framework::onboarding::RECORD_TUTORIAL_ACTION_ID;
use semio_plugin_instance_jobs::jobs_components::ToolOperations;
use semio_plugin_job::TypedOperationCompletionWitness;
use semio_plugin_retained_command_operation::typed_operation::bounded_json_items;
use semio_plugin_instance_dispatch::dispatch_emit;
use semio_plugin_instance_render::render_history_view::history_command;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_ui_contract::*;
use crate::commands_instance_root::catalogue_snapshot_from_document;
use crate::commands_instance_root::note_shell_command_label;
use semio_plugin_instance_docs::docs_plugin_app_impl::history_changed_event;

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> CommandCtx<'ctx, A, M, X> {
    /// 🧮️ One reserved gesture's work, in the STAGED EDIT ROWS every other capacity in the
    /// runtime is counted in — never the bare item count the route used to hand its job, which
    /// no longer matched the two-row footprint its own config preflight declares.
    async fn framework_reserved_work_items(&mut self, action: &str, args: Option<&DslValue>) -> Result<usize, Fault> {
        let items = self.framework_reserved_route_items(action, args).await?;
        FRAMEWORK_RESERVED_ROUTE_CAPACITY.rows_for_items(items).ok_or_else(|| plugin_sdk_fault(format!("framework reserved route '{action}' declares {items} items beyond its exact work capacity")))
    }

    async fn framework_reserved_route_items(&mut self, action: &str, args: Option<&DslValue>) -> Result<usize, Fault> {
        match action {
            "commitCheckpoint" | "checkoutCheckpoint" => Ok(self.child_composition.children.len().saturating_add(1)),
            REVERT_TO_COMMAND_ACTION_ID => {
                self.as_render().refresh_cache().await?;
                let entry_seq = args.and_then(|value| value.get("entrySeq")).and_then(DslValue::as_f64).map(|seq| seq as u64);
                let target = entry_seq.and_then(|seq| self.history.cache.as_ref().and_then(|(_, _, _, history)| history.commands.iter().find(|entry| entry.seq == seq && entry.revertible)).and_then(|entry| entry.edit_id.clone()));
                match target {
                    Some(edit_id) => {
                        let applied = self.stores.store.applied_edit_ids();
                        Ok(applied.iter().position(|id| *id == edit_id).map_or(1, |position| applied.len().saturating_sub(position + 1).max(1)))
                    }
                    None => Ok(1),
                }
            }
            _ => Ok(1),
        }
    }

    /// 🎰️ `pending_reserved` is DIRECT-MAPPED on `job % ARTIFACT_LIVE_OUTPUT_SLOTS`, and this caller
    /// MINTS the id — so a residue class already held by an unrelated reserved verb (a
    /// `noteShellCommand` the shell records for every user command, an in-flight `undo`) must be
    /// answered by minting into a vacant class, never by faulting the whole route. It used to fault:
    /// a canvas pick landed as `interactive-job.reserved-spawn-capacity` with 63 slots standing empty
    /// (ticket 26/09/02/PUZZLE-3D-END-TO-END battery #44-pre: `framework route 'interactionSelect'
    /// has no exact pending spawn slot`). `retire_pending_reserved_latest_wins` still runs first, so
    /// an interaction storm keeps its latest-wins retirement rather than filling the table.
    pub(super) async fn dispatch_framework_reserved_action(&mut self, action: &str, args: &mut Option<DslValue>, meta: &ActionMeta, cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {
        if let Some(fault) = X::reserved_action_refusal(&*self.time_travel, &*self.tool_runs, action) {
            return Err(fault.into());
        }
        if INTERACTION_ACTION_IDS.contains(&action) {
            return self.dispatch_inline_interaction_action(action, args.as_ref(), meta, cx).await;
        }
        let contract = self.tools.qualified_tool_proof(&*self.stores, action)?.contract();
        if CLIPBOARD_ACTION_IDS.contains(&action) {
            let mut finished=None;
            if !self.as_dispatch().advance_original_reserved_action(action,args,meta,contract,&mut finished,cx).await?{return Ok(None)}
            let operation=finished.ok_or_else(||plugin_sdk_fault("clipboard producer settled without its operation"))?;
            return Ok(Some(self.as_dispatch().reserved_started_result(action,meta,operation).await));
        }
        let args = args.as_ref();
        let decoded_items = bounded_json_items(args, contract.max_decoded_items)?;
        let raw = semio_framework_pack_json::to_json_string(&(action, args.cloned())).into_bytes();
        let work_items = self.framework_reserved_work_items(action, args).await?;
        let job = if let Some(job) = self.pending.superseded_reserved_interaction(action, meta, self.stores.store.generation_now()) {
            self.pending.pending_reserved.get_mut(job).ok_or_else(|| plugin_sdk_fault("superseded reserved interaction lost its pending slot"))?.args = args.cloned();
            job
        } else {
            let Some(permit)=self.as_dispatch().admit_framework_reserved_spawn(action,&raw,decoded_items,meta,cx).await?else{return Ok(None)};
            let job = permit.operation.operation.0;
            self.pending.retire_pending_reserved_latest_wins(action, job);
            assert!(self.pending.pending_reserved.can_insert(job),"original reserved admission seals its exact vacant spawn slot");
            self.pending.pending_reserved.insert_admitted(job, PendingFrameworkReserved { action: action.to_string(), args: args.cloned(), meta: meta.clone(), permit });
            self.tools.release_reserved_emit_slot(job);
            job
        };
        let mut admitted = ToolOperations::<A>::empty_result(action, meta, vec![Effect::SpawnJob { job, kind: FRAMEWORK_RESERVED_JOB_KIND.into(), input: encode_framework_reserved_job_input(work_items as u64, &raw), placement: semio_framework::kernel::JobPlacement::Isolated }], Vec::new(), UiDirtyScope::None)
        .await;
        admitted.output = DslValue::Object(vec![("operationId".into(), DslValue::String(job.to_string())), ("generation".into(), DslValue::String(self.stores.store.generation().to_string()))]);
        Ok(Some(admitted))
    }

    /// 🕹️ Answers an interaction verb in the dispatch turn: it moves only the session interaction snapshot, so it admits no lease or job and queues no commit. It authors through its own admitted receipt under the loan of this turn, never through the identity the host handed over, which holds no Work lender in the shard host.
    async fn dispatch_inline_interaction_action(&mut self, action: &str, args: Option<&DslValue>, meta: &ActionMeta, cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {
        let decoded_items = bounded_json_items(args, INLINE_INTERACTION_MAX_DECODED_ITEMS)?;
        let raw = semio_framework_pack_json::to_json_string(&(action, args.cloned())).into_bytes();
        let Some(permit)=self.as_dispatch().admit_framework_reserved_spawn(action,&raw,decoded_items,meta,cx).await?else{return Ok(None)};
        let mut admit = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
        let receipt = match semio_framework_value::NativeEncodeControl::new(INLINE_INTERACTION_MAX_OUTPUT_BYTES, &mut admit).pause() {
            Ok(receipt) => receipt,
            Err((error, _)) => { self.tools.finish_reserved_emit_producer(&mut *self.pending, permit); return Err(plugin_sdk_fault(error.to_string()).into()); }
        };
        drop(admit);
        let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
        let mut work = cx.native_encoder_work();
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::resume(receipt, &mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).with_work_lender(Box::new(semio_plugin_retained_command_operation::typed_operation::MountedIdentityWork(&mut work)));
        let applied = match self.as_render().dispatch_interaction_action(action, args, meta, &permit, &mut identity).await {
            Ok(result) => self.child_composition.follow_derivable_children(&mut *self.stores, &mut identity).await.map(|_| result).map_err(Fault::from),
            Err(fault) => Err(fault),
        };
        let paused = identity.pause().map_err(|error| plugin_sdk_fault(error.to_string()));
        cx.consume_fuel(work.performed());
        drop(observer);
        self.tools.finish_reserved_emit_producer(&mut *self.pending, permit);
        paused?;
        Ok(Some(applied?))
    }

    /// 🪜️ Runs the bounded units of the commit at the head of the queue that one turn's grant, fuel and progress fund (at most [`FRAMEWORK_RESERVED_COMMIT_UNITS_PER_TURN`]): a turn pays every unit it can fund, not one. Each unit is ONE bounded step. Commits are strictly FIFO,
    /// and the head waits while a finished outcome is still untaken, so at most one outcome is ever
    /// owed to the host. A finished commit leaves its result in `reserved_commit_outcome`. A running
    /// commit never reports itself complete: stages that discover more units than the opening
    /// estimate (the repin of composed pins) grow `total` so `applied` stays below it.
    pub async fn step_framework_reserved_commit(&mut self,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        for _ in 0..FRAMEWORK_RESERVED_COMMIT_UNITS_PER_TURN {
            let before = cx.retained_progress();
            self.step_framework_reserved_commit_unit(cx).await?;
            if self.pending.reserved_commit_outcome.is_some() || self.pending.reserved_commits.is_empty() || cx.should_yield() || cx.retained_progress() == before { break; }
        }
        Ok(())
    }

    async fn step_framework_reserved_commit_unit(&mut self,cx:&mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        if self.pending.reserved_commit_outcome.is_some() {
            return Ok(());
        }
        let Some(mut commit) = self.pending.reserved_commits.pop_front() else {
            return Ok(());
        };
        if commit.sealed.is_some() {
            if !commit.meta.terminal_is_empty() {
                let closed = commit.meta.close_step(cx);
                self.pending.reserved_commits.push_front(commit);
                return closed;
            }
            match commit.permit.lease.retire_step(&self.tools.tool_cancellations, cx) {
                Ok(true) => {
                    if let Some(Some(Ok(result))) = commit.sealed.as_ref() {
                        if !self.tools.typed_completion_outbox.can_push() {
                            self.pending.reserved_commits.push_front(commit);
                            return Ok(());
                        }
                        let witness = TypedOperationCompletionWitness { operation: commit.permit.operation.operation.0, ui_scope: result.ui_scope.clone() };
                        if self.tools.typed_completion_outbox.push(witness).is_err() {
                            self.pending.reserved_commits.push_front(commit);
                            return Ok(());
                        }
                    }
                    if let Some(Some(outcome)) = commit.sealed.take() {
                        self.pending.reserved_commit_outcome = Some(outcome);
                    }
                }
                Ok(false) => self.pending.reserved_commits.push_front(commit),
                Err(failure) => {
                    self.pending.reserved_commits.push_front(commit);
                    return Err(failure);
                }
            }
            return Ok(());
        }
        match self.run_framework_reserved_commit_unit(&mut commit,cx).await {
            Ok(Some(result)) => {
                let result = self.as_render().finish_recorded(commit.log_generation_before, &commit.action, result).await;
                commit.sealed = Some(Some(Ok(result)));
                self.pending.reserved_commits.push_front(commit);
            }
            Ok(None) => {
                commit.applied = commit.applied.saturating_add(1);
                commit.total = commit.total.max(commit.applied.saturating_add(1));
                self.pending.reserved_commits.push_front(commit);
            }
            Err(failure) => {
                if let Some(fault) = failure.plain_refusal().cloned() {
                    drop(failure);
                    commit.sealed = Some(Some(Err(fault)));
                    self.pending.reserved_commits.push_front(commit);
                    return Ok(());
                }
                self.pending.reserved_commits.push_front(commit);
                return Err(failure);
            }
        }
        Ok(())
    }

    async fn run_framework_reserved_commit_unit(&mut self, commit: &mut FrameworkReservedCommit<A::Snapshot,A::Mutation>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {
        let receipt = commit.permit.identity.take().ok_or_else(|| plugin_sdk_fault("reserved commit lost its authoring receipt"))?;
        let token = commit.permit.lease.token.clone();
        let publication = commit.permit.lease.publication_claim.clone();
        let mut progress = commit.permit.identity_progress;
        let mut observer = |next: semio_framework_value::native_encoding::NativeEncodeProgress| { progress = next; !token.is_cancelled_now() && !publication.is_cancelled() };
        let mut work = cx.native_encoder_work();
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::resume(receipt, &mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).with_work_lender(Box::new(semio_plugin_retained_command_operation::typed_operation::MountedIdentityWork(&mut work)));
        let result = match self.run_framework_reserved_commit_unit_admitted(commit, &mut identity,cx).await {
            Ok(output) => self.child_composition.follow_derivable_children(&mut *self.stores, &mut identity).await.map(|_| output).map_err(Into::into),
            Err(fault) => Err(fault),
        };
        commit.permit.identity = Some(identity.pause().map_err(|error| plugin_sdk_fault(error.to_string()))?);
        cx.consume_fuel(work.performed());
        drop(observer);
        commit.permit.identity_progress = progress;
        result
    }

    async fn run_framework_reserved_commit_unit_admitted(&mut self, commit: &mut FrameworkReservedCommit<A::Snapshot,A::Mutation>, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {
        if matches!(commit.stage, FrameworkReservedCommitStage::RevalidateHistory { .. }) {
            self.as_render().revalidate_interaction_on_document_change(identity).await?;
            let FrameworkReservedCommitStage::RevalidateHistory { result } = std::mem::replace(&mut commit.stage, FrameworkReservedCommitStage::Validate) else { unreachable!() };
            return Ok(Some(result))
        }
        if commit.permit.is_cancelled().await{
            match &mut commit.stage{FrameworkReservedCommitStage::Revert{closing,..}|FrameworkReservedCommitStage::Repin{closing,..}=>*closing=true,_=>return Err(Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.cancelled"),format!("framework route '{}' was cancelled between commit units",commit.action)).into())}
        }
        if matches!(commit.stage, FrameworkReservedCommitStage::Validate) {
            self.stores.validate_framework_reserved_commit(X::reserved_action_refusal(&*self.time_travel, &*self.tool_runs, &commit.action), &commit.action, &commit.permit).await?;
            commit.stage = match history_command::<A>(&commit.action, commit.args.as_ref()).await {
                Some(ArtifactCommand::CommitCheckpoint { message, authors }) if !self.child_composition.children.is_empty() => {
                    let keys: Vec<MemberKey> = self.child_composition.children.keyed_entries().map(|(key, _)| key.to_key()).collect();
                    self.child_composition.admit_child_content_publication_span(keys.len())?;
                    commit.total = keys.len() as u64 + 1;
                    FrameworkReservedCommitStage::CheckpointChildren { message: message.unwrap_or_else(|| "checkpoint".to_string()), authors, keys, next: 0, pins: Vec::new(), moved: false }
                }
                _ => {
                    commit.total = 1;
                    FrameworkReservedCommitStage::Route { pins: Vec::new(), moved: false }
                }
            };
        }
        match std::mem::replace(&mut commit.stage, FrameworkReservedCommitStage::Validate) {
            FrameworkReservedCommitStage::RevalidateHistory { .. } => unreachable!(),
            FrameworkReservedCommitStage::Validate => Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.reserved-commit-stage"), format!("framework route '{}' re-entered its validation unit", commit.action)).into()),
            FrameworkReservedCommitStage::CheckpointChildren { message, authors, keys, next, mut pins, mut moved } => {
                if let Some(key) = keys.get(next) {
                    let (dirty, pin) = self.child_composition.checkpoint_child_unit(&message, &authors, key.borrowed(), identity).await?;
                    moved |= dirty;
                    pins.extend(pin);
                }
                commit.stage = if next + 1 < keys.len() {
                    FrameworkReservedCommitStage::CheckpointChildren { message, authors, keys, next: next + 1, pins, moved }
                } else {
                    FrameworkReservedCommitStage::Route { pins, moved }
                };
                Ok(None)
            }
            FrameworkReservedCommitStage::Route { pins, moved } => {
                let moved = moved || (!pins.is_empty() && self.stores.store.current_checkpoint_id().and_then(|id| self.stores.store.envelope().vcs.checkpoints.iter().find(|checkpoint| checkpoint.id == id)).is_some_and(|checkpoint| checkpoint.composition_pins != pins));
                let action = commit.action.clone();
                if HISTORY_ACTION_IDS.contains(&action.as_str()) {
                    let generation = self.stores.store.generation();
                    let outcome=self.commit_framework_history_route(&action,commit.args.as_ref(),commit.meta.get(),&commit.permit,!pins.is_empty(),moved,identity).await;
                    let outcome=match outcome{Ok(route)=>self.stores.follow_document_edits(identity).await.map(|()|route),refused=>refused};
                    let result=match outcome{Ok(FrameworkHistoryRouteOutcome::Complete(result))=>result,Ok(FrameworkHistoryRouteOutcome::Pins{changed})=>{commit.stage=FrameworkReservedCommitStage::Repin{pins:Some(pins),publication:None,retirement:Default::default(),resident:Default::default(),changed,closing:!changed};return Ok(None)},Err(error)=>{commit.stage=FrameworkReservedCommitStage::Repin{pins:Some(pins),publication:None,retirement:Default::default(),resident:Default::default(),changed:false,closing:true};return Err(error.into())}};
                    if matches!(action.as_str(), "undo" | "redo") && (self.stores.store.generation() != generation || result.ui_scope != UiDirtyScope::None) {
                        commit.stage = FrameworkReservedCommitStage::RevalidateHistory { result };
                        commit.total = commit.total.saturating_add(1);
                        return Ok(None)
                    }
                    if action == "checkoutCheckpoint" && result.ui_scope != UiDirtyScope::None {
                        let pins = self.child_composition.checkout_cascade_pins(&mut *self.stores)?;
                        if !pins.is_empty() {
                            commit.total = commit.total.saturating_add(pins.len() as u64);
                            commit.stage = FrameworkReservedCommitStage::CheckoutChildren { pins, next: 0, result };
                            return Ok(None);
                        }
                    }
                    Ok(Some(result))
                } else if action == REVERT_TO_COMMAND_ACTION_ID {
                    match self.begin_framework_revert_route(commit.args.as_ref(), commit.meta.get(), identity).await? {
                        Ok(result) => Ok(Some(result)),
                        Err(edit_id) => {
                            commit.stage = FrameworkReservedCommitStage::Revert { edit_id,command:None,result:None,resident:Default::default(),closing:false };
                            Ok(None)
                        }
                    }
                } else {
                    self.commit_framework_shared_host_route(&action, commit.args.as_ref(), commit.meta.get(), &commit.permit, identity).await.map(Some).map_err(Into::into)
                }
            }
            FrameworkReservedCommitStage::CheckoutChildren { pins, next, result } => {
                let Some(pin) = pins.get(next) else { return Ok(Some(result)) };
                self.child_composition.checkout_child_unit(pin, identity).await?;
                commit.stage = FrameworkReservedCommitStage::CheckoutChildren { pins, next: next + 1, result };
                Ok(None)
            }
            FrameworkReservedCommitStage::Revert { edit_id,mut command,mut result,mut resident,mut closing } => {
                let outcome=self.stores.framework_revert_unit(&edit_id,&mut command,&mut result,&mut resident,&mut closing,cx);
                commit.stage=FrameworkReservedCommitStage::Revert{edit_id,command,result,resident,closing};
                match outcome?{
                    None=>Ok(None),
                    Some(true)=>{commit.total=commit.total.saturating_add(1);Ok(None)},
                    Some(false)=>{
                        self.history.invalidate_cache();
                        self.tools.record_command(&mut *self.history,REVERT_TO_COMMAND_ACTION_ID,ActionKind::History,None,None,Vec::new(),None);
                        self.stores.follow_document_edits(identity).await?;
                        Ok(Some(ToolOperations::<A>::empty_result(REVERT_TO_COMMAND_ACTION_ID,commit.meta.get(),Vec::new(),vec![history_changed_event().await],UiDirtyScope::Full).await))
                    }
                }
            }
            FrameworkReservedCommitStage::Repin{mut pins,mut publication,mut retirement,mut resident,changed,mut closing}=>{
                let outcome=self.stores.checkpoint_composition_pins_unit(&mut pins,&mut publication,&mut retirement,&mut resident,&mut closing,changed,4096,cx);
                commit.stage=FrameworkReservedCommitStage::Repin{pins,publication,retirement,resident,changed,closing};
                if !outcome?{return Ok(None)}
                self.history.invalidate_cache();
                if changed{self.tools.record_command(&mut *self.history,&commit.action,ActionKind::History,None,None,Vec::new(),None);}
                let mut result=ToolOperations::<A>::empty_result(&commit.action,commit.meta.get(),Vec::new(),if changed{vec![history_changed_event().await]}else{Vec::new()},if changed{UiDirtyScope::Full}else{UiDirtyScope::None}).await;
                if !changed{self.name_refused_history_step(&commit.action,&mut result);}
                Ok(Some(result))
            }
        }
    }

    /// 🧩️ A pending CHILD redo outranks a chrome replay for the same reason a parent one
    /// does: the document stack is reapplied before the shell rows stacked above it.
    ///
    /// 🧩️ A `Child`-lane row is a real undo target too, so chrome undo never jumps OVER
    /// the user's own composed-document edit to replay a panel toggle behind it.
    async fn dispatch_chrome_history_action(&mut self, action: &str, meta: &ActionMeta) -> Result<Option<InvocationResult>, Fault> {
        if action == "redo" {
            if !self.stores.store.redo_edit_ids().is_empty() || self.child_composition.child_history_tails().await.1 {
                return Ok(None);
            }
            let Some(replay) = self.history.shell_redo.pop() else {
                return Ok(None);
            };
            semio_plugin_reactor_app::debug_runtime_line(format_args!("[TRACE] chrome history action=redo seq={}", replay.seq));
            self.history.shell_undone.remove(&replay.seq);
            self.history.history_dirty_sequences.insert(replay.seq);
            self.tools.record_command(&mut *self.history, action, ActionKind::History, None, None, Vec::new(), None);
            return Ok(Some(ToolOperations::<A>::empty_result(action, meta, vec![Effect::ReplayShellCommand { action_id: replay.redo.action_id, args: replay.redo.args }], vec![history_changed_event().await], UiDirtyScope::Full).await));
        }
        if action != "undo" {
            return Ok(None);
        }
        let (child_applied_tails, _) = self.child_composition.child_history_tails().await;
        let applied: HashSet<&str> = self.stores.store.applied_edit_ids().iter().map(String::as_str).collect();
        let target = self.history.command_log.iter().rev().find(|entry| {
            let shell = entry.inverse.is_some() && entry.edit_id.is_none() && !self.history.shell_undone.contains(&entry.seq);
            let document = entry.edit_id.as_deref().is_some_and(|id| applied.contains(id));
            let child = entry.child_edit_ids.iter().any(|id| child_applied_tails.contains(id));
            shell || document || child
        });
        let Some(entry) = target else {
            return Ok(None);
        };
        if entry.edit_id.is_some() || entry.inverse.is_none() {
            return Ok(None);
        }
        let seq = entry.seq;
        let inverse = entry.inverse.clone().expect("chrome undo target has inverse");
        let redo = InverseAction { action_id: entry.action_id.clone(), args: None };
        semio_plugin_reactor_app::debug_runtime_line(format_args!("[TRACE] chrome history action=undo seq={seq} inverse={}", inverse.action_id));
        self.history.shell_undone.insert(seq);
        self.history.shell_redo.push(ShellHistoryReplay { seq, redo });
        self.history.history_dirty_sequences.insert(seq);
        self.tools.record_command(&mut *self.history, action, ActionKind::History, None, None, Vec::new(), None);
        Ok(Some(ToolOperations::<A>::empty_result(action, meta, vec![Effect::ReplayShellCommand { action_id: inverse.action_id, args: inverse.args }], vec![history_changed_event().await], UiDirtyScope::Full).await))
    }

    /// 📥️ Undo or redo across a document load: hands the host the archive on the other side of the newest load record, with
    /// this document as its way back.
    async fn restore_kept_document_action(&mut self, action: &str, meta: &ActionMeta) -> Result<InvocationResult, Fault> {
        let current = self.child_composition.document_archive(&*self.stores).await?;
        let restored = store::os_store::text_format::restore_kept_document(&current, action == "redo", self.stores.store.local_actor_id(), self.stores.store.clock_now())
            .await
            .map_err(|error| error.into_fault())?
            .ok_or_else(|| plugin_sdk_fault("the due document load record is gone"))?;
        let pack = protocol::encode_document_archive_bytes(&restored.archive).map_err(|error| plugin_sdk_fault(error.to_string()))?;
        let restored_to_shell = Effect::ReplayShellCommand { action_id: "shell.documentRestored".to_string(), args: Some(DslValue::object([("redo".to_string(), DslValue::Bool(action == "redo"))])) };
        let mut effects = vec![restored_to_shell, Effect::LoadDocument { pack, spr: Vec::new() }];
        if restored.way_back_dropped {
            effects.push(Effect::Notify { message: store::os_store::text_format::KEPT_DOCUMENT_DROPPED_MESSAGE.to_string() });
        }
        self.tools.record_command(&mut *self.history, action, ActionKind::History, None, None, Vec::new(), None);
        Ok(ToolOperations::<A>::empty_result(action, meta, effects, vec![history_changed_event().await], UiDirtyScope::Full).await)
    }

    /// 🗣️ Says in an `undo` or `redo` result that nothing was stepped and why, as the `{rejected: <code>}` every shell tells in words.
    fn name_refused_history_step(&self, action: &str, result: &mut InvocationResult) {
        if !matches!(action, "undo" | "redo") {
            return;
        }
        let edits_applied = self.stores.store.applied_edit_ids().iter().any(|edit_id| self.stores.store.edit_lane(edit_id) == HistoryLane::Document);
        result.output = DslValue::Object(vec![("rejected".into(), DslValue::String(history_step_refusal(action == "redo", edits_applied).into()))]);
    }

    async fn commit_framework_history_route(&mut self, action: &str, args: Option<&DslValue>, meta: &ActionMeta, permit: &FrameworkReservedCommitPermit, defer_receipt:bool, members_moved:bool, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<FrameworkHistoryRouteOutcome, Fault> {
        semio_plugin_reactor_app::debug_runtime_line(format_args!("[TRACE] history route action={action}"));
        if permit.lease.is_cancelled().await {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.cancelled"), format!("framework route '{action}' was cancelled at commit")));
        }
        if action == "undo" && self.tools.cancel_unpublished_preparation(meta) {
            return Ok(FrameworkHistoryRouteOutcome::Complete(ToolOperations::<A>::empty_result(action, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await));
        }
        if (action == "undo" || action == "redo") && self.tool_runs.cancel_pending_edit() {
            return Ok(FrameworkHistoryRouteOutcome::Complete(ToolOperations::<A>::empty_result(action, meta, Vec::new(), Vec::new(), self.tool_runs.dirty_scope()).await));
        }
        if action == "undo" || action == "redo" {
            if let Some(result) = self.as_time_travel().dispatch_supersede_history_action(action, meta, identity).await? {
                return Ok(FrameworkHistoryRouteOutcome::Complete(result));
            }
            if let Some(result) = self.dispatch_chrome_history_action(action, meta).await? {
                return Ok(FrameworkHistoryRouteOutcome::Complete(result));
            }
            let load_due = self.stores.kept_document_due(action == "redo");
            let parent = if load_due {
                None
            } else if action == "redo" {
                self.stores.store.redo_tail().await
            } else {
                match self.stores.store.tail_edit_id().await {
                    Some(edit_id) => Some((edit_id, self.stores.store.tail_group_id().await)),
                    None => None,
                }
            };
            let group_id = self.child_composition.child_group_history_target(&*self.history, action, parent).await;
            if let Some(group_id) = group_id {
                let grouped = self.as_dispatch().dispatch_group_history_action(action, &group_id, meta, identity).await?;
                if grouped.ui_scope != UiDirtyScope::None {
                    return Ok(FrameworkHistoryRouteOutcome::Complete(grouped));
                }
            }
            if load_due {
                return Ok(FrameworkHistoryRouteOutcome::Complete(self.restore_kept_document_action(action, meta).await?));
            }
        }
        let checkout_before = (action == "checkoutCheckpoint").then(|| (self.stores.store.applied_edit_ids().len(), self.stores.store.viewer_head_now()));
        if action == "checkoutCheckpoint" {
            if let Some(code) = checkout_wait_refusal(self.stores.store.open_transaction().is_some(), self.stores.store.ensure_durable_group_idle().is_err(), self.stores.store.local_step_pending()) {
                return Err(Fault::new(FaultOrigin::Framework, FaultCode::new(code), format!("checkoutCheckpoint cannot run yet: {code}")));
            }
        }
        let current_checkpoint = self.stores.store.current_checkpoint_id().map(str::to_string);
        let command = match (action, current_checkpoint) {
            ("checkoutCheckpoint", Some(checkpoint_id)) if args.and_then(|value| value.get("checkpointId")).is_none() => Some(ArtifactCommand::CheckoutCheckpoint { checkpoint_id }),
            _ => history_command::<A>(action, args).await,
        }
        .ok_or_else(|| -> Fault {
            if action == "checkoutCheckpoint" { Fault::new(FaultOrigin::Framework, FaultCode::new("app.command.unsupported"), "checkoutCheckpoint has no checkpoint to check out: commit a checkpoint first".to_string()) } else { format!("history action {action} missing required argument").into() }
        })?;
        let dispatched = match command {
            ArtifactCommand::CommitCheckpoint { message, authors } if members_moved => self.stores.store.dispatch_composed_checkpoint(message, authors, identity).await,
            command => self.stores.store.dispatch(command, identity).await,
        };
        match dispatched {
            Ok(_) => {
                if let Some(before) = checkout_before {
                    if !self.stores.store.local_step_pending() && before == (self.stores.store.applied_edit_ids().len(), self.stores.store.viewer_head_now()) {
                        return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("history.checkout-unchanged"), "checkoutCheckpoint left the document unchanged".to_string()));
                    }
                }
                if defer_receipt{return Ok(FrameworkHistoryRouteOutcome::Pins{changed:true})}
                self.history.invalidate_cache();
                if self.stores.store.local_step_pending() {
                    self.as_time_travel().defer_history_step_row(action);
                } else {
                    self.tools.record_command(&mut *self.history, action, ActionKind::History, None, None, Vec::new(), None);
                }
                Ok(FrameworkHistoryRouteOutcome::Complete(ToolOperations::<A>::empty_result(action, meta, Vec::new(), vec![history_changed_event().await], UiDirtyScope::Full).await))
            }
            Err(vcs::VcsError::ForeignEdit(_)) if !defer_receipt => Err(Fault::new(FaultOrigin::App, FaultCode::new("app.history.foreign-step"), "this step was made by someone else".to_string())),
            Err(ref end @ (vcs::VcsError::NothingToUndo | vcs::VcsError::NothingToRedo)) if !defer_receipt => {
                let code = if matches!(end, vcs::VcsError::NothingToUndo) { "app.history.nothing-to-undo" } else { "app.history.nothing-to-redo" };
                let table = semio_framework::fault_notice_definitions(A::fault_notices());
                let refusal = Fault::new(FaultOrigin::App, FaultCode::new(code), code.to_string());
                let notice = meta.view_state.as_deref().and_then(|view| semio_framework::kernel::fault_notice(&refusal, &table, view.terminology, view.locale)).map(|notice| notice.text);
                Ok(FrameworkHistoryRouteOutcome::Complete(ToolOperations::<A>::empty_result(action, meta, notice.map(|message| Effect::Notify { message }).into_iter().collect(), Vec::new(), UiDirtyScope::None).await))
            }
            Err(vcs::VcsError::NothingToUndo) | Err(vcs::VcsError::NothingToRedo) | Err(vcs::VcsError::ForeignEdit(_)) => if defer_receipt{Ok(FrameworkHistoryRouteOutcome::Pins{changed:false})}else{Ok(FrameworkHistoryRouteOutcome::Complete(ToolOperations::<A>::empty_result(action, meta, Vec::new(), Vec::new(), UiDirtyScope::None).await))},
            Err(vcs::VcsError::ValidationFailed(ref message)) if message.as_str() == vcs::os_store::document_materialize::EMPTY_CHECKPOINT_MESSAGE => if defer_receipt{Ok(FrameworkHistoryRouteOutcome::Pins{changed:false})}else{Err(Fault::new(FaultOrigin::Framework, FaultCode::new("history.nothing-to-commit"), "commitCheckpoint has nothing to commit: make an edit first".to_string()))},
            Err(error) => Err(error.into_fault()),
        }
    }

    /// ⏪️ Resolves a `revertToCommand` target. A document or configuration edit answers the lane and
    /// edit id [`Self::framework_revert_unit`] walks back one undo per commit unit; every other target
    /// answers its complete result.
    async fn begin_framework_revert_route(&mut self, args: Option<&DslValue>, meta: &ActionMeta, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Result<InvocationResult, String>, Fault> {
        let action = REVERT_TO_COMMAND_ACTION_ID;
        self.as_render().refresh_cache().await?;
        let entry_seq = args.and_then(|value| value.get("entrySeq")).and_then(DslValue::as_f64).map(|seq| seq as u64);
        let transition_id = entry_seq.and_then(|seq| self.history.command_log.iter().find(|entry| entry.seq == seq)).and_then(|entry| entry.transition_id.clone());
        if let Some(transition_id) = transition_id {
            return Ok(Ok(self.as_time_travel().revert_history_edit_row(&transition_id, meta, identity).await?));
        }
        let target = entry_seq.and_then(|seq| self.history.cache.as_ref().and_then(|(_, _, _, history)| history.commands.iter().find(|entry| entry.seq == seq && entry.revertible)).map(|entry| (entry.edit_id.clone(), entry.kind, entry.inverse.clone())));
        let edit_id = match target {
            Some((Some(edit_id), _, _)) => edit_id,
            Some((None, ActionKind::Shell, Some(inverse))) => return Ok(Ok(ToolOperations::<A>::empty_result(action, meta, vec![Effect::ReplayShellCommand { action_id: inverse.action_id, args: inverse.args }], Vec::new(), UiDirtyScope::None).await)),
            _ => return Ok(Ok(ToolOperations::<A>::empty_result(action, meta, Vec::new(), Vec::new(), UiDirtyScope::None).await)),
        };
        if !self.stores.store.applied_edit_ids().iter().any(|id| *id == edit_id) {
            return Ok(Ok(ToolOperations::<A>::empty_result(action, meta, Vec::new(), Vec::new(), UiDirtyScope::None).await));
        }
        Ok(Err(edit_id))
    }

    async fn commit_framework_shared_host_route(&mut self, action: &str, args: Option<&DslValue>, meta: &ActionMeta, permit: &FrameworkReservedCommitPermit, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<InvocationResult, Fault> {
        self.stores.validate_framework_reserved_commit(X::reserved_action_refusal(&*self.time_travel, &*self.tool_runs, action), action, permit).await?;
        if action == SET_HISTORY_COMMAND_FILTER_ACTION_ID {
            let value = args.and_then(|value| value.get("value")).and_then(DslValue::as_str).unwrap_or(semio_framework::HISTORY_COMMAND_FILTER_ALL);
            self.history.history_filter = HistoryCommandFilter::from_value(value).ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("history-filter.unknown"), format!("'{value}' is no declared history filter option")))?;
            self.history.log_generation += 1;
            self.history.history_dirty_sequences.extend(self.history.command_log.iter().map(|entry| entry.seq));
            return Ok(ToolOperations::<A>::empty_result(action, meta, Vec::new(), Vec::new(), UiDirtyScope::Partial { window_bodies: Vec::new(), panel_bodies: vec![FRAMEWORK_HISTORY_BODY_KEY.to_string()], utilities: false, tools: false, engagements: false, measures: false, labels: false })
            .await);
        }
        if action == NOTE_SHELL_COMMAND_ACTION_ID {
            let command_id = args.and_then(|value| value.get("commandId")).and_then(DslValue::as_str).ok_or_else(|| "noteShellCommand missing required commandId".to_string())?;
            let detail = args.and_then(|value| value.get("detail")).cloned();
            let label = note_shell_command_label(args.and_then(|value| value.get("label")), command_id, detail.as_ref());
            let inverse = args
                .and_then(|value| value.get("inverseCommandId"))
                .and_then(DslValue::as_str)
                .map(|inverse_command_id| InverseAction { action_id: inverse_command_id.to_string(), args: args.and_then(|value| value.get("inverseArgs")).cloned().or(detail) });
            self.stores.validate_framework_reserved_commit(X::reserved_action_refusal(&*self.time_travel, &*self.tool_runs, action), action, permit).await?;
            self.tools.record_command(&mut *self.history, command_id, ActionKind::Shell, Some(label), None, Vec::new(), inverse);
            return Ok(ToolOperations::<A>::empty_result(action, meta, Vec::new(), Vec::new(), UiDirtyScope::Partial { window_bodies: Vec::new(), panel_bodies: vec![FRAMEWORK_HISTORY_BODY_KEY.to_string()], utilities: false, tools: false, engagements: false, measures: false, labels: false }).await);
        }
        if action == RECORD_TUTORIAL_ACTION_ID {
            return Ok(ToolOperations::<A>::empty_result(action, meta, Vec::new(), Vec::new(), UiDirtyScope::None).await);
        }
        Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.unknown-shared-host-route"), format!("unknown shared host route '{action}'")))
    }

    /// 🕰️ The actual body of `PluginApp::handle_action` — renamed to an inherent method so
    /// `handle_action` itself can stay a thin `finish_recorded` wrapper (see `🔖️CommandLog`). B1:
    /// FRAMEWORK-reserved verbs only (history/revert/filter/noteShellCommand/clipboard/interaction) —
    /// an app's own behavior is dispatched exclusively through `dispatch_typed_command` now.
    pub(super) async fn dispatch_catalogue_example(&mut self, action: &str, body: &str, meta: &ActionMeta, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<InvocationResult, Fault> {
        let snapshot = catalogue_snapshot_from_document::<A::Snapshot>(body)?;
        let pack = snapshot.encode_pack();
        let spr = store::os_store::text_format::empty_document_spr("", A::DOCUMENT_SCHEMA).await;
        self.as_dispatch().dispatch_emit(action, Emit { effects: vec![Effect::LoadDocument { pack, spr }], ui_scope: UiDirtyScope::Full, ..Emit::default() }, meta, identity).await
    }
}
