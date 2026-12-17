# Post-settle guest spin (1213)

## Symptom
After all 7 nodes are Evaluated (about t+33 s) the procedural shard worker stays about 98 percent busy and rarely answers `idle`.

## Evidence
- Probe `g3d-spin-slow.ts` (per crossing: poll count, stop reason, wall). Early at rest a 511-poll `steps` crossing takes about 55 ms (0.1 ms per poll). After the preview-eval ticks start (t+40 s) the same 511-poll crossing takes 4.5-4.7 s (about 9 ms per poll). Crossings repeat every 5 s.
- So the cost is per poll: each poll runs about 1500 typed-operation units of about 5 us each (`plugin_continue_typed_operations`), all of them silent no-ops.
- `PROBE_DIAG=1`: every turn `more-work` sources are `["typed_operation"]`, no effects, no patches. Runnable ops are `flowEvalTick` (most), `flowEvalResolve`, `flowTessellateResolve`, stage `Worker`; last worker step in about 87 percent of samples is `stage=initial poll=Outcome work=0` (job step returned at its top gate: `should_yield`, no items or no depth).
- `g3d-check-codes.ts`: host `originalCheck` only returns 0 (never deadline or cancelled), granted wall effectively infinite: the host deadline is not the starvation cause.
- `g3d-spin-effects.ts`: after settle the guest emits a `previewEval` result page then `dispatch-action flowEvalTick` every 5-9 s, alternating the two preview windows. The chain is finite (stall gate `windows + PREVIEW_EVAL_STALL_SLACK + 1`, about 5 redundant ticks, then `idle` at about t+71 s) but each tick starves for 5-20 s.

## Root cause
`plugin_continue_typed_operations` (`reactor/runtime/ops/typed-operations/🦀️.rs`, `quiet` at line 413) decides a unit is quiet only when the full ledger `(retained, reserved, fuel)` is unchanged. `original_lifecycle_step` (`ownership/failure/🦀️.rs:79-88`) charges `cx.consume_fuel(1)` whenever the advance closure left fuel unchanged. A no-op unit (Worker op whose job step yields at its gate) therefore always changes the fuel term, is never quiet, resets `typed_idle_streak` every unit, and never reaches the park streak (64 awaiting, 4096 unmoved). The turn answers `more-work typed_operation` with about 1500 no-op units per poll until the tick completes.

Partly confirmed: the fuel charge matches the measured fuel of about 1 per unit and the constant per-poll cost; the exact branch that leaves the Worker op unfunded (starvation behind the `latest_wins` sibling) was not isolated, and the stall-gate slack (5 redundant ticks) is a secondary multiplier left unchanged.

## Fix
`typed_operation_unmoved` ignores the lifecycle minimum charge (`TYPED_OPERATION_MINIMUM_CHARGE = 1`); `quiet` uses it. A no-op unit now accumulates its park streak and parks after at most 4096 silent units, ending the turn `idle` until a real input arrives. Real work (fuel spend above 1, stock movement, output) still resets the streak.

Test first: Rust law `unmoved_ledger_laws` data-driven from `🧪️unmoved-ledger/🔣️.json` beside the source.

## Pending commands (not run, Rust not compiled)
- `repo cargo test -p <typed-operations owner crate> --lib unmoved_ledger_laws` (crate = package of `⚛️reactor`).
- Component rebuild required, then re-run `g3d-spin-slow.ts 80` and the 5 failing browser journeys.
