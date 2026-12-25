# 📝️ nest-spatial: 3D nesting engine

Crate `semio-s-plugin-nest-spatial`, `✏️s/🔌️plugins/🪺️nest/⚙️engine/🧊️spatial`. No dependency but the nest foundation; `serde_json` for tests.

## Commands

Plain `cargo` (nightly-2026-07-20) from outside the repo, own target dir, `-j 2`, under `engine.lock`, with `--manifest-path ✏️s/🔌️plugins/🪺️nest/Cargo.toml -p semio-s-plugin-nest-spatial`. Machine: **Apple M6**, not the M4 the targets name.

| Claim | Command | Result |
| --- | --- | --- |
| Tests | `test --release --lib`, filter `tests::` | 41 passed, 6 ignored (benches and export) |
| Third-party oracle (trimesh + python-fcl) | `export_layouts --ignored` with `NEST_SPATIAL_OUT`, benches with `NEST_ORACLE_DIR`, then `uv run 🧪️tests/🔮️oracle/🐍️.py <dir>` | 52/52 layouts valid |
| Compiles for wasm32 | `build --release --lib --target wasm32-unknown-unknown` | ok |
| Clippy | `clippy --lib --tests` | 0 errors, a few style warnings |

## API

`SpatialNester::{new, step, amend, replace_problem, live, best, metrics, report, conflicts, encode, restore, set_threads}`, free `verify`, `report`, `nearest_valid`. Pose: translation + quaternion `[w,x,y,z]`. Box parts are centred on their local origin, box containers span `[0,size]`, z up.

## What works

- Box loads: empty maximal spaces. Meshes, cylinders, mesh containers: bit-column voxels; exact tests use a bounding volume hierarchy.
- Search: four lanes, ruin and recreate; for the height objective also an overlap-minimising squeeze (`live.overlapping`, `metrics.overlap` move during it). Same layout for 1, 2 and 4 threads and any step slicing.
- Orientation policies, obstacles, clearance, support ratio, fragile, stackable, max load, max mass, balance, groups, priority, value, unload order, no interlocking, part in cavity, multiple containers, gravity on or off.
- Pins and drags never move; amendments and `replace_problem` continue the run; checkpoint resumes identically.
- `verify` (`🔍️verify`) shares no predicate with the solver; support there is exact (face clipping). A test blinds the solver's clash test and `best` stays valid. Only layouts it accepts are published.

## Speed (release, one thread)

Measured 2026-12-24 on an M6 shared with other sessions (load average about 5).

| Case | Target | Measured | Before |
| --- | --- | --- | --- |
| First valid layout, 200 boxes | < 10 ms | 8.8–9.4 ms in 4 runs | 12.8 ms |
| First valid layout, 50 meshes of 5k triangles | < 500 ms | 339 ms | 335 ms |
| Drag to next frame, 200 boxes | < 16 ms | median 4.6, worst 5.5 ms | worst 13.2 ms |
| Drop to next frame, 200 boxes | < 16 ms | median 4.7, worst 11.8 ms | worst 24.9 ms |
| Drag to next frame, 50 meshes | < 16 ms | median 1.6, worst 4.0 ms | worst 28.9 ms |
| Drop to next frame, 50 meshes | < 16 ms | median 0.2, worst 1.9 ms | worst 71.9 ms |

The first-layout margin is thin: one of about ten runs under higher load took 11.4 ms.

Single `step` work unit: 200 boxes 99th 9.7, worst 11.4 ms; 50 meshes 99th 5.8, worst 18.0 ms. With more than one thread a `step` looks at `should_yield` only between rounds of 16 units.

After a drop, the frame shows the held part and what survived; the rest is placed again over later steps. All parts placed again: 200 boxes median 34, worst 61 ms; 50 meshes median 161, worst 359 ms; 20 drops each, none unrepaired after 2 s.

How: faster maximal-space update; voxel insertion, compaction, squeeze moves and the judging of a new mesh layout are each cut into slices (all in the checkpoint except the judge's cache).

## Fixed on the way

- The solver's triangle test (`penetrates`, `🧱️shape`) called crossing triangles separated, so meshes could overlap inside the search. `verify` kept such layouts out of `best`, but parts went missing: 19 of 20 mesh drops stayed incomplete after 2 s. Regression test: `the_solver_clash_test_sees_every_crossing_the_judge_sees` (4,000 random tetrahedron poses; the oracle confirmed the case that exposed it).
- A body within 0.0001 cell below a voxel boundary was rastered one cell short.

Fill rate, BR1–BR7 style (instances from our own generator after Bischoff & Ratcliff, all orientations, no support minimum, 3 per class, 5 s): mean 88.6 % final, 80–83 % from construction. Not the OR-Library `thpack` files, so not comparable to published numbers.

## Missing or weak

- No wasm test run: native/wasm equality is by construction (no libm in solver paths), not measured.
- The gain of the overlap squeeze over ruin and recreate alone is not measured.
- Compaction runs for mesh and irregular loads only. Box loads already sit on maximal-space corners, so it is skipped for them, pallet rules included.
- Trying more than the minimum corner of a space was not compared.
- Voxel loads have at most 128 levels and lose up to one cell against walls until compacted.
- For meshes the solver estimates support with 12×12 probes; `verify` is exact and rejects what falls short, so such parts are retried or stay unplaced.
- Interlock and unload sweeps for non-box parts are stepped, not continuous.
- Threads are used only after the first construction.

## Crate split (2026-12-24)

- New crate `semio-s-plugin-nest-solid` (`⚙️engine/🔷️solid`): `math`, `problem`, `shape`, `voxels`, `boxes`, `model`. 1338 lines, 7 files, 50 KB. `semio-s-plugin-nest-spatial`: 3049 lines, 10 files, 136 KB (tests not counted).
- Public API unchanged: the modules are re-exported. Added to the `members` of the nest `Cargo.toml`.
- The test hook that blinds the clash test is now the `blind` feature, enabled by the spatial dev-dependency only.
- `#[inline]` on the short public functions of the new crate (release also uses thin LTO).
- Checks: 41 tests pass, 6 ignored; wasm32 release lib builds; clippy 0 errors.

| Benchmark (same loaded machine, one run each) | Before | After |
| --- | --- | --- |
| 200 boxes first layout | 17.3 ms | 9.8 ms |
| 50 meshes first layout | 642 ms | 347 ms |
| 200 boxes drop, worst | 12.3 ms | 11.5 ms |
| 50 meshes drop, worst | 3.0 ms | 3.1 ms |
| 50 meshes drag, worst | 6.3 ms | 8.2 ms |

The first-layout gap is machine load (the baseline ran under heavier load), not a gain.
