# Requester turn performance (2026-11-28)

## Measured root causes (browser, requester worker, build of 09:57)

Tooling: `guest-turns-tools/guest-turns-probe.mjs` (per-crossing log) and the new `import-count-probe.mjs` (counts every lowered guest import by name inside the requester worker, printed every 10 s from inside the worker).

1. Crossing log (330 s, React 6018): steady state is NOT many small turns. After every extension answer the guest runs 2 to 4 silent crossings (`(none) ev=0 more-work`, no effects, no events) of 4.2 to 4.9 s each (9.5 s when two merge). Crossings of ordinary work are 1 to 130 ms. So a delivery is about 14 s (3 x 4.7 s) and the brep delivery plus its tick about 85 s (about 18 such crossings). The 1 ms interactive lane wall is not in force inside them.
2. Import counts inside one 10 s window of the same state: `operationClockUs` 2.2 M calls, `wasi:clocks/monotonic-clock#now` 1.05 M calls, `nowMs` ~1 k, everything else a few thousand (`stderr write` 2 147 in total). 21 M `operationClockUs` plus 9.9 M `monotonic now` in the first 110 s. Every guest clock read is one jco async task plus subtask, which is the 25 % the CPU profile shows. A strided clock would read about 2 000 times per second; 220 000 per second means the reads do not go through `ClockStride`.
3. Source: the per-unit readiness check of every original work loan reads the raw clock import, not the stride:
   - `⏱️context/🦀️.rs` `with_original_effect_at` (`ready=move||retirement||now().is_some_and(..)`), the core wrapper of every retained step, called once per unit of work by `OriginalJobWorkRecipient`;
   - `with_native_encoder_work`, `NativeEncoderWork::lend`, `with_native_retirement` (three closures), `🪙️retirement-pump` (two closures), `🛬️owned` decoder loan (`ready`);
   - the tool-run member fold deadline (`⏯️tool-run/👥️member-owners-and-visitors`, `default_now_us()` per call), which is the `monotonic-clock#now` class.
   `StepContext::should_yield` itself was already strided (512 us); the loans bypassed it.

## Changes

- `🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🪜️stride/🦀️.rs`: `ClockStride::recalibrating` (keeps calibration, first answer is a real reading) and `ClockStride::before_deadline` (strided deadline test).
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs`, `🪙️retirement-pump/🦀️.rs`, `🛬️owned/🦀️.rs`: every loan readiness closure reads through a `ClockStride` seeded from the step's own stride (`NativeEncoderWork` gained a `stride` field).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/👥️member-owners-and-visitors/🦀️.rs`: member fold deadline strided.
- Applied by `apply-strided-ready.py` (ticket folder).
- Laws: `🧪️tests/🔬️clock-stride` new `a_detached_work_loan_reads_the_clock_once_per_stride_and_still_sees_its_deadline` (fixture `🪜️clock-stride-law.json` key `detachedLoan`: 20 000 units read at most 400 times, a passed deadline is seen within 4 096 calls); generation3d app law `a_resumable_phase_answer_costs_the_requester_a_bounded_number_of_clock_reads` in `🔁️extension-round-trip` (registered in `🧪️tests/🧫️fixtures/🔣️.json`, sha updated by hand because `repo tools exec bun` was broken by a concurrent TS syntax error): serves 6 synthetic `done:false` phase answers per node, counts logical-clock reads between two extension answers and asserts at most 2 000.

(Results, numbers and probe outcome: see the sections below once measured.)

## Status at hand-over (not finished)

- Done: root cause for the clock share (above), fix written (apply-strided-ready.py applied), two laws written (not yet run green: every compile of `test-generation3d-app-laws` died on ENOSPC or concurrent edits; my retry loop `app-laws-one.sh` was stopped on the coordinator's request).
- Not done: native run numbers (before/after), requester rebuild, probes `perf1`/`full`, the viewer-mount investigation of row 1, name-section policy (task 3: `strip` for role `component` is `symbols` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts` lines 58 and 71; changing it needs the consumption fixture `🧪️tests/📥️consumption/🔣️.json` and a fleet-wide wasm rebuild, so it was left alone).
- Open root cause: the browser shows each silent post-delivery crossing is a full 2 000 000 fuel turn (about 1 clock read per fuel unit, 4.7 s, no events). The clock fix removes the import cost (about 25-35 %) but not the volume of work units. Which loop spends 2 M fuel per turn is not identified (no name section); the run job (`🧵️preview-eval/⏯️tool-run/🦀️.rs` step_value: parses status+eval JSON every step, never consumes fuel while waiting) and the per-hop `host_with_session` rebuild plus `retire_cold` in `⏱️tick-and-resolve` are the leading suspects. Next step: run the phase-cost law with its printed per-step wall time, then profile natively with `xctrace` (samply is not installed) or rebuild with names.
- Run with: `sh app-laws-one.sh NAME a_resumable_phase_answer` once run 36 has compiled (retry loop included, `--law-filter` selects the law).
