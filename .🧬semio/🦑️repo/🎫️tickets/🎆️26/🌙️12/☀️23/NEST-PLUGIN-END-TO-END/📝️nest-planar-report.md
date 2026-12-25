# nest-planar report: foundation, facade and 2D engine

Code: `✏️s/🔌️plugins/🪺️nest/Cargo.toml`, `⚙️engine/🏛️foundation`, `⚙️engine/◻️planar`, facade `⚙️engine`.

## Verdict

The engine is complete in features and passes its tests. All measured speed targets pass. **The quality target is missed**: none of `swim`, `shirts`, `trousers` gets within 2 % of the published best in 60 s.

## How to run

`<check>` = `cargo <cmd> --manifest-path ✏️s/🔌️plugins/🪺️nest/Cargo.toml` with `-j 2` under `engine.lock` (plain cargo, nightly-2026-07-20, private target dir). `repo cargo` was not used: its lock updates on this workspace waited over 10 minutes.

## Evidence (re-run after the second round, 2026-12-23 ~23:10)

| Command | Result |
| --- | --- |
| `test -p …-foundation -p …-planar --lib --test behaviour --test properties` | 3 + 8 + 11 + 8 passed, 0 failed (7 long laws ignored) |
| `test -p …-planar --test properties -- --ignored long::` | 6 passed |
| `… -- --ignored export_layouts`, then `🧪️tests/🔮️oracle/🐍️.py` (Shapely) | 64 layouts, 754 placements, 0 findings |
| `check -p semio-s-plugin-nest-engine --target wasm32-unknown-unknown` (facade with spatial) | finished, no errors |

## Speed (`test --release --test bench -- --ignored --nocapture`)

Measured on an **Apple M6** (the contract names M4), load average 3 to 15 from other sessions. Single thread.

| Target | Limit | Measured | |
| --- | --- | --- | --- |
| First valid layout, 100 irregular parts | 20 ms | 12 ms | pass |
| Collision query, 1000 placed parts (`PlanarNester::collisions`) | 5 µs | 0.51 µs | pass |
| Amendment to next live frame, 100 parts | 16 ms | worst 1.1 ms (1000 parts: 6.8 ms) | pass |

## ESICUP (density %, gap to published), after the second round (~23:10)

| Instance | Published | First round, 60 s, 1 thread | **Now, 60 s, 1 thread** | Now, 20 min, 3 threads | 2 % target |
| --- | --- | --- | --- | --- | --- |
| swim | 79.83 | 72.69 (−8.9) | **73.15 (−8.4)** | 74.67 (−6.5) | **missed** |
| shirts | 90.92 | 85.89 (−5.5) | **86.50 (−4.9)** | 87.33 (−4.0) | **missed** |
| trousers | 92.62 | 89.30 (−3.6) | **89.40 (−3.5)** | 89.42 (−3.5) | **missed** |
| albano (check) | 89.82 | 86.91 | 86.70 | | |
| jakobs1 (check) | 89.26 | 86.53 | 88.65 | | |
| shapes0 (check) | 69.98 | 63.49 | 64.31 | | |

Gaps here are relative (points divided by the published value). Published values are sparrow records at 20 min on 3 threads; the 20-minute column is the like-for-like budget, so the gap is real and not a matter of time. The three 20-minute runs ran concurrently, under load from other sessions. Single 60 s runs vary with load; differences under about 0.5 points are not meaningful. Sources and licences: `🧫️fixtures/🏅️esicup/README.md`.

## Second round: what each step gave (60 s, 1 thread; swim / shirts / trousers)

| Step | Result | Gain (points) | Kept |
| --- | --- | --- | --- |
| 1. On failure keep the least overlapping state: up to 3 strikes back to it, then up to 4 continuations with two parts swapped | 73.14 / 86.45 / 89.36 | +0.45 / +0.56 / +0.06 | yes; problems of ≤ 32 parts use 2 and 2, because 3 and 4 slowed their convergence |
| 2. Disc surrogates first and bounded; exact edge test only for spots that still look worth it | 73.13 / 86.58 / 89.35 | ≈ 0; evaluations per second +21 % (swim) to +60 % (trousers) | yes, for throughput |
| 3. Lanes split the items of one attempt and merge moves | 8 threads: 68.64 / 85.32 / 88.98 against 72.82 / 85.52 / 89.21 with independent lanes | negative | no, reverted |

Stopped by the rule (two steps in a row under 0.3 points). Still open: independent lanes give almost nothing beyond one thread, and `trousers` stalls at 89.4 with any budget, which points at the move set (rotations are only 0°/180°, no swap or multi-part moves during separation) rather than at speed. Untried.

## What works

- Parts with holes, lines, arcs and Béziers; quantity, priority, value, rotations (fixed, step, list, free), mirroring, grain, material, thickness, spacing, allowed stock, groups, minimum grade.
- Rectangular and irregular sheets with holes, defects, grade zones, margins, quantity, cost, remnants.
- Spacing, kerf, four objectives, part-in-hole, common-line cut length, guillotine (rectangular sheets only, refused otherwise), four start corners, work limit (bounds improvement only; every pending part is still placed), seed.
- Constructive start, guided local search with compression, sheet elimination, portfolio lanes; same result for any thread count.
- `amend` (drag, drop, pin, unpin, unplace, restore), `replace_problem`, `encode`/`restore` with identical continuation, `verify` (separate exact code path, also gates every published best), `nearest_valid`, `collisions`, cut length/pierces/order (hole contents first), remnants.

## Not done or weaker than it sounds

- Quality target (above).
- Time limit is the caller's job; the engine only counts work units.
- Free rotation samples 24 angles plus local perturbation.
- A part may stick out of a sheet by at most 1e-4 mm (absorbs accumulated contact gaps).
- Guillotine improvement is reconstruction in other orders, not an optimal cutting algorithm; groups are excluded from value-objective swaps.
- Common-line cutting shares only axis-parallel edges.
- wasm32 determinism is by construction (own trigonometry and random numbers); no test compared native and wasm outputs.
- Clippy still reports a few style warnings (argument counts, one complex type).
- IO (SVG, DXF, CSV, reports) belongs to the 2D artifact.

## Density round 3 (Sparrow comparison)

Supersedes the 60 s / 1 thread values above: swim 75.42, shirts 87.76, trousers 89.55, albano 87.37, jakobs1 89.04, shapes0 65.07. Only jakobs1 is within 2 % of the published value. Differences, changes and per-change numbers: `📝️nest-density-comparison.md`. 20 min and 8 thread runs were not repeated.

After the changes: unit, behaviour, property and 6 long laws pass; oracle 64 layouts, 0 findings; wasm32 check of foundation and planar passes; 100 parts first layout 12 ms, collision 0.515 µs, amendment 10.4 ms (100 parts) and 11.7 ms (1000 parts) worst, all under limits. The 100-part amendment was 1.09 ms in the previous round; the cause of the rise was not investigated.

## Crate split for the release source boundary

`semio-s-plugin-nest-planar` was at 3810 active lines (limit 4000). Problem, shape, compiled model and collision moved to `semio-s-plugin-nest-geometry` (`⚙️engine/🔷️geometry`); planar re-exports them, so its API is unchanged. Now planar 2870 and geometry 957 active lines. Tests and wasm32 check of the facade pass.

Open: the worst 1000-part amendment exceeds the 16 ms target on a loaded machine (load about 11): 19.7 to 54.9 ms split, 17.4 and 24.0 ms unsplit, so it is not shown to come from the split. It was 6.84 ms before density round 3 and 11.7 ms after it; the finer refinement is the likely cause (not verified). 100 parts stays under (7.6 to 14.1 ms).

## Amendment latency fix

Profile with 1000 parts: `search.amend` rescanned every part (5–9 ms), one round of 8 relocations took 9–13 ms (also the 1 → 10 ms rise with 100 parts), the two publishes 3–6 ms. Now `amend` queues only the edited part and what it covers, and a slice does `200 / parts` relocations (1 to 8). Construction was already left to `step`.

Worst amendment to next live frame, three runs at load about 14: 100 parts 1.95–2.13 ms, 1000 parts 8.2–15.0 ms (under 16 ms). At load about 70 the 1000-part figure was 15–41 ms. The benchmark now asserts both sizes. Tests, 6 long laws and the facade wasm32 check pass.

swim 60 s, 1 thread: 74.75 % sliced against 74.31 % with 8 relocations per slice, back to back at load about 8. The earlier 75.42 % was not reproduced on this loaded machine (about half the evaluations per second).
