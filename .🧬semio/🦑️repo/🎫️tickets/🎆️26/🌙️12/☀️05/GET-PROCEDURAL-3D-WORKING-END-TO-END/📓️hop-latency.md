# Hop latency: measurements and root-cause status

Status: measured and narrowed, NOT fixed. No Rust source was edited by this pass, so no rebuild ran and the journeys were not re-run. The 8x2 table below is the previous result.

## Hypotheses

| id | verdict | evidence |
| --- | --- | --- |
| A build profile | partly true, not the main cause | Served wasm is the `prototype` profile: opt-level `s`, `debug-assertions=true`, `overflow-checks=true`, lto off, symbols stripped (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json`, settings `component-lean` / `prototype-component`, hub flow and procedural components are in the `lean` list). It is not opt-level 0. Sizes: procedural 234 MB, flow 345 MB, brep 78 MB, math/list/text ~60 MB. Debug assertions and overflow checks cost a small constant factor, not 30x. A release build (`G3D_NATIVE_BUILD_MODE=release`, `release-wasm`: opt `s`, thin lto, no assertions) is a worthwhile constant-factor experiment but cannot alone give 195 s to 6 s. |
| B resolve busy poll | confirmed (symptom), trigger not yet located | See measurements. |
| C per-turn trace logging | ruled out | `trace_turn_phase_retention`, the guest linear-memory line and the more-work trace all sit behind `semio_framework_trace::runtime_diagnostics_enabled()` (env or localStorage `SEMIO_RUNTIME_DIAGNOSTICS`), default off. The probe arms them itself (`PROBE_DIAG`). |

## Measurements (served 6018, default example, diagnostics armed)

Probe: `T/g3d-hop-probe.ts` (new; per 5 s window: node statuses, page script share via CDP `Performance.getMetrics`, guest turns and busy time from the `guest linear memory ... elapsed_us` lines, silent typed-operation lines by operation). Raw output: `T/🗑️generated/hop-latency/probe-diag.out`, `probe-workers.out`.

- From t+10 s until the end of the 70 s window the nodes stay `EEEQCQE` (Polygon queued, Vector computing): no hop completes in that time.
- The shard worker is 94 percent busy for the whole window: about 500 turns per 5 s, 9.3 ms per turn (the quiet slice `QUIET_TURN_SLICE_US` is 8 ms), about 4.7 s of guest execution per 5 s. The page main thread spends about 1.5 s of 5 s in script.
- The turns are filled by "silent" typed-operation units: 1 100 to 2 500 trace lines per 5 s, all `flowEvalResolve` (about 90 percent) and `flowEvalTick`. Streaks reach 1 024 or more consecutive silent units, so a turn runs on the order of a thousand units at about 9 microseconds each. At the diagnostic line: `ext=true`, every other runnable flag false, `gate=none`; the operation worker reports `stage=initial poll=Outcome work=0 receipt=copied_items 0`.
- Mechanism: `poll-kernel-turn` loops `plugin_continue_typed_operations` while the typed operation stays runnable and `quiet_slice_open` holds, so one silent job step per iteration burns the whole 8 ms slice every turn. `FlowResolveJobWork::step` (`✏️s/🔌️plugins/🌊️flow/.../✏️editor/🧵️retained/📬️resolve/🧵️job.rs`) returns `Pending{stage:"flow-resolve-original"}` when no progress was made, and `retained-command-job` then always `consume_fuel(1)` when the step spent none, so the job is reported as progressing and is never parked.
- Consequence: every hop costs about 5 000 full-slice turns. Anything sharing that worker (the extension actors) gets one turn per 8 to 9 ms slice, which matches the earlier finding of 28 000 extension turns in 50 s and a hop of about 50 s.

## Not yet established

- Which resolve phase is the silent waiter (phase 25 receiver step waiting for reply pages, or the reserve and retain phases 40 to 42). That needs one diagnostic rebuild (log the phase and whether `once` returned without progress) or a native law that drives `FlowResolveJobWork` through a parked wave.
- Whether the extension actors share the worker with the guest (turn lines only show one actor; the per-worker split showed a single shard worker url).

## Recommended batch for the next rebuild (one rebuild, 60 to 85 min)

1. Park instead of spin: a resolve (and tick) unit that spent no retained stock and no real fuel must not set `typed_operation_runnable`, and `retained-command-job` must not fake progress with `consume_fuel(1)` when the work reported `Pending` with an unchanged retained ledger; the job must return the existing `Idle`/awaiting-input outcome and be woken by the extension result (`register_wake`/`take_wake` already exist in the worker session). Law (native cargo test, flow-host or reactor `extension-continuation` suite): after the reply is queued, resolve completes in O(1) turns, and while the reply is absent the resolve consumes zero turns beyond the one that parks it.
2. Cap the quiet slice that only covers silent units to a short slice (for example 1 ms) so co-resident actors are not starved even before (1) lands.
3. Include the coordinator's fix of `evaluate_cold_step_with_seeds` (`🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🦀️.rs`, lost parked wave) and run `a_coalesced_tick_parks_a_whole_wave_and_paints_every_member_computing`.
4. Optional constant factor: serve the generation3d and extension components with `G3D_NATIVE_BUILD_MODE=release`.

## Journey table (unchanged from the previous pass)

| journey | en | de |
| --- | --- | --- |
| mount | pass | pass |
| examples | pass | pass |
| inspection | pass | pass |
| evaluate-mesh-workbench | fail | fail |
| evaluate-box-fillet | fail | fail |
| edit | fail | fail |
| undo-redo | fail | fail |
| export | fail | fail |

## Changes in this pass

- New: `T/g3d-hop-probe.ts` (measurement probe), this note, outputs under `T/🗑️generated/hop-latency/`.
- No repository source edited; `T/fleet-convergence-post-backup-edits.list` untouched.
- Server on 6018 stopped.

## Update: coalesced-wave fix rebuilt and measured

- Rebuilt the flow component and the generation3d chain (`T/g3d-flow-rebuild.sh`, flow 22:39 to 23:41, generation3d to 00:36) including the coordinator's `evaluate_cold_step_with_seeds` fix, served on 6018 and probed (`T/g3d-hop-probe.ts`, `🗑️generated/hop-latency/probe-after2.out`, 300 s).
- Result: unchanged latency. Vector computing until t+135 s, Polygon and ExtrudeCurve at t+140 s to t+195 s, all 7 Evaluated at t+195 s. The lost wave was not the cause of the slow hops. Journeys were not re-run because 195 s against the 6 s step budget determines the failures (same 3 pass, 5 fail in en and de).
- Law `a_coalesced_tick_parks_a_whole_wave_and_paints_every_member_computing`: the parked-wave and census assertions pass (the original failure `left: []` is gone). The test then panics in teardown, `original fixture registry did not close` (`fixture-session-operators-and-registry-host` line 159). `FlowHost::retire_cold` returned Ok (no close refusal captured), yet the shared registry retirement never reaches terminal-empty, so something outside the host still holds the registry after `settle_baseline` (suspect: the displaced publication owner). Not fixed.
- Park-until-woken was not implemented: the silent `flowEvalResolve` units are real fold work (receiver, origin lookup, tick effect phases of `FlowResolveJobWork`), not a wait on an external event, so there is nothing to be woken by. Capping the quiet slice only improves fairness, not total CPU, so it was not applied either.
- Still open: why one hop needs about 50 s of 94 percent busy guest CPU at 9 microseconds per silent unit. Next experiments: a phase-tagged native count of units per resolve, and a CPU profile of the shard worker (needs wasm names, the served modules are stripped).
- Housekeeping: freed the cargo cache image (deleted my failed lane and old component run reports); removed a dangling doc comment at the end of `extension-bridge-and-chain-census-laws/🦀️.rs`. Server stopped.
