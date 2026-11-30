# 🏰️ Institution diagram open: settle turns and step cost (2026-11-29)

Test: `registered_real_world_institution_diagram_opens_edits_saves_and_reopens_like_the_reference_readers` in `semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests`. Native, debug, every run through repo cargo and the memory gate (each build 30 to 60 minutes under load). Temporary traces (per-step wall census in `📥️natural-file/🦀️.rs`, per-action census in `advance_pack_export`) are removed again; the sample log lives in the scratchpad, not in the repository.

## 1. Stall or budget? Budget.

Per-step census of the natural-file import job (steps, stage, wall, work), failing run with the 1,024-turn limit:

| stage | steps | units | note |
| --- | --- | --- | --- |
| Decode (stage 1) | about 640 | 375,264 work units | 185 intake turns, rest in the first settle turns |
| Encode = Pack export (stage 2) | about 3,660 (steps 640 to 4,300) | 5,673,213 fuel units (16.5 per decoded byte) | about 2,800 units per step, stable from first to last step (no growth, no stall) |
| Publish (stage 4) | reached at step about 4,300 | | |

- Progress per step is constant (2.2 to 3.6 thousand units per step, capped at `max_work_units_per_step` 4,096). There is no livelock and no fault: no `fail()` was ever raised. The settle loop stopped at turn 1,024 with the job in `Publishing` (`term=true`), i.e. at the very end of the Pack export; "maintenance empty false / close owner Begin" in the refusal text is just the unfinished operation.
- With the limit lifted to 8,192 the test passes completely (open, edit, append-only Save, lopdf page checks, reopen): open settles in **1,045 turns** (185 intake), reopen in **1,130** (saved file, same decoded volume). Copy 149.6 MB of 157.1 MB. The old limit `512 + 512 per MiB of file` = 1,024 was 2 percent (open) and 10 percent (reopen) short.
- Why the file-size term is wrong: the dominant stage is the Pack export, whose fuel is proportional to the **decoded stream bytes** (343,228 here, 648,725 file bytes), not to the encoded file.

## 2. Does a step do unbounded work? No, but debug steps are long.

- A step is capped by fuel (4,096 units) and the Pack export loop by `PACK_EXPORT_ACTIONS_PER_STEP`; per-action work is at most 256 codec events. The debug test run measured 47 actions per step on average (about 190 microseconds per action) and one action up to 6.6 ms (35x the mean).
- In the native debug test about 38 percent of the Pack export steps took 8 to 13 ms wall (the other steps were under 8 ms) on a host running other cargo builds; decode steps also reach 24 to 78 ms occasionally. The in-step clock does not tick against wall time (the loop kept running past its own half-step slice for 9 to 13 ms), so the step bound is the fuel cap, which is calibrated for an optimized build. The test harness has no overrun ledger, so these steps are not quarantined natively; the same fuel in a debug or slow wasm build is the mechanism behind four consecutive 8 ms steps and `job-session.terminal-fault`.
- Not changed: lowering the Pack export per-step fuel or the 256-event batch needs a measurement on the browser build (not available here); the 8 ms ceiling is unchanged. Recommended follow-up: measure the browser step time per stage and, if the Pack export exceeds 8 ms, cap its fuel per step by the measured microseconds per unit (the single 6.6 ms action suggests one codec event, probably the deflate block flush, is the heaviest unit).

## 3. Fix

`🧰️harness/🦀️.rs` of the registered-edit tests: the turn limit is derived from the decoded stream volume (the stage that decides the turns), replacing the file-size constant.

`turns = 512 + ceil(21 x decoded / (4,096 units per step x 2 steps per turn))`

- 21 units per decoded byte is the measured 16.5 with the 1.25x allowance used for the copy bounds; 4,096 is the contract's step cap; 2 steps per turn is the measured minimum (slice 11: two decoder steps per turn; the Pack export ran two to four).
- 512 base covers the non-Pack stages (under 200 turns measured).
- Institution diagram: limit 1,392 against 1,045 open and 1,130 reopen. A stall is still caught by the idle-turn detector of the settle loop; the limit only bounds a slow but progressing import, now proportional to what it has to do.

Verified with the command of the task (result in section 5).

## 4. Thesis failure (`media_in_of_the_bachelor_thesis_opens_edits_and_saves_incrementally`)

Not run (another agent owns it). The same mechanism is plausible but not proven: "cold pair ingress requires bounded terminal close before teardown" is the drop-time assertion of an app torn down while its import is still in flight, which is exactly the state after a failed settlement (in this very test the failing run spent 2,708 of 5,208 profile samples in `close_registered_fi…` closing the unfinished import). The thesis has 20x the decoded volume (slice 13: 27.8 MB decoded), so a constant or file-size-based turn budget there runs out first, and the first panic (the settlement or output ceiling refusal) is then followed by the teardown assertion. To confirm: read the first panic of that run for `did not settle within … host turns` or `decoder retained … output bytes`; if it is a turn refusal, the same `real_world_turn_limit(decoded)` applies; if it is the 33,554,432-byte output ceiling it is the separate retained-output issue of slice 13.

## 5. Result

See the final line of this file.

`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --manifest-path …/📖️pdf/Cargo.toml -p semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests registered_real_world`: **2 passed, 0 failed** (site plan open 203 / reopen 227 settle turns, institution diagram open 1,045 / reopen 1,130 against its limit of 1,392). The reverted tracing code is not part of this run.
