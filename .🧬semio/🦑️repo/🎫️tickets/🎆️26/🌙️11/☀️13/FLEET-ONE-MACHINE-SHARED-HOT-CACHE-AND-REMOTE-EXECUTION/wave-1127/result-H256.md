NOT READY: SP/H256/stage (stage built on live at 15:00, 12 files, 5 new; new need test 7/0 against the independent Python oracle (70 cases, vectors fresh) and all 9 staged .ts files parse; NOT RUN: typecheck of the stage and the touched existing tests (agent why/disk, unit-admission, placement/scheduler, checkout-test client/policy): hand to a worker or to the train's gate in an overlay, nothing of this ran on a fleet worker)

SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad ; stage = SP/H256/stage (stage.json, base/, tree/). Data/scripts of this lane: SP/H256 (table-now.txt, rings.ts/rings.json, re.txt).

# 1. Per worker now (11/29 14:50-14:55, store memory.json 1-4 s old, `repo remote-execution status` 14:50, scheduler log 23:01-14:47)
`repo fleet run` does not exist in the live CLI (H172 s4 is not landed); nothing was run on a worker, only read.
Floor = 2048 MB (12.5 % of 16 GB), interactive reserve 4096 MB, warden guard line 1638 MB. "room" = available - floor. Need of the gate today = 2048 MB undeclared (build kind), real: typecheck >= 3.2 GB (lower bound, H146), vitest file 1.4-3.2 GB held (g1-m03/m16 tree, 14:50).
| worker | avail MB | warden level / trigger (now) | swap used/free | room | subjects held (MB, kinds) | booked grants (MB) | foreign (MB) | scheduler headroom (256 MB probe) | verdict for a 2048 MB gate |
|---|---|---|---|---|---|---|---|---|---|
| m01 | 5533 (3435 at 14:50) | calm (danger/compressed 14:50) | 454/1593 | 3485 | 1477 pool-child, cargo, git | 5394 | 7137 | true | admits at 14:55; held at 14:50 (danger: any unit >= 512 MB) |
| m02 | 5227 | guard/swap-free (danger 14:50) | 2180/891 | 3179 | 6985: slice-worker 3.9 GB, stage 3.5 GB, units 2.7 GB | 3683 | 8115 | false | worker is in the readiness stage (not a peer) |
| m03 | 5777 | guard/swap-free | 3159/936 | 3729 | 832 vitest, browser | 11700 (5 grants) | 8101 | false | physically fits; refuses `memory` on the budget (booked 11.7 GB) |
| m04 (linux) | 6164 | guard/grant | 6907/2039 | 4183 | 6916 cargo 2.9 GB | 12070 | 3819 | true | tools stage failing (33 attempts), not a peer |
| m06 | 6346 | calm | 2475/1621 | 4298 | 4380 | 7193 | 7786 | false | readiness stage running |
| m07 | 4627 (3326 at 14:50, warn, swapping 7.7 MB/s) | calm (danger/compressed 14:50) | 3414/1705 | 2579 | 3245 (slice-worker 8.5 GB at 14:50) | 10686 (6) | 12187 | true | pressure-warn at 14:50: a 2048 MB unit is over the 1024 MB warn cap |
| m08 | 5265 | guard/swap-free | 3191/904 | 3217 | 1713 | 13000 | 10941 | false | readiness stage running |
| m10 | 5381 | calm | 2593/1502 | 3333 | 1650 cargo | 8723 | 9539 | true | 825 refusals today, 735 `memory` |
| m11 | 4578 | danger/swap-free | 1614/433 | 2530 | 6846 browser 1.8 GB | 7550 | 8106 | true | held by the warden (danger, trigger swap-free = less than one 1 GB swap file free) |
| m12 | 4204 (4734) | guard/compressed | 2302/769 | 2156 | 3210 | 11315 (6) | 7059 | true | typecheck cannot fit (needs 3600), a test file fits |
| m13 | 5245 | guard/swap-free | 2523/548 | 3197 | 6208 | 13885 | 8318 | false | |
| m14 | 5548 | calm | 1332/715 | 3500 | 529 + slice worker 3.3 GB | 7684 | 6124 | true | |
| m15 | 5578 | calm | 672/1375 | 3530 | 877 + slice worker 3.2 GB | 7254 | 6210 | true | |
| m16 | 4585 (836 critical at 14:50) | calm | 2987/1108 | 2537 | 11117 | 5135 | 7184 | false | critical swapping earlier, "offline" 69 min in the status |
| m05 (win, 64 GB) | 40134 | calm | - | big | 0 | 8704 | 31716 | true | not a peer (readiness stage 10 attempts) |
Threshold the worker compares with: `tryHold` (host-capacity gate, request `lent`, 2048 MB): needs observed room (available - floor - unrealized) >= 2048 AND budget room (total - floor - max(unmanaged, warden foreign, 4096) - committed) >= 2048. With foreign 6-12 GB the share to divide is 2-8 GB; with booked grants of 5-14 GB (3-7 times what the subjects hold) the budget room is negative on 13 of 14 workers if the grants count at their booking, on 5 of 14 even at what the subjects hold (m02 -764, m07 -1096, m11 -616, m13 -190, m16 -3965). The scheduler's `headroom` is true for 9 of 15 workers meanwhile.

# 2. Share of the day and what dominates (rings t2, 1-minute buckets, 23:00 11/28 to 14:50)
| worker | calm % | guard % | danger % | pressure warn+ % | available median / p10 MB | available < 3686 MB % |
|---|---|---|---|---|---|---|
| m01 | 12 | 28 | 60 | 28 | 4962 / 3878 | 3.9 |
| m02 | 46 | 9 | 46 | 46 | 4261 / 3163 | 31.8 |
| m03 | 19 | 72 | 9 | 5 | 5760 / 4334 | 2.1 |
| m06 | 60 | 15 | 25 | 24 | 5582 / 3974 | 5.1 |
| m07 | 67 | 12 | 21 | 21 | 6353 / 3420 | 13.3 |
| m08 | 36 | 43 | 22 | 20 | 4973 / 3855 | 6.0 |
| m10 | 76 | 8 | 15 | 13 | 5125 / 4035 | 3.6 |
| m11 | 80 | 4 | 16 | 15 | 5328 / 4067 | 3.9 |
| m12 | 32 | 39 | 29 | 28 | 4773 / 3583 | 12.3 |
| m13 | 52 | 12 | 36 | 18 | 5337 / 3747 | 8.5 |
| m14 | 76 | 4 | 20 | 18 | 5066 / 3924 | 4.7 |
| m15 | 94 | 2 | 5 | 5 | 6168 / 5157 | 1.7 |
| m16 (11.5 h) | 68 | 2 | 30 | 31 | 5193 / 3385 | 16.4 |
| server | 31 | 3 | 66 | 65 | 7223 / 5784 | 0 |
Available memory median 4.2-6.4 GB on every 16 GB Mac, p10 3.2-5.2 GB, below 2150 MB in 0-1 % of the samples and below 3686 MB in 2-32 %: memory is NOT what the warden reacts to; the levels come from the compressed-memory (36 % of RAM = danger when pressure is not normal) and swap-free (free swap < one 1 GB swap file while the volume has 28-82 GB free, i.e. macOS grows swap) lines.
Scheduler log (23:01-14:47): 26,446 declines, 25,853 with `1 compatible` (the gate is pinned to one Ready peer), while 1-11 other workers (median 4) reported headroom; 4,834 worker refusals: memory 3,614, not-ready 598, pressure-warn 393, input-differs 155, queue-order 40; per worker m03 830, m07 739, m10 825, m11 437, m12 371, m13-15 together 1,249, m01 201. 14:10-14:15: 83 declines, 48 refusals, 6.1 workers with headroom on average. The land logs (H248): 143 "no-idle-machine: No other machine has headroom", 5 "every Ready machine already runs another test file of this run", 18 queue-timeout.
Slice re-inference per landing (ready-timings): workspace stage runs of 35-159 min and almost all `stage-failed`/interrupted (m01 14:09+35 m, 12:23+102 m; m02 12:12+159 m; m06 13:19+64 m, 09:57+67 m; m08 11:29+50 m); busy share of the day (union of stage runs in the kept records, a lower bound) m01 89 %, m16 80 %, m08 73 %, m04 63 %, m06 53 %, m05 48 %. No run after 13:25 completed `ok` on a worker I can see, so no shrink is visible; H251 stage-1's effect cannot be read yet. Workers in a stage are not peers (`peers()` = liveness `ready` only): at 14:50 9 of 15 were Ready, 6 not. This is the second cause: it removes machines, it does not make the Ready ones refuse.
Dominant for the gates: (a) the pinned Ready peer answers no headroom or refuses `memory`/`pressure-warn`/`not-ready` (the counts above), (b) the Ready set is only 8-9 machines, of which 3-4 are in warden guard/danger at any time.

# 3. The rule (file:function)
- `🌡️load/🟦️.ts:buildRemoteExecutionLoadReportV1` (`headroom`, `freeMegabytes`): the machine reports headroom for a 256 MB probe with `evaluateRemoteExecutionAdmissionV1`; no warden hold, no foreign memory, no pressure cap for the real unit. The scheduler (`⚖️placement:placementHasHeadroomV1`) trusts it.
- `👷️worker/🟦️.ts` (poll/task `admit`) + `🛰️agent/🟦️.ts:admit/reserve`: the checkout test arrives with `peakMegabytes` 0 (`🔬️checkout-test/📐️policy:checkoutTestPlatformV1` declares none), so the worker asks 2048 MB (`remoteExecutionActionMegabytesV1`, build kind), then `reserve` -> `tryHoldHostCapacityV1` with the warden: `hostWardenHoldsV1` refuses every unit >= 512 MB at level danger and at guard unless available - need >= 1638 MB, and `foreignOf(warden)` (sum of process RSS outside the grants, 6-12 GB: counts shared pages per process) is a floor of the unmanaged memory; `decideHostCapacityV1` then charges grants by `observedMegabytes ?? reservedMegabytes` (committedOf), so unobserved booked grants (graph-farm, readiness stage) of 5-14 GB count in full against the 2-8 GB share. The reasons fold into `memory` / `pressure-warn`.
- `remoteExecutionPressureGateV1`: under pressure `warn` only a unit <= 1024 MB passes (`warnMaximumMegabytes`): a 2048 MB gate never does.
- `🗓️scheduler/🧊️cooldown`: a refusal with peak 0 gets a class cool-down with `peakMegabytes` 0, which stops every request incl. the smallest, 10 s then 20, 40 ... up to 300 s (streaks seen: 894 first, 23 second refusals: mostly 1, so the cool-down is not the main loss); the scheduler answer to the gate is the constant `DECLINED` text with no numbers.
- Same need for a 0.5 GB and a 6 GB action? No: every undeclared action is 2048 MB; every declared one its peak; there is no class table. The premise "small typecheck 0.5 GB" is wrong: typecheck is >= 3.2 GB, a vitest file 1.4-3.2 GB. A 16 GB worker has 2.1-4.3 GB of room above the floor, so a test file fits most of the time, a typecheck only when room >= 3600 MB (available >= 5648): m03, m04, m06, m14, m15 right now, m12/m07/m13 not.
- H185 (scheduler books vs capacity ledger): it is the same family (two books that disagree), staged and not landed; it does not replace this fix, because the disagreement here is report vs worker, not scheduler vs ledger.

# 4. Changes (stage SP/H256/stage, base = live 15:00; paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/`)
1. NEW `🌡️load/🧮️need/` (schema `🧬️schema/🔣️.json`: class table typecheck 3600 MB (measured >= 3171, lower bound), test-file 2304 MB (measured 1418-3187), rules, bilingual texts; `🟦️.ts`): `decideRemoteExecutionNeedV1` (pure: critical/swap refuse, warden hard trigger refuses, room above the floor less the ungrown part of running units must cover the need, else yield plan, pressure warn needs 1024 MB margin above 1024 MB, warden guard line after the action, danger only for <= 2304 MB), `planRemoteExecutionYieldV1` (pause not cancel, largest first, half counted, provisional share), `remoteExecutionNeedInputOfV1` (fresh warden state only), `remoteExecutionNeedTextV1` (en/de with numbers), `remoteExecutionNeedClassOfV1`.
2. `🛰️agent/🟦️.ts`: a task that declares <= 4096 MB is judged by that rule (slots and CPU load still apply), not by the ledger and the warden hold; admitted units skip the retained grant (`needAdmitted`), refusals carry the numbers (`why`, en / de). `yield` is treated as a `memory` refusal: the pause port is NOT wired (a port that SIGSTOPs the readiness stage and resumes through the warden suspension records is the next stage).
3. `🌡️load/🟦️.ts` (type `why?`), `👷️worker/🟦️.ts` (message and log line carry it), `🗓️scheduler/🟦️.ts` (declines say `(16 workers, 1 compatible, 6 with headroom)` and the refusing worker's numbers; the `refused` event shows them), `🗓️scheduler/⚖️placement/🟦️.ts` (a gate-class peak needs no reported ledger spare), `🚀️offload/🔬️checkout-test/📐️policy` + `🔌️client` (the gate declares `semio-peak-mb` = class need: typecheck gate 3600, test file 2304).
4. Tests: `🧪️tests/🧮️need-admission/` (🟦️.ts 7 tests, 🐍️.py oracle, 🔣️.json 70 vectors: 22 worker states of today (14:50/14:55 rows incl. danger/compressed, critical swapping, guard swap-free, slice worker rows, ungrown units, no warden) x typecheck/test-file/other + large defer; injected warden states and samples; texts en/de; yield plan).

# 5. Proof
Ran (coordinator, load 25-30, one process each, no repo land): `bun test` of the new test file from the stage tree: 7 pass / 0 fail, 138 expects; `python3 🐍️.py --check`: fresh; Bun transpile of all 9 staged .ts files: parse ok. Not run: typecheck (a defect is likely somewhere: agent `needRefusal` narrowing, `unit.held` use, `HostWardenStateV1` vs `RemoteExecutionNeedWardenV1`, placement import cycle `load/🟦️.ts` <-> `need`), existing tests of the touched files (🧪️tests/🔎️why, 💽️disk, 🏋️unit-admission, 🧮️single-charge, 🌐️fleet, scheduler/placement tests, checkout-test tests; a placement test with a peak of exactly 2304 or 3600 would change), any spawned worker. Behaviour change to expect and gate: every declared unit <= 4096 MB (compile units with a learned peak too) is now judged physically; two units admitted a second apart are protected by `ungrownMegabytes` (held units) and by the scheduler's own charge, not by a ledger grant.

# 6. What the next landing gate should show
With the stage live: typecheck and test gates waiting line `no-idle-machine: No other machine has headroom (16 workers, 1 compatible, 6 with headroom)` or `... (<worker>: The machine has no headroom: memory (typecheck needs 3600 MB, only 2156 MB are free above the floor of 2048 MB ... / ...))`; test files admitted on every Ready 16 GB worker with >= 4.4 GB available and no hard warden trigger (today 8 of 9 Ready ones); typecheck on workers with >= 5.7 GB available; `refused` events with numbers instead of bare `memory`. If a gate still falls back: read the number in the line, it is the room that was missing.

# Left / for the successor (handover)
1. Typecheck the stage in an overlay on a worker and run the touched tests listed in 5; fix what shows. 2. Wire the pause port (readiness stage and slice workers: SIGSTOP via the warden suspension records, resume after the gate ends; measure the real freed memory before trusting the provisional 50 % share). 3. Make the load report honest per class (add the class verdicts so the scheduler never places what the worker refuses). 4. Warden: `swap-free` danger/guard while the swap volume has tens of GB free (macOS adds 1 GB files) holds 33-88 % of the day: the line should use the growable room (`swapRoomMegabytes` is already computed) - a warden change, not staged. 5. `foreignOf` counts RSS sums; measure against total - available - subjects (m03: 8101 vs 9775). 6. Slice re-inference (35-159 min, failing) keeps 6 of 15 workers out of the peer set: lane H251/H254 territory.
