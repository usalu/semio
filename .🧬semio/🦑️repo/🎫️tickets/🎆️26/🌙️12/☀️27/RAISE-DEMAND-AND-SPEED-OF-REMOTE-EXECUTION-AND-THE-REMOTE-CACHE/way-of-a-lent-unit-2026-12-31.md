# The way of one lent compile unit (2026-12-31, about 18:30, hub g1-server)

Marks: **[M]** measured here from records, **[R]** read in code, a policy text or an older record, **[I]** inferred or guessed.
Paths: `RE` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution`.

## Answer
- [I] The way today is about **2 to 2.5 s in the median**, not 6 s. The 6 s is a text of 27 to 30 December [R] (`RE/🚀️offload/⏳️unit-wait/🔣️.json`).
- [M] Between "action stored" and "result stored", minus computing: median 1.9 s, p90 4.0 s (n=34). The sender's work before and after comes on top and has no numbers.
- [R] On 27 December one lease check asked one HEAD per blob (p50 23.7 s for 186 blobs, load 55; `rce-logs/round-trip-probe.out`). One POST (p50 0.9 s) is in the code today.

## Steps, code and what records a time
| # | step | file:line [R] | time recorded |
|---|---|---|---|
| 1 | wrapper: key, ask the caches | unit cache `📜️script.ts:189-440` | unit event log of the sender |
| 2 | plan, session, probe | `RE/🚀️offload/🟦️.ts:317-349` | sender `x/offload.jsonl`: `plan` |
| 3 | hash inputs, ask for missing (1 POST), PUT 8 at a time | `RE/🚀️offload/📜️action/🟦️.ts:68-125` | sender: `upload` |
| 4 | Execute; scheduler reads action, cache lookup, placement | `RE/🗓️scheduler/🟦️.ts:249-276` | no |
| 5 | scheduler reads the whole input tree and leases it, only then queues | `…/🟦️.ts:279-284`, `🗓️scheduler/🔐️input-leases/🟦️.ts:12-59` | no |
| 6 | queued to assigned | `🗓️scheduler/🟦️.ts:662-665` | last 512 waits as p50/p90 in status (`:864`), not per unit; `assigned` is filtered from the log (`🛰️sidecar/🗓️scheduler/🟦️.ts:47`) |
| 7 | worker: poll, admission, grant | `RE/👷️worker/🟦️.ts:830-857`, `🛰️agent/🎟️lease/🟦️.ts:60-90` | no |
| 8 | read action, then command | `👷️worker/🟦️.ts:501-505` | yes (`worker_start` to `input_fetch_start`) |
| 9 | fetch inputs, lay out root | `…:461-479, 528-538` | yes, with files and bytes (`input-fetch`) |
| 10 | sandbox and compiler | `…:575-589` | yes (`execution_*`) |
| 11 | hash outputs, ask for missing, upload | `…:597-639` | yes (`output_upload_*`) |
| 12 | report; scheduler stores the result | `…:784-813` | only the file time on the hub |
| 13 | sender reads result, fetches outputs, places them | `🚀️offload/🔌️client/🟦️.ts:169-211` | sender: `download` |

The worker writes its times at `👷️worker/🟦️.ts:648-652`. The sender writes `plan, upload, queue and execute, download` at `🚀️offload/🟦️.ts:104`, but only in its own `.cache`.

## Numbers
Source [M]: action results with worker times in the hub's cache, stored since 17:40 (`.cache/b/p/m/fleet/cache-server/v1/main/ac`). All in ms.

| step | g1-m22 n=1321 median | p90 | g1-m17 n=289 median | p90 |
|---|---|---|---|---|
| read action and command (8) | 51 | 327 | 109 | 516 |
| input fetch and layout (9) | 224 | 730 | 336 | 1952 |
| computing (10) | 1172 | 4742 | 982 | 5096 |
| output upload (11) | 204 | 822 | 268 | 1110 |
| worker total | 1908 | 6333 | 2202 | 7600 |
| worker total minus computing | 606 | 1907 | 901 | 3141 |
| worker done to result on the hub (12) | 111 | 322 | 129 | 409 |

- [M] g1-m22 shares of worker time: computing 68 %, fetch 14 %, upload 14 %, reading action and command 4 %.
- [M] 932 of 1321 units (71 %) computed under 2 s; 43 % under 1 s. Their way inside the worker: median 521, p90 1400.
- [M] Per unit, median: 244 files from the blob cache (159 MB), 14 fetched (2.7 MB), 2 outputs.
- [M] Fetch by files fetched: 0: 51 (n=35); 1 to 9: 153 (n=480); 10 to 99: 281 (n=765); 100 and more: 1840 (n=41).
- [M, two clocks] Action stored to worker start (steps 4 to 7): median 509, p90 2169, n=34. Only 34 rustc actions of g1-m22 still had their blob in `~/.cache/semio/cas`.
- [M, two clocks] Action stored to result stored: median 3719; computing of the same units 1474.
- [M] Sender's whole attempt, only units that waited for a worker (`unit-waits.json` of 14 machines): mean 5.7 s on 31 December (n=49, 0.64 s waiting, 9.2 s at home by record), 14.1 s on 30 December (n=36). It includes computing and is not a median.

**No numbers:** wrapper start; steps 2, 3 and 13 (recorded, but on the senders); steps 4, 5, 6 and 7 one by one; step 12's report apart from storing. `open-m22.log` and `open-m17.log` hold start times only, `build-scheduler.log` no assignment or completion. `quarter-hours.md` holds counts.

## What makes it slow
- [R] In a row, could run together: tree walk before queueing (step 5); action then command (8); a folder's subfolders start only after its files are placed (`👷️worker/🟦️.ts:473-478`); result folder, root file, outputs, stderr, stdout are read one after another (`🔌️client/🟦️.ts:177-181`).
- [R] One request per file: input GETs, output PUTs, and one HEAD per output blob, because the worker asks without a lease (`🗄️content/🟦️.ts:225-247`). Nothing is compressed.
- [R] Fixed pauses: 2000 ms after the worker's admission refuses at poll time (`👷️worker/🟦️.ts:833`); grant retries 50/100/200/400 ms. Execute is a stream and the poll is long: no polling delay when idle.
- [R] The grant is taken inside the poll loop (`…:852`): the next poll starts only after it.
- [R] The sandbox is probed once per worker start, not per unit (`…:722`). Cached inputs are cloned one by one, not re-hashed.

## At most five changes, best first
Every saving is per unit, in the median. None was tried.

| # | change | where | saves | basis | risk |
|---|---|---|---|---|---|
| 1 | queue first, walk and lease the input tree beside it (or let the sender hand over its blob list) | `🗓️scheduler/🟦️.ts:279-284`, `🔐️input-leases/🟦️.ts:12-59` | 0.1 to 0.4 s | guessed: one request per folder blob plus one POST, inside the 0.5 s of steps 4 to 7 | a missing blob is seen by the worker instead (it already names all, `👷️worker/🟦️.ts:655-658`); the sender's lease covers the gap |
| 2 | read result parts all at once | `🚀️offload/🔌️client/🟦️.ts:169-181` | 0.1 to 0.3 s | guessed: 3 to 4 round trips in a row; a 1 MB GET took 0.7 s under load 55 [R] | low; keep the digest check |
| 3 | fetch small inputs in one batch request, start subfolders together with files | `👷️worker/🟦️.ts:461-479`, `🗄️content/🟦️.ts:252`, cache server | up to 0.2 s, far more at 100+ files | computed: 281 ms (10 to 99 fetched) minus 51 ms (none fetched) | new server route; memory bound and per-blob digest check needed; most work of the five |
| 4 | upload: one batch "what is missing" (or plain PUT for new outputs), asked while hashing | `👷️worker/🟦️.ts:597-639`, `🗄️content/🟦️.ts:225-247` | 0.05 to 0.1 s of 0.2 s | guessed: one HEAD round trip saved | a batch query must not leave a lease on outputs |
| 5 | wake the poll on a change of memory or grants instead of 2 s; poll while the grant is taken | `👷️worker/🟦️.ts:830-857` | 0 in the median, up to 2 s in the tail | guessed from the constant | over-booking a small machine |

Do 1 and 2 first: small, local, on every unit. Measure (below) before 3.

## Several small units in one trip
- [M] Records of shared units on the hub (`rce-logs/20261231/units.jsonl`, 29 December 21:08 to 31 December 00:44, 21 142 units): under 0.5 s: 53 %; under 1 s: 72 %; **under 2 s: 83 %** (17 579), holding 17 % of 52 638 s compile time; 2 to 6 s: 9 %; over 6 s: 8 % holding 71 %. [I] `cost` is read as the compile time of the machine that shared the unit.
- [M] Fleet counters of small units kept at home since 30 December (`unit-waits.json`): of 34 435 waits, 81 % under 0.5 s, 12 % at least 2 s, 7 % at least 6 s. A unit that home starts at once gains nothing from any way.
- [I] A trip of n units, run one after another on one worker slot, from g1-m22 medians of units under 2 s: fixed part about 0.6 s (steps 4 to 7, 0.5; report, 0.1), per unit about 0.4 s (read 0.05, fetch 0.2, upload 0.16) plus sender parts, unknown. Way per unit: n=1: 1.0 s; n=4: 0.55 s; n=8: 0.48 s. Shared inputs could lower the per-unit part.
- [I] Price: results arrive at the end of the trip unless streamed one by one, computing adds up on one slot (8 x 0.5 s = 4 s), and the sender needs a broker: Cargo starts one wrapper per unit and only units ready at the same moment can travel together. How often that happens has no record.
- [I] **Single changes first.** They lower the way of every unit, also the 2 to 6 s ones, and need no new protocol. Bundling removes only the fixed 0.6 s. Revisit it when a sender record shows how many small units wait at home together.

## What to record, smallest addition
1. The scheduler puts `queuedMs` and `assignedMs` into the task and keeps `receivedMs` (Execute arrived); the worker writes them as REAPI `queued_timestamp` plus one auxiliary entry `type.semio.dev/way` = `{receivedMs, assignedMs, grantedMs}`, next to `input-fetch` (`👷️worker/🟦️.ts:648-652`). All scheduler times are on the hub's clock. This covers steps 4 to 7.
2. Nothing new on the sender, only publishing: fold the existing `phaseMilliseconds` and `plan/upload/execute/download` of `offload-run` (`🚀️offload/🟦️.ts:91-104`) per day into the machine's `unit-waits.json`, split at compute under 2 s. This covers steps 2, 3 and 13 and the whole.
3. Compare before and after on one worker with the table above, same hours, medians and p90 by fetched-file class; computing time is the control for load.

## Limits
Medians of different rows do not add up. The hub was loaded (load 70 to 80 [M]). g1-m16 had 2 results and is left out. "Two clocks" rows compare the hub's file times with the worker's clock. Nothing was run, changed or timed on any machine.

## The rule that keeps units at home (added after the stage)
- [R] "6 s" is only the reason written beside the rule. What decides is `small.belowMilliseconds` = 2000 (`RE/🚀️offload/⏳️unit-wait/🔣️.json`): a unit whose last compile at home took less is not sent, unless home holds every start (`🚦️admission/🟦️.ts:370`).
- [R] A second test is already learned: a unit is "worth" a trip when its compile time times the load per core reaches the sender's measured overhead (`🚦️admission/🟦️.ts:307-333`): the whole trip minus computing and queueing, halved in with each sample; 8000 ms while nothing was measured; above that it decays back with a half life of 10 minutes. It never applies to units under 2000 ms.
- [I] A threshold that follows a way of 2 to 2.5 s sends **no unit more** than today. One that follows a learned way of 1 s would open units of 1 to 2 s (11 % of shared units [M]).
- [M] Of 34 435 small units kept at home since 30 December, 3998 (12 %) waited 2 s or more, 5206 (15 %) 1 s or more: the most that could have gained by travelling, whatever the rule.
- [I] Advice: keep 2000, write no second stage yet. The learned overhead comes only from units above the threshold (larger inputs, so too high for small ones), is one halved number, and nobody has seen it. Look at `trips` in `unit-waits.json` for a day first. Dangers of lowering: more requests on a loaded hub, more uploads, more units on lent machines.

## The stage
`~/.local/share/semio/a-lent-unit-takes-a-shorter-way-stage`. It differs from "What to record" in one point: the schema of the task is read by native code, so the hub's times are not sent to the worker; the scheduler adds them to the entry the worker wrote when the report arrives (`RE/🗓️scheduler/🛣️way`).
