# Unstrided operation-clock readers in the procedural guest (2026-12-14)

Symptom: while Brep ExtrudeCurve computes, `semio:framework/pure@1.0.0#operationClockUs` is called about 190 000 times per second (7.76 M in 40 s), idle spin already fixed. Sampled stacks end `trampoline <- f490354 <- f489797 <- f368189 <- f368338`, callers above f368338 vary.

Static reading only. Nothing was compiled or run (coordinator owns builds).

## How the guest reaches the import

The only Rust sources of the import are `original_job_clock()` (`⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs:184`, the `StepContext` clock fn) and `close_clock()` (`🚪️io/🛂️authority/🪶️snapshot/🦀️.rs:104`, retirement pump). Everything else holds that `fn() -> Option<u64>` (`cx.clock_source()`, `StepContext::now_us`) and either calls it raw or reads it through a `ClockStride`. A `ClockStride` read is only cheap when its state is warm and survives between calls; a cold or discarded copy costs one real read per call. The producers of the fn pointer are procedural-free: the procedural geometry crates (`⚙️compute/🎟️original`, `🚂️engine`, `🚀️original-field`) only compare it for identity.

## Every reader found (guest-reachable, non-test)

Hot = per unit of work (a typed-operation unit is about 5 us, so one read per unit is about 190 k/s).

| # | Reader | Pattern | Hot for generation3d | Status |
|---|--------|---------|----------------------|--------|
| 1 | `🧵️job/🚦️clock-stride-and-job-protocol/▶️drive/🦀️.rs:7` `drive_step` end of step | `let end=now();` raw fn pointer, then `observe_step_clock(end)` | YES: every job step of every typed-operation unit (Worker op steps return at their gate in 87 % of samples) calls it once; the shared helper with many callers above it | fixed |
| 2 | `⚛️.../🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs:217` and `🔁️stall-witness-and-unit-advance/🦀️.rs:179`, `🧷️command-routes/.../🧊️reserved-routes/🦀️.rs:196`, `⏪️time-travel/.../🔄️reprojection-turns-and-base-watch/🦀️.rs:62` | `cx.native_encoder_work()` snapshot built with `recalibrating()` (first check = real read), stride dropped with the snapshot | YES: one snapshot per typed-operation unit (publication pump, stall witness), per reserved commit | fixed |
| 3 | `⏯️tool-run/🎞️tick/🎮️operations/🔁️fold/🦀️.rs:45` fold gate | raw gate per derived step, no stride | YES (retained-stock fold) | fixed 12-13, left as is |
| 4 | `⏱️context/🛬️owned/🦀️.rs:289`, `⏱️context/🦀️.rs:326,500,861` loans | cold `nested()` copy never written back | YES | fixed 12-13, left as is |
| 5 | `⚛️.../🧰️ops/🧾️typed-operations/🦀️.rs:395` `plugin_continue_typed_operations` slice gate | `cx.clock_stride().recalibrating()`, local, never folded back | per poll (1 real read + about 11 calibration reads per poll of up to 1500 units); also left every unit's loans on a cold context stride | fixed |
| 6 | `🏪️store/🏗️initialization/🏠️owners/🦀️.rs:173` and `🔁️replay/🧬️native/🦀️.rs:132` | `&mut \|\| clock().is_none_or(\|now\| now>=deadline)` handed to `step_derived_*`, called per replayed operation | store open / replay, not the Brep compute | fixed |
| 7 | `🔌️plugin/🧵️instance/📄️docs/📥️staging/📸️checkpoint/🦀️.rs:67` checkpoint preview | same raw gate | per checkpoint step | fixed |
| 8 | `🔌️plugin/👷️job/📨️emission/🏛️host/🦀️.rs:145` job host emission | raw `accepted` closure per encoder progress callback | every JSON-encoded host field | fixed |
| 9 | `🔌️plugin/💡️inference/🫴️receiving/🦀️.rs:83` base64 artifact document decode | raw `observe` per decode chunk | document load | fixed |
| 10 | `⏪️time-travel/🗄️store-state/🦀️.rs:661,685` (`step_preview`, `step_replay`) and `🧵️instance/🪄️supersede-authoring-and-extension/🦀️.rs:45` | raw gate per replayed operation | history only | fixed |
| 11 | `⏱️context/🦀️.rs:337` `with_native_retirement` | three private cold stride copies, never written back (short-circuited while `retirement` is true) | retirement turns | fixed (one shared gate, folded back) |
| 12 | `🧵️job/⏱️context/🪙️retirement-pump/🦀️.rs:24` | `retirement\|\|now()` raw, but `retirement` is constant true so it never reads | no | left |
| 13 | `🎭️actor/🎟️retained-turn/🎟️context/🦀️.rs:59,82,194`, `⚛️.../🌉️call/🦀️.rs:70`, `close_clock` | one entry reading per admit or crossing (about 700/s) | no (below 1 %) | left |
| 14 | `⚛️.../🧰️ops/🧾️typed-operations/🦀️.rs:274` grant `slice_deadline_us((cx.clock_source())(),..)` | one raw read per turn grant | no | left |
| 15 | `🧵️job/⏱️context/📦️owner/🦀️.rs:25`, `🧵️job/⏱️context/🦀️.rs:363` | new context born with `ClockStride::new()` per guest crossing; the stride saved by the worker authority (`👷️worker/🎟️authority/🦀️.rs:266`) is never used to seed the next context | about 11 calibration reads per crossing, about 700 crossings/s: at most about 8 k/s | left, see residual |
| 16 | `🛍️.../⏯️tool-run/👥️member-owners-and-visitors/🦀️.rs:157` | cold `ClockStride::new()` per fold call, clock is `default_now_us` (trace clock, WASI `monotonic-clock`, a different import) | not `operationClockUs` | left, see residual |
| 17 | `🌊️flow/🖥️host/📥️evaluation-source/⏱️tick-budget/🦀️.rs:46-48`, `⚛️.../🧵️executor/🦀️.rs:246,309`, `⚛️.../🔄️turn/⏱️turn-execution-and-poll-entry` | `default_now_us` / `Instant::now`, all WASI clock, strided or per call | not `operationClockUs` | left |
| 18 | `🏪️store/🔁️replay/⏱️budget/🦀️.rs:27,33` `ReplayTurnBudget` | raw `(self.now_us)()` per replayed op, default clock is `default_now_us` (WASI) | no | left |
| 19 | `🌊️flow/🧩️extensions/🕸️wasm/🎫️evaluate-request-admission-and-drive/🦀️.rs:135`, `🔌️plugin/⚛️reactor/🔄️turn/📥️receiving/🎟️source/🦀️.rs:11`, `typed-operations` `grant.expired`, `StepContext::now_us/should_yield/deadline_exceeded` | already through `cx.now_us()` or a `ClockStride` | n/a | already strided |
| 20 | raster `🪜️base64/🦀️.rs:84,242`, WFC, neural `⏱️evaluation/🦀️.rs:371`, headless callers, hub inference, wgpu media slots, host side `🔧️engine`, `🔔️wake` | raw reads, but not compiled into `semio-hub-procedural-component` or host-side | no | left |

Root cause of the 190 k/s: entries 1 and 2 are per unit and bypass the stride's calibration (1: raw fn pointer, 2: a recalibrating copy that is discarded). The earlier 12-13 fix covered entries 3 and 4 (not yet measured in the browser: component rebuild pending).

## Changes (file:line after the edit)

New shared primitive
- `🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🪜️stride/🦀️.rs:152` `DeadlineGate`: an atomics-backed (Sync) deadline test shared by all closures of one loan (`before_deadline`, `reached`, `stride`). Re-exported in `🕰️clock-identity-and-budget/🦀️.rs:9`, `⏱️context/🦀️.rs:60` and `⏱️context/🪟️facade/🦀️.rs:5`, so `semio_framework_job::DeadlineGate` exists.
- `⏱️context/🦀️.rs:572` `StepContext::deadline_gate()` (the step's clock and deadline, `nested()` stride) and `absorb_deadline_gate(&gate)` (merge back, also on the error path). `⏱️context/🦀️.rs:576` `settle_native_encoder_work(&work)` (merge the snapshot's stride, then charge its performed fuel). `NativeEncoderWork::stride()` accessor.

Per-reader fixes
1. `▶️drive/🦀️.rs:7`: the end reading is `cx.now_us()` (strided); the raw `now()` and the `observe_step_clock(end)` call are gone. `observe_step_clock` refills the stride's answers with whatever reading it is handed, so it must only get real readings; a strided read already keeps the stride consistent. The cold first step (stride 1) still reads for real on entry and on exit, so the `stepReadsOutsideTheJob = 2` law and `last_step_end_us` of the worker authority are unchanged. Deadline semantics: the end is at most one calibrated interval stale, the same bound every other deadline check has; `Watchdog` overrun verdicts can understate a step by at most that interval once the stride is warm.
2. `⏱️context/🦀️.rs:333` `native_encoder_work()` now seeds the snapshot from `nested()` instead of `recalibrating()`; the four same-step users call `settle_native_encoder_work`: `🏃️mounted-run-and-pump/🦀️.rs:223`, `🔁️stall-witness-and-unit-advance/🦀️.rs:182`, `🧊️reserved-routes/🦀️.rs:203`, `🔄️reprojection-turns-and-base-watch/🦀️.rs:17` (Drop), plus `🏪️store/🧰️test-support/🦀️.rs:157`.
3. `⚛️.../🧾️typed-operations/🦀️.rs:396` `plugin_continue_typed_operations` is now a wrapper: `nested()` stride, unit loop moved to private `drive_typed_operation_units` (`:403`), stride folded back with `absorb_clock_stride` after the loop on every exit path.
4. Raw gates become `cx.deadline_gate()` + `absorb_deadline_gate` right after the receiving call, before `?`: `📨️emission/🏛️host/🦀️.rs:143`, `💡️inference/🫴️receiving/🦀️.rs:78`, `📸️checkpoint/🦀️.rs:67`, `🏪️store/🏗️initialization/🔁️replay/🧬️native/🦀️.rs:132`, `🏠️owners/🦀️.rs:173`.
5. Time travel: `🗄️store-state/🦀️.rs:476,529` build a `DeadlineGate` from the context stride, `step_preview` and `step_replay` take `&DeadlineGate` instead of `(deadline_us, clock)`; `🪄️supersede-authoring-and-extension/🦀️.rs:45` does the same inline.
6. `⏱️context/🦀️.rs:337` `with_native_retirement`: one `DeadlineGate` for the three closures, folded back into `clock`.

Law and tests (language-agnostic fixture first)
- `🧰️framework/🔨️modules/🧵️job/🧪️tests/🧫️fixtures/🪜️clock-stride-law.json`: new entries `deadlineGate`, `encoderSnapshot`, `stepEnd`.
- `🧪️tests/🔬️clock-stride/🦀️.rs:231` `a_shared_deadline_gate_folded_back_into_its_step_reads_the_clock_once_per_interval` (absorbed gates: at most 40 reads for 5000 two-call gates; not absorbed: exactly 2 reads per gate; a clock-less gate is reached), `:269` `a_native_encoder_snapshot_continues_its_steps_stride_and_settles_back_without_a_read` (snapshot equals the context stride, 5000 snapshots read at most 40 times), `:295` `a_step_end_read_through_the_context_stride_costs_one_read_per_interval` (5000 step ends at most 40 reads against 1 per step raw). These use the same fake-clock counting as the existing laws; they are blind-written, not compiled.

## Residual (not changed)
- Entry 15: calibration is not carried from crossing to crossing (a new `StepContext` per crossing starts at stride 1). Cost about 11 reads per crossing. Fix would be seeding contexts from the worker authority's saved stride; larger refactor, only worth it if the post-fix probe still shows more than about 8 k calls/s.
- Entries 16, 17: WASI `monotonic-clock` reads (`default_now_us`), a separate import from `operationClockUs`; check the WASI import count in the same probe.

## Commands for the coordinator (not run)

```
repo capacity run --memory=2000 -- env CARGO_INCREMENTAL=0 repo test-rust "semio-framework-job::clock_stride_tests"
repo capacity run --memory=2000 -- env CARGO_INCREMENTAL=0 repo test-rust "semio-framework-job::clock_tests"
repo capacity run --memory=2000 -- env CARGO_INCREMENTAL=0 repo test-rust "semio-framework-job-clock"
repo capacity run --memory=2000 -- env CARGO_INCREMENTAL=0 repo test-rust "semio-plugin-runtime-ops"
```

Typecheck every edited crate (each is a library crate with its own `Cargo.toml`; if one is not a workspace member use `--manifest-path`):

```
repo cargo check -p semio-framework-job-clock -p semio-framework-job-context -p semio-framework-job -p semio-plugin-runtime-ops -p semio-plugin-instance-typed-ops -p semio-plugin-instance-commands -p semio-plugin-instance-docs -p semio-plugin-time-travel -p semio-plugin-time-travel-turns -p semio-plugin-host-configuration -p semio-os-store-initialization-replay -p semio-os-store-engine-owners -p semio-os-store-test-support -p semio-plugin
repo cargo check --manifest-path "🧰️framework/🔨️modules/🧵️job/📦️packages/🦀️rust/Cargo.toml" --tests
repo cargo check --manifest-path "🌎️hub/🧩️compositions/🌀️procedural/🧩️component/📦️packages/🦀️rust/Cargo.toml"
```

Crate names were taken from the nearest `Cargo.toml` above each edited file; the base64 file sits in a crate that resolved to `semio-plugin`, check its real package if `-p` refuses it.

Then rebuild the procedural component (`g3d-wasm.sh` or `g3d-rebuild-all.sh`) and rerun `g3d-import-count.ts`: expect `operationClockUs` far below 10 000 calls/s (one per about 512 us of guest work plus about 8 k calibration reads at crossings). Points to watch while compiling the blind edits: the `received?` / `built_result?` / `settled?` restructurings (error type conversion unchanged), `&mut || gate.reached()` closures inside `with_native_receiving` closures, the `step_preview`/`step_replay` signature change, and the `Send` of the supersede future (`DeadlineGate` is now atomics-backed and Sync).
Also rerun `semio-framework-job` worker laws (`microsecond_exact_callback_quarantine_retains_original_session_identity`, `a_worker_step_reads_the_clock_once_on_entry_and_once_on_exit`) because `drive_step` changed.
