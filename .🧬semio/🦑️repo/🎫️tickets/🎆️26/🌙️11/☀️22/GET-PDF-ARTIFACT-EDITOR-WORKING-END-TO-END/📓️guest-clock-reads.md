# Guest clock reads (shard worker profile, 1550 page PDF open)

## Finding

`ClockStride` (`🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🪜️stride/🦀️.rs`) already strides every `StepContext::now_us` / `should_yield` read, so `original_job_clock` itself is not read per iteration. The ~28% came from two sites that bypassed it, one per clock import:

| Import | Site | Reads |
|---|---|---|
| `semio:framework/pure#operation-clock-us` | `TypedOperationGrant::expired` (`⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`) called raw `(grant.clock)()` once per typed-operation unit, `TYPED_OPERATION_UNITS_PER_TURN` = 256 per turn | up to 256 per turn (~24 k/s at 94 turns/s) |
| `wasi:clocks/monotonic-clock#now` | `ReactorExecutor::run_until_deadline` and `ColdFutureExecutor::run_until_deadline` (`⚛️reactor/🧵️executor/🦀️.rs`) called `Instant::now() < deadline` per executor unit (64 per pass, two executors per turn) | up to 128 per turn |

(The remaining per-turn reads, `with_turn_execution` two per guest poll, drive entry/exit readings and `TypedOperationGrant::turn`, are O(1) per turn or poll and were left alone.)

## Host side (jco)

Both clock imports are already lowered synchronously: `browserActorAsyncImports` in `🌐️browser-bundle/📜️script.ts` (schema `asyncImports`, exactly 8 entries) lists only blocking `wasi:io` calls. The per-call `AsyncTask` is the cost of jco's `instantiation: async` / JSPI codegen for every lowered import, which the browser actor requires (schema const `async`). There is no sync lowering to switch on without leaving JSPI, so the guest-side stride is the fix. wasmtime-node-host and the native wasmtime host call the clock as a plain function and are unaffected.

## Design

- New `InstantDeadline` next to `ClockStride` (`🪜️stride/🦀️.rs`, re-exported by `semio_framework_job`): an `Instant` deadline converted once to microseconds on a process-epoch clock (no clock read) and answered through a stride. Overshoot is bounded by `ClockStride::TARGET_READ_INTERVAL_US` (512 µs) plus one unit; a gate always owes its first answer a real reading, so a calibrated stride never answers from a previous turn; a lost clock counts as reached.
- Executors: `PassDeadline` wraps `InstantDeadline` per `run_until_deadline` pass and carries the calibrated stride to the next pass in a thread-local (Drop guard). Two executor passes per turn no longer read per unit.
- Typed operations: `TypedOperationGrant::expired(&mut ClockStride)`; `plugin_continue_typed_operations` seeds a local stride from `cx.clock_stride().recalibrating()` (the turn's calibration, first answer real). Turn deadline semantics are unchanged; the slice deadline is overshot by at most one stride interval plus a unit, documented on the method.
- Expected reads per full turn: 256 + 128 raw reads before; about 20 to 25 per site afterwards (steady stride of ~12 units for 40 µs units).

## Laws / tests

- `🧪️tests/🔬️clock-stride/🦀️.rs::an_instant_deadline_gate_reads_once_per_stride_and_bounds_its_overshoot` (crate `semio-framework-job-clock`): reads at most 1 per 8 checks, overshoot at most 512 µs + unit, first answer after construction is a real read, no clock means reached, real `Instant` cross-check (future deadline not reached, past deadline reached).
- `typed-operations/🦀️.rs::slice_deadline_laws`: `a_full_typed_operation_turn_reads_the_clock_a_bounded_number_of_times` (255 expiry checks, at most 63 reads), `a_typed_operation_slice_reads_once_per_stride_and_overshoots_its_deadline_by_at_most_one_interval` (8 ms slice, 40 µs units: reads at most a quarter of the units, overshoot at most 552 µs), `a_typed_operation_slice_without_a_clock_is_expired`.

## Files

- `🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🪜️stride/🦀️.rs` (`InstantDeadline`)
- `🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🦀️.rs`, `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs`, `🧰️framework/🔨️modules/🧵️job/⏱️context/🪟️facade/🦀️.rs` (re-exports)
- `🧰️framework/🔨️modules/🧵️job/🧪️tests/🔬️clock-stride/🦀️.rs` (law) and its mount, moved from the clock sub-crate (where the file's `StepContext`/value-crate tests never compiled) to the `semio-framework-job` lib root `🧰️framework/🔨️modules/🧵️job/🦀️.rs`; removed from `🕰️clock-identity-and-budget/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧵️executor/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`

## Wasm rebuild needed (not started)

The executor module is compiled into `semio-plugin-actor-host` (`🌐host`) and the reactor into `semio-plugin-reactor-core`, so every plugin wasm that links them needs a rebuild, in particular `stdio-pdf` (`✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf`), plus the generic reactor guests and the browser-bundle guests built from the same reactor.

## Test results (native, one cargo at a time via `repo cargo --store=shared --configuration=prototype`)

Note: runs started with `SEMIO_REPO_SEAL=promote` exited silently without running cargo; they work without that variable.

| Crate | Filter | Result |
|---|---|---|
| `semio-framework-job` | `--lib clock_stride_tests` | 7 passed, 0 failed (includes `an_instant_deadline_gate_reads_once_per_stride_and_bounds_its_overshoot`) |
| `semio-plugin-runtime-ops` | `--lib slice_deadline_laws` | 4 passed, 0 failed (3 new + the existing slice law) |
| `semio-plugin-actor-host` | `--lib executor` | does not compile its test target for reasons unrelated to this change: `PagedBytes` missing from `semio_framework_value` (`📡️backbone/🔗️binding/🧪️tests/🔬️unit-standalone`), `📮️requests/🧪️tests/🔬️unit` 238/245 and `🧵️executor/♻️wake/🧪️tests` 13-18 pass a `RetainedCloneGrant` where the API now takes `&mut RetainedAllocationEffect`. Every error is in a test file; none touches `PassDeadline` or the executor passes. 0 executor tests run. |
| `semio-plugin-actor-host` | `check --lib` | started, not finished in 40 minutes on the loaded host; stopped. The test build above type-checked the lib portion (all errors in test files only). |
| wasm target check of stdio-pdf reactor crates | | not run (not cheap: the native check alone exceeded 40 minutes under host load). |

`semio-framework-job-clock` `--lib` test did not compile before this change either: its mounted `clock-stride` test uses `StepContext` and the value crate, which only the job crate has; the mount moved as listed above.

## Actor-host test fix

`semio-plugin-actor-host` test target (`--lib`) did not compile: `PagedBytes` is exported only as `semio_framework_value::paged::PagedBytes` (not at the crate root), and `RetainedAllocationEffect` now replaces the plain `RetainedCloneGrant` in `close_step`.

Files changed (tests only, under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`):
- `📡️backbone/🔗️binding/🧪️tests/🔬️unit-standalone/🦀️.rs`: `semio_framework_value::paged::PagedBytes::try_from_slice`.
- `⚛️reactor/🧵️executor/♻️wake/🧪️tests/🦀️.rs`: wake-owner `close_step` now runs inside `OriginalJobFixtureCaller::with_effect(grant, |effect| owner.close_step(effect))` via a local `closed` helper; caller retired at the end.
- `🌐host/📮️requests/🧪️tests/🔬️unit/🦀️.rs`: loop uses `close_original_effect_step(cx, demand, |effect| ...)`; the final zero-grant check uses `caller.with_source_effect`.

Test results (`repo capacity run --memory=3072`, `-j 2`, `--lib`): the test target now compiles. 38 tests: 37 passed, 1 failed. The wake/executor tests and the backbone test pass.

Remaining failure: `requests::tests::retained_request_is_send_preserves_original_body_and_requires_funded_close`, assertion at the first close turn: heap observed `(requested 0, released 312)` vs. receipt `(0, 248)`. The receiver reports releasing only the 248-byte `Arc<Mutex<Reply>>`; a further 64 bytes are physically freed inside the same caller turn (largest single release 248). Same result with `close_original_effect_step` and `close_original_source_effect_step`. `📮️requests/🫴️retained/🦀️.rs` is unchanged since 2026-06-04, so the cause is either an unaccounted 64-byte release in the receiver or harness bookkeeping freed lazily by the fixture caller; not yet isolated (needs a per-allocation trace).

### Root cause of the 64 bytes (2026-12-08)

A temporary per-call heap observation around `receiver.close_step` alone (removed afterwards, test and `HeapWitness` restored byte-identical) showed that the 312 bytes are released inside `close_step` itself: `(requested 0, released 312, largest 248)`, while the receipt reports `(0, 248)`. The fixture port is not at fault.

The receiver held its reply in `Arc<std::sync::Mutex<Reply>>`. On every pthread target (macOS here; std selects `sys/sync/mutex/pthread.rs`) `Mutex` is a lazily boxed 64-byte `pthread_mutex_t`, allocated on the first `lock`/`try_lock` and freed when the `Arc` drops. Futex targets (Linux, Windows) have no such block. The 248 quote `shared_retirement_allocation_bytes::<Mutex<Reply>>()` could therefore never name the hidden block, so the receipt under-reported by a platform-dependent amount. A genuine receiver under-report, not a harness artefact.

Fix (`📮️requests/🫴️retained/🦀️.rs`, receiver only, test untouched): the reply now sits in a private allocation-free `Lock<T>` (`AtomicBool` + `UnsafeCell`, RAII guard, no poisoning), and the release quote is `shared_retirement_allocation_bytes::<Lock<Reply>>()`. Receipt and allocator are now equal on all platforms.

Verification status: NOT yet run green. After this change the `repo cargo` door started refusing every cargo invocation with "Cargo runs only through the native repo binary" (the sealed build implementation, promoted by someone else at 05:59:14, rejects `cargo` in the script path while the installed native binary `~/.local/bin/versions/neutral-112537/repo` from Dec 6 does not take it). It reproduced on every retry (about 8 runs, with and without `repo capacity run`), and only `SEMIO_REPO_SEAL=promote` could move the seal, which this task forbids. Last pre-block counts (before the fix): 38 tests, 37 passed, 1 failed. Rerun `--lib` once the seal or the native binary is fixed; expected 38/38.
