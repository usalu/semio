ready to land: /Users/ueli/semio-wave-sp/1201/H428/stage (lane H428, stage id stage-H428-memory-release-external-and-settled; READY (typecheck of the load file by the train's gate); no overlap with H416/H418/H420/H422, land in any order). The read's memory was NOT measured by me (no idle machine, see "Numbers"); the stage is the one lever the existing samples prove, plus the instrument that measures it on the fleet.

# Result H428: the memory release now fires on late-freed external memory (also while swapped out), at settle round ends and before a seal, and reports what it freed; the heap retainer is still unnamed

## Numbers first
- Before/after peak MB and wall time of `repo-mcp` / `norm-din4108` / 3 probes: **not measured, no after number exists.** Reasons, all checked 12/01 07:10-07:35:
  - coordinator 1-min load 52-101 the whole lane (rule: measure below 40; the log of my sampler stopped at 100);
  - the fleet gave no machine: the production test-file port answered `no-idle-machine` ("15 workers, 1 compatible (pinned to g1-m11), 7 with headroom"); `repo fleet status --json`: 8 of 14 workers `working` (they run this very read in their own readiness loop), g1-m11 `danger`, g1-m13 `guard`, g1-m05 (34 GB free) in stage `tools`. There is no remote command port for a read that is not a test file.
- Evidence I could read without load (`S/origins/<o>/slice-memory.json`, 07:12):
  | worker | phase | rss | heapUsed | external | footprint (heap+external) | external share | objects |
  |---|---|---|---|---|---|---|---|
  | g1-m07 | inventory attempt 2 | 3530 | 2485 | 1622 | 4107 | 39 % | 12.2 M (5.2 M strings, 1.9 M arrays, 0.64 M WeakRefs) |
  | g1-m16 | inventory attempt 2 | 3120 | 2015 | 1246 | 3261 | 38 % | |
  | g1-m03 | inventory attempt 1 (196 s) | 1080 | 632 | 69 | 700 | 10 % | 3.5 M |
  Named collections of m07: settledReads 200 MB, rowPool 47, rowTable 46, originalInferencePublications 30, scopes 16 (the sampler estimates keys only, so it undercounts rows by a large factor); about 85 % of the heap stays unnamed (H422).
- Mechanism proof in miniature (`T/🧰️scripts/H428/external-garbage.ts`, one process, nice 15): reading and parsing a 1.5 MB JSON 360 times keeps `external` between 21 and 46 MB; one `Bun.gc(true)`+`shrink` (pause 18 ms) brings it to 2 MB. External memory is string/buffer backing the runtime frees late; the same effect at 1.2-1.6 GB is what the workers show (H422: m07 1653 -> 225 MB, m16 2102 -> 334 MB within one phase).
- Tests (bun, nice 15, clone of `🔨️modules`+stage): release member 9/9 (255 expects, oracle 141 + 66 cases); `tsc` strict of that test file: clean (4 s). Graph harness tests that extract the load source and mock the release: seal-under-churn + stale-facts 7/7 green with the stage; repair-rounds 30 pass / 2 fail, **the same 2 fail with all-live files in the clone** (pinned-implementation tests are environment bound to the real path; live: 32/32); candidate fails in the clone with live files too (invocation issuance), live 2/2. Not run: typecheck of `📥️load/🟦️.ts` (one process of the whole import graph; load 50-100), `repo land check`.

## Finding (the cut is in the code, not in a new structure)
The worker already had a release (`🧠️memory/🫧️release`, GIS lane addendum 8) but its only trigger is **resident memory above 1.5 x (heap + external)**:
- a worker under swap pressure (m07: rss 3.6 GB -> 1.0 GB while heap+external stays 4.1-4.4 GB) never satisfies it, and the footprint is exactly what the pool measure and the plan guard judge (heapUsed+external);
- it ran only after an owner check, never at the end of a settle round or an inventory attempt (m07/m16 read "attempt 2": the garbage of attempt 1 is still on the heap while attempt 2 starts) and never before the admission memo is sealed.
Neither dedup of observations across owners nor a smaller row representation could be justified: the owner count (621) is ownership-only (607 of them never observed), per-owner JSON is small (H422), the rows are already one instance per distinct row (rowTable + rowPool) and the closure of each rust crate is memoised once per context; the dominant retainer is not named by any measurement that exists.

## Staged (9 files, all bases current)
- `🧠️memory/🫧️release` (schema, `🟨️.mjs`, `🟨️.d.mts`, tests, new oracle `🐍️.py` + fixture `🔣️.json`):
  - `memoryReleaseDecisionV1` now answers the reason: `resident` (as before), `external` (external >= 512 MB and >= 20 % of heap+external, never looks at the resident memory), `settled` (footprint >= 1 GB and 5 s since the last release; used at settle round ends and before a seal); the policy values are in the schema (single source, en/de text).
  - Self-limiting: every release measures what it freed (`memoryReleaseFruitfulV1`: footprint or resident down by >= 10 %); a fruitless one doubles the between-owner interval (15 s x 2^n, n <= 3), a useful one resets it; so a live set that really is large costs a few pauses, not one per 15 s. No ceiling, budget or limit was raised.
  - `[slice-release]` rows now carry `reason`, `footprintAfterMegabytes`, `freedMegabytes`; `stats()` adds `freedMegabytes` and `fruitless`.
- `🕸️graph/📥️load/🟦️.ts` (5 lines): `memoryReleaseV1.settled()` at every `onRound` of the settle, after every inventory attempt, and before `memo-publish` (before the seal); the release stats are a slice-report source `release` (always in `slice-memory.json`).
- Four graph harness tests that inject the release mock (`🔄️candidate`, `🧊️stale-facts`, `🌊️seal-under-churn`, `🩹️repair-rounds`): `memoryReleaseV1:{between,settled}`.
- Oracle: `🧪️tests/🐍️.py` computes the decision and the fruitfulness from the schema JSON independently; the TS equals it on 21 named + 120 seeded decision cases and 6 + 60 fruitfulness cases.

## Land order and live check
Any order (disjoint from H416-H422); `--rebase` if H410/H416 change the graph load file first (it does not). After landing, no tool is needed to measure: on a worker that reads the selected plan, `[slice-release]` lines in the service log and `release` in `S/origins/<o>/slice-memory.json` (`releases`, `pausedMilliseconds`, `freedMegabytes`, `fruitless`) say how much each release freed and what it cost; `T/🧰️scripts/H422/slice-memory-poll.py <origins> <seconds>` follows it without load. Expected: footprint peak of m07/m16 falls toward the 2.5-3 GB live set instead of 4.1-4.9 GB; if `fruitless` climbs to 3 the external memory is live, and the next step is the heap summary below.

## Not done (and how to finish it)
1. The measurement the lane was asked for (peak/wall for repo-mcp, norm-din4108, 3 probes; plan equality oracle against the old read). Plan equality is not applicable: no plan or discovery code changed (a release collects garbage, observations and rows are untouched). Run `T/🧰️scripts/H422/measure-selected-read.sh` (check its `ps` filter against a real worker command line first) on an idle machine at load < 40, in this order: repo-mcp, `@semio-tech/norm-din4108`, the 3 probes, once with `SEMIO_SLICE_MEMORY_RELEASE=off` and once without; the heap summary (armed at 1500 MB) names the dominant retainer for the structural fix (GIS `slice-restart-resume-fix.md` Addendum 10: ids for repeated path/witness strings, drop the captured `observations` after the memo publish, spill cold segments).
2. A heap summary of a real read is still the missing fact (strings are 5.2 M of 12.2 M objects on m07). Nothing structural was changed blind.

## Cleanup
Proof clone (`tc`), blob file, offload-proof copy and probe dir removed; load sampler stopped (pid recorded, checked). Kept: `T/🧰️scripts/H428/external-garbage.ts`, `/Users/ueli/semio-wave-sp/1201/H428/{stage,probe.jsonl,load.log,bases.txt}`. No live file edited, no land check, no sub-agents, ticket not closed.
