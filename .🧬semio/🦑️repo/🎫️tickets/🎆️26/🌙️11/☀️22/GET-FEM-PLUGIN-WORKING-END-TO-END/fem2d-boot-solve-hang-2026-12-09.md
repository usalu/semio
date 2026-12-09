# FEM 2D boot solve hang, 2026-12-09

## Symptom

2D editor (6086, wasm built 14:11 to 14:57) boots with the Demo model, Results caption stays `Pending · 0 / 0 · Residual 0.000e0`. 3D boots and solves.

## Not the cause

- The impossible-need refusal (`receiving-impossible-need-refusal-2026-12-09.md`) is not in the served wasm: the string `original receiving need exceeds` is absent from `semio_hub_fem_component.wasm` (framework crates were compiled from the 14:11 tree, the refusal landed 14:48). The guest trace (`SEMIO_RUNTIME_DIAGNOSTICS=1`) shows `receiving:ran admitted=Some(true)` on every crossing and one `Ok(false)` exits at most, never 1024 repeated refusals.
- The `[lanedbg]` probes only logged operation settles of the harness; they did not influence the stall.
- The job lane change in `PluginRuntime/handle-turn-drive` (Background lane, early yield): serving it with the lane reverted (route rewrite) did not change the stall.

## Evidence chain (Playwright, `matrix-v3/route-probe.mjs`, `boot2d-probe.mjs`, `pause-probe.mjs`, `cpu-probe.mjs`)

1. Console stops after about 17 s; all browser processes and shard workers are idle (CDP `SystemInfo.getProcessInfo` cpu delta 0), so nothing spins, something awaits a reply that never comes.
2. Host job driver (`createSpawnedJobDriver`, instrumented by rewriting the served module): the last `[jd] step start` for job `0xf2d0...02` (the 2D mounted analysis) never gets a `step end`.
3. Worker instrumentation (prefix injected into the served `shard-worker.js`): right after `msg stepJob` the worker posts `worker-fault` with `original-job.output-stalled` (stack `#pending` / `#collect` / `OriginalJobFunds.step`). A worker fault leaves the host's `stepJob` request unanswered, so the solve job never advances again. Another run faulted with `original-job.start-stalled` (see Open).
4. The fault arrives about 100 ms after `stepJob`: the step consumed the whole step wall. Every healthy output collection is four reads (page, two pendings, close); the stalled one gets `pending` reads because the guest answers `pending` without progress once `should_yield()` is true.

## Cause

The 2D mounted job now ends a running step with `JobStep::Running(Some(progress_frame))` (18 byte frame, `SESSION_PROGRESS_FRAME_BYTES`, `💼️job-bridge-and-live-mount` + `🗂️mounted-state-and-preparation`, concurrent re-solve batching work compiled into the 14:57 wasm). Before, a running step had no output and `OriginalJobFunds.step` returned at once. Now every running step is followed by an output collection (`readJobOutput` x4 plus `acknowledgeJobOutput`), and `OriginalJobFunds` ran that collection under the step's own request wall (`#deadlineUs = started + wallUs`, and the crossing budgets carry the same `absoluteDeadlineUs`). When the step used its wall (a unit longer than the 8 ms ceiling, here about 100 ms), the guest's `read_on_source` answers `pending` at once (`cx.should_yield()`), the host's `#pending` sees `clock >= deadline`, throws `original-job.output-stalled` and the worker faults. The first such step ends the solve for good.

## Fix

`🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts`: draining the output of a finished step is its own phase with its own wall.
- `OriginalJobCrossing` and `OriginalJobFunds.#request` take a `fresh` flag; `originalSourceJob`'s drive builds the crossing funds from `clock()` and `ORIGINAL_JOB_CONTROL_WALL_US` for a fresh crossing (so the guest's `should_yield` reads a live deadline).
- `#collect` reads pages and acknowledges on fresh crossings and bounds its `#pending` checks by `until = clock() + ORIGINAL_JOB_CONTROL_WALL_US` (plus the existing 1024 page bound) instead of the step wall.
- Tests (`🧪️tests/💼️job-funds/🟦️.ts`, 18/18, succession suite 15/15): new law "a step that spent its whole wall still drains its output on a wall of its own"; the old wall-stall test now asserts the collection wall (`clock` helper got a stride).
- The ungated `[lanedbg]` `console.log` probes were deleted (`🧩️shell-core-state/🟦️.ts` x2, `🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts` x1); no trace flag was needed since the probes were debugging only.

No Rust and no wasm change: `bridge.js` and `shard-worker.js` are generated from this TS by the publish step (`describe-fem.sh` materialize), so `fem-wasm-pipeline.sh 40 --publish-only` republishes the fix.

## Verification

- Before publishing, the identical patch served into the 2D page by route rewrite of `bridge.js`: Results caption reached `Converged · 23 / 512 · Residual 5.639e-9` after 46 s (unpatched: `Pending` forever, 421 s in the original report).
- After `fem-wasm-pipeline.sh 40 --publish-only` (no wasm rebuild, published 16:36, both servers 200; the 3D matrix run had ended at 16:28): 2D boots, the served `bridge.js` carries the `fresh` crossings, Results reach `Converged · 23 / 512 · Residual 5.639e-9` (46 s on a loaded machine).
- 3D boots (`3d.boot` PASS, 27.8 s) and solves as before.

## 3D History > Commit Checkpoint (coordinator's extra evidence): a different defect, not the same root cause

- It is not a stall and not the refusal. With `[ws]` probes injected into the served `shell-core-state`, the Commit Checkpoint operation settles at once without a fault (`settle <op> null` arrives before `await`, no watchdog), no worker fault, no console line. The 30 s in the matrix row is the harness waiting for `Checkout Checkpoint` to become enabled (and the `OPERATION_SETTLE_WATCHDOG_MS` = 30 s coincidence).
- What fails is the effect: after Commit Checkpoint the History Commands list gets no Commit Checkpoint entry (the "history text changed" in the row comes from the harness's own Switch Panel Tab/Toggle Panel entries) and the Checkout row keeps `aria-disabled=true`. The fix above does not change that (re-run after publish: still FAIL). Not diagnosed further here; start from the History panel's checkpoint state in `🔌️plugin/⏪️time-travel/🪟️panel` and the host history snapshot refresh (`refreshHistorySnapshot` in `🖱️shell-actions/.../program-dispatch`).

## Follow-ups

- Start-stalled variant: one probe run faulted with `original-job.start-stalled` (startJob not admitted 1024 times). Not seen after the fix in three boots; if it returns it is a real stock/admission stall of the Source (the `receiving` area), unrelated to the wall.
- The native host (`🔌️plugin/🖥️host/🎭️guest-runtime/💼️job-crossing/🦀️.rs`, `collect_job_output`) collects output on the funds of the step too; check it for the same wall coupling when native progress frames are run.
- Probe scripts (inputs): `matrix-v3/boot2d-probe.mjs`, `route-probe.mjs` (+ `jd-rules.json`, `aw-rules.json`, `os-rules.json`, `ws-rules.json`, `fix-rules.json`), `pause-probe.mjs`, `cpu-probe.mjs`, `scan-probe.mjs`, `ckp-probe.mjs`.

## Follow-up: Commit Checkpoint (3D and 2D) is a harness defect, not a product defect

Root cause: the `ckp.commit`, `ckp.create-alternative` and `ckp.switch-alternative` checks committed a document with no uncommitted edit. Committing nothing is a deliberate no-op (empty checkpoint, see `fem-checkout-checkpoint.md`, same cause as the earlier `ckp.checkout` finding), so no checkpoint exists, no `Commit Checkpoint` command entry is written and `Checkout Checkpoint` stays disabled. The 30 s "execute" was the harness verify waiting for Checkout to enable (it coincides with `OPERATION_SETTLE_WATCHDOG_MS`, which never fired).

Evidence:
- 2D twin fails identically (`run.mjs 2d --only ckp`: commit, create-alternative, switch-alternative FAIL; `ckp.checkout`, which edits first, passes). So it is framework-wide, not 3D specific.
- `[pd]` probe (served `program-dispatch`): the `commitCheckpoint` admission answers a typed operation `{operationId, generation}` without a history patch; the settle probe (`[ws]`) shows the completion arriving fault-free; no spawn effect, no worker fault, no console line. Start-stalled is not involved (not seen in any of these runs).
- `ckp-probe.mjs` with `EDIT=1` (addNode, then commit): the history list gets a `Commit Checkpoint` entry, the Checkout row is enabled.

Fix (harness only, no Rust, so no native test or wasm rebuild is needed): `matrix-v3/checks-core.mjs` gets `editOnce` (addNode plus a 2.5 s settle) and `commitAndWait(x, edit = true)`; `ckp.commit` and the preconditions of create/switch alternative edit before they commit (`ckp.checkout` already edited and passes `edit = false`). `ckp.create-alternative` now accepts the first alternative creation, which lists the trunk row and the new `alternative-*` row (0 -> 2 rows), instead of demanding exactly one new row.

Re-run after the fix:
- 2D: `ckp.commit` SLOW (effect 2047/1500 ms), `ckp.create-alternative` (after the row fix) ok on the data (0 -> 2 rows, 1716 ms), `ckp.switch-alternative` PASS (1430 ms), `ckp.checkout` SLOW (1936 ms).
- 3D: `ckp.commit` SLOW (1504 ms), `ckp.create-alternative` SLOW (1826 ms), `ckp.switch-alternative` SLOW (1796 ms), `ckp.checkout` SLOW (2112 ms).
- All are functionally correct; the remaining SLOW verdicts are latency over the 1500 ms interactive budget of the history rows (a checkpoint commit takes 1.5 to 2.1 s on this machine). That is a performance budget question (or a budget of 2500 ms for history rows), not a correctness defect; left open.

Product gap noted, unchanged: a no-op commit gives the user no feedback (no notice that there was nothing to commit).

## Product gap closed: Commit Checkpoint with nothing uncommitted (framework level, needs the wasm rebuild)

History is shared framework code (`🔌️plugin`, kernel notice tables), so the fix is at that level and serves every app (2D, 3D, vcs, ...).

Surfaces and what each does now:
- History panel button and Actions row: `ui_history_panel` (`⏪️time-travel/🪟️panel/🛬️lifted/🎮️command/🦀️.rs`) enables `commitCheckpoint` only while `uncommitted_command_count(history) > 0` (the same fold Check In uses; every edit of the envelope has a command row, see `backfill_command_log`, so a document opened with edits from an earlier session counts too). When disabled for lack of an edit, the row carries the reason as its visible description and the run button as its accessible description (`try_describe`). `action_item` got a `reason` argument; the reason is the new `HistoryPanelText::NothingToCommit` ("Nothing to commit: make an edit first." / "Nichts festzuschreiben: zuerst etwas ändern."), picked by the viewer's locale, no default. A viewer or a frozen time-travel session stays disabled without that reason (it is not the cause).
- Command palette and command menu (and the keyboard chord): impossible to disable. `ActionDefinition` is static manifest data with no per-action availability (the same reason Undo/Redo are never disabled there), so these surfaces now get a typed refusal instead: `commit_framework_history_route` (`🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs`) answers an empty checkpoint with `Fault{Framework, "history.nothing-to-commit"}` instead of a silent empty success (a composed parent whose children were checkpointed, `defer_receipt`, keeps its quiet success). The shell already tells every typed-operation fault through `subscribeOperationFaults` -> `settledFaultNoticeV1` -> kernel `faultNotice`, which consults the history notice table, so no TS change is needed: the notice appears on every surface, in the shell language.
- Notice copy, one row in the three twins (Rust `HISTORY_NOTICE_LABELS` 13 -> 14, TS `HISTORY_NOTICE_LABELS`, fixture `history-notices/🔣️.json`): `history.nothing-to-commit` en "There is nothing to commit — make an edit first." / de "Es gibt nichts festzuschreiben — zuerst etwas ändern.".

Tests:
- Native (`cargo test -p semio-plugin-tests-14-2 --lib commit_checkpoint_without checkout_checkpoint_without`, lane `C:\t\bh`, not the wf lane): `commit_checkpoint_without_an_uncommitted_edit_is_a_typed_refusal` PASS (refused on a clean document with `history.nothing-to-commit` and no checkpoint written; commits after an edit; refuses again right after the commit), with the two checkout laws still passing (3/3).
- Native panel law `history_panel_disables_commit_checkpoint_with_a_reason_while_nothing_is_uncommitted` in `🧪️tests/🔬️app-panel-kit` (crate `semio-plugin-tests-04`): disabled plus EN and DE reason on an empty log, enabled after an applied edit, disabled again after a landed commit, viewer disabled without the reason (result below).
- Vitest/bun: kernel `🧪️tests/🧪️history-notices/🟦️.ts` 3/3 (new law: the notice is told in en and de through `faultNotice`, the one function every surface uses); the shell's all-rows law in `🛠️ShellHelpers/⏪️time-travel/🧪️tests/🧺️list-notices-and-document-load` covers the new row from the fixture (not run here: it needs the ad-hoc vitest config).
- Matrix check `ckp.commit-noop` (`matrix-v3/checks-core.mjs`, 2D and 3D, fresh document): the History row is `aria-disabled`, its button is disabled, the reason (nothing to commit / nichts festzuschreiben) is on the row and described on the button, the runner refuses the disabled control and no command is added. It FAILS on the currently served wasm (row still enabled, `aria-disabled=null`, verified on 2D) and must pass after the rebuild; the harness selectors were confirmed against the served DOM.

Not changed: the palette and menu cannot show the reason before the click; they tell it as a notice after it (typed refusal). No wasm rebuild was started.

Native results (lane `C:\t\bh`): `semio-plugin-tests-14-2` 3/3 (new commit refusal law plus the two checkout laws); `semio-plugin-tests-04` `history_panel*` 5/5 (new panel law plus undo/redo chords, checkout row, node ledger, windowing). Side effects: `🧪️tests/🔬️app-panel-kit/🦀️.rs` line 797 (a peer's new test line, `ActionId::try_v1(..).map_err(..)` on an `Option`) did not compile and blocked the crate; it now uses `.ok_or_else(..)` like every other caller.

Regression sweep of the composed-commit laws (`semio-plugin-tests-16`, filter `checkpoint`): 1 pass, 4 fail (`a_composed_checkpoint_commit_cancels_between_units`, `a_composed_checkpoint_commit_is_driven_one_ready_unit_per_turn_with_progress`, `checkpoint_completion_waits_for_retirement_and_outbox_capacity`, `shared_retained_command_checkpoint_resumes_exact_cursor_and_cancels_with_bounded_close`). They are not the new refusal: a refusal would make `step_framework_reserved_commit(..).expect(..)` panic with the fault, but they fail at later asserts (`semantic checkpoint must seal`, `a cancelled commit answers` = no outcome yet, a tool-job admission `unwrap`), the stall/admission signature of the concurrent receiving-admission work; the composed path also never reaches the refusal (its children's pins set `defer_receipt`). Confirm after the rebuild or by running them on a tree without the receiving changes. `semio-plugin-tests-09-2` could not be built (`semio-plugin-tests-06` lacks `semio_framework_async`, a peer break).
