# 🌀️ Typed-Operation Spin and Self-Wake (2026-12-14)

## Symptom

After flow, math and brep were rebuilt with the clock-stride fix and everything was re-activated, all 7 nodes of the default example evaluate, but slowly: Polygon finishes about t+30 s and Extrude about t+40 s. The five evaluate, edit, undo-redo and export journeys fail with "treeitem Evaluated count 4, expected 7/5" inside their 5–6 s phase budgets.

## Measurements

| Probe | Script | Result |
|---|---|---|
| Clock import count | `g3d-import-count.ts 40` | `operationClockUs` is called 7.76 M times in 40 s, about 190k/s, while nodes compute. After settle the count is flat, so the idle spin is fixed. |
| Direct clock lowering | `g3d-clock-leaf-try.ts 45 1` | Lowering the import without the jco task wrapper works but is not faster: still about 250k calls/s, still 6/7 nodes at t+45 s. The cost is the loop itself, not the import. |
| Worker profile | `g3d-profile-1212.ts 40 10`, output in `🗑️generated/profile-1214` | Only the procedural shard worker is busy, at about 98 %. The extension turns are fast: math 30 ms, brep 34–104 ms. The procedural guest uses 35 s of guest time over 13,176 worker-driven polls. |
| Guest trace | `g3d-guest-trace.ts 20` | Spinning polls each make about 4,280 clock reads in about 20 ms and spend about 1 fuel per read. |
| Diagnostics | `g3d-silent-gates.ts 20`, with `SEMIO_RUNTIME_DIAGNOSTICS=1` | The silent-unit counter reaches 4,096 942 times in 20 s. The ops are `flowEvalTick`, `flowEvalResolve`, `setActiveExample` and `setContributions`, all in the Worker stage. |

The Worker-stage states behind the spin:
- **Pump moved nothing.** With `rej=false session=true`, the worker pump answers `Outcome` with `work=0`, a zero receipt, no outcome descriptor and `resume()` ok. The job is waiting on an extension result.
- **Admission refused.** With `rej=true refused_pending=true session=false`, the worker session admission is refused by session capacity and retried every unit.

## Root Cause

Two defects compound each other.

**Unmoved waits are never declared awaiting.** Neither Worker-stage wait calls `StepContext::note_awaiting_input()`. The typed-operation loop therefore uses `TYPED_OPERATION_UNMOVED_PARK_STREAK = 4096` instead of `TYPED_OPERATION_IDLE_PARK_STREAK = 64`. The streak lives on the cell, so any sibling op that makes progress resets it.

**The parking turn wakes itself.** `poll-kernel-turn` computes `moved = work_units_spent > start || stock moved`, and `moved` triggers `note_input()`, which wakes every parked op. Each quiet unit still pays the 1-fuel lifecycle charge (`original_lifecycle_step`), so the turn that parks an op always counts as moved and wakes it at once. `typed_operation_scan.runnable || wake_parked` then reports `MoreWork`, and the shard worker's own MoreWork drive polls again immediately. The result is one full park streak, about 20 ms, per poll, indefinitely, while the awaited extension request waits behind it.

## Fix

- **`typed-operations/🦀️.rs`** (`semio-plugin-runtime-ops`):
  - The per-unit loop adds the work units charged by quiet units to a thread-local, read through `take_quiet_typed_operation_work()`.
  - The pure rule is `typed_turn_moved(spent, quiet, start, stock_moved) = stock_moved || spent - quiet > start`.
  - Law fixture: `🧪️turn-moved/🔣️.json`, test `turn_moved_laws::quiet_lifecycle_charges_never_wake_the_operation_they_parked`.
- **`poll-kernel-turn/🦀️.rs`** (`semio-plugin-reactor-turn`): resets the accumulator before the typed drive, reads it after, and computes `moved` with `typed_turn_moved`. A turn whose only spend was quiet charges no longer wakes parked ops and ends Idle.
- **`full-operation/🦀️.rs`** (`semio-plugin-retained-command`, `drive_worker_step`): it now notes awaiting input in two cases, so the op parks after one 64-unit lap.
  - A worker pump that returned no outcome, a zero receipt and no fuel, noted as gate `worker:pump-moved-nothing`.
  - A refused session admission that moved nothing, noted as gate `worker:admission-refused`.
- **Not changed:** the jco direct-lowering probe showed the `operationClockUs` wrapper is not the bottleneck, so the jco rewrite stays as it is.

## Verification

1. `repo capacity run --memory=2700 -- env CARGO_INCREMENTAL=0 repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-runtime-ops --lib -- turn_moved unmoved_ledger`
2. `… -- check -p semio-plugin-reactor-turn -p semio-plugin-retained-command`
3. Rebuild procedural (`g3d-chain.sh component`), plus flow, math and brep if activation reports them `incompatible`.
4. Re-run `g3d-import-count.ts`, `g3d-silent-gates.ts`, `g3d-probe.ts` and `g3d-journeys-all.sh`.
