# Browser Command Stall, Residual Cause and Fix, 2026-12-06 (run b)

Follows `browser-command-stall-2026-12-06.md` (root cause #1: hover query floods filling the snapshot read issuer). This note covers what still stalled after that fix: `patchNode`, `patchMaterial`, `patchRegion`, `noteShellCommand`, `setResultAnimation` holding `fem#1`'s lane for 5000 ms with `continuation 4105/16 (guest status more-work, ingress command-pending, 0 acknowledgements pending)`.

## What the stall is, measured

Reproduction (served wasm, 2D `:6086`): `node matrix-v3/run-stall.mjs 2d --only selection,edit` stalls the first inspector edit of the `edit` area (`node-x`), deterministic. A smaller probe stalls the same way: boot, Direct Select, 6 picks (A, B, A, B, A, B), then edit node X (`🗑️generated/stall-1206b/probe-edit.mjs`, `CLICKS=6`).

With guest diagnostics armed (`localStorage SEMIO_RUNTIME_DIAGNOSTICS=1`, workers print `[TRACE]` lines through the actor console) the guest tells exactly where the command waits:

1. `[TRACE] reactor more-work ... sources=["command_ingress"]` on every turn of the stall and nothing else: no executor, no job, no cleanup, no typed-operation runnable, no UI retirement. The command is the only reason for `more-work`.
2. The command is NOT stuck in ingress, decode, metadata or surface refresh: its typed operation was admitted and mounted. The guest prints, at every power of two from 64 units:

   `typed-operation patchNode advanced N units with no change: operation=2304 stage=Publishing flags=0b01001100 lane=None checkpoint=None returned_reads=1 (then 0) ...`

   `typed-operation silent units=N ... op 2304 'patchNode' Publishing ... term=true ... wait=Some(PublicationWait { cause: "the tool settlement ran no funded step", phase: "unquoted by its phase", resource: "an admission or close quote the framework left unfunded this turn", have: [0,0,0] })`

   The gate `gate=none` (no job-worker gate), `lw=0` (no latest-wins command), all close blockers false. Publication frontier unchanged for 4096 units, then `fault_stalled_typed_operation_publication` refuses the command with `interactive-job.publication-stalled` (`input #37 patchNode refused: dispatch-failed ... interactive-job.publication-stalled`); the host banner shows `continuation ~4100` because the guest answers one unit per host turn.
3. The stall is history and timing dependent: it needs a click history (6 direct-select picks suffice, hover-only history leaves only the returned-read part) and it vanishes when the host-side guest trace recorder is made cheaper (the `operationClockUs` recording patch), so it depends on turn pacing, not on a fixed unit count. The native fixtures never reproduce it (see Tests).

## Root cause

`settle_tool_operation` (`🔌️plugin/🧵️instance/🖼️render/📥️staging/🛠️tool-machine/🦀️.rs`) is the single point where an operation's completion becomes its tools' publication. For an ordinary command (patchNode is a plain `ChangeNode` emit) the only stage that can spend nothing is `Capture`, and the only branch of `Capture` that spends nothing is `follow_before_writer`, taken when `refold_owed && original_tool_follow.reads_gestures`: the preview tool follow (a resumable walk over the press, gesture and typing ledgers that publishes the overlay preview) holds a retained read of the window's gesture ledger slot, and the authoritative writer must wait until the follow returns it.

The writer drives the follow one step per unit (`follow_before_writer`, added by ticket 26/11/22 for the press, gesture and typing writers). That is correct while the follow progresses. The residual stall is the case where the driven follow step spends nothing: the unit then reports `the tool settlement ran no funded step`, the publication frontier does not move, nothing else in the guest is runnable (maintenance is the only other driver of the follow and it answers `AwaitingInput`/no work in this state), so the writer re-polls the same no-op follow step every turn until the 4096-unit ceiling faults the command. A preview, which only decorates the document, therefore blocks the authoritative write for as long as it cannot move, and how long the click history makes it unable to move is not bounded.

NOT established: which exact line inside the follow's `advance` returns without spending (candidates: the gesture ledger walk's `read.advance` pending original-effect reply, a demand the turn's fixed grant cannot fund, a read lent to another gesture of the same window). The silent-unit trace did not record a gate for it (`gate=none`) because only the job worker notes gates. The new fix does not depend on that line, and it adds the missing gate names (below), so one more browser run names the line if it ever recurs.

## Fix (domain-neutral, framework only)

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🛠️tool-machine/🦀️.rs`:

1. `follow_before_writer` compares the work and retained spend across the follow step. `follow_wait_exhausted(progressed)` counts consecutive silent steps (`FOLLOW_WRITER_PATIENCE_UNITS` = 64, reset by any spend); the exhausting step calls `follow_tool_machines(true)`, which bumps `refold_request` and keeps `refold_owed`. The follow is then no longer `current`, so its next `advance` takes the existing, funded `close_step` path (cancellation path used for every stale follow), returns the retained read, and the writer is admitted on the next unit. Maintenance re-births a fresh follow afterwards from the unchanged `refold_owed`. A preview never blocks the authoritative writer for more than 64 silent units, whatever history the follow has to fold.
2. `settle_tool_operation` names its gate when the unit spent nothing (`tool-settlement:capture-unspent`, `scrub-unspent`, `typing-unspent`, `unspent`) through `note_silent_gate`, and the abandonment notes `tool-follow:preview-abandoned-for-writer`; both show up as `gate=...` in the `typed-operation silent units` trace instead of `gate=none`.

No FEM code was touched; every writer that waits on the follow (press, typing, scrub dispatch, typing commit, gesture settlement) shares `follow_before_writer`, so all gain the bound.

## Tests

- Unit law `follow_wait_tests::a_silent_follow_is_abandoned_after_its_patience_and_any_progress_restarts_the_count` (crate `semio-plugin-instance-render`, `cargo test --lib follow_wait`): passes.
- Source law `a_writer_abandons_a_follow_that_spends_nothing_for_its_patience` in `🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧾️source-rejection-anchors-and-host-lane/🦀️.rs` (crate `semio-plugin`, `--features artifact-app-testing`), next to the three existing follow-writer laws, which still hold.
- FEM 2D `pointer_stall::a_click_history_never_starves_the_next_edit` (`✏️editor/🧪️tests/🖱️pointer-stall/🦀️.rs`, test exe `editor_app_2`): 6 direct-select clicks (move, down, up) then `PatchNode`, bound 1500 host turns. It passes before and after (185 turns), together with `a_hover_flood_never_starves_the_next_command_of_its_snapshot_reads` (172 turns). It does NOT reproduce the browser stall: the native fixture runs the maintenance ladder every turn and has no turn pacing, exactly as noted in the first report. It stays as a guard for the click-history path; the discriminating evidence is the browser run below.

## How to confirm after the next wasm build

`node matrix-v3/run-stall.mjs 2d --only selection,edit --out <dir>` (writes `stalls-full.txt` with every full `command stalled` line; `STALL_DIAG=1` additionally dumps the guest `[TRACE]` context of each stall to `diag.txt`). Before: `edit.node-x` stalls and fails. After: no `command stalled` line, `edit.node-x` passes in about 15 s like its neighbours. If a stall still appears, `diag.txt` now carries `gate=tool-settlement:...` or `gate=tool-follow:...` naming the branch.

## Inputs

`matrix-v3/run-stall.mjs` (copy of `run.mjs` with full stall capture and the `STALL_DIAG` trace collector), `stall-1206b-build.sh`, `stall-1206b-test.sh`, `stall-1206b-fw.sh` (native cargo wrappers, short target dir `C:\t\stb`), `🗑️generated/stall-1206b/probe-edit.mjs`, `wasm-list.mjs`. Generated logs, traces and the 245 MB downloaded wasm were deleted.

## Second round (wasm 11:45: material-e and material-rho still stall)

Gate named by `STALL_DIAG=1` (`typed-operation silent`, the first stall of the diag run is again the first edit, patchNode): `gate=tool-settlement:scrub-unspent`, the stage is `Scrub` (inspector number fields commit as a scrub press), grant at that unit `maximum_items: 18` of the mounted 64 per turn. The guest trace of a stalled run (`FEM_GUEST_TRACE`, 2M calls) shows the stalled turns are NOT silent: a strict 5 turn cycle spending 15, 15, 15, 28, 16 retained items and about 62 fuel per turn (idle is 6 items), nothing else runnable. The writer-driven follow therefore spends every turn: it walks the press and gesture ledger rows one funded step per host turn, and the round 1 escalation (zero spend only) never fires. A hover or click history leaves hundreds of rows (a gesture keeps one leaf per tick), so the fold needs more than the 4096 units the publication stall ceiling allows; the later edits of the matrix (material-e is the 12th) are where it crosses.

Fix: the patience counts every writer-driven follow step, paid or not (`FOLLOW_WRITER_PATIENCE_UNITS` 128); `follow_wait_exhausted(&mut tool_machines.follow_writer_waits)` has no progress argument any more, and a follow that finishes or closes (`original_tool_follow.take()` in `tool_overlay_retirement_step`) restarts the count. A writer therefore waits at most 128 units for the preview, then the follow is invalidated, closes and returns its read.

Not proven in the browser: whether the 12th-edit stall is exactly this fold length or the admission quote (about 19 items) not fitting the turn's leftover grant. Both end at the same writer, and the 128 unit bound plus the gate names (`scrub-unspent`, `preview-abandoned-for-writer`) decide it on the next `STALL_DIAG` run.

Tests: unit law `a_follow_is_abandoned_after_its_patience_whether_it_spends_or_not` (render crate) and source law `a_writer_abandons_a_follow_that_outlasts_its_patience` (tests-01 lib, with the three neighbours): 5 passed.

## Third round (wasm r8: 5 stalls, follow patience never fired)

Evidence from r8 `silent.txt`: 10 890 `gate=none`, 12 `tool-settlement:scrub-unspent`, no `preview-abandoned-for-writer`. The follow is not on the stalled path, so the patience mechanism of rounds 1b/2 is removed (function, constant, `follow_writer_waits` field, its unit and source laws): it bounded nothing that stalls. The zero-spend admission of the Scrub stage (`OriginalPressSettlement::admit`, settled quote about 19 items against `maximum_items: 18` left) stays the best-supported gate.

Changes:
1. Instrumentation: `note_admission_decline` names `tool-settlement:{press,scrub,typing}-admission-declined` and, with diagnostics armed, prints `quote(items,copy,capacity,release,depth,fuel)` beside the grant and fuel the turn had left. The reactor turn prints `[TRACE] typed-operation continuation units=N items_at_entry=.. items_left=..` once per turn with typed units, so the next `STALL_DIAG` run shows how many units a turn runs and where the 64-item grant goes. Collect both: they do not match the `typed-operation (silent|... advanced)` filter of `run-stall.mjs`, extend it with `|continuation|admission-declined`.
2. Reserve: the repeat pumps of the live cleanup that the round 1 lever grants a waiting command (`command_waits`) stop when the remaining retained items fall below `COMMAND_ADMISSION_RESERVE_ITEMS` (32, above the measured quote). Pump 0 and the pressure repeats are unchanged. Caveat: at the entry of the turn `cx.retained_grant()` is the host-issued lifetime stock (about 2e9 items in the guest trace), so this check only acts if the retirement phase runs on the 64-item mounted loan; if the instrumented run shows `items_at_entry` huge, the competitor is inside the typed-operation loan and the reserve has to move there.

NOT established: where the 46 items go. The continuation trace above is meant to prove it.

Tests: `admission_reserve_tests` (runtime-instances: competitor spending reserve-quote items per pump never starves a quote of 24 over 5 turns; without the reserve a competitor of grant-quote+1 starves every turn), `command_admission_reserve_anchor` (reactor-turn), `a_declined_settlement_admission_names_its_gate_quote_and_grant` (tests-01): all pass. These model the policy; a native test of the real per-turn competitor needs the instrumented browser numbers.

## Fourth round (wasm r9: no admission starvation)

r9 data (`stall-r9/silent.txt`): the only `Publishing` silent lines belong to the stalled op (patchNode 8064): `gate=tool-settlement:scrub-unspent`, `wait="the tool settlement ran no funded step"`, `worker=[stage=retained-command-publish poll=Terminal]`, `completion_strong=Some(1) own=true foreign_aliases=0`. The `completion_strong=Some(2) ... foreign_aliases=1` lines the coordinator read are the `Worker`-stage lines of other operations (setActiveExample, canvasPointerMove): a running worker job holds one clone of its completion cell by design (`completion_holders`, `🧵️retained-command/🔄️full-operation`); the strong count matters only to retirement (`granted_retirement_blocker`), never to publication. There are no `admission-declined` lines and `items_at_entry` is ~2.1e9, so the reserve is reverted (cleanup-turns constant and helper, repeat-loop check, both test modules).

What the stalled unit really is: stage `Scrub` with `original_press_settlement` present, so `settle_press` runs `owner.advance`, which returned `None` while spending nothing (and `awaits_writer && follow` did not fire). Candidates, all silent before: phase 3 writer admission `OriginalScrubWrite::admit` returns `false` when `ledger.writing` (another original writer holds the press ledger) or the window's slot `has_read` (a reader that is not the follow); or a `unit()` phase (0,1,2,5,6,7) declined because its settled construction quote exceeds the leftover grant while `funding` checked only the step demand.

Not fixable by reading: who holds the read or the writer. Made it impossible to stay silent:
1. `ScrubLedger::writer_blocker(window)` names the holder; phase 3 returns `PressWait` "writer admission" with that text instead of `None`.
2. `settle_press` turns a `None` that spent nothing into `wait=Some("the press settlement phase ran no funded step", <phase name>, ...)` with gate `tool-settlement:press-phase-unfunded`; a blocked writer notes `press-writer-blocked-{follow-present,scrub-dispatch-present,no-follow}`; `OriginalPressSettlement::phase_name()` names the phase.

Tests: `writer_blocker_tests` (tool-machine crate) passes; render crate builds, 6 unit tests pass; the tests-01 source law `a_declined_settlement_admission_names_its_gate_quote_and_grant` (extended with the new gates) could not be built because a peer's in-flight edit of `mounted-run-and-pump` (`semio_framework_trace` unresolved at line 226) breaks `semio-plugin-instance-typed-ops`; its assertions were replayed against the source with the same string checks and hold.

Next run: `silent.txt` will carry the blocker in `wait=` for the Publishing lines (`resource` = holder, `phase`). If it says "a retained read holds the press slot" with `press-writer-blocked-no-follow`, the reader is not the follow and the writer must drive that reader; if "another original writer holds the press ledger", the previous press writer (`original_scrub_dispatch`, gate `...scrub-dispatch-present`) waits for maintenance that `tool_overlay_waits_for_foreground` refuses while this settlement is the foreground: the writer must close that dispatch itself.

## Fourth round: the unfunded press phase (r10, coordinator)

r10 named the stalled gate: every stalled Publishing unit reports `tool-settlement:press-phase-unfunded` with a unit grant of `maximum_items: 19` (6 stalls on `run-stall.mjs 2d --only selection,edit`). `OriginalPressSettlement::advance` funds its unit phases with `funding()` against the step demand only (1 item), then calls `unit` → `built` → `settle_original_construction`, which first reserves the whole settled quote and returns `Ok(false)` silently when it does not fit. The settled quote (`original_construction_settled_quote`) is reserve 6 (1 + 2 + Source placement 2 + capture 1) + settle overhead 5 + receiving-scope headroom 10 (2 + 2·(2+2)) = 21 items, above the 19 the unit is lent on every attempt, so the phase never runs and never names its demand.

## Fifth round (wasm r10: every stalled Publishing unit is `press-phase-unfunded`, grant 19 items)

Measured: `unit_settled_items()` = 21 (`original_construction_settled_quote::<()>`, native law `settled_quote_tests`). The press settlement phases that run through `unit()` (lane drain, leaf order, request build, leaf return, lane order, hand back) were funded with `funding(.., move_demand, 0)` = 1 item, so with 19 items left `settle_original_construction` returned `false` silently. Change: `unit_funding` also requires the settled quote; a short grant returns `PressWait` carrying demand 21 and grant 19 (resource "retained items (settled construction quote)"), reported by `settle_press` as "the press settlement step is not funded".

Not a double count: the scope headroom (10 items) is charged because `settle_receiving_scope` releases the scope after every unit (`publish_mounted_typed_operation_pump`), so each unit re-claims it.

Where 64-19=45 goes: not proven. The 15/15/15 per-turn spend seen in the r8 guest trace fits three units of 15 items each leaving exactly 19, so the fourth unit of every turn is the one that cannot fit; but that alone still advances three phases per turn, so something repeats. Next run: `wait=` on the Publishing lines now carries `phase` and 21/19; add the per-unit item cost trace in the pump to name the three preceding units.

Typing settlement (`OriginalTypingSettlement`, other crate) and the gesture slot have no `funding` wrapper and were not changed; same pattern unchecked.

## Fifth round: r11 (pump handback + named press waits)
- The press-phase freeze is gone: 2D selection + edit went from every edit stalled to 33 PASS / 6 FAIL, and the passing edits read back after about 15 s.
- `edit-timeline.mjs` (matrix-v3) times one edit with guest diagnostics. Node X on a fresh page: readback after 6.6 s, but the trace shows TWO patchNode operations, the scrub Tick (op 512) and the Commit (op 576).
- The Tick's provisional overlay produces the readback. The Commit reaches Publishing / Scrub with the press settlement at writer admission while `original_tool_follow` is present. `follow_before_writer` runs the follow's retirement step, which spends nothing, yet returns `Advanced`. So `tool-settlement:scrub-unspent` repeats with 50 items left until the host refuses the Commit (`interactive-job.publication-stalled`). That holds the lane for more than 5 s and delays the next edit by about 15 s.
- This is a correctness bug, not only latency: the committed transaction is refused, so the edit lives only as an overlay. Handed to the freeze agent: make the follow retire, make `follow_before_writer` report an honest wait, and find the 14 items spent before the unit.

## Sixth round: r12 names the follow wait, a press/follow deadlock
- r12 (named follow wait) on one Node X edit: the Commit spins `tool-settlement:press-follow-unspent` with `have=[2, MAX, MAX]`. `original_tool_follow.is_some()` is true, but `progress()` is None: the follow slot is only reserved (birth in progress), no follow owner exists yet.
- Deadlock. `settle_press` routed the writer admission through `follow_before_writer` whenever `original_tool_follow.is_some()`, which includes a reserved slot. `tool_overlay_retirement_step` with no born owner returns zero progress while `tool_overlay_action_source_pending()`, which is true exactly while `original_press_settlement` exists. So the press waited for the follow and the follow waited for the press. An unborn follow holds no retained read of the press slot, so it never blocked the writer in the first place.
- Fix (the typing path already works this way): `OriginalPressSettlement::awaits_writer(ledger)` holds only while `ledger.retained_read_pending(request.window())`. Press and typing drive `follow_before_writer` only for a born follow (`original_tool_follow.as_ref().is_some()`). The source anchors in `🍎️tests-01` are updated, plus a new anchor, `a_press_writer_waits_on_the_follow_only_behind_its_slot_read`.
