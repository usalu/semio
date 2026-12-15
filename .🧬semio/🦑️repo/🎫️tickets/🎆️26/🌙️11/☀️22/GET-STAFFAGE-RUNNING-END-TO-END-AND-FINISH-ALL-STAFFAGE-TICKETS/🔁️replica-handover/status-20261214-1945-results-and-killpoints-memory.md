# Status 2026-12-14 19:45: test results and the killpoints memory leak

Authoritative until a newer `status-*` file appears in this folder. The diff and bases to apply are `handover-20261214-194025-*` (this folder).

## Test results on the current tree

| Run | Result |
|---|---|
| Engine crate (`test-engine12`, 18:5x tree) | 148 passed, 0 failed, 11 ignored |
| Engine crate (`test-engine13`, after m12's TS and tiers edits) | 148 passed, 0 failed, 11 ignored |
| Tiers Rust crate (`test-tiers4`, merged tiers files) | 28 passed, 0 failed |
| TS set (`test-ts14`, merged materialise): retirement-lift 8, older-copy 5, stale-base 5, stale-ring 9, retired-puts 6, retired-restart-flush 1, rebaseline 11, race 52, echo-revert 2, absent 1, deleted-put 4, tiers TS 364 | all passed, 0 failed |
| `killpoints` | failed once in `test-ts14` at the 3072 MB ceiling (no assertion failed); passed alone 4/4 before and after the fix below |
| Store-gate TS tests after the probe fix (probe 8, gate 10, shared-verdict 13) | 31 passed, 0 failed |
| Update-pin (`daemon --lib update::`, `test-pin4`) and engine again (`test-engine14`) | still queued in the scheduler behind other jobs; a fresh status file follows when they land (the previous `test-pin3` passed 5, 0 failed) |

Earlier red runs (`test-pin2`, `test-ts10/11/12/13`) were caused by files being replaced mid-run: tiers files by m12 (genuine edits adding `ANCESTRY_POLICY_V1`, which I wrongly restored over once and then merged properly) and `materialise` by m12's 18:57 put.

## killpoints: what grew to 3 GB, the fix, before and after

Cause: `probeStoreAccessV1` (store-gate `🔌️probe`) keeps one Worker thread per store root in a module-level map and never ends it. The replica probes the store on open and on publish. `killpoints` opens a fresh temporary store for every kill iteration (about 200 iterations over four sweeps), so each iteration left two probe threads (each a full JS runtime, one event-loop descriptor, one blob URL). Production has one store root per process, so it never showed there. The JS heap stayed flat (about 110 MB); the growth was native thread memory.

Evidence (scratch copies in the session scratchpad, live tree untouched; in-process RSS after a forced GC per iteration):

| | before | after |
|---|---|---|
| RSS growth per kill iteration | about 25 MB, linear | flat |
| RSS at iteration 1 / 25 / 45 | 246 / about 900 / 1367 MB | 204 / 481 / about 570 MB |
| RSS at iteration 116 | about 3137 MB, stopped at the 3072 MB ceiling | about 590 MB |
| RSS at the end (iteration 204) | not reached (killed) | 590 MB; sampled peak 808 MB |
| open descriptors (event loops) per world | +2 each, 10 to 24 over 8 stores | plateau at 12 |
| RSS growth per created world | 20 to 80 MB | about 3 MB |
| unmodified test through the runner | stopped at the ceiling in 5 of 7 runs; the 2 clean ones peaked at 2.92 GB | 3 of 3 passed, 41 to 45 s, no kill |

Note on the runner-level number: `/usr/bin/time -l` around `repo tools exec bun -- test` reports about 1.9 to 2.1 GB even for a 3-second one-test file (echo-revert 2.10 GB, absent 1.85 GB), so that figure is a floor of the tooling and not the test process. A forced GC per iteration in the harness did not change it either (1.94 and 2.09 GB), so no harness change was made.

Fix (code, no assertion touched): `store-gate/🔌️probe/🟦️.ts` ends the least recently used idle probe thread before it creates one beyond `maximumIdleProbeWorkers` (policy value 4 in `store-gate/🧬️schema/🔣️.json`), never ends a thread whose probe is still blocked (the next caller must share it), and shares one blob URL per worker source. Tests added in `🔌️probe/🧪️tests/🟦️.ts` with data in its fixture: twelve distinct roots never hold more than the bound, and a blocked probe's thread survives that pressure. The existing consent-prompt, stalled and shared-blocked-probe tests still pass.

## The impact of my own pieces on memory

`storedShasV1` and `historicV1` do not raise the peak: with my TS pieces 2.92, 3.36, 3.27, 3.37 GB; without `storedShasV1` call sites 3.28, 3.31, 3.27 GB; also without `historicV1` 3.29 GB (all through the runner, all at the ceiling because of the probe leak above).
