# WFC engine: scoped solving and speed

State on 2026-12-23 about 07:40. Later sections are the history; this table is current.

## Status

| Item | State |
| --- | --- |
| Scoped API, large-document fixes, `drain_changed`, refusal codes, optimisation | In the shared tree, compiled and tested. |
| Engine tests in the shared tree (dev profile) | engine 3, foundation 78, job 48 (1 ignored: benchmark), kernel 54, lattice 75, oracle 8, solve 71; none failed. |
| Framework `semio-framework-job-headless` | 13 passed, 0 failed, with the step-fuel refusal. |
| Benchmark | Measured before and after; see "Optimisation: before and after". |
| Not run | The five editors' tests (their sessions); tick byte sizes after the optimisation. |

## Job test failures, first notes (cause found later, see below)

- `checkpoint_resume_preserves_preview_sequence`, `..._rng_trail_and_progress`, `minimum_checkpoint_is_exactly_the_fixed_header_and_restores`, `scope::checkpoints_carry_the_scope`: all four restore through `from_checkpoint`, which fails with `...-worker-admission-pending` from `🧰️framework/.../🧵️job/🏃️headless`, even for zero nodes. The new tests restore through `WfcRestore` directly and pass.
- `publication::...cancellation_closes_finished_and_partial_streams_incrementally`: module and test not touched here.
- `disjoint_and_adversarial_graphs_finish`, `every_large_domain_unit_..._watchdog`, `maximum_checkpoint_restore_...`: long step-driven runs that stall. Hypothesis (unverified): the finite cumulative `TEST_SOURCE` stock of `🧿️oracle/🧰️step-context` is used up by preview publications.
- The last test also lacked the new `Scope` stage in its expected list; added after the run.
- No baseline of these tests without the changes of this task exists, so they are not shown to predate it.

## API semantics

- `WfcJob::with_scope(Option<Vec<NodeId>>)`: ids outside the topology are dropped, duplicates removed, order is irrelevant. Only scoped nodes are observed. The job completes when every scoped node is a singleton, propagation is quiescent and no domain is empty. `Some(vec![])` only propagates. `None` is the previous behaviour.
- Set the scope before the first step. On a started or restored job `with_scope` is a no-op for the same scope and panics for a different one.
- `scope()`, `domain_counts()` (shorter than the node count while initializing), `domain(node)`, `entropy(node)` (`Some(0.0)` decided, `None` empty, uninitialized or out of range).
- `activity() -> WfcActivity`: `active`, `wave` (propagation sources since the last decision or preview, at most 256), `contradiction` (only while unresolved), `backtrack` (cells restored since the last contradiction or preview). The two resets on decision and contradiction are new, so headless `advance_one` callers see a current wave.
- `partial_assignment()`: one entry per node, singletons only, all `None` after a failed run. Final once the pulse is `Solved`.
- Result of a scoped run: `terminal_pulse` reports `Solved` for the scope. `commit()` and `take_completed_commit()` return a `WfcCommit` only when every node is a singleton, else `None`. The published completion output is the same JSON as before with `null` for open nodes; parse it as `WfcPartialCommit`.
- Checkpoints: magic `SWFCJ005`. The header carries the scope length, a pin digest and a restriction digest; a scope section follows the observations; every domain is followed by its two weight sums (16 bytes per node).

## Restore refusal

- `WfcRestore` and `from_checkpoint` refuse a checkpoint whose pins or `initial_domains` differ from the ones given. Pin order, repetition and pins outside the topology do not count; `None` equals all-full domains.
- `WfcRestore::with_scope(Option<Vec<NodeId>>)` (new, before the first step) states the job's scope; any other checkpoint scope is refused. Without it the checkpoint's scope is carried, so `WfcRestore::new` and `from_checkpoint` keep their signatures.
- Typed: `WfcRestore::refusal() -> Option<WfcRestoreRefusal>` (`Input`, `Pins`, `Restrictions`, `Scope`); the same `code()` is the published fault detail and the `Err` text (`wfc-checkpoint-pins-mismatch`, ...), readable with `WfcRestoreRefusal::from_code`. No panic path.
- `job.with_scope(other)` on an already restored job still panics (changing the scope of a started job). Hosts must state the scope on the restore instead.
- Not checked: `WfcJobConfig` (heuristic, sampler, restart schedule), apart from the attempt limit.

## Resume determinism

- Cause of the divergence: restore recomputed the per-node weight sums from scratch, while a live run adds and subtracts them, so weighted-entropy ties could break differently.
- Fix: the two sums are stored bit for bit per node and reused. Restore recomputes them only to reject values that are not finite or are off by more than 1e-6 of the model totals (`wfc-checkpoint-domain-invalid`).
- Test: at every quiescent boundary of the uninterrupted run, snapshot, restore, finish; final domains, assignment, metrics, failure and all later checkpoint bytes must be equal. Cases: scoped with backtracking, full solve, unsatisfiable with backtracking, scoped with restarts; 12 seeds each.
- Checkpoints exist only at quiescent boundaries; pausing at any other step resumes from the last one and replays.
- `initial_domains` with a pin outside the restricted domain: that node empties and the job ends unsatisfiable with `contradiction` at that node (fixture cases `pin-outside-the-restriction-*`, not yet run in Rust).

## Speed: review by reading (unmeasured)

Current code, per unit:

- Propagation walks every pattern once per 64-bit word of the domain: `words x patterns` units per arc (256 patterns: 1024 units per arc), and allocates one `PatternSet` per arc.
- Initialization, choice and removal handle one pattern per unit. Pins are scanned linearly per node: `nodes x pins` units.
- The entropy heap is lazy: each backtracked removal pushes an entry, and each stale entry costs one unit to pop.
- Every unit also pays the stage label compare, fuel, cancellation and clock reads in `run`.
- In `step` mode a preview is built and published every 16 units, so units this small make publication a likely main cost.

What `wfc-engine-optimise.py` changes (same removal order, so same seed gives the same result; to be confirmed by the benchmark digests):

- One unit folds a whole arc (bounded to 1024 row words and 64 removals), with one reused support buffer and no per-arc allocation.
- Initialization, weighing, selection, removal and trail undo handle 64 patterns per unit, walking set bits (`PatternSet::next_set`). Pins are sorted once and found by binary search.
- Indexed entropy heap with one entry per node; the `revisions` vector goes away. Adds its own fixture, oracle and Rust test.

Unit counts shrink, so tests that budget an exact number of steps (artifact fill tools) need a look when this lands.

## Resume

1. `sh <ticket>/wfc-engine-bench.sh test <log>` (normal profile, reuses editor builds).
2. `sh <ticket>/wfc-engine-bench.sh bench <log>` for the baseline; keep the `bench` lines.
3. `python3 <ticket>/wfc-engine-optimise.py` from the repository root, then test, then bench. Compare `digest` per case (must be equal) and `median_ms`.

The benchmark profile is the dev profile with `opt-level=3` for the job and foundation crates only, so dependencies are not rebuilt. TypeScript oracles: `repo capacity run --memory=256 -- repo tools exec bun -- test ./🟦️.ts` inside the test folder.

## Files

Under `✏️s/🔌️plugins/🀄️wfc/⚙️engine/💼️job/`:

- Changed: `🦀️.rs`, `🧭️protocol-and-determinism`, `📚️persistent-state-and-materialization`, `🧩️job-struct-and-preview`, `🔁️job-queues-patterns-and-initialize`, `🌊️job-propagate-backtrack-and-checkpoint`, `🔄️restore-job-state-and-resume`, `⏯️restore-job-run-and-interactive-job`, `🚦️job-run-and-interactive-job` (each `🦀️.rs`), `🧪️tests/🔬️unit/🦀️.rs` (two module lines).
- Added: `🧪️tests/🔁️resume/{🦀️.rs,🟦️.ts}`, `🧪️tests/🚪️refusal/{🦀️.rs,🟦️.ts}`, `🧪️tests/🧫️fixtures/{🔁️resume,🚪️restore-refusal}/🔣️.json`, `🧪️tests/🎯️scope/{🦀️.rs,🟦️.ts}`, `🧪️tests/🧫️fixtures/🎯️scope/🔣️.json`, `🧪️tests/⏱️bench/{🦀️.rs,🔣️.json}`, `🌡️entropy-queue/🧪️tests/{🔣️.json,🟦️.ts}` (the module itself arrives with the optimisation).

Ticket folder: `engine-production.md`, `wfc-engine-bench.sh`, `wfc-engine-optimise.py`.

## Open points and call sites

- Artifact folders: no change is required. Signatures of `new`, `from_checkpoint` and `WfcRestore::new` are unchanged. The host inferences that call `WfcRestore::new` (3d job-core, grid3d, bitmap, 2d, grid2d) should add `.with_scope(..)` with their job's scope (`None` for a full solve) so that a foreign scope is refused. Editors that use `with_scope` must read `partial_assignment()` or `WfcPartialCommit`, not `WfcCommit`. Host inference code that restores a job must not call `with_scope` with another scope.
- Old checkpoints are refused.
- Not done: early exit of an arc once its support covers the target; a longer preview unit interval (measure `step` mode first).

## Cause of the 8 failing job tests (2026-12-22)

- 4 `from_checkpoint` tests: the return-origin birth needs 50 work units per step (`original_return_table_birth_quote`), the test site granted 1; the headless runner spun 4096 turns (`worker-admission-pending`). Test site now grants the quote; `HeadlessCaller::new_until` refuses a smaller step fuel with `<label>-step-fuel-refused` (fixture `🏃️headless/🧪️tests/🧫️step-fuel`, TS oracle 1/0).
- 3 long tests: `TEST_SOURCE` (1 GiB copy) ran dry after about 160,000 turns, because each turn pays about 6 KB of origin refresh; the job was then never called again. The stock now lends a full turn grant to every work unit; the driver panics with a message when it runs dry.
- Publication cancellation: `retirement_demands` quoted the child depth without the +1 it lends back.
- Exposed once restores worked: two forged header offsets in the unit tests were stale by the new scope field.

## Can a budget or cap end a real solve early (by reading, not run)

### Interactive fill/collapse of the five editors
- The fill jobs call `advance_one()` directly: no retained stock per engine unit, no checkpoint or commit materialization. A turn runs until 48 visible changes, the observation boundary (3d), 2,000,000 fuel or the deadline (driver turn 4 ms).
- The turn's stock is the plugin actor's operation stock, renewed by `OriginalStockSuccession` between turns. There is no per-solve lifetime budget.
- If renewal fails the user sees `plugin.original-stock-exhausted` (EN and DE, `🎠️kernel/📜️history`); it asks to cancel the running task, which drops the provisional result.
- Cost an editor should know: each tick builds a whole-grid payload, so ticks cost O(cells) and a full solve O(cells^2/48). Editor-owned.

### Headless inference jobs (child.step_value): documented maxima do NOT fit
| artifact | documented maximum | patterns |
|---|---|---|
| bitmap | 65,536 output cells | 4,096 |
| grid2d | 16,384 (extent 128), inference cap 262,144 | 4,096 |
| wfc2d | 65,536 slots | 65,536 |
| grid3d | 262,144 cells | 4,096 |
| wfc3d | 65,536 slots | 256 |

Limits that end them first:
1. `MAX_CHECKPOINT_BYTES` = 1 MiB. The terminal checkpoint is required before the commit and holds domains, trail, decisions and observed: about `8*(words+2) + 8*(P-1) + 56` bytes per cell, so about 11,900 cells at P=2, 5,200 at P=16, 1,800 at P=64. Over it the job faults with an EMPTY detail.
2. Intermediate checkpoints (grid2d, wfc2d, grid3d, wfc3d) start at observation 1 and fault the same way above about 43,000 cells.
3. `MAX_COMMIT_ITEMS` = 95,310 cells.
4. A preview every 16 units ends the turn, so a turn does at most 16 units however much fuel it has. Estimated from the test driver (16 KB capacity and 37 KB release per preview, half of 1 GiB usable): 14,000 to 33,000 previews, 0.2 to 0.5 million units. 128x128 cells with 16 patterns needs 262,000 units for initialization alone.
5. `lifetime_fuel` 100 million: bitmap at 65,536 x 4,096 needs 268 million to initialize.

What the user sees: the string `<label>-retained-stock-exhausted` (a code, no EN/DE text), or an empty fault for the size caps. The partial result is not kept.

### Plan (engine first, after the current test run)
- Publish previews at the end of a turn (or every 16 ms), not every 16 units: small-fuel callers keep their cadence, large-fuel callers run thousands of units per turn.
- A checkpoint that does not fit is skipped, never a fault; a commit is published without state when the state does not fit.
- Commit capacity from the documented maximum of 262,144 cells; remaining refusals get a named code.
- Test first: a solve above each cap, through the step path.
- Benchmark: add a case driven by job turns next to `advance_one`, so the 6 KB per-turn refresh is measured. Its cost is not measured yet.

Editor-owned follow-ups (their sessions): localized EN/DE text for the headless codes and keeping the partial result (`partial_assignment`) in the five inference jobs; `lifetime_fuel` and retained stock of their `HeadlessSite`s; O(cells) tick payloads in the fill tools.

## Large-document fixes and `drain_changed` (2026-12-22, late)

Changed in `⚙️engine/💼️job`:

- A due preview ends a turn only when the turn is spent or 16 ms passed (first preview immediate).
- A checkpoint that does not fit is skipped. A commit without saved state has an empty commit state; `WfcRestore::new` refuses it as `wfc-checkpoint-state-absent`. Intermediate checkpoints run every `max(64, cells / 32)` observations after the first.
- Commit capacity is 262,144 cells (`wfc-commit-too-large` above it). The former 95,310 came from a 1 MiB byte limit, not from any document maximum.
- No empty fault detail remains. Codes and EN/DE texts: `production-contract.md`, "Large documents". `headless_refusal(message)` maps runner messages.
- `WfcJob::drain_changed` reports every narrowed or restored node, also outside a scope. Bitmap and list are allocated once per job (`new`, restore). `changed_domains` is removed; no artifact folder read it.
- Tests: `🧪️tests/📏️large-documents`, `🧪️tests/🧮️changed`, each with a TypeScript oracle and a fixture.

Test results:

- Job crate, normal profile: 46 passed, 1 failed, 1 ignored (benchmark), 208 s. The 8 earlier failures are gone.
- The failure was the fixture: the scoped case `[1,5,6]` exhausted its search before the first restart. Scope is now `[0,1,2,5,6]` and the oracle asserts a restart in every row. Rerun result: see below.
- The check run before it ended in `admission-tempfail` (machine load), not in a code error.
- Rerun of `changed` and `large_documents`: 4 passed, 0 failed (158 s). One attempt before it failed to compile in a framework store file that another worker was changing.

## Benchmark method and noise (A/A)

`sh wfc-engine-cpu.sh build <binary> <log>` keeps a binary; `compare <before> <after> <out>` runs both alternately for 5 rounds, one case per process group, and reports median and minimum user CPU time of `processes` runs, plus counters. The baseline binary against itself (load average about 6):

```
grid64-p4:advance                    before user_median=1.15s min=1.13s processes=17 units= 593886 digest=c9da5e4ef8ac5c0d observations=3947 propagations=56235 backtracks=0
grid64-p4:advance                    after  user_median=1.18s min=1.13s processes=17 units= 593886 digest=c9da5e4ef8ac5c0d observations=3947 propagations=56235 backtracks=0
grid64-p4:step                       before user_median=18.05s min=16.37s processes=1 units= 6187 digest=c9da5e4ef8ac5c0d observations=3947 propagations=56235 backtracks=0
grid64-p4:step                       after  user_median=17.91s min=16.25s processes=1 units= 6187 digest=c9da5e4ef8ac5c0d observations=3947 propagations=56235 backtracks=0
grid48-p64:advance                   before user_median=1.70s min=1.62s processes=2 units= 20686176 digest=c0d7c44f7389c5d7 observations=2154 propagations=291778 backtracks=0
grid48-p64:advance                   after  user_median=1.64s min=1.58s processes=2 units= 20686176 digest=c0d7c44f7389c5d7 observations=2154 propagations=291778 backtracks=0
grid24-p256:advance                  before user_median=2.38s min=2.12s processes=1 units= 78234964 digest=5d98cef19ee22f63 observations=574 propagations=74948 backtracks=0
grid24-p256:advance                  after  user_median=2.26s min=2.15s processes=1 units= 78234964 digest=5d98cef19ee22f63 observations=574 propagations=74948 backtracks=0
grid64-p4-pinned:advance             before user_median=1.13s min=1.12s processes=8 units= 4525541 digest=5e91339dfe868e86 observations=3072 propagations=28256 backtracks=0
grid64-p4-pinned:advance             after  user_median=1.16s min=1.12s processes=8 units= 4525541 digest=5e91339dfe868e86 observations=3072 propagations=28256 backtracks=0
clique10-p9-backtracking:advance     before user_median=1.11s min=1.08s processes=1 units= 14020246 digest=f895fda6c99ae789 observations=20007 propagations=978894 backtracks=20000
clique10-p9-backtracking:advance     after  user_median=1.11s min=1.06s processes=1 units= 14020246 digest=f895fda6c99ae789 observations=20007 propagations=978894 backtracks=20000
grid16-p8-interactive:advance        before user_median=0.74s min=0.71s processes=100 units= 69178 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-interactive:advance        after  user_median=0.72s min=0.71s processes=100 units= 69178 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-interactive:step           before user_median=8.46s min=7.83s processes=6 units= 410 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-interactive:step           after  user_median=8.54s min=7.85s processes=6 units= 410 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-short-turns:advance        before user_median=0.73s min=0.72s processes=100 units= 69178 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-short-turns:advance        after  user_median=0.72s min=0.71s processes=100 units= 69178 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-short-turns:step           before user_median=7.55s min=7.06s processes=1 units= 19651 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-short-turns:step           after  user_median=7.43s min=7.12s processes=1 units= 19651 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
```

Medians of the same binary differ by up to 5 percent, so smaller differences are noise.

## Optimisation: before and after

Same profile (dev, `opt-level=3` for job and foundation), both binaries alternated for 5 rounds. `before` is the tree with the large-document fixes and `drain_changed`; `after` adds `wfc-engine-optimise.py`, built from a copy of the engine outside the shared tree. Load average was 9 to 15.

```
grid64-p4:advance                    before user_median=1.09s min=0.95s processes=14 units= 593886 digest=c9da5e4ef8ac5c0d observations=3947 propagations=56235 backtracks=0
grid64-p4:advance                    after  user_median=0.30s min=0.27s processes=14 units= 106183 digest=c9da5e4ef8ac5c0d observations=3947 propagations=56235 backtracks=0
grid64-p4:step                       before user_median=18.42s min=16.53s processes=1 units= 6187 digest=c9da5e4ef8ac5c0d observations=3947 propagations=56235 backtracks=0
grid64-p4:step                       after  user_median=15.55s min=14.19s processes=1 units= 3909 digest=c9da5e4ef8ac5c0d observations=3947 propagations=56235 backtracks=0
grid48-p64:advance                   before user_median=0.83s min=0.78s processes=1 units= 20686176 digest=c0d7c44f7389c5d7 observations=2154 propagations=291778 backtracks=0
grid48-p64:advance                   after  user_median=0.10s min=0.10s processes=1 units= 385647 digest=c0d7c44f7389c5d7 observations=2154 propagations=291778 backtracks=0
grid24-p256:advance                  before user_median=2.74s min=2.36s processes=1 units= 78234964 digest=5d98cef19ee22f63 observations=574 propagations=74948 backtracks=0
grid24-p256:advance                  after  user_median=0.19s min=0.11s processes=1 units= 101507 digest=5d98cef19ee22f63 observations=574 propagations=74948 backtracks=0
grid64-p4-pinned:advance             before user_median=0.66s min=0.55s processes=4 units= 4525541 digest=5e91339dfe868e86 observations=3072 propagations=28256 backtracks=0
grid64-p4-pinned:advance             after  user_median=0.09s min=0.06s processes=4 units= 64099 digest=5e91339dfe868e86 observations=3072 propagations=28256 backtracks=0
clique10-p9-backtracking:advance     before user_median=1.38s min=1.14s processes=1 units= 14020246 digest=f895fda6c99ae789 observations=20007 propagations=978894 backtracks=20000
clique10-p9-backtracking:advance     after  user_median=0.14s min=0.08s processes=1 units= 1307728 digest=f895fda6c99ae789 observations=20007 propagations=978894 backtracks=20000
grid16-p8-interactive:advance        before user_median=1.05s min=0.72s processes=100 units= 69178 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-interactive:advance        after  user_median=0.35s min=0.24s processes=100 units= 8050 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-interactive:step           before user_median=9.69s min=7.89s processes=6 units= 410 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-interactive:step           after  user_median=8.47s min=7.03s processes=6 units= 157 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-short-turns:advance        before user_median=0.81s min=0.65s processes=76 units= 69178 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-short-turns:advance        after  user_median=0.24s min=0.21s processes=76 units= 8050 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-short-turns:step           before user_median=9.22s min=7.57s processes=1 units= 19651 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
grid16-p8-short-turns:step           after  user_median=2.40s min=1.81s processes=1 units= 2496 digest=718d0310f6e5148e observations=250 propagations=4579 backtracks=0
```

All 11 cases have equal digests, observations, propagations and backtracks. Units differ because one unit now does a bounded batch of patterns.

- `advance` (the interactive path): median CPU time 3 to 14 times lower.
- `step` with 4096 fuel: 13 and 15 percent lower; this includes fixed test driver setup.
- `step` with 64 fuel: 3.8 times lower.

## Optimisation applied (2026-12-23, 07:00)

`wfc-engine-optimise.py` is applied to the shared tree (do not run it again); the result equals the copy it was tested in.

- Change before applying: a backtrack unit restores patterns of one node only, so a unit changes at most one cell, as before. Without it pause and step would have merged several undo steps into one turn.
- In the copy: job 48 passed, 1 ignored; engine 3, foundation 78, kernel 54, lattice 75, solve 71, oracle 8 (all but job before the one-node change, which only touches the job crate).
- Benchmark digests, observations, propagations and backtracks equal the baseline in all cases. The CPU table above was measured before the one-node change; it only affects the backtracking case (units 1,307,728 to 1,410,796).
- The step-context test contract pinned a stock of 16M items and 1 GiB. That value was wrong (exhausted after about 160k turns); contract and schema now state the per-turn stock.

Units per editor tick (by reading, not run): all five fill tools check cancel, fuel and deadline after every unit; a unit is bounded by 64 patterns or 1,024 rule words and changes at most one cell. A turn does more work for the same fuel, so solves finish in fewer turns; more cells can be narrowed per turn, which tick byte-limit tests should confirm. No editor test found that asserts an engine unit count; the `saw_partial` loops in the five fill test files are the ones that depend on a solve taking several turns.

## Returns to the host under a whole-solve grant (2026-12-23)

Law: `⚙️engine/💼️job/🧪️tests/🚶️walk/🦀️.rs`, fixture `🧫️fixtures/🚶️walk/🔣️.json` (24x24 cells, 256 patterns, chain model, fuel 6e12, at most 48 returns).

Measured with the engine's default publications: 1,347 returns. 1 first preview, 6 intermediate checkpoints, 1 commit; 1,302 of the returns are yields that page a publication out while the job stands in the solve stage. With `with_terminal_publications()` the law holds (at most 48 returns, no preview or checkpoint). No engine code changed; only the test, its fixture, the module line in the unit tests and `pub(super)` on the benchmark's `job` helper.

Frozen copy, `test -p semio-s-plugin-wfc-engine-job --lib`: 49 passed, 0 failed, 1 ignored. The law has no third-party oracle: it bounds a count of scheduler returns, not an output.

The behaviour predates the optimisation by reading (publications are per 16 KiB page; the optimisation changed work units, not what is published); it was not measured on the old binary.

### Host jobs (read only, not compiled or run)

| editor | place (`🔨️modules/🏠️host/💡️inferences/`) | change |
|---|---|---|
| wfc2d | `🦀️.rs` child `WfcJob::new` in `Fixed` (~461) and `take_job` in `Restore` (~587) | apply `with_terminal_publications()` where nothing intermediate is read (bitmap's `publish_intermediate` pattern, ~436/~622/~1030) |
| grid2d | `🦀️.rs` child `WfcJob::new` (~342) and `take_job` (~542) | same |
| grid3d | `🦀️.rs` child `WfcJob::new` (~395) and `take_job` (~564) | same |
| grid3d | `🦀️.rs` `encode_one` (~431), called once per step (~666) | add an `encode_turn` that loops while the grant reaches (about 4 returns per cell now) |
| wfc3d | `🧮️job-core/🦀️.rs` child (~75); `🔁️job-lifecycle/🦀️.rs` `take_job` (~56) | same terminal switch |
| wfc3d | `🧮️job-core/🦀️.rs` `preview_due` (~128), used in `🔁️job-lifecycle/🦀️.rs` (~87) | take `spent` and fire on units only when the turn is spent; it returns every 16 units now |
| wfc3d | `🧮️job-core/🦀️.rs` `encode_one` (~310), called once per step (`🔁️job-lifecycle` ~160) | add `encode_turn` (about 3 returns per slot now) |
| bitmap | none further from this check | has the terminal switch (headless only) and `encode_turn` |

No change found: `map_one` and the compile stages loop inside one turn in all four; the `preview_now`/`preview_due` of wfc2d, grid2d and grid3d already waits for a spent turn (a time-based preview after 16 ms still ends a turn); wfc2d encodes its commit as one buffer.

Trade-off: the terminal switch also drops the intermediate checkpoints, so a job that must stay resumable keeps them and pays for their pages.

## Checkpoints are bound to the problem, not to the run (2026-12-23)

Fault: restore required the publishing run's `operation_id` and `generation`; every request of the inference service has its own, so a caller's checkpoint was never accepted.

Format `SWFCJ006`: operation, base revision and generation are gone; a restore takes the identity of the new run. `RevisionId` (the wire request's `revision`) is no longer part of the binding.

| checked on restore | before | refusal |
|---|---|---|
| seed, model fingerprint, node count | yes | `wfc-checkpoint-input-mismatch` |
| topology arcs (digest) | no | `wfc-checkpoint-input-mismatch` |
| solver configuration (digest) | no | `wfc-checkpoint-input-mismatch` |
| pins, initial domains, scope | yes | `-pins-`, `-restrictions-`, `-scope-mismatch` |
| integrity of the bytes (trailing digest) | no | `wfc-checkpoint-damaged` (new, in `production-contract.md`) |

The digests are not cryptographic: they catch damage and mistakes. A forged checkpoint with a recomputed digest is still checked structurally; progress counters saturate so that forged values cannot overflow.

Files: `⚙️engine/💼️job/` (protocol, state, job, queues, propagate, restore, `🦀️.rs`), tests `🪪️binding/` with fixture and TypeScript oracle, `🔁️resume`, `📏️large-documents` (header formula), `🔬️unit` (three tests adjusted: foreign operation now resumes; two forged-bytes tests reseal the digest). Resume tests of the five editors now resume under a new operation, revision and generation; they were not compiled or run by the engine session.

Not rerun after this change: the tests of the `solve` and `oracle` crates, which depend on the job crate. The coordinator stopped the run (it waited on locks of another build) and will call for it later.

## No saved state for a caller that reads none (2026-12-24)

Fault: with `with_terminal_publications()` the job still built the terminal checkpoint and published it as the commit's state, one 16 KiB page per turn. Found by bitmap's genesis law: 141 crossings (126 in Solve) against at most 48.

Proof by reading that nobody needs it in that mode:
- The mode is set only by the hosts' headless paths (and bitmap's crossing law). The inference services, tool job factories, fill tools and bitmap's board keep the default.
- The headless runner captures only the `output` payload of a completion (`🧵️job/🏃️headless/🦀️.rs`, `capture_step`).
- All five host jobs take the solution from `take_completed_commit()`; their completion state is only the child's `commit_state()` handed through, and every `turn()` ignores it.
- A terminal job is not stepped on; resume takes intermediate checkpoints from `Checkpoint` turns, which this mode never had. No reference to `WfcJob` or `commit_state` in the bridge, sqlite or commands.

Change: in `WfcStage::Complete` such a job goes straight to `begin_commit`; its commit state is the empty payload, as for a state over the checkpoint limit. Jobs with intermediate publications are unchanged.

Law (`🧪️tests/🚶️walk`, fixture, TypeScript oracle): two cases, a final state of 934,608 bytes (57 pages) and one over the checkpoint limit; the headless solve stays within 48 crossings, publishes no state and commits what the interactive run commits.

`tree2`, `engine-job --lib`: 53 passed, 0 failed, 1 ignored. Headless crossings after: 15 and 15. Interactive: 5,623 and 1,347 (the latter is the same count as before the change). Headless crossings before were not measured by this law on the old engine; a saved state of 57 pages alone needs more than 48. TypeScript oracle: 2 pass. `solve` and `oracle` have not run since the checkpoint change (at that point).

Later the same day, `tree2`, after both changes: `engine-solve` 71 passed, `engine-oracle` 8 passed, 0 failed, 0 ignored.
