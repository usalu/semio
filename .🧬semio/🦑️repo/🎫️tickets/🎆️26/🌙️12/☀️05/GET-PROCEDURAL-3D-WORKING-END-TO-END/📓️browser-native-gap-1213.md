# 🔬️ Browser vs native gap of the procedural guest, 2026-12-13

Scope: why the procedural plugin's guest turns cost 2-4.6 s in the shard worker (200-500 polls each) while the same preview-eval tick costs about 10 ms natively. No wasm was rebuilt and no browser was started; every number below is read from the served artifacts, the profiles in `🗑️generated/profile-1213/` and the source.

## 1. What the served component was compiled with (evidence)

Policy planner, evaluated for the exact request (`mode=prototype`, `target=wasm32-wasip2`, `producer=artifact`, `compositions=[semio-hub-procedural-component]`, owner `🌎️hub/Cargo.toml`) with `renderCargoProfileConfigurationV1`:

| setting | value |
| --- | --- |
| profile key | `component-lean` (the procedural component is in `componentLinks.prototype.lean`) |
| opt-level | `s` (per-package overrides: 227 packages at 1-3, e.g. `semio-framework-job*` 3, `semio-os-flow*` 2) |
| lto | off |
| codegen-units | 16 |
| incremental | false |
| **debug-assertions** | **true** (hard-coded `plan.profile === "prototype"`) |
| **overflow-checks** | **true** (same) |
| strip | symbols |

The wasm confirms it: `semio_hub_procedural_component.core.wasm` carries 10 213 occurrences of `unsafe precondition(s) violated` (518 `slice::from_raw_parts requires`, 1 626 `ptr::copy_nonoverlapping requires`, 106 `Layout::from_size_align_unchecked`) and the `misaligned pointer dereference` check. Those strings exist only when `-Cdebug-assertions` is on in the crate being compiled (std's `ub_checks` are evaluated in the user crate at monomorphization). The module has 625 252 functions (median 117 B, code section 216 MB), `transpile.json` records `optimized: []` (no wasm-opt for prototype).

Verdict: not unoptimized (opt-level `s` plus selective 2/3 overrides), but it ran with debug assertions and overflow checks, no LTO and no wasm-opt. That is a constant factor on the 63 % wasm share (estimated 10-25 % of it), not a 100x explanation.

## 2. Host import calls and the clock

- Every one of the 24 jco trampolines runs through `_lowerImportBackwardsCompat`, which builds `[...arguments].slice(1)`, `{ args, params }` debug objects and a cloned task meta, and then the per-import `_trampolineN` creates another `AsyncTask`, a subtask, a global task meta, enters and exits the task. `_trampoline23` is `wasi:clocks/monotonic-clock#now`, a synchronous parameterless leaf.
- Profile windows 32/42 s (10.5 s each): `_lowerImportBackwardsCompat` 611/631 ms, `AsyncTask` 354/444, `_withGlobalCurrentTaskMeta` 305/330, `createSubtask` 235/253, `clearCurrentTask` 171/179, `Waitable` 128/118, `_trampoline23` 98/110, shim `now` 213+129 / 236+142: about 2.2-2.4 s of 10.5 s, i.e. 22-27 % of the worker. No function of the host shim `🟨️.js` (operation-allocation, operation-progress, log, now-ms, operation-clock-us) appears among the top 28, so the clock import is by far the dominant host call.
- Call rate: the shim `now` costs about 0.35 us per call, so 340-380 ms per window is about 1 M clock reads per 10 s, 100 k/s: with about 100 polls/s that is about 1 000 clock reads per poll, about one per 8 us of guest work. This matches "1 000+ silent units per turn" of `📓️profile-1212.md`.
- Who reads the clock per unit (unstrided; `StepContext::now_us` and the executor's `InstantDeadline` are already strided by `ClockStride`):
  1. `guest_turn_executing_us()` (`⚛️reactor/🔄️turn/⏱️turn-execution-and-poll-entry/⏱️execution.rs`), called through `quiet_slice_open` once per iteration of the typed-operation continuation loop (`🌀️poll-kernel-turn` line 102), the restored-document loop and command ingress: one real host clock read per unit.
  2. `publish_mounted_typed_operation_pump` took `std::time::Instant::now()` for every publication unit for a trace that only prints when `SEMIO_STROKE_TRACE` is set.
- What drives 200-500 polls per turn: the worker drive loop (`📨️message-handler`) re-polls while the guest answers `more-work` with nothing for the host; each poll is one guest turn that runs the quiet loop until `QUIET_TURN_SLICE_US = 8 000` is spent. So polls per crossing = guest busy time / 8 ms (4.6 s / 9 ms = 511 polls). It is a symptom of the unit volume, not of pacing: the 2 ms `SHARD_TURN_DRIVE_YIELD_SLICE_MS` makes every 8 ms poll yield one MessageChannel macrotask (100-125 per second, under 2 % of the worker). Coarser slices would hand back about 1-2 %, at the price of host-input latency, so they were left alone.

## 3. Root causes, ranked by estimated share of the 31 s (worker about 100 % busy)

| rank | cause | share | status |
| --- | --- | --- | --- |
| 1 | Guest unit volume (retained-stock fold: 20+ `flowEvalTick`/`flowEvalResolve` ops of about 100 k units each, 8 us per unit in wasm vs 0.1 us natively) | about 55 % (the wasm share net of the codegen cost) | not addressed here; see Next |
| 2 | Host clock read per unit through the jco task machinery | 22-27 % | fixed three ways (below) |
| 3 | Debug assertions + overflow checks (+ no LTO, no wasm-opt) in the component | 6-15 % | policy fixed for debug assertions and overflow checks; LTO and wasm-opt untouched |
| 4 | Drive/poll pacing, page pump | under 3 % | no change |

Expected effect after a component and support rebuild: about 20 % from the clock (fewer calls and 6x cheaper calls) and 6-15 % from the checks, so about 31 s to 19-23 s. The 5 s budget needs the unit volume (rank 1) cut by another 4x; that is the next work item.

## 4. Fixes

1. **Schema-first runtime-check table** (`runtimeChecks` in the profile policy schema, one row per target key; `RuntimeChecks` definition; `checks` in `PolicyPlan`). Prototype native, descriptor and browser-module keep debug assertions and overflow checks on; `prototype-component`, `component-lean` and all release keys have them off. TS planner/verifier and the Rust twin read the same table; golden vectors regenerated from the TS planner (44 Rust render rows, 5 consumption rows). **Needs a component rebuild** (the selectors change the cargo profile of every wasm32-wasip2 prototype component).
2. **Strided turn-execution clock**: `guest_turn_executing_us()` reads through a `ClockStride` (calibration kept across turns, begun at every poll's own real start read; the poll end still reads for real so the accumulator is exact). A quiet loop costs at most one real clock read per about 512 us of work, never one per unit. **Needs a component rebuild.**
3. **No clock read for a disabled trace**: `stroke_trace_enabled()` is read once per thread and the publication pump only takes `Instant::now()` when it is on. **Needs a component rebuild.**
4. **jco clock leaf rewrite** (`rewriteJcoClockLeaf`, applied by `rewriteJcoComponentFactory`, so every materialization site gets it): the core import of `wasi:clocks/monotonic-clock#now` calls the shim directly (`() => toUint64(now())`) instead of the task-wrapped trampoline. The rewrite refuses an unknown trampoline shape (jco upgrade) instead of silently keeping the slow path, and is idempotent. Verified against the served `semio_hub_procedural_component.js` (exactly one wiring site). **Needs a support rebuild** (the materialization step re-transpiles the unchanged component, so the clock rewrite alone does not need the wasm rebuilt).

## 5. Tests

- TS `🎚️mode/🦀️profile/🧪️tests/🟦️.ts` (new test `runtime checks follow the authored table...`, driven by the language-agnostic `🔣️runtime-checks.json`; TOML parsed independently with `@iarna/toml`; verify refuses a flipped flag): 24 pass. `📥️consumption` 27 pass (its one failure, `isolated bridges retire redundant profile declarations`, is an ENOENT of a dashboard Cargo.toml in the snapshot, not related); `regular-wasi-lean`, `pass-partition`, `browser-lean`, `hub-lto-link` pass; `⚙️arguments` and `profile-precedence` fail in the snapshot with "a test reached the live repository store" (environment, not related to this change).
- **NOT RUN (capacity starvation: the 2 GB request waited 12+ min behind 4 other waiters with negative spare memory, then was cancelled):** the three Rust tests below were written test-first and desk-checked against `ClockStride`, never compiled. Run them next: `repo capacity run --memory=2000 -- repo test-rust "semio-plugin-reactor-turn-tests::execution_clock_reads::tests"` and `repo test-rust "semio-repo-build-profile::tests::..."` (crate `🎚️mode/🦀️profile/📦️packages/🦀️rust`), one at a time with `CARGO_INCREMENTAL=0`.
- Rust twin test `the_runtime_checks_follow_the_authored_table` in `🎚️mode/🦀️profile/🧪️tests/🦀️rust/🦀️.rs` (same JSON), plus the regenerated golden vectors (`the_selectors_follow_the_typescript_policy...`).
- Rust law `guest_turn_execution_reads_the_host_clock_once_per_stride_not_once_per_call` (`⚛️reactor/🔄️turn/🧪️tests/🪜️clock-reads/🦀️.rs` with `🔣️.json`, mounted in the companion crate `semio-plugin-reactor-turn-tests`): 20 000 calls inside one poll cost at most 64 real reads, readings never decrease, the settled accumulator equals the span between the poll's first and last real read.
- TS `🌐️browser-bundle/🏗️materialization/🧬️jco-module-rewrites/🧪️tests/🟦️.ts`: 5 pass (lowering, u64 value, idempotence, untouched without clock, refusal of unknown shapes, factory composition).

## 6. Files changed

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json`
- `…/🎚️mode/🦀️profile/🟦️.ts`, `…/🦀️profile/🦀️.rs`
- `…/🎚️mode/🦀️profile/🧪️tests/🟦️.ts`, `🔣️runtime-checks.json` (new), `🦀️rust/🦀️.rs`, `🦀️rust/🧫️fixtures/🔣️.json`, `📥️consumption/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️turn-execution-and-poll-entry/⏱️execution.rs`
- `…/⚛️reactor/🔄️turn/🧪️tests/🪜️clock-reads/🦀️.rs` and `🔣️.json` (new), `…/🧪️tests/🧿️companion/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧬️jco-module-rewrites/🟦️.ts` and `🧪️tests/🟦️.ts` (new)

## 7. Rebuild needed

- **Component** (procedural, and every other wasm32-wasip2 prototype component): items 1-3 change the cargo profile and the guest code.
- **Support** (browser bundle materialization, re-transpile of the component JS): item 4. If the coordinator rebuilds the component, the support step that re-transpiles it picks item 4 up in the same pass.

## 8. Next (not done)

- Measure the unit count per op natively through the same reactor path (not the preview-eval library) to see why 100 k units per `flowEvalTick`/`flowEvalResolve` are needed: that is the 4x still missing for 5 s.
- Candidate extra levers for prototype components, untested: `wasm-opt -O1` on the stripped component (`optimized: []` today), thin LTO for the lean key, opt-level 2 for the remaining `s` packages on the typed-operation path.
- Other unstrided per-unit clock sources if a post-fix profile still shows `now` above 5 %: `timed` ledger in `preview-eval/⏱️hop-pacing` (two reads per phase call; fine per tick, wrong per unit) and `Instant::now()` in `close_instance_step`/`shutdown_step`.
