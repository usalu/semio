# 🤲️ A command finishes with its own work, not with the guest's idleness (`settle`, 28 December)

All product changes are in `/Users/ueli/t/s26`. The shell changes are tested; the Rust changes below are not compiled.

## Cause

- The shell command itself ended promptly. What waited was the **UI refresh** after it: `createRefreshUi` settles with `drainOperations=true`, which runs until the guest is idle. It left early only for a queued caller or a progress frame. The boot publish therefore stood in the refresh lane behind an earlier pass that drove the whole geometry job (about 4 s).
- Once that wall was added, the wait survived in a second form: the operation drain's poll is a queued caller, so the refresh yielded after one turn, was resumed (`owed && !progress`), and every resume restarted the 100 ms grace. Refresh and drain ping-ponged until the guest was idle.
- The job-completion and timer settles (`🚚️handle-turn-drive`) had the same rule.

## Change

- `settleHandsToDrainV1` (`🔁️turn-settle`): once the settle's own operation is committed and published, nothing is owed (no acknowledgement, deferred event or unpublished required surface), it ends after 16 ms, or after `PLUGIN_OPERATION_OWED_SLICE_MS` (100 ms) while a retained surface may still be reconciling.
- Correction: patches the operation drain installs afterwards were **not** painted by themselves; the publication listener set in `🧺️handle-ui-intake` has no subscriber. A drain poll that installs patches now asks the shell for a refresh (`announceDrainedSurfaces`, law "has the shell project what the operation drain published").
- `settlePluginTurn` takes `published(results)`. Refresh and timer: always true. Job completion: true for a background job; for a reserved job (undo, redo) only once `OperationCompleted` or its fault frame arrived, so history and undo still see the committed state.
- A refresh resumes a sliced settle only while a surface has no first publication, or within the 100 ms measured from the refresh's start.
- Boot: `openWatchingBrowserDocumentV1` compares the archive before and after opening the example. Unchanged, nothing restored and no window settings stored: the canvas opens without the final full refresh. Anything else publishes first, as before.
- Extension-completion and document-port settles are unchanged: their callers read frames from the result.

## Tests (red first, then green)

- Fixtures `🔄️surface-refresh.json` (`handToDrain`, `busyGuest`), browser-document `opening`, initial-example case "needs no further publication".
- vitest `initial-example plugin-runtime band ui-refresh typed-operation channel job`: 8 files, 249 pass. `bun test` browser-document: 32 pass.
- No type check was run (memory rules; a journey browser was running).

## Measured, `:6394` (before) against `:6395` (after), alternating, load 5 to 16

| First pool row | visits | median |
|---|---|---|
| before | 10.70, 10.45, 10.58, 8.03, 8.56 s | 10.45 s |
| after | 2.95, 3.26, 3.31, 3.33, 2.98 s | **3.26 s** |

One probe run each (`settle-probe-dec28.ts`):

| | before | after |
|---|---|---|
| first row, English / German | 11.3 / 6.5 s | 2.6 / 2.6 s |
| first click on `+`, English / German | 1.2 / 0.65 s | **7.3 / 8.9 s** |
| second click / click after 12 s | 1.02 / 0.44 s | 0.58 / 0.51 s |
| reload after a stock deletion, first row | 9.1, 7.4 s | 6.2, 8.9 s |
| first frame with rows after reload | "29 of 29" | "29 of 29" (no flash of the demo) |

`probe-undo-dec26.ts` (before / after, ms): delete 482 / 884, undo 408 / 204, redo 225 / 408, restock 2090 / 2275, undo restock 409 / 612. No difference beyond the load. German first visit: 30 von 30, no faults.

The idle-machine goal of 2.5 s is **not shown**: the machine was never idle.

## Click while the geometry job runs: guest fix (made, not compiled)

Before the fix (measured above): 6 to 9 s. In `turn-log-click-dec28.ts` (click at 2.84 s, answered at 9.17 s) `curationSetCount` is sent at 3.09 s and commits about 160 ms after `evaluateGeometry` completes: the guest advances one unit of one operation per turn, round robin, and each of the click's about 110 units waited behind a geometry step of 40 to 220 ms.

- **User operations first.** `select_typed_publication` (`👷️job`): a `Worker`-stage, uncancelled operation whose lanes are only `HostOnly` takes no unit while another operation is runnable, until user operations have taken `TYPED_BACKGROUND_DEFERRAL_UNITS` (256) units. One class alone behaves as before. The stall witness reads the same selection. A cancelled job is not held.
- **Bounded geometry step.** One step reads a definition, or resolves values, or adds solids; solids stop after 30 ms (`GEOMETRY_STEP_MICROSECONDS`) or 8 solids. A single resolution or solid longer than 30 ms stays one step: splitting `Evaluation::new` needs an engine change.
- **Progress repaints: nothing to change.** The shell already throttles them to one per 250 ms (`createProgressRefreshThrottleV1`); the log shows 23 refreshes in 5.8 s. The "123" above were turns (five per refresh), not repaints, and the "four sections" came from the boot publish, not from progress. Skipping unchanged windows would need the guest to name them.

Expected, not measured: a click costs its about 110 turns again (0.18 to 0.28 s warm before this work), plus the geometry step in flight. A click that finds a resolution in flight can still exceed 200 ms. The one-unit-per-turn rhythm of a mounted operation is unchanged: the 256-pump loop only ever covered latest-wins admission. While a user result page waits for the host's acknowledgement, the job takes that turn. The job takes up to two more steps per object; whether it stays within 10 percent is unmeasured.

Laws (not run): `typed_publication_takes_user_operations_before_background_work` (cases `🤝️typed-background-yield.json`), `retained_background_operation_yields_to_user_operations_and_still_ends` (the fairness law with its first operation in the background), `a_step_reads_or_resolves_or_adds_solids_and_stops_adding_when_its_time_is_up` (`🔣️step.json`). `rustfmt` parses the changed files.

`tool-job-latest-wins` harness strings were updated; the harness already stops at unrelated missing tokens (for example `ToolCancellationLease::try_claim_publication`). The child-group pins hash the changed fairness law: run `repo run @semio-tech/framework-plugin:child-group-pins`.

## Other open points

- A restored or changed document whose surfaces the guest reconciles later than 100 ms could show the previous content for a moment before the publication arrives. Not seen in two reloads.
- Run the type check of the React renderer package before the merge.

## Files

Product (S26, under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`): `🧱️elements/🔌️PluginRuntime/{🔁️turn-settle,🚚️handle-turn-drive,🧩️module-loader}/🟦️.ts`, `🧱️elements/🏛️ShellHost/💾️browser-document/{🟦️.ts,🪝️shell/🟦️.ts}`, `🧱️elements/🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx`, `🧱️elements/🐚️Shell/🎬️initial-example/🟦️.ts`.

Tests: `🧪️tests/{🔂️settle-continuations,🎬️initial-example}/🟦️.tsx`, `🔌️PluginRuntime/🧪️tests/🧫️fixtures/🔄️surface-refresh.json`, `💾️browser-document/🧪️tests/{🟦️.test.ts,🧫️fixtures/🔣️.json}`, `🎬️initial-example/🧪️tests/🧫️fixtures/🔣️.json`.

Ticket: `settle-vitest.sh`, `settle-probe-dec28.ts`, `turn-log-click-dec28.ts`, raw output in `🗑️generated/{settle,boot}/`. Build: `/Users/ueli/t/site/s26-settle`.

## Why clicks and reloads still waited with the new guest (second round, 28 December evening)

The build of `:6396` (guest with the first fix) still answered the first click after 5.4 to 6.7 s. In `click-d.json` the guest is busy, not idle: 6.2 s of guest time in the 6.7 s between click and answer. `curationSetCount` commits only when `evaluateGeometry` ends.

Cause, read from the code and matching the logs: **an ordinary typed command is not started while any ordinary typed operation is computing or publishing** (`ordinary_typed_operation_unsettled`, so that it captures the published root). No sourcing command is latest-wins, so every command waits for the geometry job: the click, the search, and the document load of a reload (`reload-b-1.json`: rows at 6.56 s, job end at 6.3 s; reloads alternate between about 3 s, load admitted first, and about 6.5 s, job admitted first). The first fix never applied, because the command was not mounted yet.

Guest fix, made in S26, **not compiled**:
- A host-only operation no longer delays the next ordinary command (it moves no root).
- A waiting command is admitted before background work advances (`typed_admission_takes_unit`), bounded by the same 256 units; it used to take turns with the job one unit at a time. The pump loop also runs while only background work is mounted.
- A host-only operation is no longer rejected as stale when the document moved: it publishes nothing that could conflict, and a user's export would otherwise be dropped silently by an edit made while it ran. This is a behaviour change to check.
- Laws: `a_waiting_command_is_admitted_before_background_work_advances` (fixture `admission`), three assertions in the background variant of the fairness law.

Measured on `:6395` (new shell, guest **without** this second fix), load 5 to 18:

| | ms |
|---|---|
| first click, English, five runs | 7324, 7197, 6152, 8671, 6846 (median 7197) |
| first click, German, five runs | 9151, 7733, 9549, 6739, 9668 (median 9151) |
| two quick clicks on two rows | 8544, both counted |
| typing in the search during the job | 8528 |
| undo right after those clicks | 629 |
| reload of a changed document, first row, ten visits | 2931 to 7401, five of them over 6 s |

Neither goal (click under 300 ms, reload under 3 s) is met without the guest rebuild, and neither is proven for it. Expected after it: the click costs about its 110 turns; a reload no longer waits for the job. A reload was 2.9 to 4 s when it did not wait, so "under 3 s" is not certain.

Rerun after the guest build: `settle-commands-dec28.ts` (clicks in both languages, two clicks, search, undo), `turn-log-reload-dec28.ts` (reload times and turn logs).

Tests: vitest 8 files, 253 pass.

## Cancel regression, example switching and reload (28 December, night)

**Cancel (reproduced on `:6397`, `settle-cancel-dec28.ts`).** The Preview kept "Cancelling · Completed units: 384", or never left "Working"; the turn log then shows about 1,500 turns a second, each `more-work`, `waiting`, no effect. The mechanism inside the guest is read, not observed: a waiting command that could not move took the unit again and again, and the second fix had also stopped rejecting host-only operations as stale. Both changed: an admission unit that moves nothing now hands the unit to the selected operation (`typed_admission_keeps_unit`), and the stale exemption is removed again (so an export overtaken by an edit ends as superseded). Law `a_cancelled_or_running_job_settles_within_a_bounded_number_of_units_whatever_waits` simulates the pure rules; no law drives a real cancel through a mounted operation. Reviewed against the other agent's window rule: the hand-over happens only when the admission consumed nothing, so a window still carries one receipt.

**Document replacement (guest, in S26).** An admitted archive load ends running host-only jobs as superseded (`supersede_background_typed_operations`), and a host-only command is not started while a load runs, so it captures the new document. Finished geometry stays in the cache.

**Example switching (shell, unit tests only, not verified in a browser).** Cause, traced on `:6394`: two picks sent two commands against the same old document, and their two archive loads ran at once; one stalled and failed, leaving the restocked rows with "No example" picked. Picks now run one at a time and wait for their load (`createPickLaneV1`); a scheduled dispatch cancelled while a load replaced the document is scheduled again. vitest 11 files, 301 pass.

**Click time.** On a quiet machine (load 5) the first click took 382 ms (`click-e.json`: 37 turns, 232 ms guest, about 100 ms React paint after the patch). The 1.1 s was measured under load.

## Hanging cancel in build f: cause and fix (28 December, late)

**Cause (observed on `:6398`).** The guest names it itself with `localStorage SEMIO_RUNTIME_DIAGNOSTICS=1` (`settle-stall-dec28.ts`): the cancelled job, the edit and a section change stayed `AwaitingAck` while the turns spun. In the turn log the three result pages of one turn were never acknowledged (12 sent, 9 answered), and the next crossing was the command page of a command admitted beside the running settle. The shell ran such calls (`drainIngressBoundaryRunsV1`) while it still held the acknowledgements. The guest parks an operation until its acknowledgement lands, so its end never reaches the shell (the "Cancelling" that stays) and user work behind it spins (the livelock). One cause for both; cancel is only the usual way a command arrives in that moment.

**Fix (shell only).** `drainIngressBoundaryRunsV1(actorId, owed)` parks the holder's acknowledgements, the first turn anyone submits for the actor carries them, and what no turn took is returned to the holder. Used by `settlePluginTurn` (both boundaries) and the command continuation loop. Test `PluginRuntime/🔁️turn-settle/🧪️acknowledgement-custody.test.ts` (red, then green); vitest 11 files, 301 pass. Bun tests under `PluginRuntime` keep 7 failures in files this change does not reach (missing exports, fixtures resolved against the wrong folder, two signed-text timeouts).

**Guest.** No product change. Native law added: `a_geometry_job_an_edit_and_a_cancel_all_end_in_every_order` (editor_app, fixture `interrupted-geometry-job.json`); it passed on the unfixed source, which is why the search moved to the browser.

**Open.** Not yet verified in a browser with the fix (needs a shell build): rerun `settle-cancel-dec28.ts` several times. Click under 300 ms and reload under 3 s stay unmet. No TypeScript type check run since the shell changes; child-group pins need regeneration before a merge.

## Cancel: passes 22 of 22 on `:6395` (29 December, 01:00)

The first fix (parked acknowledgements) still hung 5 of 10 (`:6400`). Two further causes, both in the shell:

1. **Acknowledgements held by a caller.** A caller that threw (`command-ingress-unowned`) lost them. Now `PluginRuntime/🧵️turn-dispatch` is their only owner (`oweTurnAcknowledgementsV1`, once per page): every operation turn carries what is owed, a failed crossing keeps it, and when nobody submits a turn a drain is started. No loop computes or passes typed-operation acknowledgements any more.
2. **Command receipts taken by another command.** The loop read any `command-complete` as its own. With a cancel beside an edit, one consumed the other's receipt; the edit then answered "more-work" for ever (`command stalled … ingress idle, 0 acknowledgements pending`). Receipts are now read by cursor `seq` (`commandIngressOfV1`), and an end carried by another caller's turn is kept for its command (`takeCommandEndV1`).

Tests: `🔁️turn-settle/🧪️acknowledgement-custody.test.ts` (4 cases), `🧵️turn-dispatch/command-receipts.test.ts`; vitest 11 files, 301 pass. The widened native interleaving law passes (editor_app, 337 s).

Browser, build `/Users/ueli/t/site/s26-settle`: `settle-cancel-dec28.ts` 22 of 22 end with no operation left, none spinning. Commands (load 7): two clicks 577 ms, undo 853 ms, search 2655 ms, first click median 775 (en) and 737 ms (de). Switching: en probe ends on the last pick, no faults. Reload of a changed document: 2410 to 3058 ms, median 2444, one of five over 3 s.

**Open.** Click under 300 ms is not met. No TypeScript type check. For the next guest build: a typed operation in `Worker` stage whose worker-session admission is refused counts as runnable (`has_runnable_tool_operation`, `owes_guest_step`), so while the host owes an acknowledgement the guest answers `more-work`/`waiting` at about 1,600 turns a second; a wait for the host should report idle. Not changed. Diagnose such stalls with `localStorage SEMIO_RUNTIME_DIAGNOSTICS=1` (`settle-stall-dec28.ts`).

## Build h spin, refused session, fairness law (29 December, 02:50)

**Spin seen once on `:6401`** (`hx-14`, 1 of 6 completed probe runs): every typed operation had finished (`slots live=0`), yet the shell waited on `showDetailsSection` (`command stalled … more-work, ingress idle, 0 acknowledgements pending`). So it is not a session held by someone. `refused_job=true refused_pending=true` is the normal pending admission every operation starts in, not a refusal; no guest session defect is proven. Found in the shell: the lifecycle (patch-ack) turns dropped `commandIngress`, so a command ended in one was never seen (`receiveTurnV1` now takes every turn; test `command-receipts.test.ts`). Not proven to be the `hx-14` cause, which rests on the receipt value the probe did not record then (it does now). vitest 11 files, 301 pass. Build `s26-settle` (guest h): 4 probe runs completed without a spin; 15 did not reach the cancel (details field not shown in time, load 9 to 16, each ends with no operation left). Not the 20 of 20 asked for.

**Fairness law** (`retained_background_operation_yields_to_user_operations_and_still_ends`): not the browser's refusal. Its operation 1 has no session on purpose and the law expects it to be faulted by name; S26 (like BASE) let that error end the whole turn. Product fix: `contain_typed_operation_worker`. Fixture drift then fixed: the publisher lacked a completion with authoring identity, and a one-item grant cannot fund a publication (now 64). It still fails: `shared original alias must retire or transfer` in the hand-mounted owners after publication. The other six `retained_*` failures in that package are of the same kind and were not touched. The `TurnVerdict` handling of an endlessly pending admission exists in the shared tree and is not in S26.

**`editor_app`** 32 of 32 and `history_edits` 1 of 1 pass with these edits (run by the history agent, 29 December). **Not done.** The guest reporting idle for a wait only the host can end: not changed.

## Slow reload and the 4.75 s turn (29 December, 07:30)

**Law** `a_document_load_and_a_geometry_job_both_end_in_every_order` (editor_app, fixture `load-beside-geometry-job.json`, 17 orders). It did not reproduce the 16 s wait: without any change a waiting job was cancelled and both ended. It did find a fault in the supersede rule of builds h and k: ending a running job by `fault_typed_operation_worker` in the middle of its session failed the turn (`original lifecycle receipt exceeds its exact phase loan: items 2 > 1`). Fixed: a superseded job now gets its stale fault and its lease is cancelled, so it ends on the cancel path. A host-only command given while a load runs is now held before it captures anything and notes a workless step, so it takes no slice from the load. `editor_app` 33 of 33 with these edits. Whether this removes the 16 s reload is unproven until the next guest build. `semio-plugin-tests-12-2` was not recompiled after the signature change.

**Drive slice (shell).** The worker-owned drive now crosses back after 14 ms (`SHARD_TURN_DRIVE_SLICE_MS`, stop `slice`). vitest 335 of 336; the one failure expects a source line that reads the same in BASE26. Build `s26-settle` against `:6404`, alternating, load 11 to 17: first click median about 890 ms (slice) and 1010 ms (without), two clicks 689 to 1262 against 947 to 2801, search 842 to 2019 against 999 to 1860. **Undo looked slower with the slice** (741 to 1507 against 368 to 855; median of 4 about 1090 against of 5 about 660). The load is too high to decide; remeasure on a quiet machine. Cancel 4 of 4. Reload outliers of 17 to 22 s appear on both builds (old guest). Note: `settlePluginTurn` counts stalls in crossings (512); with 14 ms crossings a silent phase of about 7 s with a required surface outstanding would now be declared stalled.

**The two reactor laws** (by source comparison with BASE26, not run there). `mounted_origin_retires_with_the_real_exchange_owner`: older than our work (its file differs only by `gives_way_to`, which it does not call; `🧵️job` and the ingress operations are identical). `original_extension_invocation_receiver_retains_failed_source_and_completes_paid_close`: probably older; the changed lines on its path are the refused-publication guard and the receipt start mark, neither in the receiver it measures.

## Viewer: first click on Editor ignored (29 December)

**What happens** (seen with temporary logs on a build of S26). The handler runs and `sessionRef` names the viewer. The switch waits 12 s for the viewer's typed operations, gives up (`surface-switch draining … typed-operation=1`, a short "Finishing the current operation…" notice) and drops the click. No late answer writes the old session back.

**Why an operation stays.** The Copy operation's `clipboard.copy.empty-selection` fault page reached a `job-completion` call. That call adopted the operation (first page of an unowned operation), so the fault was thrown into the delivery and the shell's waiter for the copy was never settled: it ended only after about 30 s as `completion-unconfirmed`, and the next command waited behind it.

**Fix.** Job-completion and timer deliveries open their calls without adopting operations, so the fault settles the operation's waiter. A role switch over a busy program now waits for it (up to 2 min, saying so) instead of dropping the click, and says in en/de when it gives up; a spawned app without an owner says so too. Tests: `📬️typed-result/fault-adoption.test.ts`, `surface-switch` waits; vitest and fault-notices green.

**Measured** (`probe-copy-journey-dec29.ts`, own build): 3 of 4 runs pass both steps, before 0 to 1 of 3. The fourth still found Editor unpressed 15 s after the click; its cause is not known. `LOOK after` also allows only 15 s. Temporary console logs make the journey's "no faults" step fail, so measure without them.

**Not done:** the shell's stall count still counts crossings only.
