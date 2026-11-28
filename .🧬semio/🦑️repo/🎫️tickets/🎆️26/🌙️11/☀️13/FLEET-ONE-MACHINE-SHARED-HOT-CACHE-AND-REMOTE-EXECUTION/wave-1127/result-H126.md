# H126: owner pool refusal, fleet adoption and local inference rate

Stage: `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H126/stage` (lane H126, title "Owner pool retry backoff"). Touches graph-read code (`project-nodes/owner-pool`): the landing train must hold it until the running whole-graph read (pid 41584) ends.

## 1. What really happened (the premise needs a correction)
Source: `H108/graph.log`, lines 52,057-58,778 and the end of the log (68,375).

- The breaker was open because earlier requests of this machine got no answer: `breaker-open` is the client circuit breaker of `graph-state/exchange` (`code breaker-open`, "an earlier request of this machine got no answer, the cache is left alone for a while", transient). The log before 52,057 shows the sequence: capacity refusals (507, store 43.95 of 44 GiB cap, lines 29,006, 37,590, 39,652) and an earlier `breaker-open` for a 36-owner wave at 36,307 that was offered again at 36,352.
- One transient refusal does NOT drop the fleet for the whole wave. The log line 52,058 (5054 owners "not accepted") is followed at line 52,092 by `owner pool 4d910679a076: 5054 owners published to the fleet`, about 35 log lines later. The publisher (`owner-pool/publisher`) keeps `retryable=true` for a transient refusal and offers again after `faultRetryMilliseconds` (30 s) from `learn`/`miss` events. A second refusal (`pointer-read`, `unavailable`, line 52,704) was recovered the same way: the wave was republished as `b393cdfa585e` with the 4758 remaining owners (shrink republish) and kept alive every few minutes (lines 52,928 ... 57,891).
- So the wave was served by the fleet all along: at the end of the log 3139 of 5054 owners were done: 151 present, 1661 fetched from the fleet, 1327 inferred here; 1899 still "wanted from the fleet".
- Weaknesses that were real: (a) the retry was a fixed 30 s with no growth and only triggered by `learn`/`miss` events, which a blocked event loop (process at 10 GB) emits rarely; (b) no timer of its own.

## 2. Fix (staged)
- `owner-pool/🟦️.ts`: new `ownerPoolRetryDelayV1(failures)`: 30 s, 60 s, 120 s, 240 s (cap `faultRetryMaximumMilliseconds`), reset by a success.
- `owner-pool/🧬️schema/🔣️.json`: `faultRetryMaximumMilliseconds: 240000`.
- `owner-pool/📣️publisher/🟦️.ts`: a transient refusal arms an unref'd timer (injectable `schedule`) that offers the wave (or the keep-alive renewal) again after the growing delay, independent of events; cancelled by success and by `finish`; `alive` uses the same delay. Remaining owners are re-offered by the existing shrink republish, `ask(units)` batches stay as they are.
- Tests: `owner-pool/🧪️tests/🧯️backoff/` (language-agnostic table `🔣️.json`, SQLite oracle for the delay, publisher behaviour with injected scheduler).
- Not changed: local inference memory bound. The process holds 10.3 GB against a 2.3 GB grant (82 M live objects: 31 M strings, 22 M arrays) from earlier phases, so the footprint gate reports "headroom -4673 MB, inferring one project at a time" and looks wait at the gate (342 waits, 34,539 s summed over parallel looks). That is retained graph state, not inference growth; shrinking it needs a read to measure and is a separate item (see findings).

## 3. Rates (measured from the log, `still running after N s` stamps)
- Local inference: 63 -> 1310 inferred here between 21,160 s and 31,282 s = 1247 owners in 10,122 s = 7.4 owners/min with 8 running (the 4/min of the brief is the serial phase "one project at a time" before the pool recovered).
- Fleet adoption: 345 -> 1613 fetched = 1268 owners = 7.5 owners/min.
- Together 14.9 owners/min; 1964 owners left at the end of the log = about 130 min, not 10 h.
- Farm capacity now (`S/origins/*/pool.json`, 11/28 11:4x): 8 workers pulling, summed ownersPerMinute about 36 owners/min (m15 12, m14 8.6, m06 5.6, m03 5.2, m11 1.8, m01 1.2, m10 1.2, m02 0.6); most workers show running 0-1 of their slots (reason `starting`/`nothing-fits`: 16 GB machines, 1.5-2.4 GB rss, grant 4.9 GB), m05/m12/m13 are stuck on old waves (pool.json 8-21 h old). If every one of the 12 Ready workers ran its slots at the m15 rate the farm would take about 100+ owners/min (about 5054/100 = 50 min).

## 4. Gate output (`repo land check <stage>`, load 66 on the coordinator, run 11:5x)
```
debug-lines: passed        dangling-imports: passed        typecheck: passed (113 s)
rust: skipped              suite-law: skipped              bench: skipped
tests: FAILED (288 s)
  owner-pool/🧪️tests/🧯️backoff/🟦️.ts (new): 4 pass, 0 fail, 33 expects
  owner-pool/🧪️tests/🟦️.ts: 32 pass, 2 fail  (both are host-state dependent, not touched by this change)
    - "sizing, limits ... equal an independent Python implementation": the fixture expects freeMegabytes 7532 / heldMegabytes 0 / children 4, the live coordinator reports 1118 / 6414 / 5 (swap full, load 66): the test reads the live host.
    - "real processes ... scale with the number of children": per-minute ratio 1.68 against the required 1.8 under load 66.
```
Verdict: new code green (typecheck, imports, 4/4 new tests); the gate is red only through the two load-dependent legacy tests above, which also need a quiet host on the live tree. The first check run (red on a wrong import depth in my new test) was fixed.

## 5. Tests (language-agnostic + oracle)
`🧯️backoff/🔣️.json` is a data table (failures -> delay) any language can replay; `bun:sqlite` computes the same delays independently (`min(max, base * (1 << (n-1)))`) and must equal the table and `ownerPoolRetryDelayV1`. Behaviour tests with an injected scheduler: delays 30 s, 60 s, 120 s then success arms nothing; `finish` cancels the timer and a late firing offers nothing; two timer firings never run two offers at once.

## 6. Expected speedup
The retry change itself is a robustness gain (a refusal never waits on events, repeated refusals stop hammering a breaker); it does not move the main phase. The main phase is bound by (a) the parent process at 10.3 GB against a 2.3 GB grant (one-project-at-a-time inference, looks at the memory gate) and (b) workers running 0-1 of their slots. Derived: today 14.9 owners/min total; filling the worker slots to the m15 rate (12/min per machine, 8-12 machines) gives 100-140 owners/min from the fleet, i.e. the remaining 1900 owners in about 15-20 minutes instead of 130; this needs the worker-side slot issue (reason `starting`, running 0/N) fixed, which is not in this stage.

## 7. Open findings (not staged)
1. Parent heap 10.3 GB (31 M strings, 22 M arrays) retained from the closure/shared-closure phases: the footprint gate can never admit under a 2.3 GB grant, so every inference runs alone and looks wait at the gate. Releasing per-phase caches (take-memo, closure rows) before the main phase is the lever; it needs a measured read.
2. Workers m05, m12, m13 hold waves 8-21 h old (`pool.json` stale): they never move to the current wave.
3. The brief's claim "gives up on the fleet for the whole wave" is not what the code does; the log proves the retry works.

Landing: this stage touches graph-read code (`project-nodes/owner-pool`); the landing train (H120) must hold it until the running whole-graph read (pid 41584) has ended.
