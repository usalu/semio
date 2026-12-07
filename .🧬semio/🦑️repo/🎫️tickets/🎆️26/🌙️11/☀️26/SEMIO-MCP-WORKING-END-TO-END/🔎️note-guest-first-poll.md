# 🔎️ Note guest: why `action_prepare` spins ~8.4e9 fuel without settling

## Result of the probe (this session, `e2e-note-41`, flow `scratchpad/flow-short-41.jsonl`, stdout `note41-probe.jsonl`)

The currently published server (21:54 binary, with the canonical fault decoder) no longer reports the opaque `BUDGET_EXCEEDED ... poll stage=0`. After 171 s `action_prepare framework.createAlternative` answers the guest's own typed stall fault:

`document archive load made no progress for 30634871us (ceiling 30000000us): its history decoder owner never answered (owner: decoder) [grant=... items 1045390, copy 266038832 ... archive_target=Some((1,1)) waits_for_host=false [archive op=1 state=Pending phase=DecodeParent ... demand=Ok(RetirementDemand{0,0,0,depth 1}) funded=Some(true)]]; phase=DecodeParent stage=0 members_done=0 state=Pending`

## Findings (certain)

- Host/guest ABI is not the problem: create, open, instance open, command admission and status polls all work with note build 37; the guest answers its own typed faults.
- It is not a decoder or a starved axis: the quote is funded on every axis (axis is absent from the fault, the generic "owner never answered" cause was chosen) and the grant is ample.
- The load never started: `state=Pending`. The only place that moves `Pending -> Running` is the first line of `advance_document_archive_load` (`🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs`), reached only through the maintenance ladder (`drive_document_archive_original`). In more than 30 s of guest time that unit step never executed once.
- The fault was raised by the host-status backstop (`poll_document_archive_load` -> `observe_poll`, `🧵️instance/🔌️plugin-app-impl/🦀️.rs`), i.e. the status polls themselves arrive, but the ladder does not hand the archive unit a step.
- The execution fuel (36 M/s, 8.36 G in 234 s) is the interpreter running whole guest turns, not an infinite loop in one poll.

## Structural facts that bound progress (static)

- Each host status poll is a command turn (`idle_ingress == false`); `drive_turn_retirement` then runs exactly ONE live-cleanup ladder pass per turn (extra pumps need `idle_ingress` and the 8 ms `QUIET_TURN_SLICE_US`, `⚛️reactor/🔄️turn/⏱️quiet-slice-turn`), and `plugin_step_live_cleanup` rotates over instances. One pass returns at its first unit with non-empty progress.
- So a load needs (unit steps x instances) host round trips; on the interpreter a turn costs seconds (about 70 M to 400 M fuel), while the 30 s `DOCUMENT_ARCHIVE_WAIT_CEILING_US` and the host walls were sized for compiled guests. Which unit starves the archive step (an earlier unit that always reports progress, instance rotation, or pure turn cost) is NOT yet determined; the next probes decide it.

## Instrumentation added (not yet measured)

1. Host (`🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel`): with env `SEMIO_LOAD_TRACE=1` the host prints `[load-trace]` per guest turn (`🔁️exchange-turns`: wall ms, settled/more-work, poll stage, execution fuel) and per status poll (`📂️documents-and-backbone`: elapsed, state, completed/total, fuel). Gives turns per second and fuel per turn.
2. Guest (`🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs`): a bounded ring of the last 64 ladder decisions (`L f=<fuel> y=<yield> i=<items>`, then `<unit>S|D|U<axis>|e|p|w|b|c` per visited unit: starved, deferred, unfunded, empty, progress, awaiting, blocked, complete), appended with the first silent gate (`gate=... fuel= now_us= deadline_us=`), `fuel` and `deadline_exceeded` to the stall fault's diagnostic. Requires a note component rebuild.

## Runs in flight (scratchpad `/private/tmp/claude-501/-Users-ueli-Documents-semio/4d57f306-97c4-4893-9e53-966f952c2c99/scratchpad`)

- `mcp-rebuild2.N.txt`: `repo run @semio-tech/framework-os-mcp-rs:build` (host trace). First attempt died on a peer's `taskArgumentSchema.definitions.GitObservation.const` tool error; restarted.
- `note-rebuild.N.txt`: `repo run semio-hub-note-component:component:prototype` via `🐚️run-until-settled.sh` (guest trail). Both were queued behind a foreign graph-slice read (pid 84599) at the time of writing.

## Next steps once both finish

1. `SEMIO_LOAD_TRACE=1 PROBE_STDERR=$S/note42-err.txt python3 🐍️probe-flow.py $S/flow-short-42.jsonl 3000` (new artifactId): read turn timing and the ladder trail in the fault.
2. Fix on the side the trail names. Likely options: (a) pump the funded archive unit repeatedly inside one turn bounded by the turn deadline instead of the 8 ms quiet slice and instead of requiring `idle_ingress`; (b) scale `DOCUMENT_ARCHIVE_WAIT_CEILING_US` / host walls to turn cost; (c) fix an early unit that never yields its pass. Then rerun prepare, invoke, undo/redo and the full `flow-note-40.jsonl` with a new artifactId.

## Host Trace on the Old Guest (2026-12-05, `e2e-note-43`)

The rebuilt MCP server (`mcp-rebuild5`) carries the host load trace; the note component is still build 37, without the fairness fix.

- Each command turn costs about 310 M fuel and takes about 4 s; the host polls once per turn.
- Every poll reports `Pending 0/1, poll stage=0`, so the archive load never advances.
- The 30 s stall ceiling ends the load after about 7 turns: `document archive load made no progress for 34375006us (ceiling 30000000us): its history decoder owner never answered (owner: decoder)`.
- This matches the starvation reading: turns are spent, but the archive unit never gets a step. The fairness fix is checked once `note-rebuild4` stages a new component.

## Trail Result on `note-rebuild4` (`e2e-note-44`)

- The rebuilt guest carries the fairness fix and the trail. Still `state=Pending phase=DecodeParent funded=Some(true)`, `gate=none`, `fuel=99943898`, `deadline_exceeded=false`, `trail=[]`.
- An empty trail means the ladder never runs a pass during these turns, so this is not ladder starvation. The fault path does plumb the trail (the same string carries gate and fuel).
- Each command turn still costs about 310 M fuel and 4 s, so something before the ladder spends the turn.

## Fairness Fix (kept, independent of the root cause)

A fixed-priority unit (positions 0..=14) that always reports progress could starve the rotating stages, because each pass returns at its first progressing unit and restarts at position 0. Fix: `fixed_unit_won_last_pass` makes the next pass skip fixed positions (`ladder_visits_position`, `FIXED_PRIORITY_POSITIONS = 15`), so a rotating stage such as the archive unit is reached within one extra pass. Test `a_fixed_unit_that_always_progresses_cannot_starve_a_rotating_stage` plus `"fairness"` rows in `🚦️archive-stall-policy/🔣️.json` (maximumPasses 54/54/1). Not verified on a run yet.

## Root-Cause Hypothesis: 2 ms Nested Step Budget

- The live cleanup nests a job step with wall deadline `now + 2 ms` (`RUNTIME_CLOSE_INNER_GRANT_US`), calibrated for compiled guests.
- At 36 M fuel/s the interpreter's step prologue alone exceeds 2 ms, so `MountedOwnerTurnV1::admit` sees `should_yield()` and returns None before the ladder's first unit; the turn then burns its fuel elsewhere.
- Fix: `scaled_step_budget_us(floor, turn_remaining) = max(floor, turn_remaining / 16)` in `semio-framework-trace` (rows in `📏️ceilings-and-diagnostics/🔣️.json`), used by `runtime_cleanup_step_budget_now_us` for the live-cleanup `BatchDriveConfig`. A 2 s headless turn gives 125 ms; frame-sized turns keep 2 ms.
- New silent-gate notes confirm or refute the hypothesis in the next probe: `pump:deadline`, `cleanup:fuel|deadline|contended`, `mounted:admit-should-yield|admit-no-items`.

## Status

`note-rebuild5` (`$S/note-rebuild5`) started with the budget fix and gates; the trace-crate budget test runs in parallel. Next: traced probe with a new artifactId, prepare + invoke + undo/redo, full `flow-note-40.jsonl`.

## Same Stall in the Stdio Text Guest (2026-12-05, `e2e-txt-22`)

The stdio-text component (`semio-hub-stdio-text-component`, built from the tree before the step-budget fix) now creates and opens a text artifact. `artifact_export` then fails after 222 s: `BUDGET_EXCEEDED` "the document load did not settle its cancel within its wall budget (31 polls in 214 s, last status Pending 0/1)". This is the same document-load stall as the note guest's `action_prepare`, so the cause sits in the shared framework guest code, not in the note plugin. Every component needs a rebuild once the fix is confirmed on the note guest.

## Step Budget Fix Did Not Help (Probe 45, 2026-12-05)

Note rebuild 6 (scaled cleanup step budget) built successfully. Probe `e2e-note-45` still stalls identically: 28 polls, about 380 M fuel per turn, `Pending 0/1 stage=0`, then a fault after 30 s without progress. The fault now names the history decoder as the silent owner, but the archive op reports `state=Pending`, `gate=none`, `trail=[]`. Since the first `advance_document_archive_load` call flips `Pending` to `Running`, that function is never called: the ladder never reaches the archive unit. The step budget hypothesis is refuted.

## Archive Load Never Driven

### Root cause (static trace, high confidence on mechanism)

- The load is only advanced by the maintenance ladder, which only runs inside the live cleanup job (`plugin_step_live_cleanup`, `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns`). That job is a reserved worker session driven by a state machine in `runtime_live_cleanup_pump_one`: one phase per call. Admission alone takes several caller events (source binding, cancel alias, parameters, `BatchJobSession` admission phases, acknowledgement), then every ladder pass is three more (step, outcome acknowledgement, resume).
- `drive_turn_retirement` (`⚛️reactor/🔄️turn/🪜️entry-lifecycle-and-retirement`) called the pump once per turn. A repeat pump needed `idle_ingress` AND a fixed 8 ms wall slice (`archive_maintenance_slice_open`). The host's status poll of the load is a COMMAND turn, so `idle_ingress` was false and `archive_started` was `None`: exactly one phase per host round trip. On the interpreter even one pump outlasts 8 ms, so idle turns repeated nothing either.
- With about 5 s per interpreted turn, the 30 s stall ceiling (`observe_poll`, `plugin-app-impl`) expired after about 6 phases, before admission finished, so `advance_document_archive_load` never ran. This explains every symptom: `state=Pending`, `trail=[]` (the trail is written only inside a ladder pass), `gate=none` (every yield in the admission path is silent, and the fixed `fixed_unit_won_last_pass` and step budget fixes act inside a pass or step that is never reached). The ~380 M fuel per turn is plain interpreter cost of the turn; it was never the cause.

### Fix

- `quiet-slice-turn/🦀️.rs`: `archive_maintenance_slice_open` no longer takes `idle_ingress`; new `archive_maintenance_slice_us(turn_remaining_us)` = `scaled_step_budget_us(8 ms, remaining)` (a 2 s turn gives 125 ms, frame-sized turns keep 8 ms).
- `entry-lifecycle-and-retirement/🦀️.rs`: `drive_turn_retirement` loses its `idle_ingress` parameter, starts the slice clock on every turn and repeats the pump while the load is funded and the scaled slice is open. Repeats are still marked starved (`plugin_mark_live_cleanup_repeat`), so the zero-progress count stays per turn. `poll-kernel-turn/🦀️.rs` call updated.
- Law rows in `quiet-slice-turn/🔣️.json` (`archiveMaintenance` without `idleIngress`, command turn rows, new `archiveSlice`); tests `live_archive_burst_requires_a_funded_owner_and_a_quiet_execution_slice` and `the_archive_slice_scales_with_the_turn_so_an_interpreted_command_turn_repeats_its_pump` in `quiet-slice-turn/🧪️tests/🦀️.rs`.

### Rebuild

Every guest component (note, stdio text, all hub components embedding `semio-plugin-reactor-turn`); the MCP host needs no rebuild.

### Next trace if it still stalls

Add `maintenance_probe_entries` and the pump phase (`rejected` admission phases, `session` present, `outcome_pending`, `resume_pending`) to the stall fault text.

## Archive Slice Fix Verified in the Guest (Probe 46, 2026-12-06)

Note rebuild 10 carries the archive-slice fix. Probe `e2e-note-46`: the load leaves `Pending` after 4 polls, and the ladder runs (the trail is no longer empty). Progress then comes in bursts: 48/49 at poll 5, 97/98 at poll 10, 117/118 at poll 15. After that the parent history decoder makes no progress, and the load faults at poll 25 (130 s) on the 30 s no-progress ceiling. The trail shows repeated `24p` passes costing about 42 fuel each. The next defect is the decoder never finishing the 237-byte parent SPR.

## Decoder Stalls at Last Item

Status: diagnosis by reading, NOT verified; no production fix made. The test run did not get the compile broker in 15 minutes.

- `i` is the ladder pass's remaining loan items (`remaining.maximum_items`, 64 at pass start); `e` is a unit step that ended `Progress` with an empty receipt (`p` = non-empty progress).
- A pass ends at the first step whose receipt has `copied_items == 0`. So each pass runs about 20 one-item decoder steps (`24p`, about 42 fuel each, `i` 64 down to 44), then one empty step (`24e`) ends it; the next poll starts a fresh pass. This is why progress comes in bursts. The empty step is a `Blocked` or unfunded step of `RetainedHistoryDecode::step_result` (`📡️spr/📜️history/🦀️.rs`): `permits(grant, demand)` false, `funded(...)` answering `Ok(None)` (allocation hop not admitted), or a paged-record `admit` returning `None`. It is not fuel (`fuel` stays near 99.9 M) and not `should_yield` (`y=false`).
- The stuck quote (`copy 1, capacity 0, depth 1`) has depth 1, so `self.decoder` is already `None`: the stall is in the recipient close or finish path (`finish_storage` / `close_recipient`, `recipient_demands`), not the item decode. Each pass spends the loan's capacity and release axes down (`remaining_plugin_turn_grant`), and the recipient close or the final take-ready needs more than the spent remainder, while the ladder quote (and therefore `covering_grant`) never widens it.
- Hypothesis (unconfirmed): the last step needs a capacity or release axis the spent loan cannot fund and the ladder quote understates it.
- Law test written, not yet run: `retained_history_decode_settles_under_ladder_passes_that_spend_one_loan_down` in `📡️spr/📜️history/🧪️tests/🔬️unit/🧩️composition-and-retained-decode/🦀️.rs` (crate `semio-os-history`). It replays ladder passes (one-item steps spending a 64 item, 1 MiB copy, 16 MiB capacity, 1 MiB release loan, ending the pass on an empty receipt) and fails with the step and pass count if the decode starves.
- Next trace if the test passes: add the decoder's own `demands()` axes, `admitted`, `decoder.is_some()`, `recipient.terminal_is_empty()` and the Blocked reason to the stall fault text.

### Update: capacity-spend hypothesis refuted, diagnostics added

- `retained_history_decode_settles_under_ladder_passes_that_spend_one_loan_down` PASSED (1 passed, 0.02 s): a decode under ladder passes that spend a 64 item / 1 MiB copy / 16 MiB capacity / 1 MiB release loan settles, so the grant shape alone does not stall it. No stored 237-byte note SPR exists as a fixture, so the native reproduction on the real note parent is not possible; the test uses the sample log.
- The stall fault now carries the decoder frontier. `RetainedHistoryDecode::diagnostic` (`📡️spr/📜️history/🦀️.rs`) and `RetainedHistorySourceDecode::diagnostic` (`🛬️decode/🗂️file/🦀️.rs`) print `history[quote=c/k/r/d owner=phase<N>/kind<N>/ready/receipt/child/validation/retiring/frames/closing/closed admitted closing closed fault last_step=<step> blocked_by=<reason> denied=<demand> grant=<grant> close[pending_close recipient_empty storage_needed receipt]]`, with `blocked_by` one of `no-items`, `cancelled`, `yield`, `permits-false` (with the denied demand and grant), `funded-none`, `admit-none`, `owner-blocked`, `take-ready-pending`, `none`. `document_load_diagnostic` (`🔌️plugin/🪜️maintenance-ladder/🦀️.rs`) appends it to the `archive op=` line, so the existing stall fault in `observe_poll` and `expire_archive_stall` prints it. About 350 bytes.
- Test: `the_retained_history_decode_diagnostic_names_its_frontier_and_the_reason_of_an_empty_step` (`semio-os-history`). Rebuild every guest component after it passes; read `blocked_by` and `owner=` in the next fault.

## Diagnostics in the Guest (Test 47, 2026-12-06)

Note rebuild 11 carries the decoder diagnostics. The stall reads `history[quote=c0/k0/r0/d1 owner=taken admitted=true closing=false closed=false fault=false last_step=progress blocked_by=none close[pending_close=false recipient_empty=true storage_needed=false receipt=true]]`. The decoder has finished (owner taken, recipient empty, nothing to store), but it never starts its close: every step reports one item of progress without doing work, so the counters hover at 117/118 until the 30 s no-progress ceiling fires. The staged decoder-close patch (which only handles an already-started, unfunded close) does not cover this; the missing transition to close or Ready is being fixed in the history decoder.

Applied on 2026-12-06 07:00, after note rebuild 11: the patch sets interpreter-budgets, gis-open-grants, generic-decoder-grants, input-failure-service, inference-get, stdio-export, kill-records and churn-exit-75. Verification is in [🔎️applied-patches-verification.md](🔎️applied-patches-verification.md).
