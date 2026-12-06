# 🔎️ Stale Test Aggregate Killed Note Rebuild 7

## Observation

Note rebuild 7 exited 1 during the graph read with `BUILD_OWNER_FAILED`: owner `repo`, `invalid build.test.aggregate-stale`, "the failure reproduces on unchanged inputs". The check lives in `⚡️caching/🗂️suites/🧮️aggregate/🟦️.ts` (`requireCanonicalTestAggregateV1`). It compares the declared `test` target of the caching `📋️project.json` with the one derived from both suite tables.

## Cause (Corrected)

Note rebuild 8 failed identically, so this was not churn. The deep comparison in [🟦️aggregate-diff.ts](🟦️aggregate-diff.ts) showed the same 219 entries in a different order: a peer had inserted `test-build-test-rust` by hand before `test-build-cas` instead of at its sorted position, and `isDeepStrictEqual` compares order. I moved the entry to its sorted position; the comparison is now equal. The first guess below (a mid-edit snapshot) was wrong.

### First Guess

A peer edited a suite table and the project manifest in two steps. The source snapshot captured the state in between. Shortly afterwards the live tree was consistent again: [🟦️aggregate-diff.ts](🟦️aggregate-diff.ts) reports no missing or extra dependencies and an identical rest.

Owner isolation reran the inference on the same snapshot, so the failure did reproduce, and it was classified as permanent (exit 1) rather than as churn (exit 75). `🐚️run-until-settled.sh` therefore did not retry.

## Action

Restarted as note rebuild 8 (failed the same way), then fixed the order and restarted as note rebuild 9.

## Long-Term Fix (Not Done Here)

A derived-declaration check that fails on a snapshot should compare its inputs (manifest and both tables) against the live tree. If any of them changed since the cut, the failure is churn and exits 75. This is proposal 2 of [📈️progress-2026-12-05-afternoon.md](📈️progress-2026-12-05-afternoon.md). I deferred it because editing the graph-read tooling restarts every running build's graph read.
