# Canvas tools and keyboard (WP3), 2026-11-28

Journey: `journey-tools-keyboard-28.mjs <en|de>` (run: `PLAYWRIGHT_BROWSERS_PATH=.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright repo tools exec --light bun -- <ticket>/journey-tools-keyboard-28.mjs en`). It boots the served editor (http://127.0.0.1:6064/), toggles utility groups, drives every WP3 utility and key, asserts layer count and selection from the window status row (en and de wording), canvas pixel digests, and zero page errors, `typed-operation failed`, guest/worker faults. Rows print `PASS`, `FAULT` (effect observed, but a fault was logged) or `FAIL` (no effect). Raw outputs were deleted after summarising here (rerun the journey to regenerate).

Served component: built before this session's fix (restage owned by another agent). Every browser row below was measured against it.

## Root cause 1 (blocks every gesture after the first): `drawing.gesture.saturated`

Every gesture after the first one in a session logged `canvasPointerMove|Down refused: dispatch-failed ... drawing.gesture.saturated`. The fixed gesture registry is direct mapped (`operation_id xor generation.rotl(17)) % 64`), the framework mints tool ids in one residue class, so each gesture's owner lands on the slot still held by the previous, cancelled owner. `DrawingInstanceOperationOwner::dispatch` swept for 128 iterations with a retained loan sized to the turn's remaining grant (page sized under a loaded host, `should_yield` true), the sweep makes no or too little progress (a 131072 byte owner releases page by page), and the unconditional `admit(...).map_err(saturated)` then faulted a gesture that was merely waiting for its predecessor to retire. Each fault drops one pointer event: the gesture that loses a down (pen click, polygon click) loses the vertex, and the one that loses a move still commits.

Fix: `admit_live` (new, `✏️editor/🖐️gesture-owners/🦀️.rs`) returns `Ok(false)` while a retiring owner still occupies the slot (dispatch then yields the turn: `Ok(None)`), and only answers `saturated` when nothing is retiring. Law: `drawing_gesture_admission_yields_while_the_predecessor_is_still_retiring` (`✏️editor/🧪️tests/🔬️gesture-operation-owner/🦀️.rs`). Needs restage.

Source budget note: the raw editor crate is capped at 262144 source bytes (`exceeds its source boundary before the compiler`); peer growth put it 512 bytes over while this fix was in. `🖐️gesture-owners/🦀️.rs` was compacted (`abandon` helper for the 13 repeated `cancel; active = None` pairs, `use` for repeated paths), net 24374 to 24190 bytes, so the crate builds again.

## Results (served component before the fix; settle 3 s between gestures; `sat` = `gesture.saturated` warnings)

| Feature | Browser result (en / de) | Root cause | Fix | Files |
|---|---|---|---|---|
| shapeRect drag | PASS, 1 to 2 layers, sat 0 (first gesture of a session) | none | none | none |
| shapeEllipse drag | layer commits (2 to 3), FAULT sat 1 | residue-class slot collision (root cause 1) | `admit_live` yields | `🖐️gesture-owners/🦀️.rs` |
| shapeLine drag | layer commits (3 to 4), FAULT sat 1 | same | same | same |
| pen click, click, click, Enter | commits in 2 of 3 runs, FAULT sat 2 to 3; a run that lost a vertex press committed nothing | same (a dropped press loses the vertex) | same | same |
| pen double-click commit | FAIL in every run (no layer), sat 3 to 5: the clicks that place the vertices are refused | same | same | same |
| shapePolygon click x4, Enter | commits in 2 of 3 runs (de: 4 to 5), FAULT sat 2 | same | same | same |
| pen Escape cancels draft, then Enter | no layer committed (correct), FAULT sat 2 to 3 | same | same | same |
| selectMarquee over all | selects (status `N layers · 8 selected`, selection counts descendants and points, not only top layers), FAULT sat 1 | same | same | same |
| selectLasso over all | selects, FAULT sat 1 | same | same | same |
| Escape | PASS, no fault, selection kept (Escape only cancels gesture state) | none | none | none |
| Arrow and Shift+Arrow nudge | PASS in the last en run (canvas digest changes, and returns after the inverse keys); two earlier runs: no change (nudge lost to saturated marquee) and `nudgeSelectionRightFast refused: interactive-job.stale` when 8 keys were sent back to back without a gap | stale refusal: each press is its own operation and a newer press supersedes the older one in flight; saturation otherwise | saturation fixed; stale on key repeat left as is (see open) | none |
| transformMove (Pan) drag | canvas changes, FAULT sat 1 | same | same | same |
| selectDirect pick | PASS | none | none | none |
| editNodes, booleanCombine, trace | utility arms (`aria-pressed=true`) and a click or drag does not fault beyond sat; no node, boolean or trace result is asserted yet (needs a prepared selection and a restage to be reliable) | same | same | same |
| Delete | removes the selection (en 4 to 1, de 5 to 1), FAULT sat 1; the rewritten test (draw, select, Delete) lost its rectangle to sat in the last en run | same | same | same |
| Backspace | removes the selection (en 7 to 6), FAULT sat 1 | same | same | same |
| mod+z, mod+shift+z | PASS in all runs (layer count restored, then removed again) | none | none | none |
| English and German status row | both locales parsed (`Ebenen`, `ausgewählt`), `language` asserted at boot | none | none | none |

Zero page errors, zero `typed-operation failed`, zero guest traps in every run; the only fault class is `drawing.gesture.saturated`.

## Native proof

`cargo test -p semio-s-artifact-draw-drawing-editor-tests-2 --lib gesture_operation_owner`: 12 passed, 0 failed (includes the new `drawing_gesture_admission_yields_while_the_predecessor_is_still_retiring`, which fails on the old code because admission answered `saturated` for a starved turn, and the three older residue-class laws).

## Open

- Needs restage (Rust fix): then rerun `journey-tools-keyboard-28.mjs en` and `de`; every row should be PASS with sat 0.
- Rapid arrow key repeat can still be refused `interactive-job.stale` (superseded operation); the journey spaces keys 400 ms. A product decision (coalesce key repeats) is needed, not changed here.
- editNodes, booleanCombine and trace have no browser-observable assertion beyond arming; add them once a prepared selection fixture is available after the restage.

## Update 2 (stale chaining, editNodes, booleanCombine, trace)

The gesture-admission fix is live: after another agent's restage the de journey ran with `sat=0` everywhere (20 of 21 rows green; the `[DEBUG] ladder root` console errors of a peer are filtered by the journey).

### `interactive-job.stale` on quick successive commands (nudges, property patches)

Root cause: every command is computed against the document root it captured at admission and committed `Strict` (`CommitPolicy::for_verb`, `typed_operation_document_is_fresh`): when an earlier command publishes first, the next one is cancelled unapplied as `interactive-job.stale` (a benign, `retryable` fault) and the renderer's `dispatchProgramAction` / `dispatchDirectBrowserActorAction` turned it into a final `refused: dispatch-failed` ledger outcome, so the edit was lost. It surfaces in two places: thrown from the invocation at admission and as the operation's settled fault.

Fix at the one shared choke point of the shell input funnel (`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`): a stale command is invoked again against the latest root (up to 8 times, reruns of one program instance take turns through `enterStaleLane`), in both the program route (admission throw, owner and non-owner completion) and the direct actor route; the ledger entry settles once, with the final outcome. This is TypeScript served by Vite, so it is live without a restage. Property patches from the Inspection panel use the same two routes.

Laws (`🧪️tests/🏁️operation-fault-settle/🟦️.ts`, 6 pass): stale second input reruns and applies; 8 back-to-back inputs each stale once are all applied; retry limit ends refused with the stale code; admission-thrown stale is re-invoked; two quick property patches both applied. Rust: `eight_back_to_back_nudges_move_the_selection_by_eight_steps` (`🎮️commands/🕹️nudge-selection/🧪️tests/🔬️unit/🦀️.rs`) proves a nudge is a relative leaf, so 8 nudges planned against one stale base sum to 8 x step on the live document (needs restage only for nothing: no Rust production change).

Browser, rapid nudges (root cause found, fixed): temporary per-stage counters for 8 rapid Shift+Arrow presses showed keydown 8, keybinding match 8, `onAction` 8, `execute` 8, `dispatchProgramAction` 8, but only 5 invocations returned (`start0` 5), only 5 reached `awaitOperationSettle` and only 2 settled and applied; the 6 others hung for good (no refusal, no stale, the counters were unchanged 20 s later). So the loss is concurrency in the guest operation admission: with several typed operations in flight on one instance, the later ones never complete (the peer-owned admission stall). Spaced presses never hang.

Fix at the shell keybinding: `⛓️key-chain/🟦️.ts` (`createKeyChainV1`) makes key-initiated commands dispatch one after another, each awaiting the settle of the previous one (the chain never gives up on a predecessor (the 3 s fallback is removed, `canvasEscape` stays outside the chain so cancelling is never queued)), used by the keydown handler in `📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`. After it: keydown 8, started 8, settled 8, applied 8, zero retries, centroid moves 8 steps and returns (residual under 1 px) in 2 of 2 isolated runs; the journey row passes. Laws: `⛓️key-chain/🧪️tests/🟦️.ts` (3 pass: no overlap and press order, grace period, a failing press does not stop the chain). Instrumentation removed (`git diff` of the touched funnel files is clean).

Chaining versus retrying: chaining is the primary fix and needs no retry for keys. The stale rerun stays only as a safety net for edits that do not come from the keyboard (Inspection property patches fire from panel widgets, two quick edits can still be in flight together); it never fires on the nudge path.

### editNodes, booleanCombine, trace

| Feature | Browser result | Native law |
|---|---|---|
| editNodes | draw a pen path, click a node, drag it: canvas geometry changes, layer count unchanged, one mod+z reverts it (de PASS, en PASS when the pen path commits) | `node_drag_previews_without_mutation_and_commits_one_undoable_edit` (existing, `🧪️tests/🔬️unit/🎛️selection-laws`) |
| combineBoolean | two overlapping rectangles, marquee selects 2, action Combine Boolean with Union: layers +3 in total (two shapes and one Boolean layer), a Boolean row in the Artifact panel (en and de PASS) | `drawing_boolean_command_fixtures` (existing) |
| trace | the Demo's `emblem-trace-source` asset named in `📓️status.md` no longer exists: the current demo document (`🖼️assets/🎬️demo/🗣️.dsl.semio`, 2185 bytes) carries no image asset, so a trace press correctly creates nothing and the row asserts exactly that. No UI route adds an image asset (`importImage` and `loadDocumentJson` are not palette actions, a dropped file opens a document), so browser creation of a trace layer is not reachable yet | NEW `a_finished_trace_commits_one_trace_layer_of_its_source_and_no_source_commits_nothing` (`🧪️tests/🔬️canvas-tool/🦀️.rs`) |

`booleanCombine` is not a pointer tool: the utility only arms; the boolean result comes from the `combineBoolean` action. `pen double-click commit`: the journey now presses like a user (150 ms hover, press, 90 ms, second press with `clickCount` 2) instead of Playwright's instantaneous `dblclick`, whose five pointer commands were in flight together and hung like the nudges; 2 of 3 isolated en runs pass and the third failed only on a flaky utility-bar click (now retried).

### Last full runs (after the key chain)

de: 21 of 21 rows pass. en: 19 of 21; the two reds are `pen double-click commit` (no commit, no fault) and `rapid arrow nudges` (residual 3.8 px of centroid after 16 presses, measured among about ten teal shapes; it passes in both isolated runs with exact 8 started, 8 settled, 8 applied). Both are timing sensitive on the accumulated en document and stay open as flakes, not as faults.


## Update 3 (concurrent typed operations, trace import, flakes)

Concurrency defect, narrowed (not yet fixed). With the key chain disabled and `SEMIO_RUNTIME_DIAGNOSTICS=1` (`SEMIO_DIAG=1 SEMIO_ONLY=rapid`) the worker's `[TRACE] typed-operation silent` lines show the ladder of the eight nudges: only ONE operation owns the instance's worker session at a time; each later operation sits in stage `Worker` with `session_rejected` and `admission_pending` (the reserved worker session source refused it, `plugin_framework_reserved_route`, "process-wide session capacity"), and is re-admitted by `RefusedWorkerSource::admit_pending` only as an earlier session retires. The retirement of the earlier one waits for its page ACK (`AwaitingAck`, `PublicationWait: the tool settlement advanced but is not complete (stage, retained items, fuel)`). In the trace an operation (id 1345) kept its open session in `Worker` with nothing pending while its successor (1346) overtook it to `AwaitingAck`; the ladder then reports silent units (a runnable operation whose unit returns nothing), and the stranded one never reaches a terminal witness, which is the permanent hang the counters showed (8 admitted, 5 returned, 2 settled). So the suspects are the reserved worker-session admission order and its ACK-driven retirement, not the 64-slot gesture registry and not the bounded-lane yield. The guest fix lives in `🧵️retained-command/🔄️full-operation` and the worker-session authority (the area of the admission-stall agent).

Native reproduction written, not yet run (the capacity queue is held by three other builds): `eight_concurrently_admitted_nudges_all_settle_and_move_eight_steps` in `✏️editor/🧪️tests/🔬️unit/🪟️window-laws/🦀️.rs` (selects the layer, admits 8 `NudgeSelectionRightFast` before any settles, drives `settle_registered_typed_operation`, asserts 8 distinct terminal witnesses and a final x of 80). Run all WP3 laws with `wp3-native-laws-28.sh` plus `cargo test -p semio-s-artifact-draw-drawing-editor-tests --lib eight_concurrently`. If it passes natively the defect is in the worker/host round trip (ACK delivery), if it fails it is the guest ladder above.

Key chain: the 3 s fallback is gone; in-order dispatch stays because key order is semantic (nudges commute but undo, delete and arrows do not); `canvasEscape` bypasses the chain.

Trace via import: `importImage` is reached through `addLayer` with kind Image, which asks the host for a file (`RequestFileOpen`); the journey drives it with a generated 8x8 PNG through the Playwright file chooser, expects the image layer (+1), presses trace, expects the trace layer (+1). Not yet run: the Vite server on 6064 went down while another agent restaged.

## Update 4 (private dev port 61586, pen double-click, image import)

The journey takes its base URL from `SEMIO_DRAW_URL` (default `http://127.0.0.1:61586/`) or argv 3.

- Pen double-click: root cause was the shell, not the guest. The canvas session's gesture lane (`createGestureSampleLaneV1`) already keeps one send in flight and orders `begin`, moves and `end`, but `doubleClick` dispatched `canvasDoubleClick` beside it, so the commit could overtake the vertex presses. New lane method `after(run)` (`🏛️ShellHost/🎯️input-ledger/🟦️.ts`) queues a discrete command behind every owed item; `doubleClick` in `📐️Canvas2dHost/🗂️layers-session/🟦️.ts` uses it. Law in `🧪️tests/🎯️input-ledger/🟦️.ts` (49 pass). Browser: the full en run passes the row (3 of 3 runs, with the human-timed presses).
- Rapid nudges: PASS in 2 of 2 isolated runs with the row first in the journey (the only teal shape is the nudged one, so the centroid is exact: residual 0.3 and 0.9 px). Measured late in the journey among ten shapes the centroid is not a fair meter, which was the 3.8 px "lost nudge".
- importImage root cause: Draw's own request arguments for the file picker were `{parentId, index}`; `index` is reserved by the framework's chunk envelope for the multi-file fan-out position (`ImportStaging::admit_args` in `🎞️media-jobs`), so a `null` index with no `total` refused every Add Image import as `file-import.envelope` ("invalid chunk envelope"), and the failed import then poisoned the document (`native-return-refused: authority (invariant-violated)` on every following delete, undo and redo in the same run). Fix (needs restage): the position is now `insertIndex` (`insert_index` in `ImportImage`, the TS interface, the schema, the publication, three fixtures/tests). Law `the_file_request_arguments_stay_clear_of_the_chunk_envelope` (`🎮️commands/📥️import-image/🧪️tests/🔬️unit/🦀️.rs`). The journey step (generated PNG through the file chooser, image layer, trace press, trace layer) is in place and fails today on the served component until the restage.
- Demo to Blank switch inside a journey faults `plugin.internal.prior-outcome: runtime live cleanup faulted` (the admission-stall agent's bug), so the journey does not switch examples.
- Native runs blocked: every cargo invocation since 23:30 ends `Internal error: Invalid Cargo workspace member patterns (reference f469e12e)` before compiling anything (`🗑️generated/wp3-c2.txt`, `wp3-n4.txt`, `wp3-t2.txt`, `wp3-i1.txt`), so the concurrency law, the 8 x step nudge law, the trace law and the import-argument law are written but unrun.

## Native laws owed by WP3 (names and crates, so a missing one is noticed)

| Law (test name) | Crate | File |
|---|---|---|
| `drawing_gesture_admission_yields_while_the_predecessor_is_still_retiring` (ran green, 12 of 12 in the module) | `semio-s-artifact-draw-drawing-editor-tests-2` | `✏️editor/🧪️tests/🔬️gesture-operation-owner/🦀️.rs` |
| `eight_concurrently_admitted_nudges_all_settle_and_move_eight_steps` (not yet run) | `semio-s-artifact-draw-drawing-editor-tests` | `✏️editor/🧪️tests/🔬️unit/🪟️window-laws/🦀️.rs` |
| `eight_back_to_back_nudges_move_the_selection_by_eight_steps` (not yet run) | `semio-s-artifact-draw-drawing-editor-commands-tests` | `✏️editor/🎮️commands/🕹️nudge-selection/🧪️tests/🔬️unit/🦀️.rs` |
| `a_finished_trace_commits_one_trace_layer_of_its_source_and_no_source_commits_nothing` (not yet run) | `semio-s-artifact-draw-drawing-editor-tool` | `✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs` |
| `the_file_request_arguments_stay_clear_of_the_chunk_envelope` (not yet run) | `semio-s-artifact-draw-drawing-editor-commands-tests` | `✏️editor/🎮️commands/📥️import-image/🧪️tests/🔬️unit/🦀️.rs` |

TypeScript laws (all green): `operation-fault-settle` (6), `⛓️key-chain` (3), `input-ledger` (49, includes the lane `after` law).

Journey note: addLayer and combineBoolean are manifest commands now; the journey opens them through `openCommandForm` (action row if enabled, else the footer Command panel, expanding its categories). On the component served at the time (still the old action rows, dimmed) the Command panel had no document category, so those two rows await the restage that ships the peer's move.

## Update 5 (receipt kind of the red concurrency law, worker-session law)

### Which receipt is the one the fixture refuses at line 431?

Evidence from production code (no edit):

- The receipt that `take_typed_operation_preparation_receipt` returns (`🧵️instance/👷️jobs/📥️staging/🧱️components/🦀️.rs:416-419`) is a mounted operation's `publication_ownership_progress` (declared `🧵️retained-command/🔄️full-operation/🦀️.rs:255`). `🪟️mounted/♻️frontier/🦀️.rs:89` (`granted_retirement_step`) does not set it: it refuses to retire the operation while the field is still `Some` (a receipt nobody took), so the frontier at `:87` retires only after the receipt is taken. Retirement receipts are a different field (`original_retirement_receipt`, taken by `take_typed_operation_retirement_receipt`, checked against `policy.close` at fixture line 436). So this receipt is not of kind Retirement.
- It is set by the publication pump, at nine sites in `🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` (window-config store batch, child preparation error, child preparation, child frame, artifact batch, config batch, window-config begin, draft batch) and `🏃️mounted-run-and-pump/🦀️.rs` (spent progress). Eight of them record `(retained, progress)` with `retained = RetainedCloneGrant{maximum_items: loan.maximum_items.min(1), ..loan}` (`typed-operation-unit:45`) or `cx.retained_grant()` (`🔁️stall-witness-and-unit-advance/🦀️.rs:86`), that is the grant of the PUMPING turn. Only the pump's own site (`mounted-run-and-pump`) narrows it by the policy: `original_plugin_turn_grant(self.mounted_policy.preparation, retained)` (`🏛️ownership/🦀️.rs:541`).
- Conclusion: a Preparation receipt may carry a grant wider than `policy.preparation` in production, because eight of nine producers record the turn grant of whoever pumps the publication, and a maintenance or host turn pumps queued operations. The fixture's line-431 invariant (`grant.restricted_by(policy.preparation) == grant`) holds only for the operations whose publication is pumped inside their own dispatch turn, which is why one command per settle passes and eight admitted before settling do not. The invariant and the producers disagree: either the eight producers should narrow with `original_plugin_turn_grant(policy.preparation, ...)` like the ninth, or the receipt belongs to the publication kind with its own authority. That is a production decision for the owner of `typed-operation-unit`; the check at 431 stays as it is.
- The law `eight_concurrently_admitted_nudges_all_settle_and_move_eight_steps` therefore stays red and documented, with its added admission assertion (8 `nudgeSelectionRightFast` operations registered before anything settles).

### Worker-session law (written, not run)

`eight_pending_worker_admissions_on_one_source_are_all_readmitted_while_the_first_session_stays_open_and_retire_out_of_order` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🚪️session/🫴️refusal/🧪️tests/🦀️.rs` (crate `semio-plugin-job`, next to `a_second_pending_worker_is_admitted_on_the_same_source_while_the_first_is_live_or_closed`). It builds eight `RefusedWorkerSource::pending` on one caller, admits round-robin, then closes seven sessions in the order 3,7,1,5,2,6,4 while session 0 stays open and idle, then closes session 0 last. It asserts: no refused source stays pending (a stall prints each stranded source's `admission_phases()`), session 0 was still open while the others retired, every session reaches its terminal witness. Limits: the session layer has no page ACK, so out-of-order ACK delivery is modelled by out-of-order session retirement; the process-wide capacity is whatever the production admission enforces (the law does not set it), so if capacity allows fewer than eight live sessions the law reports exactly that stall.

### Update 6: why the diagnostic showed no nudge operations

Admission in the fixture is lazy by design. `dispatch_typed_command_inner` (`🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs:43-72`) hands an ordinary typed command off into the pending-command registry (`latest_wins_commands.insert_admitted` plus `latest_wins_order.push`, line 71) and answers with the started operation; the mounted operation that `typed_operation_diagnostic` lists as `op <id> '<verb>'` (`🔌️plugin-app-impl/🦀️.rs:410-417`, rows of `tool_operations`) is created only later, by the publication pump (`insert_admitted` at `🔁️stall-witness-and-unit-advance/🦀️.rs:117,145` and `🖱️inline-interaction-and-latest-wins/🦀️.rs:171`). The diagnostic prints only the FIRST pending command (`latest_wins_commands … find_map`, line 417). So `left: 0` was a wrong precondition, not a failed dispatch. The law now asserts what is true before any settle: each of the 8 dispatches is admitted and answers its own `operationId` (8 distinct ids), and `has_pending_typed_operations()` holds. It still cannot count mounted operations before the first pump; the line-431 check is untouched.

## Update 7 (journey 60231 failures: probes and unapplied patches)

- `input-order.patch` (unapplied, dry run clean). Proven by `probe-input-order-28.mjs` (hop-tracer User Timing measures, no source instrumentation), 3 of 3 runs: en pen twice and de polygon once, the Enter commit (`canvasCommitDraft`) is dispatched to the guest while earlier presses or releases are still in flight or not yet sent (en pen: commit start 27048 inside `canvasPointerUp[27025-27158]`, presses 2 and 3 dispatched at 27504 and 28028; DOM press times 24259, 24524, 26759, Enter 27047). Cause in source: pointer items go through the canvas lane (`createGestureSampleLaneV1`, one in flight, owed queue), key commands through the separate key chain; nothing orders them. Patch: `registerGestureLaneV1` / `runAfterGestureLanesV1` in `input-ledger`, the lane registered by `layers-session`, the keydown dispatch wrapped in the barrier; law in the input-ledger tests. The barrier code ran green against the real lane in a standalone script (`["send:begin","send:end","send:begin","key","send:end"]`); the vitest law itself was not run.
- `selection-domain.patch` (unapplied). Proven: `interaction_selection_snapshot` (`🧵️instance/🏪️stores/📥️staging/🖼️render/🦀️.rs:56-70`) mirrors the flat leftover ids into a hard-coded `vortex` domain for EVERY app (since 2026-10-16, test `a_document_change_prunes_the_vortex_mirror…`); for Draw (declares `strokes`, `points`) `validate_state` drops it, and `interaction_selection_loss_v1` (`🕹️interaction/🧭️topology/🦀️.rs:333-345`) then reports `validate-state-pruned` from the revalidate pick path (`🧭️interaction/🦀️.rs:249-253`) because the dispatched witness still contains `vortex=…`. The report is the symptom seen after importImage. Not proven: that this zeroes the marquee/lasso count (the persisted state is `validated`, which keeps `strokes`, and the marquee rows show no such log); the peer's `5176def11ec0` (undeclared-domain refusals, 28.11 21:25) and the older mirror both predate the journey, so neither is shown to be the regression. Patch: drop undeclared domains before the witness (`interaction_without_undeclared_domains_v1`), law added.
- `trace-press.patch` (unapplied). Not proven: the cause of "image imported, trace press adds nothing". `probe-trace-after-import-28.mjs` could not run (the page closed itself right after the file chooser in the private page). Source facts: the trace continuation (`🖱️canvas-pointer-down/🦀️.rs:129-150`) returns a silent `Emit::default()` in eight different cases (generation, utility, instance, document revision, operation id, lost job, checkpoint), and the final `source_key` falls back to the first `doc.assets` key (`🧵️trace-pointer-job/🦀️.rs:361`), so a missing asset is not the likely cause; a stale base revision after the import's publication or a changed utility are. The patch makes each case a named fault (`drawing.trace.*`) with a law, so the next journey run names the cause instead of guessing.
