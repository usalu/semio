# Retained commands: undo, wake port, lanes (2026-12-24)

Paths are relative to `/private/tmp/r6/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`. Nothing was compiled or run.

## Implemented

### (a) Undo cancels the command in flight
- Decision: `♻️cancellation/↩️undo-target/🦀️.rs` (`undo_cancels`): the newest operation id wins; if its edit is already in history, ordinary undo runs.
- Candidates and cancel: `🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs` `cancel_newest_pending_command` (same instance and actor, `ActionKind::Mutation`, mounted or still queued).
- Route: `🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` `dispatch_framework_reserved_action`, before any admission, so no queue can hold it back.
- Redo: a cancelled command keeps no planned edit, so `CommandHistory::redo_withdrawn` withdraws redo (also older redo entries) until the next recorded command or ordinary undo.

### (b) Wake port
- `🌐host/⏰️wake/🦀️.rs`: `stepping(instance, operation, run)`, `wait_for(receiver)`, `parked(instance, operation)`.
- `BlobTransfer::settle` calls `wait_for`; the mounted worker is stepped inside `stepping`; `original_read_parked` also parks on `wake::parked`. Reply, refusal and abandonment wake through the receiver's existing waker; cancellation overrides parking.
- Any other host reply (store, job) uses the same `wait_for` on its `SharedRequestReceiver`.

## Open in (a) and (b)
1. Mounted-app tests (not run): raster `✏️editor/🧪️tests/🔬️unit/⏳️queued-strokes`, target `queued_strokes`. Still untested: redo withdrawal and the progress Cancel button.
2. Done: the history patch and revision report `can_undo` while a document command is in flight, the admission's own response carries the change (no extra event), the undo-cancel response carries its withdrawal, and `withdraw_undo_availability` pushes a patch only after a fault or progress cancel, which have no response of their own.
3. A held preview that an earlier tick published (window config or transient gesture state) is owned by the plugin and survives the cancel of the commit. The framework needs a cancel notice to the app (a `gesture cancelled` call with operation id, next to `request_gesture_cancellation`), or the plugin must tie its preview to the commit operation.
4. Done: `latest_wins_runnable` reports no work while the queue head only waits for the ordinary operation in front. Left: with all 64 slots taken, the command page held in ingress keeps the reactor in more-work (`ReactorTurnState::has_runnable_work`). It is held, counted as a named wait (`wake::hold_command`, so the stall limit of 16 384 quiet turns cannot fault it) and not dropped. Sleeping it needs the ingress lane to know which retirement wakes it.
5. Member/child documents (`🧵️instance/🪢️members/📥️staging/📨️action-dispatch`) and paste/cut commits in `reserved_commits` are not candidates.
6. A Mutation-kind stream tick that is still in flight counts as the newest command.

## (c) Lanes: designed, not implemented

Today:
- One queue `latest_wins_order` of 64 (`ARTIFACT_LIVE_OUTPUT_SLOTS`); slot admission in `🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs:76-81`. A full table returns `Ok(None)` (retried, not dropped) without telling the user.
- Only the head is admitted: `🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs:69`.
- An ordinary command mounts only when the previous ordinary one settled: same file, `pending.ordinary() && self.ordinary_typed_operation_unsettled()`.
- Publication rejects any moved document root: `📬️typed-operation-unit/🦀️.rs:~175-179` and `:733` (`artifact_generation`, `canonical_revision`).

Design:
1. `ArtifactToolRegistration.lane: fn(&dyn Any) -> Lane`, `Lane::Keys(small fixed set of resource ids)` or `Lane::Whole` (default: merge, resize, crop, canvas).
2. A command conflicts with an earlier unsettled one if either is `Whole` or their keys intersect. Admission scans the queue in order and takes the first entry that conflicts with nothing earlier; a waiting `Whole` entry blocks all later ones.
3. Computing and storing then run in parallel across lanes; within a lane the order above keeps emission in drawing order.
4. The hard part: publication must accept a moved root when every publication since capture touched disjoint keys. That needs a per-key generation in the store (or a rebase of the emit onto the new root), replacing the two whole-document checks above, for artifact, window-config and transient roots.
5. Full slots: keep the command in ingress and publish a localized (en, de) "waiting for n commands" progress row.
6. Undo stays as implemented (newest operation id across all lanes).

Size: registration schema and every factory default, queue admission, `ordinary_typed_operation_unsettled`, and store revision semantics. Several of these crates are within 10 KB of the size limit (`instance-jobs`, `retained-command-operation`), so it needs a new scheduling crate. Item 4 is a store-protocol change; without it lanes only parallelise computing and then fail as `interactive-job.stale`. Do not patch it in.

## Waiting row and rate (2026-12-24)
- `⏪️time-travel/🪟️panel/⏳️waiting/🦀️.rs`: history panel row, en and de, shown while a document command is queued; the count is every document command not yet in history. A command held in ingress with full slots is not counted.
- `🌐host/⏰️wake/🧪️tests/🚦️queue-rate.rs`: simulated clock, 20 ms store delay: 50 commands per second, 64 in 1.28 s. This is the ceiling of one serial queue (1 / store delay) over the real blob port and wake port. It does not run the mounted queue, so turn and IPC overhead are not in it.

## Batching queued commands: not available
No work can take further queued commands. The queue hands one command to one work; latest-wins keys replace a queued command, and a gesture id only groups published edits into one undo step.

Smallest hook: `ArtifactApp::absorb_typed_command(head: &mut Self::Command, next: &Self::Command) -> bool` (default `false`), asked in `advance_latest_wins_command_one` before `start_typed_command_operation`, for the entries behind the head with the same verb, instance, actor and window. An absorbed entry must retire through the paid close ladder, its progress and undo identity must move to the head, and the head must publish one transaction per absorbed command, or one undo would take back several strokes. That last part and the retirement make it more than a small change; not implemented.

## Follow-ups (2026-12-24)
- A command whose ingress spanned another command's publication was refused (`typed pending source changed its canonical capture frontier`), which would drop a stroke queued behind full slots. It now recaptures generation and base revision before the handoff.
- `instance-jobs` split: `semio-plugin-instance-render-work` (`🧵️instance/👷️jobs/🖼️render-work`) owns the render identity, interaction stamp and retained render work; `instance-jobs` re-exports them.
- `reactor-split.patch` still applies to r6 without offsets or fuzz; no rebase.
