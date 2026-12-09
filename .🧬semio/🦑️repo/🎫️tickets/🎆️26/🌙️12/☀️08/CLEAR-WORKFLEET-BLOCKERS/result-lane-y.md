# Lane Y: LaneGrowthRefusedV1 on g1-m01 (repo-mcp) and g1-m11 (native)

Code: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/` (`🧹️gc/🔮️growth/🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/📈️lane-growth/`). No Rust twin exists for the growth rule (grep of `LaneGrowthRefused` finds TS only).

## Defect 1: the estimate
Old rule: `growth = ceil(expected * 1.25) - held`. The margin was taken on the whole crate-set size, so a lane that already held most of it still asked for the margin on all of it (m11: 16.5 * 1.25 - 10.2 = 10.4, though only 6.3 GiB were left to grow; m01 cold: 5.3 * 1.25 = 6.6, correct for cold). The refusal text also printed "grew to 16.5" and "needs 10.5 more" without saying a margin was in it, and "{shortfall} GiB could not be reclaimed" was really the amount still missing (growth + floor - free), not what the reclaim managed.
Fix: `growth = ceil(max(0, expected - held) * (1 + margin))`. The margin applies only to growth still to come, the same for every lane. `marginBasisPoints` stays declared in the schema policy (`growth.marginBasisPoints`, 2500). The message now names the margin (`{marginPercent}`) and says "still missing after reclaiming" (en and de).
New numbers: m11 would ask 7.9 GiB instead of 10.5; m01 (cold) still 6.6 GiB.

## Defect 2: the reclaim
Local evidence (`du` of `.cache/b/r/m/u`, 40 GiB image now): 33 of the 35 GiB are lanes `l/` (8 lanes, 1.5 to 6.1 GiB each, 24 GiB of it Cargo incremental sessions). Every lane has a live holder (`repo cargo` processes of other agents, several running for 2+ hours), so lane eviction correctly skips them (never evict leased lanes). Dry run of `collectIncrementalV1` on the same image says 20 GiB of unlocked incremental sessions are removable, yet the recent `gc.log` rows show `sessions:0` and `lanes:0` at the time of refusal.
Root cause found in `admitLaneGrowthV1`: the single-flight collector returns `{running:true}` when another process (the fleet always has one) holds the collector claim; the admission ignored that result, counted the round as done (`reclaimRounds` was 1) and refused with nothing collected. That matches "2.5 GiB / 0.1 GiB could not be reclaimed": the small shortfall was never even tried.
Fix: a round now waits (`reclaimPollMilliseconds` steps, at most `reclaimWaitMilliseconds`) while the collector runs elsewhere and asks again with the re-measured shortfall; `reclaimRounds` 1 -> 4. All three values are in the schema policy (`growth`). The collector itself (temporaries, incremental sessions, stale targets, idle LRU lanes, retained lanes under demand) is unchanged; it already evicts idle unleased lanes LRU-first. Refusal now only happens after 4 rounds in which a collection really ran (or the collector stayed busy for the whole wait) and the image is still short.
Not changed (needs a decision, left to disk-o): lanes with a live holder that has idled for hours still protect their non-incremental bytes.

## Tests
`🧪️tests/📈️lane-growth`: Python oracle and SQLite oracle updated to the new rule; vector corpus `🔣️.json` regenerated (2 vectors changed) and 2 new vectors added (the m11 and m01 shapes); new test "admission waits for a collector another process runs" (3 calls with 2 poll sleeps, then a perpetually busy collector refuses).
Command: `SEMIO_LANGUAGE=en repo test "<unit-cache>/🧪️tests/📈️lane-growth/🟦️.ts"`. Outcome: see the end of this file.

## Binary pin
`UNIT_CACHE_POLICY_V1` and the messages are schema consts bundled into the repo binary: the schema changed (`growth` policy fields, two messages), so `repo run repo-mcp:install` is needed for installed binaries to carry it.

## What workers need
The code replicates live. Workers pick it up on their next refresh (the repo-mcp stage rebuilds and reinstalls the binary, which is the stage that was failing; once the pinned binary has the new schema, the retry admits the lane or waits for the collector instead of refusing). If the stage itself cannot start because of the refusal, the coordinator should run `repo run repo-mcp:install` once on that worker.

## Verification outcome
`repo test` of the lane-growth file: 7 pass, 0 fail, 124 expect() calls (Python and SQLite oracles agree with the TypeScript rule on all 12 vectors).

# Follow-up: lane protection by stale holders

## Design
A holder marker (`l/<lane>/v/<pid>-<nonce>`) is kept fresh by a heartbeat inside the holder itself, so a wedged but alive process still beats: the marker age says nothing. The lease therefore looks at work, not at the beat. New pure rule `laneHolderLeasedV1` (TS) / `holder_leased` (Rust): a holder keeps its lane iff the lane saw work within `pool.holder.idleMilliseconds` (schema policy, 7200000 = 2 h) OR a non-zombie descendant of the holder (its cargo/rustc children, found through the process table like the stall supervisor does: `processTreeV1`) still runs. Work of the lane = newest of its `usedMs`, the holders' `startedMs` and the mtimes of base, target, temporaries and the `deps` directory of each profile below the target (compilers write there). An unreadable process table counts as running work (fail safe). The process table is only read for a lane that already has no recent work.
`laneLiveV1` (and the Rust `lane_live`) now implement this lease, so every consumer agrees: the collector's `listLanesV1`, the removal re-check in `removeLaneV1`, image retirement, unit retirement. A lane whose holder is alive but idle past the limit is no longer `live`, so `planGcV1` may evict its non-incremental bytes too (retained lanes still go last, under demand). A lane whose holder wakes up later and starts a child simply recreates its directories (cold rebuild); nothing is killed.
Files: `🧵️lane/🟦️.ts` (rule, activity, `laneLiveV1`), `🧯️stall/🟦️.ts` (`activeDescendantsV1`, `readProcessTableSyncV1`), `🧬️schema/🔣️.json` (`pool.holder.idleMilliseconds`, vectors `HolderLeaseVector`, `HolderTableVector`); Rust twin `🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs` (`holder_leased`, `active_descendants`, `parse_process_table`, `lane_activity_ms`, `lane_live_with`) and its schema `pool.holder`.
Schema consts changed again (pool.holder in both schemas): the next `repo run repo-mcp:install` picks them up; I did not install.

## Tests
- `🧪️tests/🫀️holder-idle/` (new corpus `🔣️.json`, Python oracle `🐍️.py`, TS test): lease vectors (6) and process-table vectors (4: no child, cargo+rustc tree, zombie, warden-stopped child), plus a real lane with the test's own live marker: fresh lane leased, idle lane freed, running child keeps it, zombie child does not, unreadable table keeps it. Result: 2 pass, 0 fail.
- Rust: `holder_lease_agrees_with_the_unit_cache_corpus_and_frees_an_idle_alive_holder` in the lanes crate reads the same corpus (outcome below).

## Holders on this machine (`.cache/b/r/m/u/l`)
At the first look (17:40-ish) all 8 lanes had an alive holder (`repo cargo` processes); two of them (p8f1fe pid 97187, pcde2b pid 94800) were 2 h 20 min old, pcf31f (79998) 52 min. When rechecked minutes later those long holders had ended on their own (pids gone), so nothing here was killed or needed killing. Current state, from the process table and lane records:

| lane | holder pid | holder age | descendants | lane last used | verdict |
|---|---|---|---|---|---|
| p137cd | 47773 | 39 min | 3 | 33 min | active (check --tests -p semio-plugin...) |
| p8f1fe | 17556 | 6 min | 0 | 4 min | fresh start |
| pcde2b | 21768 | 3 min | 0 | 2 min | my own `test -p semio-framework-repo-cargo-lanes` run |
| pcf31f | 90449 | 17 min | 3 | 13 min | active |
| pa788a, pe595a, pfcc08, qeabc71 | none | | | | markers released, lanes idle and evictable |

No holder is idle past 2 h right now; none was killed. The earlier 2 h 20 min holders were long compile runs, not wedged ones, which is why the lease keys on descendants and recent work and not on holder age alone.

## Follow-up verification
- TS corpus test `holder-idle`: 2 pass, 0 fail. Rust `repo cargo ... test -p semio-framework-repo-cargo-lanes --lib holder_lease`: 1 passed, 0 failed (reads the same corpus).
- Regression run of the restart-hold and lane-growth test files after the lease change: 2 passed, 0 failed (lane-growth 7 pass).

## Verification (coordinator)
- Restart-hold and lane-growth regression run finished green (lane-growth 7 pass 0 fail; restart-hold 0 fail). Install pending via key-u (`growth`, `pool.holder` pins).
