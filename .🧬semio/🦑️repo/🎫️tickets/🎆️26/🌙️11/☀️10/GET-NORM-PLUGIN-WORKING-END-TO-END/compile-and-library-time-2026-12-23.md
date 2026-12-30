# EN 1996 proof run: the library binary and the compile time (read only, 23 December)

Runs: baseline `20261223T043858301Z-92197-iqoz0s` (22.6 min), proof `20261223T061833249Z-3527-mjj6qu` (25.9 min, both patches).

## Editor library binary: 112 s against 60 s
- Not the splitting: `test-split-runner.py` splits only `integration` binaries of editor and viewer crates; the library binary ran unsplit.
- Not the patches: the same proof binary run again alone (768 MB booking, load 9 to 12): 38 passed in 65.6 s; `every_unit_declares_all_it_reads` 2.1 s; `every_grip_of_every_entity_kind_…` 58.1 s, next 35.8 s.
- So 112 s was the load of the machine at 07:38 to 07:40, when other booked jobs ran beside it (two audit scripts of 1024 MB, a typecheck, `rustB-audit`, `repo cache gc` of the unit cache). The per-test times of the proof run itself were not printed, so this is the remaining explanation, not a measurement of that moment.
- No runner change. One test is 58 of 65 s, so splitting this binary would gain at most a few seconds.

## Compile: 19 min 22 s against 13 min 37 s
| | baseline | proof |
| --- | --- | --- |
| units compiled (fleet, here) | 65 (46, 19) | 80 (29, 51) |
| fleet unit time, median | 22 s | 38 s |
| local unit time, sum / longest | 1,674 s / 309 s | 2,906 s / 204 s |
| fleet attempts that fell back (infrastructure) | 11, 429 s waited | 32, 1,460 s waited |
| of these: execution deadline 30 s / offer preparation | 4 / 7 | 21 / 11 |
| offload declined | 5 | 13 |

Unit times are the `miss` rows of `.cache/b/r/m/u/x/p871e8.jsonl`; waited times are summed over parallel units and are not wall time.

- 15 more units: the patches changed shared crates once.
- More fallbacks: the main loss. A release `cargo check` of 3,000 MB ran beside the run from 07:22 to 07:34; how much of the difference it explains cannot be separated.
- The last units to finish are local test harnesses of the large crates: artifact 204 s, `regenerate_en1996_example_assets` 180 s, editor integration 159 s, viewer 103 s, editor library 88 s. They run in parallel.

## Cheap gain for the next 13 norms: none proven
1. `regenerate_en1996_example_assets` is a bin with 0 tests that `--all-targets` compiles as a harness. Only EN 1996 has such a bin among the norms of the frozen tree, so there is nothing to gain elsewhere.
2. `NORM_FLEET_FIRST=off` for `test-large` (environment only). It would avoid the 30 s deadlines of cheap units (21 in the proof), but the EN 1995 small run of 07:00 had it off and still fell back 45 times (28 in offer preparation) against 4 fleet units. Not recommended without a comparison on a known norm with the machine otherwise idle.
3. Keep other booked builds off the machine while a norm compiles. Effect not measured.
4. The durable remedy for the 30 s deadlines is `offload-slow-fleet-keeps-cheap-units.patch`, already in the pause order.

No change to `norm-frozen-build.sh` or the runner.
