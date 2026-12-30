# Host capacity: the six open red files

Verdicts by reading. No test, build or copy was run. For `memory-fit` I also re-implemented the relevant part of the decision in Python (not repo code); it reproduces the three logged numbers (-316, 2, 2) exactly.

| hash | verdict | certainty | cause in one sentence |
|---|---|---|---|
| f3be530b law 1 (seed 5) | **product** | 90 % | A one-job `run` that was learned to need 7168 MB is still admitted "shrunk" with 2928 MB, because its least stays at the declared 2304 MB. |
| f3be530b laws 2 and 3 | **test** | 95 % | The `previous` policy still carries `slotMegabytes`, so it also runs at most two runs and cannot overshoot the way the test expects. |
| cee032ad bounded projection | **test** | 75 % | A fresh 5200 MB holder counts only about 2600 MB against free memory (30 s ramp look-ahead), so about 3100 MB are left and the 2304 MB least fits. |
| 98c14a72 cargo-scheduler | **undecided** | test/fixture 55 %, product 45 % | The test hides every failure of the run and then waits for a child that never starts. |
| d79bc8d3 direct SIGTERM | **undecided**, probably product and already repaired | product 60 %, environment 40 % | Likely the child's `exit` event was lost, which the relay did not handle at the time of the log. |
| df211d68 scheduler cancel | **test** | 85 % | The command now takes a capacity grant for its fingerprint before it creates the scheduler job, and under critical pressure that grant never comes. |
| 991f722a leftover handle | **product, already repaired** | 95 % | `capacity run` did not report to the settle bound yet; patch `lingering-run` wired it at 18:31. |

`decision`, `gate`, `estimates` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/{📏️decision,🎫️gate,📐️estimates}/🟦️.ts`; `lib` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`; tests are under `lib/🌡️host-capacity/🧪️tests`.

## 1. f3be530b memory-fit

### Law 1: product

Read and reproduced:
- The trained estimate asks `fixed 3072 + 4096 = 7168 MB` (ratio capped at 20000 bp).
- `estimates:157` (`scaleHostRequestV1`) scales `fixedMegabytes` and `perJobMegabytes`, but only clamps `minimumMegabytes` (2304, from the `run` row of `lib/🔣️policy.json`) to the total.
- `decision:977-981` admits a request as `shrunk` whenever `min(room) >= minimum`.
- Seed 5: run 4 (peak 5970 MB) holds 6084 MB, then run 6 (peak 5877 MB) is admitted with 2928 MB. Together they need more than the 10384 MB the host has. A one-job run does not use less because less was booked.
- With shrinking switched off, law 1 has no negative seed (but then only one run at a time).

Repair (`estimates:157`), inside `scaleHostRequestV1`:

old
```ts
{minimumMegabytes:Math.min(request.minimumMegabytes,total)}
```
new
```ts
{minimumMegabytes:Math.min(round(request.minimumMegabytes*Math.max(10000,ratioBasisPoints)/10000),total)}
```
The least then rises with a learned need above the declared one (here 4608 MB). In the simulation this gives no negative seed in law 1, keeps two runs side by side and leaves laws 2 and 3 as they are. The docstring of the function needs the same sentence.

Not checked: other tests that assert `minimumMegabytes` of a scaled request (`🍽️starved-minimum` only asserts least <= total, which holds; `🪜️phases` and `🚉️gate-need` not read through). The alternative "least = whole total" also turns law 1 green but lets only one such run in at a time.

### Laws 2 and 3: outdated test

`slotMegabytes: 6144` came with 2dab52f8517 (09.12.): a 16 GB host has two run slots. `previous` (test line 12) is today's policy with `maximumRamping: 64`, so it has the slots too: both sides reach 2 at once, and only 2 of 16 seeds overshoot (expected: >= 4 and >= 10).

Repair (test line 12):

old
```ts
const previous:HostCapacityPolicyV1=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,memory:{...buildPolicy.hostCapacity.memory,maximumRamping:64}});
```
new
```ts
const previous:HostCapacityPolicyV1=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,operations:buildPolicy.hostCapacity.operations.map(row=>{const{slotMegabytes:_slots,...rest}=row as typeof row&{slotMegabytes?:number};return rest;}),memory:{...buildPolicy.hostCapacity.memory,maximumRamping:64}});
```
Simulated result: law 2 sees 6 overshooting seeds before and 2 now, law 3 sees 10 before and up to 8 at once; every assertion of both laws holds.

The simulation leaves out the barrier and backfill paths, which did not matter for the three numbers it had to match.

## 2. cee032ad "a bounded projection fits beside a blocked execution request"

Read:
- `decision:650` (`hostChargeViewV1`, `aheadOf`): a ramping grant counts only `reservation * (age + 30 s) / ramp` against free memory. This is deliberate (`rampLookaheadMilliseconds: 30000`); the budget still counts all 5200 MB.
- `run` has a least of 2304 MB (`lib/🔣️policy.json:575` ff.).

Inferred: the 5200 MB `exec` holder does not fit beside the light lane (9000 - 1024 - 3276 = 4700), so it is admitted by `lendHostLaneV1` (`decision:579`) and nothing is withheld for the lane afterwards. The execution then sees 9000 - 3276 - 2600 = 3124 MB and is admitted `shrunk`.

Repair (fixture `projection` and the test, lines 210-214): the holder must leave less than 2304 MB under the look-ahead.

old (`🛰️planned-grant/🧫️fixtures/🔣️.json`, in `projection`)
```json
"blockerMegabytes": 5200
```
new
```json
"blockerMegabytes": 4000, "blockedAvailableMegabytes": 7300
```
old (test, in this case only)
```ts
ports={directory,policy,tool:"semio",strip,sample,observe:async()=>0,write:()=>undefined,exitCode:()=>0};
```
new
```ts
ports={directory,policy,tool:"semio",strip,sample:async()=>({host:{...host(),availableMegabytes:cases.projection.blockedAvailableMegabytes},swappedOutMegabytes:0}),observe:async()=>0,write:()=>undefined,exitCode:()=>0};
```
By hand: holder admitted on loan (4000 <= 4024), execution sees 2024 MB and waits, the 744 MB projection fits.

Open design point, not needed for the test: two runs booked at 4000 + 2304 MB can outgrow 4024 MB of room. If the look-ahead is not meant to let that happen, this is a product fault instead.

## 3. 98c14a72 cargo-scheduler

Read: the body wraps everything in `catch{}` (test line 21), `write` is a no-op, and line 22 does `await started`, which only settles when the fake child prints. Any rejection before that, or inside the body, gives exactly this log: 10 s and no line. The signatures of `runOwnedCommand` and the fingerprint door match, and the disk wait is skipped (no `HOME` in the environment).

Missing fact: how `run` or `runOwnedCommand` ends. One run with these two changes gives it:

old `try{ ... await withScriptProcessEnvelope(...)}catch{}` -> new `...}catch(error){failure=error;}`
old `await started;` -> new
```ts
await Promise.race([started,run.then(()=>{throw failure??Error("run ended before its child started")})]);
```
(with `let failure:unknown;` beside `reached`). If it still times out, `run` is waiting: then print the lines given to `write`.

## 4. d79bc8d3 "direct ... SIGTERM"

Read: the log's two "admitted" lines before the failure are the two direct cases, so SIGINT passed and SIGTERM hung (not a cold start). Direct mode is `⌨️command/🟦️.ts` `run()`; the handler stops the child tree and then waits in `awaitBlockingStdioExitV1`. At 17:28 the relay waited only for `child.once("exit")`. Since 18:44 it also settles an ended child whose `exit` never comes (`⌨️command/🌊️relay/🟦️.ts:41` ff., 250 ms check, 2 s grace).

Inferred: a lost `exit` with the grant heartbeat keeping the runner alive would hang exactly like this. No newer log of this file exists.

Repair: none yet. Re-run alone. If still red, the missing fact is which wait hangs: whether `<directory>/signal` exists (the grandchild got the signal) and whether the runner process is still alive. Make `waitFor` print both after 10 s.

## 5. df211d68 scheduler cancel under critical pressure

Read:
- `lib/🧭️invocation/🗓️schedule/🟦️.ts` `runSingleFlightCommandV1`: the fingerprint is computed under `withCommandFingerprintCapacityV1` **before** `runScheduledInvocationV1` creates the job (a4148354808, 17.12.).
- `lib/🌡️host-capacity/🟦️.ts:617` gives that grant a warden reader even for a private directory, while the gate itself reads the warden only for the host directory (`gate:435-436`). Without a warden state, `command` is held under critical pressure (the logged "[warden] command waits"). Even with a fresh state, critical pressure refuses it.
- So `state.jobs` is empty: `job.runner` throws.

The 🗓️test expects a job while the request waits, which held before the fingerprint grant. `👶️scheduler.test.ts` uses normal pressure and is not red.

Repair (`🛑️cancellation/🗓️scheduler.test.ts`): let pressure turn critical only once the job exists.

old
```ts
sample:async()=>({host,swappedOutMegabytes:0})
```
new
```ts
sample:async()=>({host:await store.transact(state=>({events:[],result:Object.keys(state.jobs).length===0}))?{...host,pressure:"normal" as const,availableMegabytes:20000}:host,swappedOutMegabytes:0})
```
and on line 21 wait for both: a queue entry **and** `Object.keys(state.jobs).length>0`.

Why the second case (`lost`) saw an empty queue I could not explain by reading; probably the first case's leftover run. Re-run after the repair.

Side point: `🟦️.ts:617` and `gate:435-436` disagree about private directories. In production the directory is the host one, so nothing changes there.

## 6. 991f722a "leftover handle keeps it alive"

The test expects the wrapper to leave with status 6 after the settle bound. `createCapacitySettleV1` existed, but `⌨️command/🟦️.ts` did not call `context.settle` until `ports/resident-promises/lingering-run.patch` went live at 18:31 (`integration-order.md`; calls now at lines 171 and 233). So the leftover interval kept the driver alive for ever. `service-tests` (18:31) passes this case and `four-tests` (18:44, newest) passes 11/11. Nothing left to do.

## Pending patches

No patch under `ports/*/` covers the open items (f3be530b, cee032ad, 98c14a72, df211d68). 991f722a is covered and installed. `ports/native-run/learned-estimate.patch` also edits `estimates/🟦️.ts` (not the line of the law 1 repair), so apply the two one after the other.
