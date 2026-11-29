# Interpreter throughput

## Result

`artifact_create kind=s.note.note` does NOT yet answer successfully inside the unchanged 210 s `INSTANCE_OPEN_WALL_BUDGET`. It now answers (typed `BUDGET_EXCEEDED`) at 212 s after 20 completed turns and 8.14 G fuel; the previous binary reached 12 turns and 5.39 G fuel in 177 s. End to end that is 38.7 M fuel/s against 30.5 M fuel/s (1.27x), per turn 10.5 s against 14.75 s (1.4x). The core loop alone is much faster (synthetic mix 115.6 M fuel/s, see below), but the remaining wall time is not the loop.

## What changed

- `🧠️interpreter/🏗️instance/▶️invocation/🚀️burst/🦀️.rs` (new): `burst::run` executes plain instructions (nop, drop, local/global get/set/tee, memory.size, all constants, i32 arithmetic/compare inline, every other numeric through the shared evaluator, in-bounds loads/stores) back to back on hoisted machine state (operand stack, locals, pc, body slice) and stops, without executing, before anything that needs the ledger, a stack growth or a refusal. The single-instruction path then decodes that instruction again, so every diagnostic and charge is the original one.
- `🏗️instance/🦀️.rs`: `Fuel` (owed units, window, stride). Pure work is granted in windows of at most 1 024 units and posted in one `consume_fuel`; `unit`/`bytes` replace `pay_work`/`pay_work_bytes` on the hot control, call and return paths, and every retained-item charge settles first. `recycle_vector` takes the `Fuel`.
- `🏗️instance/▶️invocation/🦀️.rs`: `advance_scalar` drives the burst, uses `Fuel` for plan bookkeeping (`progress` now includes owed units); `close_returned_frame`, `admit_defined_frame`, `admit_memory_instruction` (now over the operand stack only) take the shared pieces.
- `🏗️instance/▶️invocation/🧭️control/🦀️.rs`: block/branch/select/plan steps pay through `Fuel`.
- `🧱️core-types-and-module-model/🦀️.rs`, parser: `ControlTable` (sorted vector, binary search) replaces the `BTreeMap` of block bounds.
- Tests: `🧪️tests/🔬️throughput/🦀️.rs` (registered in `🔬️laws`), fixture `🧪️tests/🧫️fixtures/🏎️throughput.json` (language neutral: module hex, export, argument, expected result, `minimumFuelPerSecond` 50 M). Laws: windowed posting equals per-instruction posting for calls, if/else, loops, br_if, loads and stores, and both agree with Wasmtime; the interpreter sustains the floor.
- The interpreter crate was split concurrently by another agent (`semio-plugin-interpreter-instance`); my files live in the new crate.

## Measurements

| | fuel/s |
|---|---|
| Synthetic call/if/loop/load/store mix (`🏎️throughput.json`), after | 115.6 M (best of 3, loaded host) |
| Real guest, old binary (whole session) | 30.5 M |
| Real guest, new binary (whole session, 20 turns in 210 s) | 38.7 M |

Tests (`repo cargo ... test -p semio-plugin-interpreter-core-laws`): 25 passed, 0 failed, including the double-release law, the metering, instance-opening, host-import and numeric laws, and both new throughput laws.

## Profile of the new binary (sample, 10 s, activation thread)

Of 3 744 samples on the thread running the open: 57 % `advance_scalar` (interpreter), 30 % `GuestFrozenHistoryCapture::advance` (host post-turn history capture: many small validations, memmove 13 % of it), the rest poll bookkeeping. Inside the interpreter: `burst::run` 33 %, `advance_scalar` loop 12 %, control admit/transfer/plan 30 %, `ControlTable::get` 5 %, calls and returns 10 %.

## Why 210 s is out of reach with the loop alone

Per turn the budget would be about 4 s (a complete open needs on the order of 50 turns at 400 M fuel each), but one turn costs about 6 s interpreting plus 4.5 s host capture. Even an infinitely fast loop leaves the capture above budget. Next leads, in order:

1. Host: the frozen history capture per poll turn (`🖥️host/🔀️post-turn-relay/🏠️native/🌱️projection.rs`, `GuestFrozenHistoryCapture`) costs about as much as the interpreter.
2. Guest: about 280 k instructions per poll that do not shrink with the work done, 18 k polls.
3. Interpreter: block/loop/end/br_if inside the burst, skipping the failed burst attempt after a burst stopped on a control instruction, and a predecoded instruction stream; expected +30 to 60 % on the interpreter share only.

## Open items found on the way

- `repo cargo test -p semio-plugin-interpreter-instance --lib` (runnable now that the crate is split): 7 pass, 6 fail (`control::tests::original_structured_control_matches_independent_vm_and_paid_label_retirement`, `memory::tests::original_small_bulk_memory_coalesces_paid_turns`, `memory::tests::retained_linear_growth_reuses_paid_spare_without_exposing_partial_pages`, `tests::original_core_stack_growth_preserves_paid_receipts_and_guest_semantics`, `tests::returned_frame_quotes_the_exact_next_physical_release`, `tests::prepared_original_core_opening_uses_exact_image_and_private_paid_storage`). The same six fail with the burst disabled and the window forced to 1, so they do not come from the burst or the windowed posting; this crate's in-crate tests had never run (source boundary) and the prepared-image one fails on a `None` unwrap after the crate split. They need their own owner.
- The 210 s probe evidence is `🗑️generated/probe-tp3.txt` (`BUDGET_EXCEEDED` at 212.17 s, 20 turns, 8 135 303 334 fuel); the binary is `🗑️generated/semio-os-mcp`.

## 2026-11-29 Control, calls and bulk memory inside the burst

### Result

Real note guest, `artifact_create kind=s.note.note`, unchanged 210 s budget: still answers `BUDGET_EXCEEDED` (212.5 s), now after 27 completed turns and 10 614 963 490 fuel (previous binary: 20 turns, 8.14 G): 49.96 M fuel/s end to end against 38.7 M (1.29x). Synthetic mix (`🏎️throughput.json`): 160 to 178 M fuel/s (was 115.6 M). 80 M fuel/s end to end is NOT reached and cannot be reached by the interpreter alone: in a `sample` of the activation thread (8 s, 30 s into the open) `advance_scalar` holds 1 321 of 3 363 samples (39 %), 91 % of that inside `burst::run`; the other 61 % is the host (frozen history capture 26 %, `resolve_native_instance_origin` and poll bookkeeping the rest). Estimated interpreter-only rate on the guest: 10.6 G / (212.5 s x 0.39) = about 128 M fuel/s. Even an infinitely fast interpreter would cap the open at about 82 M fuel/s end to end until the host share drops.

### What changed (all under `🧠️interpreter/🏗️instance/▶️invocation/🚀️burst/`)

- `🦀️.rs`: `run(core, module, used_limit, fuel_limit) -> (instructions, fuel)`. Besides the plain instructions it now runs, with the exact fuel the single-instruction path posts: `block`/`loop`/`if` (label births served from the pool), `else`/`end`/`br`/`br_if`/`br_table`/`return` (quick one-unit transfer, general transfer with label retirement and pool recycling), `select`, `call` and `call_indirect` into defined functions (frame admitted from the pool for `work_units(copied bytes)`), the returned-frame closing, `memory.fill`/`memory.copy` on memory 0 (2 + `work_units(len)`), `trunc_sat`, and inline i64 arithmetic, comparison, rotation, `clz/ctz/popcnt`, `wrap`/`extend`.
- `🧭️control/🦀️.rs` (new): `open`, `transfer`, `close`, `call`. Every one checks its whole paid sequence BEFORE mutating (pool class room for every recycle, `PoolMove::Recycle` for frame vectors, no stack growth, no birth, enough window fuel) and otherwise leaves the instruction unexecuted for the single-instruction path, which then produces the exact retained charge, plan or diagnostic. So a failed burst attempt costs one opcode inspection, and the "failed attempt after each control instruction" lead is moot: control no longer fails.
- `▶️invocation/🦀️.rs`: `advance_scalar` grants the whole window to the burst (`fuel.grant(cx, u64::MAX)`), limits instruction count and fuel separately (a branch retiring labels is one instruction but several units, exactly as before).
- `🏗️instance/🦀️.rs`: `INSTANCE_SOURCE` includes the new file.

### Laws

- Language-neutral fixture `🧪️tests/🧫️fixtures/🧭️burst-control.json` (generator `burst-control-fixture.py` in this folder, pure Python with its own reference arithmetic): nested typed blocks, `br_table`, `br_if`, `select`, `if`/`else` with results, a loop label with a parameter, `return` from inside an `if`, direct and indirect calls with locals, `memory.fill`/`memory.copy`, i64 mixing; 7 cases with expected results.
- `semio-plugin-interpreter-core-laws` `throughput::structured_control_and_calls_post_the_same_fuel_whatever_the_window`: each case agrees with Wasmtime and the fixture and posts the same total fuel at 1, 3, 17 and 1 000 000 instructions per call.
- `semio-plugin-interpreter-instance` `tests::burst::burst_control_matches_the_single_instruction_path_exactly`: the same module run under the trace capture (forces the single-instruction path with window 1) and at 1, 5, 1 000 000 per call has identical result, posted fuel, admitted instruction count and retained ledger snapshot.

### The six failing in-crate tests (fixed: they were stale, none hid an interpreter bug)

All six asserted the pre-pool or pre-work-only metering; the README contract (plan bookkeeping, pooled frame return, `memory.copy/fill` are work only) is the truth.
- `prepared_original_core_opening...`: the slice grant copied at most 1 024 bytes but `CoreInstanceOpening` alone is larger now (pool arrays); the slice is `size_of::<CoreInstanceOpening>() + 1024`. This was the `None` unwrap.
- `returned_frame_quotes_the_exact_next_physical_release`: with the pool the return never needs a release, so the callee never parked in `returning_frame`; the test fills the control and local pool stacks at depth 2 so the next release is physical.
- `original_core_stack_growth...`: pool slots are stacks of vectors; the retained bytes are `stack backing + pooled vector capacities`, the cancelled variant retires frames without pooling, and releasing a 34-deep pool needs more close steps.
- `original_structured_control...`: runs under `trace::capture` (the plan/continuation law belongs to the single-instruction path); a blocked grant (no items, no copy) must retain nothing and the continuation must advance; `live` after closing equals the pooled bytes.
- `original_small_bulk_memory_coalesces_paid_turns`: bulk moves are work only, so a blocked grant no longer stops them; narrow grants still split on stack births.
- `retained_linear_growth_reuses_paid_spare...`: the in-place extension is only partial when the admitting turn is copy-limited too (grant `maximum_copy_bytes: 1024`).
Result: `repo cargo ... test -p semio-plugin-interpreter-instance --lib` 14 passed; `-p semio-plugin-interpreter-core-laws` 26 passed; `-p semio-plugin-interpreter --lib` 8 passed.

### Source boundary

`semio-plugin-interpreter` now passes source admission (the split into `semio-plugin-interpreter-instance` already moved the instance and invocation layer). The instance crate is at 31 of 32 files, 214 190 of 262 144 bytes, 3 284 of 4 000 lines: the next added file needs a split first (candidates: move `📞️host` or `💾️memory` into their own crate).

### Next leads

1. Host (not mine): frozen history capture 26 %, `resolve_native_instance_origin` (HashMap of 32-byte keys rehashed per poll, about 14 %), poll session and relay bookkeeping. With the interpreter at about 39 % of the open, these decide whether 80 M fuel/s is reachable.
2. Interpreter: a predecoded instruction stream (LEB operands decoded once), `ControlTable::get` (6.5 % of the interpreter, one binary search per block open) and one limit compare per instruction are the remaining wins; expected 1.5x to 2x on the interpreter share only.
3. The first probe run of this binary produced no reply within 595 s while another build and `sample` ran on the host; the repeat answered in 212.5 s. Treat 595 s as host contention, not a regression.

Evidence: binary `🗑️generated/semio-os-mcp-b2` (built 2026-11-29 06:39 with the final burst, `semio-plugin-interpreter-instance` rlib 06:07).
