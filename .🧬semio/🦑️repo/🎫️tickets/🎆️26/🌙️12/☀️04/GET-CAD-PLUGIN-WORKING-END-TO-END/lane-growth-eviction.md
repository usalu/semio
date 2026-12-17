# Lane growth admission: evict stale derived areas before refusing

## Root cause
- `admitLaneGrowthV1` (unit-cache/gc/growth) only reclaimed through the native `cargo-unit-hashes` collector (incremental sets, idle lanes, stale targets).
- `published/<20-hex>`, `components/runs/w*` and `components/<id>` live in the same Rust image (`.cache/b/r/m`) but were declared by no area: they sat in the managed `cargo-store` remainder, which no generic collection or admission ever touched. They filled the image (about 1.5 GiB published, 0.7 GiB runs, 5.4 GiB component build) and the admission refused (`ELANEGROWTH`) after retiring only idle lanes.
- `repo cache gc --reclaim` had nothing finer than the whole rust image to offer for the same reason.

## Fix
1. Ledger (`caching/storage/ledger`): `collect.admission: "evict"` and `collect.compilers: "free"` (schema, type, validation). Three nested rust areas declared with age, quiet time, budget, unit patterns, bilingual purpose: `published-products` (3 d, 3 GiB), `component-runs` (1 d, 2 GiB, quiet 30 min = native held time), `component-builds` (7 d, 8 GiB, units `^[A-Za-z0-9]{7}$` so runs/stages/telemetry stay carved out). `repo cache gc` now collects them by age/budget and `--reclaim` removes them LRU-first (existing `planCachePressureV1`) instead of retiring the image.
2. Runner (`build/cache-gc/runner`): `compilers: "free"` areas are no longer held wholesale by any running compiler in the image; only quiet time / holders protect their units (they hold publications and workspaces, never compiler output).
3. Admission (`unit-cache/gc/growth/derived`, new): when short, once per admission, `reclaimDerived` runs `repo cache gc --area=<declared evict areas> --reclaim=<shortfall> --json` (progress lines forwarded, abort signal kills the child and rethrows), summarizes per area what was removed and what stayed (held / used too recently), re-plans, and only then falls through to the native idle-lane collection. A failing derived reclaim is reported and never blocks it. A root that is not the `u` dir of the workspace Rust image reclaims nothing (tests and foreign stores are never collected through the workspace ledger).
4. Refusal and report texts (bilingual, schema `Messages`): `laneGrowthRefused` now carries `{derived}` (what was reclaimed per area, what still holds the rest and why); `laneGrowthDerivedReclaimed` reports a successful eviction.

## Not covered
- `m/b/p/*`, `m/b/r/*` (compiler backing targets) remain owned by the native `cargo-unit-hashes` `stale-targets` stage (`b/*` bases); `components/stages` (0.8 GiB, Dec 10) has no area yet.
- `components/<id>` removal also drops that component set's unit-ceiling history (`units-*.jsonl`); it is derived and re-learned.
- Eviction needs the `repo` binary on PATH of the compiling process (same as the existing native collector).

## Tests (bun, JSON-driven, independent Python oracle)
- `unit-cache/tests/lane-growth/🟦️.ts` + `🔣️.json` (`derivedSummaryVectors`, `derivedTargetVectors`, `derivedAdmissionVectors`) + `🐍️.py`: 16 pass (11 old, 5 new: summary vs Python, ledger declarations vs Python, admission order and bilingual refusal, failure/cancel/no-ask, real port args/JSON/foreign root/130/exit code).
- `storage/ledger/tests`: 16 pass (remainder budget expectation updated 32 to 45 GiB).
- `cache-gc/tests`: 30 pass, 1 unrelated failure (`a delegated reclaim refusal is structured`, own fixture ledger, not touched by this change).

## Superseded component builds (second ELANEGROWTH, 11.5 GiB lane, 8.4 GiB free of 30)

### Root cause
- `components/<7 chars>` is a fresh generation (`nativeBuildGenerationV1`, `mkdtemp` with prefix `f`): every component build gets a new directory with its own `t`, `b` (rustc targets, 5+ GiB for the CAD wasm32-wasip2 pass), `q`, `m`, `r`. Nothing in it named the component set, so no collector could tell that `fUk5mX6` (failed Dec 14) and `fduXXKy` (success Dec 15) were two builds of the same set.
- The `component-builds` area only knew age (7 d), quiet time (2 h) and budget (8 GiB). The superseded build was protected by the age rule and the newest one by quiet time (its files were read until 06:15), so derived reclaim found nothing and the admission refused.

### Fix
1. Marker: `runNativeBuildDriverV1` writes `<generation>/set.json` = `{version:1,set,startedMs}` right after the fresh generation exists (`nativeBuildSetMarkerV1` / `writeNativeBuildSetMarkerV1`, policy `setMarker`). `set` is the first 32 hex digits of the SHA-256 of the passes (ordered by id: id, profile, target, sorted package names), so order and start do not change it, another package or profile does. Warm run directories hold none.
2. Ledger: `collect.supersede: {manifest}` (schema, type, validation: nested, not leased, not pid, plain file name). `component-builds` declares `set.json`. Units carry `family` and `startedMs` (`readCacheSupersedeManifestV1`; anything not a well formed marker names no set and follows the ordinary rules, so builds from before this change age out as before).
3. Planner (`planCacheCollectionV1`): per set the newest start (ties by name) stays under the ordinary rules, every older unit is removed at once with reason `superseded` (bilingual text `reason.superseded`), whatever its age or quiet time. A unit with a holder or an area with a running holder keeps it (`held`). The base plan does this, so `repo cache gc` (with or without `--reclaim`) and the admission's derived reclaim (`--area=... --reclaim=`) both apply it.
4. Runner: reads the marker per unit, and the pre-removal re-check no longer applies the quiet time to a `superseded` removal (it still refuses a unit that is held or changed since the scan).

### Not done / notes
- The newest build of a set is kept even if it failed and an older one succeeded; one bad build therefore replaces a good one. Accepted: both are derived and the next run rebuilds.
- A build of the same set running concurrently with an older one would be seen as the newer; the older one is only protected while a holder is detected (`held`).
- Bounding a 5+ GiB build: the area budget (8 GiB, LRU) already bounds the sum; shrinking one build means collecting `b/wasm32-wasip2` inside a unit, which a rebuild would re-create in full, so not attempted. With superseding the steady state is one build per set.
- Existing directories without a marker (fduXXKy) are only collected by age/budget/pressure.

### Tests (bun, JSON corpus, independent Python model)
- `cache-gc/tests/superseded/` (`🔣️.json`, `🐍️.py`, `🟦️.ts`): 4 pass (plan vectors incl. held and tie, marker parsing, ledger validation and authored declaration, real directories dry run and real removal).
- `component-pass/tests/set-marker/` (`🔣️.json`, `🐍️.py`, `🟦️.test.ts`): 2 pass (set digest equals Python, marker only in fresh generation, name equals the ledger's).
- Regression: ledger tests 16 pass, lane-growth 16 pass, cache-gc units 6 pass, cache-gc tests 29 pass (2 unrelated: `sealed implementation pointers` passes alone, flaky under concurrency; delegated refusal as before), component-pass generations test passes. `cache-gc/runner/tests/🟦️.test.ts` fails on a missing export `guardedCacheUnlinkV1` (not from this change).
