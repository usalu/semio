# Result H248: landing train v8

Tool: SP/H248/land1.sh <logdir> <id> <stage>...; logs W/🗑️generated/H248/ (train.log, probe.txt).

| stage | time | rollback id | gates ran | fleet before (ok; ready/working/silent/offline/absent) |
|---|---|---|---|---|
| SP/H244/stage (single --rebase) | 12:14 | stage-H244-20261129T111456-9ec192 | n/r from log; land-H244.txt | ok 4 (8/5/0/2/2) -> ok 7 (8/5) |
| SP/H242/stage-B (single --rebase) | 12:30 | stage-B-20261129T113053-02d9aa | tests waited on shared bun; land-H242B.txt | ok 6 (8/5/0/2/2) |
| SP/H241/stage (single --rebase) | 12:40 | stage-20261129T114024-0036f7 | land-H241.txt | see train.log |
| SP/H238/stage (single --rebase) | 12:52 | H238-20261129T115252-936e06 | land-H238.txt | see train.log |
| SP/H251/stage-1 (single --rebase) | 13:25 | stage-1-20261129T122529-81f1ba | land-H251-1.txt | see train.log |
| SP/H251/stage-5 (single --rebase) | 14:05 | stage-5-20261129T130510-d36682 | land-H251-5.txt | see train.log |
| SP/H243/stage (retry, single --rebase) | 15:01 | H243-20261129T140110-1a362b | land-H243b.txt | see train.log |
| SP/H240/stage (single --rebase) | 15:09 | stage-H240-20261129T140945-8e2b77 | land-H240.txt | see train.log |

Cache watch after H244: probes 12:15-12:25 in probe.txt. Old process 2.9-7.9 s; refused 12:17:57-12:20:03 (restart, ~2.5 min); after: median 0.21 s, max 0.74 s.

## Unlanded, exact reds
- **SP/H251/stage-2 RED 13:48** (single --rebase, log land-H251-2.txt; typecheck passed on fleet g1-m11 208 s, suite-law passed here 705 s, tests ran here, no fleet worker: infrastructure): `build/🕸️graph/🕰️generations/🧪️tests/🟦️.ts:537:18` 'a shared file edited every few hundred milliseconds never restarts a 300 project build...' `expect(busyMs).toBeLessThanOrEqual(1.2*quietMs+500)` Expected <= 17123.6, Received 17515 (wall clock under load). Nothing applied.
- **SP/H253/stage REFUSED 15:10** (log land-H253.txt, no gate ran): `Rebase conflict in build/🚢️fleet-status/🟦️.ts: both sides changed the same lines` / stale base (live changed by H240 15:09 and H243 15:01). Owner re-bases on live.
- **SP/H251/stage-3 RED 14:30** (retry, log land-H251-3b.txt; all gates on this machine, no fleet worker: infrastructure): typecheck NOT VERIFIED (host budget 842.86 s expired, compiler timeout 600 s; files `🌡️host-capacity/📡️sampling/🟦️.ts`, its test, `📈️wave-row/🟨️.d.mts` +3); tests FAILED: `build/🕸️graph/📈️wave-row/🧪️tests/🟦️.ts:120:57` source(`🔌️load/🟨️.mjs`) does not contain `published:builder&&host.published?(generation,info)=>host.published(generation,info):undefined` (the named overlay artefact). suite-law passed. Nothing applied.
- **SP/H251/stage-3 REFUSED 13:49** (log land-H251-3.txt, no gate ran): `/title must contain at most 200 character(s)`; owner shortens the title.
- **SP/H243/stage RED 13:17** (single --rebase, log W/🗑️generated/H248/land-H243.txt; typecheck passed 793 s; suite-law and tests ran on this machine, no fleet worker: infrastructure): (1) suite-law FAILED 209 s: `build/🗂️suites/🧪️tests/🟦️.ts:68:24` unrouted = [`🧺️fleet-collect/🧪️tests/🟦️.ts`] (new test file, no suite row); (2) tests FAILED 250 s: `build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts:345:92` 'a stage outlives the runner that started it...' the sleeper process group was not gone within 3000 ms after cancel (load-dependent). Nothing applied. H240 (after H243) not attempted.
