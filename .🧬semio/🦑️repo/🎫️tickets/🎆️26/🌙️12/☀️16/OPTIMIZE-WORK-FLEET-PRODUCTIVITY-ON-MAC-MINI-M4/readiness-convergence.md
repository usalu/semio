# Readiness convergence on a constantly changing tree

## Cause
`readyDecideV1` and `readyStaleIndexV1` always worked on the first stage whose digest differs from its last success. A worker without the marker never benefits from `readyRefreshV1`. With constant edits an early digest (repo-mcp has no own inputs, but `native`, `dependencies`, `tools` do) changes while later stages run, so the chain restarts early and never reaches the end.

## Rule implemented (all in `🚦️ready/🟦️.ts`)
1. First ready by recent completion: `readyFirstV1`. No marker, `repo` binary present, recorded failure null or in `refreshKeepingFailureCodes` (so `tooling-compiler` and `stale-launcher` block), at least one stale stage, and every stale stage has a recorded success within `refreshMaximumAgeMilliseconds`. The loop then writes the marker, sets `readyMs=now`, and the existing refresh path re-verifies the stale stages as a background refresh (`ready:true`, `refreshing:true`). Stages are never run before ready.
2. Forward progress: `readyStaleIndexV1(..., recent)`. While the worker has no marker, the first stale stage that is NOT recent (never passed, or older than the maximum age) runs first. A stale recent stage runs only when no other is stale. `recent` is `readyRecentNamesV1`. With a marker, nothing changes.
3. The evidence rule is shared: `readyRefreshV1` now calls `readyRecentStaleV1`, the same core as `readyFirstV1`, so "ready by completion" accepts exactly what "stays ready" accepts. No schema constant was needed; the existing `refreshMaximumAgeMilliseconds` and `refreshKeepingFailureCodes` are reused.

## Workspace graph-plan preemption
Not changed. `capacityPriority: "speculative"` on the workspace stage is a deliberate result of incident 2026-12-15 (a warming build starved foreground builds), pinned by `🧪️tests/🌫️background-priority`. The preemption is resumable by design: the capacity schema says finished units stay cached and the run is queued again; the supervisor records a SIGTERM (143) as `interrupted` and retries after the first back-off (not doubled). The unfinishable symptom is removed by rules 1 and 2: a worker whose workspace succeeded within 7 days is ready without running it first, and a refresh failure or preemption keeps a ready worker ready. A worker whose workspace has NEVER passed still has to win capacity as speculative work; making workspace non-speculative would revert the incident fix, so it is left to the owners of the capacity schema.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts` (new `readyRecentStaleV1`, `readyFirstV1`, `readyRecentNamesV1`; `readyStaleIndexV1` and `readyDecideV1` take `recent`; loop writes the marker for first-ready).
- `.../🚦️ready/🧪️tests/🟦️.ts`: test "ready.json says why a stage was started" encoded the old rule (a stale native with a 1 ms old success and no marker); it now sets the clock past the maximum age so the old chain still shows `inputs-changed`.
- New `.../🚦️ready/🧪️tests/🌅️first-ready/🔣️.json` (13 vectors), `🐍️.py` (independent oracle), `🟦️.ts` (7 tests: vectors vs TS vs Python, equality with the refresh rule, real stage names, three loop tests).

## Test results (bun, observed)
- New `🌅️first-ready/🟦️.ts`: 7 pass, 0 fail.
- `🧪️tests/🟦️.ts` after the fix: 73 pass, 1 fail. The failure ("retry exit of the repo command (75)", expects 30000 sleeps, gets 120000) fails identically against a baseline copy of `🟦️.ts` with my loop and decide changes reverted, so it is pre-existing.
- `🔄️refresh`, `🪜️stage-plan`, `🌫️background-priority`, `🎯️probes`, `🔁️resume` together: 38 pass, 4 fail; the 4 are the same names that fail on the baseline run (ready probes stages before workspace, inode/space refusal, raw database error store-full, retry exit 75 graph too heavy).
- `🩹️degraded/🧪️tests/loop.test.ts`: 2 pass, 1 fail on both current and baseline (capability fault test).
- `🧮️early-admission` 9/0, `🧮️stage-need` 5/0, `🤝️holder-custody` 7/0, each on current and baseline.
- Whole sidecar suite (103 files, current code, run while peers were editing): 553 pass, 44 fail, 1128 s. Of those, the failures I could attribute to something other than my change: names identical to the baseline run (24 of the 39 distinct failing names appear in both); a peer-caused import error (`nativeDirectoryRefreshAgeV1` missing from `📏️usage`) that failed several files for a few minutes and later cleared (early-admission, stage-need, holder-custody then passed).

## Unverified
- The remaining failing names (15 distinct) of the full run that were not in my baseline subset (tools-grace progress/series/handoff and "(unnamed)", watchdog adoption x10 in `💓️watchdog`, `🪂️sealed-fallback` x2, `🩹️degraded` stage-order law, `🧱️source-transient` classification, `🗃️store-writer`, `🤝️holder-custody` earlier run) were not re-run against a baseline; watchdog, store-writer, and sealed-fallback do not touch the code I changed, but I did not prove it. Holder-custody and source-transient failures in the full run were not reproduced on re-run (holder-custody passes; source-transient hit the transient import error).
- Not run on a live worker; the g1-m14 behaviour is inferred from the code path and the loop tests, not observed.
- `🐍️.py` of the new test runs under `python3 -I`; no Rust or other-language counterpart exists for the readiness loop.
- Scratch baseline copies of the tests were deleted; no `🗑️generated` folder was created.
