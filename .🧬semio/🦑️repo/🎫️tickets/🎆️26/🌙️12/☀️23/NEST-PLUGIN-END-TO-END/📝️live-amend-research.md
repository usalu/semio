# 🔬️ Live amend of a running tool run (nest contract, decision 3)

Source reading only. Nothing was built or run, so all behaviour and timing below is unverified at runtime.

Path prefixes: `M` = `🧰️framework/🔨️modules`, `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `TR` = `P/⏯️tool-run`.

## 1. Can a running run receive input or a changed document?

There is no input or amend call. `InteractiveJob` has only step, outcome and close methods (`M/🧵️job/🚦️clock-stride-and-job-protocol/🦀️.rs:31`).

What a run does get:
- `ToolRunRetargetableJob::rebind(identity)` after a base change, and `reconfigure(identity, config)` after a change behind a declared `settings` pointer (`P/📜️declaration/⏯️tool-run/🦀️.rs:75-81`). `rebind` carries **no snapshot**: the job learns that the document changed, not how.
- A non-retargetable job is closed and rebuilt (`TR/📒️driver-and-ledger/🦀️.rs:442-452`). The new `ToolRunJobRequest` holds the new `entry.base`, last `checkpoint`, `provisional`, `instance_owner` and `port` (`P/🧵️instance/👷️jobs/📥️staging/⏯️tool-run/🦀️.rs:27-48`). This is a warm restart that works today.
- Side channel: `ArtifactInstanceOperationOwnerHandle::with_mut` (`P/📜️declaration/👁️view/🛬️lifted/👷️job/🦀️.rs:283`). A tool run job already uses it (`✏️s/🔌️plugins/🌀️procedural/…/🧵️preview-eval/⏯️tool-run/🦀️.rs:536`).
- `ToolRunJobPort::wait`/`wake` parks and resumes a job (`P/📜️declaration/⏯️tool-run/🦀️.rs:145-154`).

`🧵️supersede` is unrelated: `begin_supersede` cancels jobs on whole-document replacement, and has no non-test caller in `🧰️framework` outside its own module (`M/🧵️job/🔀️supersede/🦀️.rs:14`). `🧷️replacement` is store-slot staleness, not tool input.

Real tools: only puzzle 3d fill (`…/🛠️tools/🪣️fill/🦀️.rs:266-295`) and the 5d planner (`…/🧠️precompute/🦀️.rs:626`) implement retargeting; 3d fill reacts to a count change in place. Puzzle 2d fill uses `Revalidate`/`Resume` (`…/🛠️tools/🪣️fill/🦀️.rs:50-51`). All wfc fills use `Restart`/`Restart` (2d: `…/🔣️fill/🦀️.rs:918-919`). I found no physics or drag tool in `🧩️puzzle` or `🏭️process` that takes input while a run is active.

## 2. Document revision changes under a run

The driver watches the store generation (`TR/🧵️instance/👀️generation-watch-and-turn-driver/🦀️.rs:16-85`), also while the job waits (`TR/🧵️instance/🔌️ref-reads-and-extension/🦀️.rs:13-19`).
- It emits `BaseChanged`: state unchanged, run generation +1, effect `Refold` (`M/⏯️tool-run/🚦️lifecycle/🦀️.rs:408`).
- `rebase = Restart`: job closed, provisional discarded. `Revalidate`: provisional ops refolded on the new head, job retargeted. `Freeze`: local emits fail `toolRun.busy` (`TR/📒️driver-and-ledger/🦀️.rs:283-285`).

So `move-placement` or `pin` does **not** cancel a `Revalidate` run. Four traps:
1. **Preview blanks.** Payload is lent only on exact identity equality (`M/⏯️tool-run/📊️progress/🪟️presentation/🦀️.rs:46-49`, `📨️payload/🌊️stream/🦀️.rs` `borrowed_view`). The generation bump (`TR/🔁️refold-finalize-and-entry/🦀️.rs:336-339`) hides it until the next tick: the picture jumps.
2. **Stale provisional.** An older `set-placements` is refolded over the user's move until the job retracts it.
3. **`Complete` is dead.** `BaseChanged` keeps `Complete` and a complete run is never stepped (watch file; `drive_selected_tool_run` in the same file). Only settings changes reopen it.
4. wfc also drops payload whose `base_revision` differs from the current one (`…/🧭️dispatch-and-artifact-editor/🦀️.rs:321`). Nest must not copy that filter.

Stale Pause/Finalize buttons are rejected `toolRun.stale`; Abort ignores generation (`TR/🧵️instance/🚀️action-dispatch-and-start/🦀️.rs:76-77`).

## 3. Drag while a run is active

Yes. A run is a ledger lane, not a tool or mode lock: `Busy` only refuses a second run on the lane (`M/⏯️tool-run/🚦️lifecycle/🦀️.rs` `ToolRunLane::admit`). Commands are refused only under `Freeze`. History editing is unavailable while a mutating run is live (`P/⏪️time-travel/🧵️instance/📖️ref-reads/🦀️.rs:208`). Switching tool or utility ends an open gesture, not the run (`P/🛠️tool-machine/🦀️.rs:17-21`).

Streamed gestures reach the guest (`GesturePhase::Stream`, puzzle 2d `…/🪛️utilities/🖱️select/🦀️.rs:321-328`; `📐️Canvas2dHost/🧭️gumball/🟦️.tsx:218`). Their preview is `tool_machines.overlay_or`, but `ToolRunLedger::overlay_or` replaces it once the run overlay differs from base (`TR/📒️driver-and-ledger/🦀️.rs:246-251`, `P/🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs:104`). wfc drag commits only on release (`…/🛠️tools/✋️drag/🦀️.rs`). The wgpu gumball stream was not checked.

## 4. Transient preview path

Job `StepOutcome::PreviewReady` carries a `ToolRunTick` (payload, ops, progress, trace). The driver receives it in funded slices, acknowledges, and marks UI dirty (`TR/🧵️instance/🎟️job-admission-and-finalize-turn/🦀️.rs:109-121`). The window reads `ArtifactView::original_tool_run().payload.reader()` (wfc `…/👁️preview/🦀️.rs:225-232`).
- Tick at most 262,144 bytes (`M/⏯️tool-run/🦀️.rs:94`). Larger payloads go as `ToolRunPayloadUpdate::Range` chunks of at most 65,536 bytes, readable only when complete (`📨️payload/🌊️stream/🦀️.rs:6,21-29,52`).
- Turn budget 4,000 µs (`TR/⏱️limits-and-job-slot/🦀️.rs:8`), runs served round-robin. **No fixed frame rate exists in code.** One preview costs at least one job step plus receive and acknowledge, then a window re-render. The real rate and the 16 ms amendment target are unmeasured.

## 5. Accept to one history entry

`toolRunFinalize` is legal while Running, Paused or Complete (`🚦️lifecycle/🦀️.rs:409`). It closes the run job, runs the optional revalidate job, then publishes all provisional ops in one `admit_apply_batch` stamped `group_id = toolRun:<run>` (`TR/🧵️instance/🎟️job-admission-and-finalize-turn/🦀️.rs:237-275`, `📤️publication-and-member-refresh/🦀️.rs:36-38`). One row, one undo. The payload is never published: **no provisional op means accept writes nothing.** Revalidation can only retract; any retraction returns the run to `Complete` with a conflict (same turn file, `complete_tool_run_revalidation`).

## Recommendation

One channel: the framework hands the resident job what the user sees. No restart, no mailbox.

Framework changes (owner: `nest-integration`):
1. `ToolRunRetargetableJob<C, S, M>`: `rebind(identity, base: Arc<S>)` and new `hold(held: &[M])`. `retarget_current_job` passes `entry.base`. Update puzzle 3d, 5d and `P/🧪️tests/🔬️tool-run`.
2. Watch `tool_machines.provisional_generation()` (`P/🛠️tool-machine/🦀️.rs:343`) beside the store generation; call `hold` with the open gestures' provisional leaves (`M/🛠️tool-machine/🌊️gesture/🦀️.rs:385`). No run generation bump. Add it to `tool_run_has_pending_work`. Release, blur and abort then clear the hold by themselves.
3. Lend the last payload of the same `ToolRunId` across generations until the next tick replaces it (`🪟️presentation/🦀️.rs:48`).

Nest tool:
- `ToolRunDefinition { mutating: true, rebase: Revalidate, reconfigure: Resume, revalidate_job }`, built by `build_retargetable_tool_run_job`.
- `rebind`: diff `base.placements`, pins and parts against the engine, call `PlanarNester::amend` (Drop with pin, Pin, Unpin, Unplace, Restore), adopt identity in the tick writer, emit `retract_to(0)` + `set-placements(best)` + payload in the next step, `port.wake()`.
- `hold`: move-placement leaves become `Amendment::Drag`; leaves that vanish release the hold. `port.wake()`.
- Apply amendments only between work units (decision 5). Removing or adding a part changes the problem: the engine API has no such amendment, so add one or rebuild via `PlanarNester::restore` with `warm`.
- Never return `Complete`; on `Exhausted` call `port.wait()`. The run stays Running and acceptable.
- Preview: render the nest window from the payload only. Publish best through the ops on every improvement.
- Revalidate job: retract a `set-placements` that contradicts the current document's pins or parts, so accept right after a move cannot clobber it. Cost: the user presses accept again.
- `move-placement` must upsert: before the first accept the part has no placement in the document.
- Keep the whole tick (ops and payload) under 256 KiB, or range the payload.

Fallback without framework changes: a plain job (rebuild from checkpoint plus diff) and `instance_owner.with_mut` for drags. It loses work since the last checkpoint, blanks the preview on every edit, and must handle gesture aborts the editor never sees.

Tests first: language-neutral fixture of (base, amendments, work units, layout); framework laws for payload retention across rebind, hold on stream/commit/abort, and accept right after a move.
