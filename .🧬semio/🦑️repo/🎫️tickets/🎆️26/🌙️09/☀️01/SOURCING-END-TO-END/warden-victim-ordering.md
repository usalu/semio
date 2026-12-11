# Warden Victim Ordering (incident 2026-12-09)

## Evidence
`warden.log` and `cancelled/{41477,68206,84963}.*.json`, host 16 GB macOS, swap ceiling at critical pressure (2429 MB available, 705 MB/s swap):

| pid | kind | MB | grant | note |
|---|---|---|---|---|
| 41477 | granted (`bun ./script.ts dev playground sourcing react prototype --source-cut`) | 2724 | 3627 | 3 h tree, within grant; earlier suspended while 142 MB over its grant |
| 68206 | stage (remote-execution wrapper) | 66 | none | last resort |
| 84963 | bun-eval (`semio-captured-loaders-501/3797cc68...loader.js ... --semio-role=slice-worker`) | 4632 | none | started 17:27, `admission` 512 |

## Root cause
Two laws act in one tick and the memory safety law (`🪓️memory-safety`) replaces generic actions on its victims but keeps all other generic danger cancels.

1. `queuedRunV1` ("a run that waits in the admission queue is never a victim") was true for any subject whose kind has `admission` and which has no grant, whatever it holds. The 4.6 GB bun-eval slice worker (kind `bun-eval`, admission 512, no grant) was therefore ineligible in both laws (`kills` in `decideHostWardenV1`, `eligible` in `decideHostMemorySafetyV1`) although it was demonstrably running, unadmitted, at nine times its admission. The largest, ungranted, youngest consumer was exempt.
2. The memory safety ranking ignored grants entirely: non-critical, not last resort, suspended first, least elapsed, largest. Among the eligible subjects the granted build tree (not `capCritical`, 3 h old but nothing younger and big remained) came up. The generic ladder had tiers (no grant, over grant, within grant) but only the safety law's ranking mattered once it fired.
3. The generic ladder's danger loop took the 66 MB last-resort stage (frees nothing, costs a whole stage tree) when the deficit was not covered, and up to two cancels per tick come on top of the safety victim: stage, cargo, granted tree, stage again, in one burst.
4. `semio-captured-loaders` is our own tool: `capturedLoaderArgumentsV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs` writes the immutable loader to `$TMPDIR/semio-captured-loaders-<uid>/<sha256>.loader.js`. The warden kind `bun-eval` (pattern: `<digest>.loader.js`) matches any process started this way, here a `--semio-role=slice-worker` of the resident host (`slice-pool/worker.ts`), whose real kind `slice-worker` (cap 6144 MB, capCritical) is matched only by the worker path pattern, not by the loader path. So the worker is accounted as an uncapped, non-critical `bun-eval` with admission 512 and no grant. It reaches 4.6 GB because a slice worker holds a whole project graph/typecheck slice. Not fixed here (not small and clearly correct; the kind-matching of loader-launched slice workers by role flag is a follow-up: add `--semio-role=slice-worker` to the `slice-worker` pattern ahead of `bun-eval`).

## Design (no new policy values; the declared tiers already existed)
Victim order at danger, one subject per tick in the safety law:
1. tier 0, no grant (unmanaged but owned work), then tier 1, above the grant, largest overage first;
2. within a tier: not build-critical, not last resort, suspended before running, least sunk work (elapsed), largest footprint;
3. tier 2, within the grant, last. Among those the subject whose end alone covers the remaining deficit with the least sunk work (elapsed, then smaller footprint) first; when none covers, the largest first (fewest ends);
4. a run is queued (exempt) only while it holds no more than its admission;
5. a last-resort subject below `memoryVictimTinyMegabytes` is never a victim of the ladder (the 66 MB stage frees nothing);
6. when the safety law has a deficit at danger it is the single authority: generic `danger` cancels beside its victim are dropped (one victim, the host is read again the next tick; ended-but-alive processes count as freed via `pending`).

## Files changed
- `🛡️warden/🌊️pressure/🟦️.ts`: `queuedRunV1` (megabytes <= admission), new `victimTierV1`, `victimExcessV1`, `coveringOrderV1`.
- `🛡️warden/🪓️memory-safety/🟦️.ts`: tier ranking with dynamic covering order, `applyHostMemorySafetyV1` drops generic danger cancels, docstring (law of 2026-12-09).
- `🛡️warden/🟦️.ts`: shared tier helpers, `dearer` with covering order for within-grant, dynamic `takeNext` in the danger loop, tiny last-resort exclusion.
- `🛡️warden/🧪️tests/🪓️memory-safety/🐍️.py` (independent oracle mirrors all of the above), `🔣️.json` (one case renamed and set to 400 MB, five new cases incl. the incident, expectations rewritten by the oracle), `🟦️.test.ts` (uses `queuedRunV1`).
- `🛡️warden/🧪️tests/🪜️victim-order/🟦️.test.ts`: new incident test (ladder and safety law).

## Test results
See the final section below.

All 22 pre-existing warden test files (`repo test-file`, snapshot a9ed2766e474, after the code changes and the oracle/test updates): 22 passed, 0 failed (including the python-oracle suites memory-safety, pace, pause-proof, tree, match; the flaky MOUNTED case did not fail). The new `🪜️victim-order/🟦️.test.ts` plus `🪓️memory-safety/🟦️.test.ts` (with the five new incident/tier cases checked against the oracle): 11 pass, 0 fail, 573 expects, run with the pinned bun directly because the `repo test-file` queue was starved on this busy host (capacity wait never admitted; that attempt was stopped). The `--check` of the oracle expectations is clean.
Not done: loader-launched `slice-worker` kind matching (see root cause 4); the generic ladder's own python oracle (`🧪️tests/🐍️.py`) has no fixture exercising the new within-grant covering order or the tiny last-resort exclusion (covered by the new TS test only).

## Follow-up: loader-launched slice workers are `slice-worker`
The kinds are declared in `🛡️warden/🧬️schema/🔣️.json` (`Kinds`), matched in table order. Change (schema first, no code change):
- `slice-worker` pattern now also matches `bun [flags] <...>/<64 hex>.loader.js [args] --semio-role=slice-worker`, so a worker started through `semio-captured-loaders` gets its 6144 MB / 25 percent cap and `capCritical`.
- `bun-eval` pattern starts with a negative lookahead for `--semio-role=slice-worker`, so it no longer claims that command; every other role of the loader (door, ...) and `--eval` stay `bun-eval`, so door-root detection (`kind==="bun-eval"` with a grant) is unchanged.
- Oracle `🏎️match/🐍️.py` (`runtime_kind`) returns `slice-worker` for the same shape; fixture `🏎️match/🔣️.json` got one runtime case and one corpus command; `🏎️match/🟦️.test.ts` got a test that the incident command classifies as `slice-worker` with cap 6144 and capCritical and that role `door` stays `bun-eval`.
- Effect on the incident: the 4.6 GB worker would be a capCritical `slice-worker` over its 6144 MB cap only above that; as an ungranted critical subject it is ranked after non-critical work in tier 0, which is the existing intended treatment of slice workers (law of 2026-12-06).

Test results: `repo test-file` on `🏎️match/🟦️.test.ts`: 10 pass, 0 fail. All 23 warden test files with the pinned bun (97 tests): 97 pass, 0 fail (23 files includes the new victim-order test). No background monitors or runs of mine remain.
