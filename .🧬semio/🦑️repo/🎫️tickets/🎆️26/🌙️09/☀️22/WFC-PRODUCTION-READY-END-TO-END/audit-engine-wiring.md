# WFC Engine Wiring Audit

Date: 2026-12-14. Scope: read-only audit of the WFC engine crate and its five artifact editors. No source files were edited and no repo-modifying git commands were run. `cargo test` was not run.

Path prefix used below: `✏️s/🔌️plugins/🀄️wfc/` (abbreviated `wfc/`). Engine = `wfc/⚙️engine/`, artifacts = `wfc/🗿️artifacts/`.

## 0. Summary

- The shipped solve path of all five artifacts runs one component: `semio_s_plugin_wfc_engine::job::WfcJob` (chronological backtracking, own propagation, own entropy heap, own trail, own checkpoint format). The job crate depends only on the `foundation` package (`wfc/⚙️engine/💼️job/📦️packages/🦀️rust/Cargo.toml`).
- About 25 of the engine's 40 modules have zero call sites from artifacts or from the job. This includes the restart/budget/cancel-aware solver `search`, `repair`, `nogood`, `prop_ac3`, `prop_ac4`, `heuristics` (as used by the job), `beam`, `evolve`, `parallel`, `chunk`, `hierarchy`, `serial`, and the `solver_grid*` / `solver_graph` solvers.
- No artifact schema or UI exposes any solver setting (heuristic, propagator, backtracking/restart, repair, sampler, budget, retries, cardinality or connectivity). Only seed, pattern size, symmetry count, periodicity, ground, and tile weights are user-editable.
- Contradiction is a silent verdict with no retry. A hard instance that exceeds the 60 s headless lifetime budget gets a generic refusal string.
- Robustness: no `todo!`, `unimplemented!`, `.unwrap()` or `panic!` in non-test engine code. There are 70 `.expect(` calls, mostly state-machine invariants, and 34 of them are in the job. There are zero `#[ignore]` tests.

## 1. Engine feature x artifact matrix

Artifact columns are the five artifacts. "Used" means a direct `engine::`/`wfc::`/`semio_s_plugin_wfc_engine::` reference in the artifact's non-test Rust (counts from grep, including the `wfc::` alias), or a call into the job.

| Engine module (package) | On shipped path? | bitmap | grid2d | 2d-box (◻️2d) | grid3d | 3d | Notes |
|---|---|---|---|---|---|---|---|
| job (`💼️job`) | Yes | used (57) | used (55) | used (41) | used (55) | used (51) | the only solver used |
| ids, model, bitset, domain (foundation) | Yes | used | used | used | used | used | data types, transitively via job |
| topology (foundation) | Yes | - | - | used (13) | - | used (13) | GraphTopology |
| extract (lattice) | Yes | used (17) | - | - | - | - | `extract_2d`, `Extract2dConfig` |
| symmetry (lattice) | Yes | used (13) | - | - | - | - | `Transform2d`, `SymmetryGroup2d` |
| grid2d (lattice) | Yes | used (16) | used (21) | - | used (6) | - | Grid2dTopology, Stencil2d |
| grid3d (lattice) | Yes | - | - | - | used (14) | - | Grid3dTopology |
| tiled (lattice) | Yes | - | used (4) | - | used (4) | - | TiledModelBuilder |
| weights (foundation) | Yes | used (entropy) | used (1) | - | used (1) | used (1) | WeightTable |
| error (kernel) | Yes (types) | - | - | - | - | - | error types only |
| heuristics (foundation) | No | - | - | - | - | - | used only by `search`, `beam`; job has its own heap (see M5) |
| propagate (foundation) | No | - | - | - | - | - | used by `prop_ac3`, `search`, `beam`, `nogood`, `oracles` |
| soft (foundation) | No | - | - | - | - | - | used by `beam`, `evolve` |
| sample (foundation, `ValueSampler`) | No | - | - | - | - | - | only mapped in `search/batch`; job uses its own `WfcSampler` |
| prop_ac3, prop_ac4 (kernel) | No | - | - | - | - | - | job has its own arc revision |
| nogood (kernel) | No | - | - | - | - | - | used only by `search` |
| trail (kernel) | No | - | - | - | - | - | job has its own `Removal` trail |
| beam (kernel) | No | - | - | - | - | - | |
| constraint, constraints_card, constraints_conn (kernel) | No | - | - | - | - | - | no cardinality or connectivity constraint reaches an artifact |
| diag, outcome, flow (kernel) | No | - | - | - | - | - | outcome types (`UnsatReport`, `ContradictionReport`) not produced on path |
| search (solve) | No | - | - | - | - | - | `solve`, `solve_cancellable`, `Budget`, `RestartSchedule`, `CancelToken` all unused |
| repair (solve) | No | - | - | - | - | - | |
| evolve, parallel, chunk, hierarchy, serial, solver_graph (solve) | No | - | - | - | - | - | |
| solver_grid2d, solver_grid3d (lattice) | No | - | - | - | - | - | `solve()` of solver-grid-2d not called by grid2d artifact (only doc references) |
| sparse3d, motif (lattice) | No | - | - | - | - | - | |
| oracle (test-only), oracles | No (test) | - | - | - | - | - | `oracle` is a dev-dependency |

Solver settings, mapped to what the engine implements, what the job does, and what the artifacts expose:

| Setting | Engine support | Shipped job | Schema exposes | UI exposes |
|---|---|---|---|---|
| Observation heuristic (MRV / weighted entropy) | `heuristics::ObserveHeuristic` with `Mrv` default and `WeightedEntropy` (`wfc/⚙️engine/🧭️heuristics/🦀️.rs:12-18`) | hardcoded min-entropy heap (`job/🔁.../🦀️.rs:24-33`, `:187` find_slot) | no | no |
| Value sampler | `sample::ValueSampler` (`🎲️sample/🦀️.rs:11-14`) | `WfcSampler`, default `WeightedRoulette` (`job/🧭.../🦀️.rs:108-113`) | no | no |
| Propagator choice (AC-3 / AC-4) | `prop_ac3`, `prop_ac4` | own arc propagation, not selectable | no | no |
| Backtracking / restart on contradiction | `search::RestartSchedule` (`🔍️search/🦀️.rs:28-60`) | chronological backtrack, unbounded (`job/🌊.../🦀️.rs:96-133`) | no | no |
| Backtrack budget | `search::Budget.max_backtracks` (`🔍️search/🦀️.rs:50-54`) | none; only lifetime 60 s / 100 M fuel per host site | no | no |
| Repair | `repair` module | none | no | no |
| Cancellation token (solver-level) | `search::CancelToken` (`🔍️search/🦀️.rs:99`) | framework context cancel only | no | no |
| Max attempts / retries | none in job | none | no | no |
| Weights | `WeightTable` | tile weights (grid2d, 2d-box, grid3d, 3d); bitmap derives from frequency | tile weight: grid2d, ◻️2d (`minimum: 0`), grid3d, 3d; bitmap none | weight edit: grid2d, ◻️2d, grid3d, 3d (`change-tile-weight`); bitmap none |
| Symmetry | `symmetry::SymmetryGroup2d` | bitmap only; count 1..8 takes a prefix of a fixed 8-element order (`bitmap/…/💡️inferences/🦀️.rs:87-100`) | bitmap `symmetry` 1..8 (snapshot schema) | bitmap change-model dialog (`bitmap/…/✏️editor/🎭️modes/…/🖼️input/🦀️.rs:143-146`) |
| Cardinality / connectivity constraints | `constraints_card`, `constraints_conn`, `constraint` | none | none (`connect-slots` in 2d-box is slot-graph editing, not a solver constraint) | none |
| Pattern size, periodic input, ground | `extract::Extract2dConfig` | bitmap only | bitmap `patternSize` 2..5, `periodicInput`, `ground` | bitmap change-model dialog |
| Periodic output / wrap | `grid2d::Boundary`, `grid3d` | yes | grid2d `periodicX/Y`, grid3d `periodicX/Y/Z`, bitmap `output.periodic` | periodic toggles (grid2d, grid3d, bitmap) |
| Seed | job `Operation` seed | yes | all five (`seed`) | seed change mutation (all five) |
| Checkpoint resume | `job::WfcRestore`, `MAX_CHECKPOINT_BYTES` | yes | bitmap request `checkpoint` (`bitmap/…/🦀️.rs:44`) | not user-facing |

Keyword sweep of all artifact JSON schemas (non-test): `heuristic`, `attempt`, `retr`, `backtrack`, `repair`, `cardinal`, `propagat`, `sampler`, `budget`, `timeout`, `restart`, `nogood`, `hierarch`, `chunk`, `evolve`, `constraint` produced zero hits. The `propagat` hit is a description in an inference schema. The `connect` hits are slot-graph mutations (`connect-slots`, `disconnect-slots`), not solver constraints.

## 2. Solve path robustness

### 2a. Contradiction behaviour (what happens today)

1. A propagation wipe-out sets `contradiction` (`wfc/⚙️engine/💼️job/🌊️job-propagate-backtrack-and-checkpoint/🦀️.rs:96-106`, `detect`).
2. `detect` pops one decision and backtracks to it (`backtrack_one`, same file `:108-133`). The candidate is removed from that node's domain and propagation resumes. This is single-level chronological DFS.
3. When the decision stack is empty, the job faults with `wfc-unsatisfiable` (`wfc/⚙️engine/💼️job/🚦️job-run-and-interactive-job/🦀️.rs:67-68`).
4. Hosts convert that into a verdict, not an error:
   - bitmap: `self.contradiction = true` (`wfc/🗿️artifacts/🖼️bitmap/🔨️modules/🏠️host/💡️inferences/🦀️.rs:564-566`), and the child end at `:716-717`.
   - 2d-box: `enter_contradiction` returns the prior entropy map with a verdict (`wfc/🗿️artifacts/◻️2d/🔨️modules/🏠️host/💡️inferences/🦀️.rs:403-416`). Its test "an unsatisfiable spec still commits a verdict" is at line 58 of the test file.
5. There is no restart, no alternate seed, no repair, and no conflict explanation. The engine's `UnsatReport` and `ContradictionReport` (`wfc/⚙️engine/🏁️outcome/🦀️.rs:30-38`) are not produced on the shipped path.

### 2b. Timeouts and cancellation

- Each artifact's headless site sets `lifetime_budget_us: 60_000_000` and `lifetime_fuel: 100_000_000` (bitmap `…/🦀️.rs:913-917`; 3d `…/🏭️factory-and-solve/🦀️.rs:72-74`; grid3d `…/🦀️.rs:825-827`; 2d-box `…/🦀️.rs:845-848`). Per-step budgets: bitmap 4,000 µs and 4,096 fuel; 3d and grid3d 250,000 µs and 65,536 fuel (schema inference files, bitmap `🧬️schema/💡️inferences/🦀️.rs:46-53`, grid3d `:31-32`, 3d `:47-48`).
- When the lifetime is exceeded, the framework refuses with `headless original lifetime deadline exhausted` (`framework/…/🧵️job/🏃️headless/🎟️caller/🦀️.rs:98,146`). The host returns this as a plain `Err(String)` (for example bitmap `…/🦀️.rs:920-921`). It is not a typed "budget exhausted" verdict, and it is indistinguishable from other faults to the user.
- Progress: yes. Preview publications at a cadence of 16 units or 16 ms (job protocol constants), `SearchPulse` events (`Collapsed`, `Discarded`, `Solved`, `Unsatisfiable`), a `progress()` helper (bitmap host `:315`), and checkpoints every 64 units (`CHECKPOINT_INTERVAL`).
- Cancellation: yes, checked each step in the job (`wfc/⚙️engine/💼️job/🚦️job-run-and-interactive-job/🦀️.rs:77, 94, 97`) and in the bitmap host (`:622, 681`). The cancelled outcome maps to a string error such as `bitmap-inference-cancelled`.
- The headless entry point is synchronous. `run_headless_supervised` drives up to 2,000,000 loop iterations on the calling thread (`framework/…/🏃️headless/🦀️.rs:444-456`). Every artifact passes a no-op supervisor `|_job| None` (bitmap `:917`, 2d-box `:849`, grid3d `:829`, 3d `:76`), so nothing in the solve closure can interrupt it except framework cancellation. Whether the production caller is off the UI thread is not verifiable from the engine. The framework ActionBus route must be checked.
- The engine offers no worker or async handle. The `WfcJob::advance_one` and `step_value` interface is non-blocking and fuel-sliced. It is only used by the interactive fill tool.
- `search::CancelToken` and `solve_cancellable` (`wfc/⚙️engine/🔍️search/🦀️.rs:99, 466`) exist but are unused on the shipped path.

### 2c. Panic and unwrap inventory (non-test engine code)

- `todo!`: 0. `unimplemented!`: 0. `.unwrap()`: 0.
- `panic!`: 3, all in `🧿️oracle/🧰️step-context/🦀️.rs:86, 101, 107`. The oracle crate is test-only.
- `unreachable!`: 5. `assert!`/`assert_eq!`: about 45 counting `debug_assert!`.
- `.expect(`: 70, of which 34 are in the job.

Ranked by reachability from user input:

1. Restore path, reachable from the bitmap inference request's `checkpoint` bytes (bitmap host schema `:44`, length check `:231`). `take()` is bounds-checked and returns `Result` (`wfc/⚙️engine/💼️job/🔄️restore-job-state-and-resume/🦀️.rs:196-202`). But state accessors use `expect` and one `unreachable!`: `:243-244`, `:284`, `:286`, `:352`, `:361`, `:364`, `:387`, `:429-430`. Adversarial checkpoints are not fuzzed (no fuzz target found). Needs fuzzing.
2. Job assertions reachable from the host lifecycle: `retirement_seed` asserts `retirement_ready()` (`wfc/⚙️engine/💼️job/🧩️job-struct-and-preview/🦀️.rs:50`, and restore `:123`). `WfcJob::new` asserts `initial_domains` length (`:77`). The hosts pass `None`, so this is invariant-protected, but it is a public constructor.
3. Job invariant `expect`s on cursors and state (about 34): `job/🔁…/🦀️.rs` lines 125, 151, 163, 199, 216, 258, 269; `job/🌊…/🦀️.rs` lines 27, 49, 52, 60, 67, 74, 93, 114, 152, 244, 255; `job/🚦…/🦀️.rs` lines 39, 62, 242; `job/🧩…/🦀️.rs:215`. Each is a state-machine invariant, not data-driven, but a logic bug panics the host.
4. Model assembly: `wfc/⚙️engine/🏗️model/🦀️.rs:307, 330` (`PatternSet::from_words(...).expect`). Shape is computed internally, so low risk.
5. Weights: `wfc/⚙️engine/⚖️weights/🦀️.rs:30-32` (`with_reference_columns` asserts) is pub but only called from the model builder with matched lengths.
6. Off-path (reachable only through unwired solver APIs, but public): `search` `unreachable!` at `:296, 365, 370, 395`; `search` `expect` at `:222, 353, 472, 531`; `beam` `:108, 133` (`partial_cmp().expect("score is never NaN")`); `evolve:81`; `nogood:102`; `heuristics:27`; `symmetry:43`; `sample:25, 31, 43`; `trail:69`; `flow:68, 74`; `topology:206, 229`; `oracles:78`; `parallel:45`; `domain:128`; `prop_ac4:141`. Wiring `beam`, `evolve` or `nogood` as-is would expose NaN-score panics.

No user-facing `panic!`, `unwrap`, `todo!` or `unimplemented!` was found on the shipped path.

## 3. Tests

- `#[test]` functions: 308 in 41 unit-test files (`🧪️tests/🔬️unit/🦀️.rs`), plus `🧪️tests/🧮️model-vectors` and `🧪️tests/🔬️grid-job-drive`.
- `#[ignore]`: 0 in the engine.
- Property-based tests (`proptest`, `quickcheck`): 0.
- Tests per module, highest first: `search` 26, `job` 23, `symmetry` 15, `solver-graph` 14, `domain` 13, `bitset` 13, `nogood` 11, `model` 11, `prop-ac4` 5, `repair` 5, `parallel` 5, `heuristics` 5, `beam` 6, `evolve` 4, `chunk` 4, `hierarchy` 4, `prop-ac3` 3, `ids` 3, `outcome` 0 (no test folder), aggregator roots 0 (by design).
- Gap: every test on the job path covers only the job. The tests for `search`, `repair`, `nogood`, `beam` and `evolve` are green but unrelated to any artifact, so the shipped solve path has no test of the wiring between the artifacts and the search/restart/repair stack. Nothing exercises `search::RestartSchedule` or `Budget` end to end.
- Differential oracle (`🧿️oracle`, `🔮️oracles`) exists and is test-only.

## 4. Ranked gaps

### Blocker

B1. Shipped solve path bypasses the engine solver stack. Artifacts call only `job` (plus data types). The job crate depends only on `foundation` (`wfc/⚙️engine/💼️job/📦️packages/🦀️rust/Cargo.toml`). The job reimplements propagation (`job/🌊…/🦀️.rs:24-96`), the entropy heap (`job/🔁…/🦀️.rs:24-33`), trail and checkpoints. About 25 modules (see the matrix) have no artifact call sites. The advertised engine capability is not what users run.

B2. No restart, backtrack budget or repair on the shipped path. Search is unbounded chronological DFS (`job/🌊…/🦀️.rs:96-133`). The only bound is the 60 s / 100 M fuel headless lifetime (see 2b). Hard specs end in a refusal string, not a verdict. The engine already provides `search::RestartSchedule` (`🔍️search/🦀️.rs:28-60`) and `Budget.max_backtracks` (`:50-54`), both unused.

### Major

M1. No solver setting is exposed in any schema or UI. `WfcJobConfig` has one field, `sampler` (`job/🧭…/🦀️.rs:135-137`), and every host calls `WfcJobConfig::default()` (bitmap `:419, 422`, 2d-box `:389, 392`, and the equivalent sites in grid2d, grid3d and 3d). Users cannot select heuristic, propagator, sampler, restart, repair, budget, retries, cardinality or connectivity. Only seed, pattern size, symmetry count, periodicity, ground and tile weights are editable.

M2. Contradiction is a silent verdict with no alternative and no explanation (2a). The `UnsatReport` and `ContradictionReport` types exist but are not produced on the shipped path.

M3. Budget exhaustion is indistinguishable from other failures. The 60 s lifetime produces a generic refusal string (2b). Partial progress is not returned as a typed result.

M4. Headless solve is synchronous with a no-op supervisor (`framework/…/🏃️headless/🦀️.rs:444-456`; artifacts pass `|_job| None`). The caller thread is unverified and may block the UI. Cancellation depends entirely on the framework token. Action: confirm the ActionBus route runs the solve on a worker, or add a supervised worker entry point.

M5. Duplicated and divergent logic. Min-entropy selection lives in the job (`job/🔁…/🦀️.rs:24-33`) while the tested `heuristics::select_unresolved` with `ObserveHeuristic` (`🧭️heuristics/🦀️.rs:12-18, 38`) is unused on the shipped path. The sampler enums `job::WfcSampler` (`job/🧭…/🦀️.rs:108-113`) and `sample::ValueSampler` (`🎲️sample/🦀️.rs:11-14`) are mapped only in `search/batch` (`🔍️search/🏃️batch/🦀️.rs:52`). This breaks the single-source rule and the "repeated code close together" rule.

M6. Checkpoint restore accepts user bytes without fuzzing (2c item 1). The state-machine `expect`s and `unreachable!` on restore are reachable from the request's `checkpoint` field.

M7. Engine modules shipped as public API but unused by any artifact: `search`, `repair`, `nogood`, `prop_ac3`, `prop_ac4`, `beam`, `evolve`, `parallel`, `chunk`, `hierarchy`, `serial`, `solver_grid2d`, `solver_grid3d`, `solver_graph`, `sparse3d`, `motif`, `flow`, `soft`. Either wire them or remove them from the public surface (greenfield: no compatibility needed).

### Minor

m1. Zero-weight semantics are unspecified. The 2d-box schema allows `weight` minimum 0 (`◻️2d/…/📸️snapshot/🔣️.json`). The engine accepts 0 (`WeightTable::new` rejects only negative or non-finite values). Job entropy returns 0 when `sum <= 0` (`job/🔁…/🦀️.rs:27-29`), and weighted roulette can still select a zero-weight pattern if it comes first (`job/🔁…/🦀️.rs:232-250`). Zero weight should mean "never sampled" or be rejected in the schema.

m2. Invariant `expect`s and `assert`s on the path (2c items 2 to 5). Low risk, but they panic the host.

m3. Off-path NaN-score `expect`s in `beam`, `evolve` and `nogood` (2c item 6). These will matter once wired.

m4. Job `WfcJobConfig` has no budget, restart, heuristic or propagator fields, so the job cannot grow those without an API change. Consider a versioned config struct before the schemas are written.

m5. No property-based tests, and `outcome` has no test folder. Consider adding proptest-style tests for domain and propagation invariants, and an end-to-end test per artifact that asserts the exact solver used.

m6. Two solve routes exist for the same bitmap inference (`solve_with_job` and the interactive `WfcJob` fill tool). Confirm they share one code path.

## 5. Verification limits

- Static read of Rust, JSON schemas and host code. The `cargo test` suite and the TypeScript side were not run or read in depth.
- The caller thread of `solve_with_job` in production (M4) was not verified; the ActionBus route is in the framework.
- `unwrap` count was re-checked with a fixed-string grep. An earlier regex pass reported 7; the fixed-string pass found 0. The 0 figure is used here.
