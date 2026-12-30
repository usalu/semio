# 💥️ History edit kills the app (D7), and the missing row after switching alternatives (D8)

28 December. Product changes are in `/Users/ueli/t/s26`. **Second round (29 December): the cause is reproduced by a native test and fixed; no wasm build or browser run has it yet.** The first fix (in build f) helped but did not cover the cause.

## D7: regression, yes

`journey-history.ts`, English and German, one browser, both builds taking turns:

| STEPS | `:6394` (`s26-c`, 03:27) | `:6397` (`s26-e`, 20:06) |
|---|---|---|
| commit with Overwrite, alone | 2/2 pass | 2/2 pass |
| three rounds of Overwrite + New alternative | 12/12 pass | Overwrite 6/6 pass, **New alternative 5/6 crash** |

Four crashes showed the English panic, one the "smaller than its already received effects" message. The crash is intermittent and hits any history commit, not only Overwrite or one language. Outputs: `🗑️generated/history-crash/`.

## Cause, reproduced natively

A publication window (`advance_typed_operation_output_inner`) binds **everything posted during the window** to the **one** receipt it collects, from the moment the window opened. The app runs several steps in one window, and only the last one may own that receipt.

Red run `history-crash/red3` (mounted editor, geometry job mounted, history Overwrite): `original publication full receipt is smaller than its already received effects`, family **Retirement** (the worker close of the geometry job), posted `items 4, bytes 326, capacity 16384`, receipt `items 1, capacity 16384`. `red4` (temporary probes): the job's unit posted exactly its receipt; the other 3 items were posted by a step **before** the typed turn, in the same window, which booked no receipt and fell through. The probe did not tell whether that step was the history session's turn drive or the command scope release.

So the first round's explanation (admissions chaining into the job after 256 units) was not what fails; no test reproduced it. The same mechanism covers it and `settle`'s fall-through hole (admission posts, a later unit drives the job), both closed by the binding below.

**The English panic** (second refusal in one turn) is unchanged from round one: a refusal inside a command exchange becomes the command's failure, the turn goes on and is refused again.

## Fix

The collector and the invariant are unchanged. A window now binds from the start of the step that posted last, not from its own opening.

- `⚛️reactor/🔌️app/🦀️.rs`: `PluginApp::take_publication_receipt_start` (default `None`).
- `⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`: `advance_typed_operation_output_inner` binds from that mark.
- `🧵️instance/🔌️plugin-app-impl/🦀️.rs`: sets the mark before the extension turn drive and before the typed turn.
- `📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs`: the pump moves the mark to each unit that posts.
- `👷️jobs/📥️staging/🧱️components/🦀️.rs`: `TypedPublicationCursor::receipt_start` holds it.
- Removed again: the first round's `typed_publication_window_continues`, its law and fixture section. Scheduling is as `settle` left it.
- Kept from round one: `refused_publication_held` and the typed-continuation gate in `🌀️poll-kernel-turn`.

## Posting and taking, per receipt family

| Family | Posts into the window | Takes the receipt | Two producers in one window |
|---|---|---|---|
| Constructor | catalog constructor step, which returns at once | `take_constructor_receipt` | no |
| Preparation | worker drive, publication pump, checkpoint | `take_typed_operation_preparation_receipt` (operations) | only behind unreceipted steps: covered by the mark |
| Preparation (admission) | command admission units | same, `pending_admission`: binds nothing | earlier admissions post without receipt: covered |
| Retirement | worker close, retirement run, frame release | `take_typed_operation_retirement_receipt` | only behind unreceipted steps: **the reproduced failure** |
| History | history session drive | `take_history_command_receipt`, binds nothing | returns early once it has a receipt |
| Tool | tool run drive, which measures its own delta | `take_tool_run_receipt` | earlier posting of the window: covered by the mark set before the extension drive |

`holds_ownership_receipt` stops a second operation receipt. One receipt is collected per window; others wait for the next.

**Double charge (checked, not changed).** History and admission receipts bind nothing, so the collector charges the recipient again for work the producer already posted. It cannot give "smaller than". It can give `exceeds its producer or remaining caller authority`: reproduced (`red2`) with a turn grant of 64 items, which equals the mounted policy. The browser issues 2^20 items (`ORIGINAL_SELF_ISSUED_GRANT`, read, not traced to this turn) and no browser run reported that message. It should be fixed separately: two existing laws assert that these families bind nothing.

## Tests

One command: `JOBS=1 repo --language=en capacity run --memory=3072 --jobs=1 -- bash TICKET/s26-cargo.sh <log> test -p semio-s-artifact-sourcing-curation-editor-tests --test editor_app --test history_edits -- --test-threads=1`

- New: `✏️editor/🧪️tests/🧾️publication-window/🦀️.rs`: commands beside the geometry job (11 starting points), and history Overwrite and New alternative beside it (5 starting points each). Every window is collected as the reactor turn does (`publication_window`, in the acceptance crate, which the acceptance pump now runs too).
- `green1`: both new tests pass. `green2`: `editor_app` 31/31 (including `settle`'s), `history_edits` 1/1.
- After `green2` I removed the diagnostic `eprintln!` lines from the new test file; `rustfmt` parses it, it was not rerun.
- `history-crash/laws` (`-p semio-plugin-tests-12-2`, `WORKSPACE=/Users/ueli/t/s26`): 3 pass, **1 fails**: `retained_background_operation_yields_to_user_operations_and_still_ends`, `interactive-job.typed-operation-session` unwrapped at `⚖️slot-and-publication-fairness/🦀️.rs:137`. It is `settle`'s background variant, run for the first time; the job there is hand-mounted without a session. Not traced; I cannot say whether the law or the product is wrong. **For native-tests.**
- `bun test` `📬️publication-stall/🟦️.ts`: repaired two search strings that the new selection and fall-through had made stale; it still fails on the older `Genesis(_, Some(_)))` string, which BASE lacks too.
- Not run: the other plugin suites, the refusal laws in the reactor turn crate, the ops laws.
- `S26/Cargo.lock` follows the two path dependencies added to the acceptance crate.

## D8: the journey's timing, not the product

`journeys/probe-alternative-dec28.ts` prints the main-line row around the Enter:

- failing run (`:6397`, English): the row still read "Main line **Current**" at the Enter. A current row has no activation, so nothing is sent. 5 s later it offers "Switch", focus still on it, no new command.
- passing runs: the row read "Switch" before the Enter.
- with a wait for the row's Switch button (`PROBE_WAIT=1`): English and German pass.

The document content had switched back before the History panel repainted. I added that wait to `journeys/journey-history.ts`. The panel trailing the document for a moment is a small product lag, seen on `:6397`; not measured.


## Unproven and open

- A guest build and several rounds of `STEPS='history edit'` in the browser. The old rate was high enough for New alternative to show it.
- Neither the English panic path nor the refusal gate has a test that drives a whole reactor turn.
- The double charge above.

## Round three (29 December): the two rarer faults on build h

**Green run** (today's S26, with the coordinator's `gives_way_to` change compiled in): `history-crash/recover-green`, `editor_app` 32/32 and `history_edits` 1/1.

### Review of `CommandIngressOwner::gives_way_to`

- Its law passes: `original_guest_failure_debit_interrupted_output_retirement_holds_the_exchange_until_terminal_empty` (`-p semio-plugin-tests-05-2`, `WORKSPACE=/Users/ueli/t/s26`), 4 of 5 laws in that run.
- The fifth, `original_extension_invocation_receiver_retains_failed_source_and_completes_paid_close`, fails on a heap witness (`left (21413888, 0)`, `⚖️invocation-failure/🦀️.rs:296`). It does not touch `gives_way_to`; cause not traced.
- `-p semio-plugin-reactor-extension-ingress`: 8 pass, `mounted_origin_retires_with_the_real_exchange_owner` fails ("original fixed fixture caller requires paid terminal closure"). Not traced.
- Read for a complete `Generic` owner that cannot end by itself: none found. `exchange_generic` runs every turn before a page is admitted; a failed decode retires and a silent command is faulted by `command_stalled`. The case to watch: a command whose completion needs a later command of the same instance (a cancel) would now wait for ever. I found no such command, but did not check every one.

### Fault 1: replay receiving recovery without its decoder

Cause, from the code: `ArtifactDerivedOperation` (the interrupted preview, `preview_derived`) can hold a pending receiving frame once it is cancelled and closing. `time_travel_retire_step_context` went straight to `retire_step_controlled`, whose `close_step` refuses such a frame. The discard path already recovered it first; this path did not. Accept cancels a preview in flight, which fits "just after Accept" and its rarity.

Fix: `TimeTravelOwners::recover_retirement_receiving`, a ledger method over live and displaced owners, and a call at the top of `time_travel_retire_step_context` (`⏪️time-travel`: `🗄️store-state`, `🧱️store-owners-and-member-visitors`, `📒️time-travel-ledger`, `🧵️instance/🧹️owners-and-retirement`).

**Not reproduced natively.** The new law `accepting_a_draft_while_its_preview_computes_never_loses_the_receiving_frame` accepts after 0 to 47 windows at three fuel levels and passed before the fix too (`recover-red`, `recover-red2`). It guards the path, it does not prove the fix. A command discarded in the middle is not needed to explain it.

### Fault 2: "New alternative" does nothing

One capture on build h (`history-crash/new-6401b/new-alternative-de-*.json`, probe `journeys/probe-history-commit-dec29.ts`): `historyEditCommit` (seq 173) was pending, then **completed**, answering stage `finalizing`. The shell then ran its queries, the guest answered idle, and no alternative and no further stage arrived in 60 s. The panel keeps showing "Choose how to finalize" with Finalize disabled.

So in this capture no command was superseded: the finalize itself is left unfinished in the guest, or ended without telling the shell. The superseded-command defect may explain other captures, but not this one. **Open.** Next step: after the next guest build, rerun the probe; if it recurs, trace `drive_time_travel_turn`'s `StepCommit` and the `TimeTravelCommit` outcome.

## Round four: "commit as New alternative does nothing" on build k (fixed in S26, not yet seen in a browser)

### Cause: the shell never repaints a patch that no refresh reads
The finalize is not lost and the guest is not idle while owing it. Evidence: `journeys/probe-history-commit-dec29.ts` on build k, dump `🗑️generated/history-crash/k-11/new-alternative-*.json` (German):

- turn 122: the command's reply carries the history patch with "Verlauf bearbeitet" and the alternative.
- turn 151: the shell's full refresh asks for `framework.panel.history`; the guest has nothing new to publish yet.
- turn 158, 300 ms later: the guest publishes panel revision 9 (finish dialog removed, "Alternativen" added) in the answer to a patch acknowledgement. The shell installs and acknowledges it (turn 159).
- No later read: the DOM keeps the finish dialog ("Art des Abschlusses wählen") until the panel is closed and reopened, which then shows the alternative. Seen in k-2, k-4, k-7 and k-11.

`PluginRuntime/🧺️handle-ui-intake` announced installed patches to `surfacePublicationListeners`, a set nothing ever added to (also so in the recovery base and the shared tree). Only the operation drain asked for a repaint. It is an old hole; a changed order of work (patches arriving after the refresh) exposes it.

### Fix (TypeScript only)
- `🧺️handle-ui-intake/publication.ts`: per instance and surface, the hash the shell holds after its last read.
- `🧺️handle-ui-intake/🟦️.ts`: the dead listener set is replaced; 120 ms after an install, and once the actor's command lane is free, a surface the shell asked for whose retained hash differs from the held one asks for a repaint through the existing spawned-job progress lane (`announceDrainedSurfaces`).
- `🧩️module-loader/🟦️.ts`: wires that lane into the intake.

### Checks
- `bun test publication.test.ts`: red (module missing), then 6 cases green, each also computed with SQLite. It covers the decision, not the wiring.
- `bun build --no-bundle` parses the three files. No type check was run.
- `handle-ui-intake`: 20 pass, 1 error: `slice.test.ts` imports `createUiIntakeSliceV1`, which `turn-settle` does not export (file not touched by me).
- `handle-turn-drive`: 5 pass, 2 time out ("signed text cancellation", `signed-original-text-transfer.test.ts`, imports nothing I changed; the shared tree passes 7 of 7). Not traced.
- Not proven: no site build contains this, so the journey has not run against it. Build, then run the history journey several rounds per language.

### Also seen, not changed
In the same turns the guest sends a history patch with `timeTravel` stage `finalizing` after the reply that already describes the finished commit, and no later history patch. Whether the shell drops it by its cursor or keeps showing a running history edit is not checked.

## Round five: undo right after a slider drag (in S26)

### (a) Shell: the release was posted after Ctrl+Z
`createContinuousGestureLane` (`framework/modules/ui/scene/gestures`) held the release while a preview was in flight. A release and a cancel are now posted at once; only previews wait or are dropped. Law: fixture `posted-order` in the `continuous-gesture-lane` test, red (4 fail) then 26/26; `ring-press` 5/5 with `SEMIO_TEST_ARTIFACT_DIR` set. Vitest was run with a hand-written `SEMIO_VITEST_POLICY` (`repo run …:test` failed downloading nextest). Not seen in a browser.
Not covered: `InputCommitLaneV1` still holds a second explicit field entry until the first one is published.

### (b) Guest: undo committed before the edit landed
The reserved history commit ran while the earlier command was still pending or computing. A history command (undo, redo, checkpoint, alternative, revert) now waits until the publishing commands given before it have landed (`history_commit_waits`); the reactor ladder keeps running meanwhile. Later writing commands wait for an earlier history command (`history_command_unlanded_before`). Host-only jobs are ignored. `historyEditBegin` is not gated.
Law: `an_undo_given_after_an_edit_takes_that_edit_back_while_a_geometry_job_runs` with fixture `undo-beside-geometry-job.json`. With the gate switched off by a temporary environment check (removed again) three scenarios end with count 1 instead of 0.

### Second repaint gap after undo (not fixed)
Settled: the guest, not the shell. `journeys/probe-undo-paint-dec29.ts` on 6405, dump `generated/history-crash/undo-paint/stale-5.json`: the undo job ends at +58 ms, its frames arrive at +78 ms, the shell asks every surface again at +98–163 ms and +217–301 ms, and the guest publishes no patch for pool or Details (only History).
Hypothesis, not proven: the render reads `tool_machines.overlay_or(snapshot)`; the refold that drops the slider's overlay runs later as maintenance, and nothing marks a surface dirty when the overlay changes.

#### What the code says about the second gap (read only, not reproduced)
- `render` reads `tool_machines.overlay_or(snapshot)`. `refresh_cache` only asks for a refold while an overlay is held; the render goes on with the old overlay.
- The mounted follow replaces `machines.overlay` later (`tool-machine/follow`, phase 7). It bumps `provisional_generation`, read only by derived views. Nothing marks a surface dirty. A `Full` scope is sent only for `gesture_ended`, and only in a `hostEvent` reply.
- So dropping the overlay does not repaint the surfaces that read it. Whether the overlay was still held in the failing browser run is not verified.
- Proposed fix: the follow records that it replaced the overlay with another one, and the next UI progress carries that as a dirty scope (the same lane as `take_typed_operation_ui_progress`). Law draft: `repaint-gap-law-draft-dec29.rs` in this ticket.

## Round six (after build n)

### Repaint gap: not reproduced natively, not fixed
- Drag (preview and release) then undo in the mounted app: the pool painted at the undo commit equals the pool before the edit (gaps 0 and 1 units). No stale paint; no product change. The overlay reading above stays a reading of the code.
- An earlier comparison in this law was wrong (it compared against a render without computed geometry).
- With 8 units between release and undo and a render before it, the fixture's undo dispatch exceeded its turn bound (remaining grant 0 items). Not traced; harness or a wait, unknown.

### Found on the way: "replay receiving recovery requires its original native decoder" reproduces natively
`repaint-gap-law-draft-dec29.rs` in this ticket (not mounted): a `changeObjectValue` preview (`commit: false`), idle, then `curationSetCount` on another object. The turns of the second command fail with that error. This is the text of the rarer crash seen in the browser. Whether the fixture's own decoder handling contributes is not checked.

### Redo after undo (count 2, expected 3)
- Fails in some runs of just two tests (`a_committed_curation_click…` or `a_curation_click_repaints…` plus the law), and the same pair also passes; alone it passed 9 of 9. Same order, both outcomes: not state carried between tests in a fixed way, but something timing-dependent.
- The undo wait cannot produce this result by withholding a commit: the law settles the reserved commit with commit units only, so a withheld commit would end in `reserved-commit-stall`, not in a wrong count. The cause is not found; whether it predates this work is not checked.

### "edit begin"
Not one line: `historyEditBegin` is a time-travel action, not a reserved commit. Left unchanged.
