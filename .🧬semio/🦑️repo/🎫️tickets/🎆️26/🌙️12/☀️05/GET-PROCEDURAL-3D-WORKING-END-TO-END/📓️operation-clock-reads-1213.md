# operationClockUs reads in the procedural guest (2026-12-13)

Measured: about 175 000 calls/s of `semio:framework/pure@1.0.0#operationClockUs` (7.0 M in 40 s, about 25% of the worker), probe `g3d-import-count.ts`. Only two Rust callers exist: `original_job_clock()` (`⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs:184`, becomes the `StepContext` clock source) and `close_clock()` (`🚪️io/🛂️authority/🪶️snapshot/🦀️.rs:104`, the retirement pump clock). Both are only ever read through a `fn()->Option<u64>`, so the question is which consumers call that fn pointer without the step's stride.

## Root cause

`ClockStride::nested()` / `recalibrating()` hand a loan a COPY of the step's stride, and no loan wrote the copy back. The step's own stride is only calibrated by `StepContext::now_us()` and `begin()`; every other consumer left it at stride 1, remaining 0. So each loan or gate born from the context started cold and paid at least one real read on its first call (plus about log2 of its calls while it re-calibrated its private copy, then threw it away). Law-level proof: `nested` loan of one unit from a cold step = 1 real read per loan.

File:line (before the fix):
- `⏱️context/🛬️owned/🦀️.rs:289` native receiving loan (`stride=clock.get().nested()`, never stored back). Runs once per native decode/encode receive, the unit of the typed-operation continuation loop and the preview-eval tick chain.
- `⏱️context/🦀️.rs:500` `with_original_effect_at` (`nested()`, `move` closure, never stored back). Runs once per original effect: flow host evaluation and every retained write.
- `⏱️context/🦀️.rs:326` `with_native_encoder_work` (same).
- `⏱️context/🦀️.rs:861` `NativeEncoderWork::lend` (`self.stride` copied by a `move` closure, never stored back; detached encoder hops).
- `⏱️context/🪙️retirement-pump/🦀️.rs:48,57` decoder/encoder work of a retirement turn (`ClockStride::new()` per call: stride 1 every time).
- `⏯️tool-run/🎞️tick/🎮️operations/🔁️fold/🦀️.rs:45` retained-stock fold: `&mut||clock().is_none_or(|now|now>=deadline)` is the raw import, no stride at all. `store.step_derived_operation` calls it at least once per derived-operation step and again per body (`🏪️store/🔁️replay/🎮️operation/🌱️derived/🦀️.rs:139,158,167`). Worst offender per call.

## Ranked by expected call rate in generation3d evaluation

1. Fold deadline gate (`fold/🦀️.rs:45`): one raw import per derived step, no stride, every unit of the retained-stock fold.
2. Native receiving loan (`🛬️owned/🦀️.rs:289`): at least one real read per receive, per decoded unit of preview-eval ticks and typed-operation continuations.
3. `with_original_effect_at` (`⏱️context/🦀️.rs:500`): one real read per effect (flow host evaluation, retained writes).
4. Native encoder loans (`⏱️context/🦀️.rs:326`, `NativeEncoderWork::lend`): one per encode hop.
5. Retirement pump decoder/encoder work (`🪙️retirement-pump`): one cold stride per call; only at close/snapshot retirement.
6. Entry readings (`🌉️call/🦀️.rs:70`, `dispatch_*_header_step`, `close_clock`): one per guest export crossing; about 700 crossings/s (`_trampoline5`), so below 1% of the measured rate. Not changed.
7. Time-travel `step_preview`/`step_replay`/supersede gates (`⏪️time-travel/🗄️store-state/🦀️.rs:661,685`, `🪄️supersede-authoring-and-extension/🦀️.rs:45`): same raw `clock().is_none_or` pattern, not on the generation3d path. Left as is, same fix applies if they show up in a probe.

Already strided and left alone: typed-operation grant `expired` (`🧾️typed-operations/🦀️.rs:289`), turn-execution clock (`actor_execution_clock`, other import), `StepContext::now_us()`, `should_yield`, preview drive, `InstantDeadline`.

## Edits

- `🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🪜️stride/🦀️.rs`: `ClockStride::merged(self, nested)` (later real reading wins and keeps its calibration; equal readings keep the fewer remaining answers; readings stay monotonic).
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs`: `StepContext::absorb_clock_stride`; `with_original_effect_at` shares one `Cell<ClockStride>` between the loan's readiness check and its write-back; `with_native_encoder_work` and `NativeEncoderWork::lend` write the stride back (non-`move` closures).
- `…/⏱️context/🛬️owned/🦀️.rs`: the receiving loan merges its stride into the context after `run_scoped_on_caller`.
- `…/⏱️context/🪙️retirement-pump/🦀️.rs`: `OriginalRetirementTurn` owns one stride shared by all its decoder/encoder loans.
- `…/🔌️plugin/⏯️tool-run/🎞️tick/🎮️operations/🔁️fold/🦀️.rs`: the fold gate is a strided `Cell` gate seeded from `cx.clock_stride().nested()` and absorbed back after `receive`, also on error.
- Test-first law: `🧰️framework/🔨️modules/🧵️job/🧪️tests/🧫️fixtures/🪜️clock-stride-law.json` (`mergedLoan`, `foldGate`) and `🧪️tests/🔬️clock-stride/🦀️.rs` (`nested_loans_folded_back_into_their_step_read_the_clock_once_per_interval`, `a_per_receive_deadline_gate_absorbed_into_the_context_reads_once_per_interval`). They prove at most 40 real reads for 5000 one-unit loans / 5000 receives (10 000 gate calls), versus 1 per loan and 2 per receive without the write-back, with monotonic readings. Overshoot stays at most one stride: the merged state always carries a real reading and at most `stride - 1` remaining answers.

Deadline semantics unchanged: cancellation stays the token's atomic, `consume_fuel` still charges declared work against the step's stride, and `begin()` still restarts from the driver's entry reading.

## Pending (NOT run: no compile on this host, cargo slot is held by another agent)

```
repo capacity run --memory=2000 -- env CARGO_INCREMENTAL=0 repo test-rust "semio-framework-job::clock_stride_tests"
repo capacity run --memory=2000 -- env CARGO_INCREMENTAL=0 repo test-rust "semio-plugin-reactor-typed-operations"
```

Then rebuild the procedural component (`g3d-rebuild-all.sh` or `g3d-wasm.sh`) and re-run `g3d-import-count.ts`: expect `operationClockUs` well under 5 000 calls/s (about one per 512 µs of guest work per active stride, and entry readings). If it stays high, the next suspects are the time-travel gates (item 7) and any context built per tiny unit with `ClockStride::new()` (`⏱️context/📦️owner/🦀️.rs:25`).

Desk-checked only: borrow shapes in the edited closures (non-`move` closures borrowing a local stride, write-back after the loan statement) were not compiled.
