# 🩹️ Interpreter Budgets Patch

Patches for the fixed wall-clock budgets of `🔎️interpreter-fixed-budgets.md` that really bound work inside an interpreted guest turn (about 2 to 5 s). Apply from the repo root in numeric order: `for f in 🩹️interpreter-budgets/*.diff; do patch -p0 < "$f"; done` (headers carry repo-relative paths). Nothing was applied, built or tested.

## Verdicts of the Three Named Rows

- `TOOL_RUN_TURN_WALL_US = 4_000`: false positive. `ToolRunDriver::turn_wall_us` is only initialised from it and never read; no code enforces it (the turn is bounded by `cx.should_yield()`). Follow-up, not patched: delete the dead constant and field.
- `INTERACTIVE_TURN_WORKER_WALL_US = 4_000`: real. Five pump loops stop after 4 ms of `cx.now_us()` regardless of the turn, so interpreted typed-operation retirement, publication and worker pumps yield after one unit.
- `PRESENCE_TTL_MS = 4_000`: real. One refresh per guest turn; a 4 to 5 s interpreted turn lets every peer mark age out on the host `PresenceHub` between refreshes.

## Changes

| Diff | File | Change |
|---|---|---|
| 01, 02 | `⏱️trace/📏️ceilings-and-diagnostics` `🦀️.rs`, `🔣️.json` | New `turn_scaled_ttl_ms(floor_ms, turn_us)` const fn = max(floor, `REFRESH_TTL_TURNS` (2) turns of `turn_us`), with `turn_us` clamped at `GUEST_LIFECYCLE_TURN_CEILING_US`, saturating at `u32`; fixture `ttlRows`, test `the_turn_ttl_matches_the_language_agnostic_rows`. |
| 03, 04 | `🔌️plugin/👷️job/🦀️.rs`, new `👷️job/⏱️worker-wall/🔣️.json` | `interactive_turn_worker_wall_us(turn_remaining)` = `semio_framework_trace::scaled_step_budget_us(4 ms, remaining clamped at the lifecycle ceiling)`, so the wall is finite (at most 312.5 ms) even for a `u64::MAX` deadline, and pure `interactive_turn_worker_wall_reached(deadline, started, now)`; fixture rows `wall`, `reached` (including the unbounded deadline), test `worker_wall_laws`. |
| 05 to 09 | `🧵️instance` retirement, publication (import, stall witness, mounted run), jobs typed-operations | All five `>= INTERACTIVE_TURN_WORKER_WALL_US` checks call `interactive_turn_worker_wall_reached(cx.deadline_us(), started, now)`; imports and doc links renamed. |
| 10 | `⚛️reactor/🔄️turn/🎨️dirty-surface-render/🦀️.rs` | The presence TTL is derived per turn at the one place that has the turn: `turn_scaled_ttl_ms(update.ttl_ms, deadline - now)`. `PRESENCE_TTL_MS` stays 4 s, so compiled and frame-sized turns keep it, while a seconds-long interpreted turn gets two turns (up to 10 s). |
| 11 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🎯️tool-job-coverage/📤️publication/🟦️.ts` | The coverage law `toolJobTypedPersistentFoundation` requires `interactive_turn_worker_wall_reached` instead of the removed `INTERACTIVE_TURN_WORKER_WALL_US` literal in `drive_typed_operation_worker`. The law is code only; no fixture holds it. |
| 12 | `⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs` | `TYPED_OPERATION_SLICE_MS = 8` becomes the floor of `slice_deadline_us`, which uses `semio_framework_trace::scaled_step_budget_us` (still capped by the turn deadline); docstring and inline law test updated. |

The earlier re-export patch of `semio-framework-job` is dropped: `semio-plugin-job` and the reactor ops crate depend on `semio-framework-trace` directly.

Frame-sized turns keep every old value (4 ms, 8 ms, 4 s); a 5 s turn gets a 312 ms worker wall and a 10 s presence TTL.

## Other High Rows

- `P/⚛️reactor/.../🧯️cleanup-pumps:183` literal `2_000`: false positive, only the `[TRACE]` print threshold.
- Real, not patched (need turn-context plumbing beyond a patch): `TIME_TRAVEL_TURN_WALL_US` (ledger `turn_clock` plus store `ReplayTurnBudget`, no `cx`), `PROCESS_POOL_WALL_MS` (wasm `Instant`, caller `more-work-sources-and-tracing:153` has no `cx`), the job-crate lane walls and `JOB_STEP_ATTEMPT_WALL_US`, `MEASURED_GUEST_TURN_COST_MS`, `REACTOR_TURN_EXECUTOR_HOLD_MS`.

## Tests

- `semio-framework-trace`: `step_budget_laws` (both fixture tests).
- `semio-plugin-job`: `worker_wall_laws`.
- reactor runtime crate: `slice_deadline_laws`.
- The `.json` fixtures are language-agnostic; any other implementation reads the same rows.

## Touched Crates and Components

`semio-framework-trace`, `semio-plugin-job`, `semio-plugin-instance` (instance and jobs staging), the reactor turn crate (dirty-surface render), the reactor ops crate (typed operations), and the repo-tool coverage law (TypeScript). Every guest component embedding them needs a rebuild; the MCP host does not.
