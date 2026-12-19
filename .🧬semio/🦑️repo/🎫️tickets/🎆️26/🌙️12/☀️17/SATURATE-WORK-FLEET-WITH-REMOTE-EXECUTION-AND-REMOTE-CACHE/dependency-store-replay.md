# Dependency Store Preparation: Provider Replay (g1-server, 2026-12-18)

Follows "Dependency store preparation (step 2)" of `darwin-lane-completion.md`. Fixes the 6770 s (75 %) spent in `javascript-source-provider-replay` of `repo tools setup all` (dependencies 3/5, 9080 s run `20261217T221542797Z-41154-3sdal1`).

## Root causes

Analysis of the run's `output.log` (78272 activity rows, 19 provider reads of 7824 edges and about 11k observations each):

| # | Cause | Evidence |
|---|---|---|
| 1 | **The walk paid one lease turn per 64 work units.** `advance()` published and called `yieldContinuation()` whenever `work >= next`, `next = work + 64`, for every edge and every replayed observation. Under load a turn costs 0.3 s up to 23 s (the stalled read: 16620 replay units, 6066 s). The `lstat` itself costs 0.07 ms. | The 18 healthy reads took 31 to 271 s each (about 1555 s together); the 19th took 6066 s. Installed-paths scans already pace by elapsed time (`InstalledPathProtocol.progressIntervalMilliseconds`), the provider walk did not. |
| 2 | **Every walk replays all observations twice** (`replay(); recheck; replay()`), each pass with a turn per 64 units. | Replay counter reaches 2 x observations (22124 in the log). |
| 3 | **No sharing between readers.** Nothing remembered a walk: `verifyExecution` (twice), `readJavascriptDependencySourceOwnerScopeReadV1` (per required scope, and its before/after sandwich in the build bootstrap), the borrowed-provider publisher and `observeExecution` each walked from scratch. The log shows the pattern: one wide read, then 8 pairs of scope A / scope B reads, then wide reads again. | 19 reads; reads 3 to 18 alternate between the two scopes with an unchanged tree. |
| 4 | **The existing replay shortcut could never match a link.** `replayJavascriptDependencyExecutionV1` (used by `observeExecution` and the scope read to avoid a re-walk) stamped symbolic links with their real change time, while the walk stamps links with the fixed change time `0` (`javascriptDependencyStampV1`). Any observed link therefore reported `mismatch`, and every "cheap" replay fell through to a full re-walk. This is why many of the 19 reads existed even though nothing changed. | Reproduced: `row.stamp` ends in `"0"`, live ctime is `1797578704039696011`. The generation module already had this fix (`generationStampV1`). |

## Fix

All in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/`:

1. `💾️storage/🟦️.ts`
   - `walkJavascriptDependencySourceOwnerCandidatesV1` (the former reader, unchanged semantics): turns are paced by elapsed time (`progressIntervalMilliseconds` 250 ms, next turn spaced by at least `turnOverheadRatio` 10 x the cost of the last turn), the same rule as the installed-paths scan. Cancellation and custody are still checked every `progressWork` (64) units by `charge()`. The observations are replayed once, after the custody recheck, instead of twice.
   - New `readJavascriptDependencySourceOwnerCandidatesV1` (the shared read): per invocation (`WeakMap` on `context.invocation`) and per input identity (workspace, store root, owners, generations) it keeps the last walk. A later read whose closure the held walk covers is answered by replaying the recorded observations against the live tree (`replayJavascriptDependencyExecutionV1`, which honours the 5000 ms settle window and the walk start). On `match` the relations of the requested closure are filtered from the held walk (relations are recorded per member scope, so this equals a walk of the smaller selection). On `mismatch`, `deferred` or an uncovered scope it walks again over the union of everything asked and replaces the held walk. Nothing is persisted; the entry dies with the invocation.
   - `javascriptDependencySourceOwnerWalksV1()` counts physical walks of the process (diagnostics and tests).
   - `requireClosedDeclaredExecutionConditionsV1()` extracted so the shared read and the walk enforce the same conditions.
2. `🧾️incremental/💾️storage/🟦️.ts`: the replay port stamps symbolic links with change time `0`, as the walk does.
3. `💾️storage/🧬️schema/📥️install.json`: `SourceOwnerExecutionProtocol` gets `progressIntervalMilliseconds: 250` and `turnOverheadRatio: 10` (schema first).

Why 19 became 1: all callers go through the one shared read, the first wide read walks the union once, and later reads of an unchanged tree are replays (about 1k to 11k `lstat`, no lease turns). A real change (borrowed-provider publication, Source binding publication, an install) makes the next read walk again, once, after the settle window; that re-walk is the same physical walk as before, not an extra one.

The step stall rule is unchanged: `javascript-source-provider:` and `javascript-source-provider-replay:` stay declared dependency activities (`📈️step-progress`). With fewer and rarer turns a turn blocking for 1800 s (the stall seen once) is exposed 19 x 345 times less often; one blocked `yieldContinuation` itself is not changed here (lease scheduling under load 86 is the open cause).

## Equivalence (oracles)

- `🧪️tests/🔭️providers/shared-read.test.ts` + `shared-read.json` (language-agnostic cases): a three-scope-closure fixture (scope `.`, scope `b` whose closure is `{., b}`, provider versions 1.2.3 and 2.4.0, hoisted provider links). Oracle 1: every request is read once in its own fresh invocation (no sharing), and the shared sequences (`narrow-then-wide` 2 walks, `wide-first` 1, `repeat` 1) must return an identical `sha256`, `scopes` and `relations`, and `observations` that are a superset. Oracle 2: expected edges from the JSON, with `semver.satisfies` (third-party) on every provider. Second test: a rewritten provider manifest forces exactly one new walk and the new version.
- `🧪️tests/🔭️providers/pressure.test.ts`: replay publishes every observation exactly once (`1..N`, interval 0), and a pacing test (turns <= ceil(wall / interval) + 1). The 7352-edge pressure test and the isolation test pass unchanged.
- `🧪️tests/🔭️providers/🟦️.ts` + `🔣️.json`: the "change after the first observation is refused" cases were keyed to a position inside the first of two replays; they are now keyed to the custody recheck between the walk and its single replay (`recheck: 2`): manifest rewritten, provider removed and provider relinked are refused, an unrelated sibling is accepted. Known, accepted consequence of replaying once: a change that lands on an already replayed path during the single replay is seen by the next verification, not by this one (the old second pass had the same window at its own end).
- Before/after on identical input: the benchmark below asserts the 19 results of the old walker (no sharing, two replays, per-64 turns) equal those of the new code (`sha256`, `scopes`, `relations`), at 4 members x 30 dependencies and 8 x 100 per scope.
- Not mine: `👓️reading/🟦️.ts` fails on `leaf-drift` in "neutral dependency preserving completion" (publication preserving binding); it does not touch the provider walk.

## Measurements (g1-server, load average about 86)

Harness `dsr-bench.ts` (this folder; it was a temporary `bench.test.ts` next to a copy of the old module, both removed): one invocation issues the 19 reads of the production sequence (wide, then 8 x scope A / scope B, then 2 wide) against a synthetic store (2 scopes, members x dependencies per scope), with a simulated lease-turn cost of 10 ms per publish. `before` is the old walker without sharing.

| Scale | before | after | turns before / after | walks |
|---|---|---|---|---|
| 8 members x 30 deps per scope (small) | 113.9 s | 1.6 s | 1999 / 1 | 19 / 1 |
| 8 members x 100 deps per scope (800 edges per scope) | 848.6 s (reads 16 to 106 s) | 10.4 s | 12979 / 2 | 19 / 1 |

Production extrapolation: the run `...3sdal1` spent 6770 s in replay and 880 s in the walk; the same input is now one walk of the union (a few minutes at most, no per-64 turns) plus replays of 1 to 11k `lstat` (about 1 s each at 0.07 ms), so the provider cost of dependencies 3/5 drops from about 7650 s to the order of one walk. Further, the replay mismatch of cause 4 is gone, so `observeExecution` and the scope read no longer re-walk when nothing changed.

A full `repo dependencies sync --all` baseline on the sealed old code did not reach the provider reads: it ran 3861 s and failed with `Immutable Store input named identity changed: j/41fbf996682577fa4f90/patches/0.patch` (another agent changed that store input), after waiting for memory (`-5600 MB spare`). Run log: `.cache/f/runs/20261218T060730418Z-30078-l45trb`. An end-to-end after-measurement therefore needs the next quiet fleet worker; the `[BENCH]` lines are in `dsr-evidence/bench-lines.txt` (the first line is an earlier run in which the memo had not yet hit because of cause 4: 19 walks, 8.3 s, kept as evidence of cause 4).

## Not done / open

- One blocked `yieldContinuation` (the 1800 s stall) is not addressed; it needs the lease scheduler under load.
- Test status: `repo test-file` on `🔭️providers/🟦️.ts` passes (4 tests, snapshot `1d4b02dd1633`, after the last edit); `shared-read.test.ts` (2 tests) and `pressure.test.ts` (4 tests) pass under `bun test` with `SEMIO_TEST_ARTIFACT_DIR` set. `👓️reading/🟦️.ts` was not re-verified (see the leaf-drift note).
- Bench harness is not kept in the suite (needs the old module); `dsr-bench.ts` documents it.

## Files

- `⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts`, `🧬️schema/📥️install.json`
- `⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/💾️storage/🟦️.ts`
- tests: `💾️storage/🧪️tests/🔭️providers/{shared-read.test.ts,shared-read.json,pressure.test.ts,🟦️.ts,🔣️.json}`
- ticket: `dsr-bench.ts`, `dsr-evidence/bench-lines.txt`
