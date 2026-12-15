# Elastic shrink: largest fit, not the minimum (2026-12-14)

## Cause
The root request (fixed 3978 MB, `minimumMegabytes` 768) is small by its least need (768 <= `lightLane.maximumRequestMegabytes` 1024). `hostLightLaneV1` admits a small request at `hostLeastNeedV1` = 768 MB, reason `light-lane`, and the ordinary `shrunk` path (`min(need, room)`) never ran for it. The gate printed the plain `admitted` line, which is the line quoted in the report (not `shrunk`).
Second gap: the grant held 768 MB, but `plan.fixedMegabytes` stayed 3978 and `plan.memoryMegabytes` is 0 for a fixed request, so `reserveRootCommandCapacityV1` fell back (`||megabytes`) to the ask (3978) as the granted amount.

## Fix
- `📏️decision/🟦️.ts`: new `topUpHostLaneV1`, called by `evaluateHostCapacityV1` after the lane. A lane admission whose request has `minimumMegabytes` below fixed + least jobs is re-decided alone by the full decision (`evaluateWithoutLaneV1`, host sample with charge and floor, ledger plus the other lane admissions of the round). If that admits the same jobs with more memory, the grant is that amount = min(fixed, spare), never below the minimum. The topped-up part is booked unrealized (`observed` 0) for later requests of the round.
- Rust twin: `📏️decision/🛤️light-lane/🦀️.rs` `top_up_lane`, used in `📏️decision/🦀️.rs` `evaluate`.
- Gate `🎫️gate/🟦️.ts`: the `shrunk` line (en/de) is also written for a `light-lane` admission below the ask (spare shown = granted amount when above the minimum). The plan of a fixed request granted less than its ask carries `fixedMegabytes` = granted amount (`holdHostGrantV1`).
- `🛍️products/🦑️repo/.../host-capacity/🟦️.ts` `reserveRootCommandCapacityV1`: returned `megabytes` is `min(ask, handle.reservedMegabytes)` instead of the ask.
- Warden: no change needed. `grantMegabytes` is the summed `reservedMegabytes` of the grants on the pid, so "above its grant" uses the real grant (768 before: 1068 - 768 = 300 excess; now 2533 covers the 1068 MB working set).

## Tests (new `🧪️tests/📐️elastic-largest-fit/`)
JSON fixture (`🧫️fixtures/🔣️.json`: 6 oracle cases incl. the observed 7037 MB / charge 1228 / floor 3276 -> 2533, ask fully covered, spare below minimum -> 768, boundaries, no-minimum request; a `pair` round), independent Python oracle `🐍️.py`, TS test `🟦️.ts` (5 pass: oracle equality, observed root 2533, pair, gate grant + plan + "2533 of 3978 MB" line), Rust `🦀️.rs` registered as `elastic-largest-fit` in the decision `Cargo.toml` (NOT built: no cargo). I did not capture the red run before the fix; the cause (lane admits at `hostLeastNeedV1`) was read from the code and the first green run gave 2533 where the lane alone gives 768.
The pair case has no fixed oracle for the second root: the decision counts the ramp look-ahead of the earlier grant (second got 1266), so only bounds (768..2533) are asserted.

## Runs (one file at a time, `repo tools exec --light bun -- test`)
149 files under `📏️decision`, `🎫️gate`, `🧪️tests`: all pass except 8 files. None has `minimumMegabytes`, so the top-up is inert there:
- `🎟️lane-loan/🌱️growth.test.ts`, `🦀️cargo-grant/selection-quote.test.ts`: already recorded as failing in `root-grant-gating-dec14.md`.
- `🚦️starvation/🟦️.ts`, `🚦️starvation/🪨️unachievable-head`, `🚧️growth-barrier`, `🛠️install-priority`, `🛤️light-lane`, `🪂️easy-backfill`: their oracles/fixtures still model the old `reserved` barrier that the previous fix removed (an ordinary request now starts beside a head no host state can serve). Not caused by this change; not touched, they need their oracles updated for that rule.
Warden: grant-shelter 6, grant-covers-life 7, victims-and-backpressure 10, main file 83 pass (one failure in the first run, not reproduced on the second).

## Open
- Rust twin and `elastic-largest-fit/🦀️.rs` unbuilt.
- `repo` runs a sealed snapshot of promoted code for some commands; the running repo binary keeps the old decision until rebuilt.
