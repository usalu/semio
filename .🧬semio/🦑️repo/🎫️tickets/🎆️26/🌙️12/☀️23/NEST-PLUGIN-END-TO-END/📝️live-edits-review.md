# 🔎️ Live amend: review before the first build

Source reading only, sources as of 2026-12-23 21:41. Nothing was compiled or run.

Path prefixes: `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `TR` = `P/⏯️tool-run`, `TURN` = `TR/🧵️instance/🎟️job-admission-and-finalize-turn/🦀️.rs`, `ENTRY` = `TR/🔁️refold-finalize-and-entry/🦀️.rs`, `M` = `🧰️framework/🔨️modules/⏯️tool-run`.

## Findings, worst first

### 1. Three builder signatures still have one type argument (certain: compile error)

- `P/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs:160`
- `P/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs:93`
- `P/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs:146`

All three return `Box<dyn ToolRunRetargetableJob<Self::Config>>`. The trait is `<C, S, M>` with no defaults (E0107). The puzzle 3d, 5d and nest editors override with three arguments, so they would mismatch too. The viewer trait and viewer app are already right.

Trigger: any build of the declaration crates. The three files were last written at 21:22, so check that a later write did not undo the change.

Fix: `ToolRunRetargetableJob<Self::Config, Self::Snapshot, Self::Mutation>` in all three.

### 2. `ToolRunRebase` is not exported from `semio_plugin` (certain: compile error)

`P/🦀️.rs:322` re-exports `ToolRunRetargetableJob` but not `ToolRunRebase`. `pub use component::*` in the package root only sees that list.

Users that fail: puzzle 3d fill (`use semio_plugin::ToolRunRebase;`), 5d precompute (`semio_plugin::ToolRunRebase`), nest run job.

Fix: add `ToolRunRebase` to the list at line 322.

### 3. Accept right after an abort of a gesture publishes the aborted pose (certain from the code; needs a job whose ops include held leaves)

`hold` has no counterpart to the restate tracking. `owes_held` (`ENTRY:306`) excludes `Finalizing`, and the accept waits for a tick only after `rebind` (`TURN:271`).

Sequence:
1. A drag streams; the job's ops now state the dragged pose.
2. Blur, lost capture or Esc aborts the gesture. Nothing is committed, so there is no rebind.
3. Accept arrives before the follow has published the new provisional generation (several turns), or after `hold([])` but before the job's next tick.
4. The job is never told, or its tick is never awaited. `TURN:274` closes it and the aborted pose is published.

The same happens with Accept by keyboard while a gesture or typing run is still open: an uncommitted value is published.

Fix: let `hold` answer `Keep`/`Restate` like `rebind`. In the `Pending` phase, deliver an outstanding `hold` first (include `Finalizing` in the delivery while the job is resident) and wait for the restating tick. While an interaction is still open, either end it before accept or hand the job an empty hold.

### 4. Accept waits for the first restating tick only (certain from the code; effect depends on the job)

`TURN:118` and `TURN:126`: the first tick with `retract_to == Some(0)` settles the restate. The trait doc (`P/📜️declaration/⏯️tool-run/🦀️.rs:77`) says the "next ticks state all of them again", while `📝️live-amend-api.md` says "that tick must carry it". A job following the trait doc loses work.

Sequence: a job restates N units over several ticks; the user moves a part and presses Accept; after tick 1 the job is closed and only the units of tick 1 are published. The toy job restates unit by unit, and its running-run law only asserts `committed > moved`, so it cannot see a truncated restatement.

Fix: either require the whole provisional in the one tick (change the trait doc, and assert the exact count in the running-run law), or add an explicit end-of-restatement marker to the tick and wait for it.

### 5. `retract_to(0)` is not emitted when nothing was appended yet (certain from the code)

`M/⏱️tick-writer/🦀️.rs:312` and `admit_original_retraction` (line 306) set `retract_to` only when `len < provisional_base`. With base 0 the tick carries `None`, so the entry stays `Owed`.

Sequence: move a part right after Start, before the first tick with an op. The job answers `Restate` and follows the contract with `retract_to(0)`. Accept then keeps stepping the job until it happens to emit a later retraction or parks. A job that searches without parking or improving holds the run in `Finalizing`.

Nest is not affected: `lend` forces `tick.retract_to = Some(0)`. Other jobs, the toy included, are.

Fix: give the writer a `restate()` that always marks the tick, or do not set `Owed` when `entry.provisional` is empty (and settle on the first tick of the new identity).

## Needs a run

- **Hold starvation while dragging.** Delivery is keyed on `provisional_generation`, which the original follow bumps only when it publishes, and the follow restarts on every ledger revision. A stream faster than one follow may deliver nothing until the pointer pauses. Fix if seen: key delivery on the ledgers' `source_revision`.
- **Accept may wait longer than "an unanswered edit".** `document_edit_pending` (`P/🧵️instance/👷️jobs/📥️staging/🧱️components/🦀️.rs:270`) counts any artifact-lane operation whose `publication` is `None`: long commands, and operations already answered whose publication was dropped during retirement. It applies to every tool, read-only auto-finalize included, with no progress shown. A failed edit is not stuck as long as its operation retires. Suggested: also require `stage != Retiring`.
- **The release-order law may not fail without the gate.** `P/🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:147` releases with a blur after the commit is in flight. The commit can land before the follow publishes, giving the same log without the publication gate. Run it once with the gate removed.
- **Error path of the presentation update.** In `M/📊️progress/🪟️presentation/🧬️update/🦀️.rs` phase 16, a refused `admit` assigns `state.payload = body.payload` over an alias that is still held when the latest stream was complete, dropping a `SealedShared` plainly. Only reachable if the pre-funded admission is refused.

## Checked, no finding

- Implementers of the changed trait: toy, puzzle 3d fill, 5d planner and nest all have `rebind`, `hold` and `reconfigure`. No other implementer in `🧰️framework` or `✏️s`.
- New `ToolRunEntry` fields are covered by the only exhaustive destructure (`TR/♻️retirement/📒️entry`); `ToolRunRef`/`ExtensionRef` constructors all pass `provisional_generation`.
- A parked job is woken by `rebind`, `reconfigure` and `hold`; a tick emitted with a wait in the same step is still received.
- Accept publishes the provisional once; no doubled history entry found.
- Payload: hidden at once after close is requested, after abort, fault and restart-discard; a new run has a new run id. `Restart` and `Freeze` tools change only in that accept now waits for pending edits and a rebuilt job keeps the old payload until its first tick.
- Hold after blur, tool switch, utility switch or freeze is cleared through the follow (apart from finding 3). A rebuilt job is told again.
- wasm32: nothing target-specific in the change. The `Send` bound is stated on the trait.
- No third-party oracle for the new laws (already stated in `📝️nest-live-edits-report.md`).
