ready to land: CB1 (/Users/ueli/semio-wave-sp/1205/CB1/a, 12 files, after FS2c,FO1d, precheck OK, queued). Not proven with ST1's `repo stage chain` (cold overlay builds of 44 min each at load 60+); proven on a private chain overlay of FS1 -> FS2a -> FS2c -> FO1d -> CB1 instead (see Proof).

# CB1 (12/05): why the fleet store answered 503 Busy for hours, and why the land read it as "no worker"

## Answers
1. **Which store.** The local cache-host sidecar, not a peer: `build-cache` on 192.168.178.70:6094 (successor pid 10205, then 47196 after each handover; log `.cache/f/sidecars/build-cache.log`). `curl -I` of a cas key from this host at 13:2x: 2 of 6 answers were 503 (the others 401 for the missing token, i.e. admitted). Peers are its clients: 1,103 established connections, 480 from one peer and 312 from another.
   `repo cache cas status --json` and `repo capacity` were not usable: both start with source capture/admission, which was still "working after 119 s" at load 62, so the answers below come from the log, lsof and the code.
2. **Code path and rule.** `🌐️remote-cache/🖥️server/🟦️.ts`, `entry`: `active>=ceiling` returned `new Response("Busy\n",{status:503,headers:{"retry-after":"1"}})` at once. The rule: one global ceiling of concurrent requests, `max(16, fileBudget/4)`, with the fd budget `min(soft/4, perProcess/4, kern.maxfiles/100)` (kern.maxfiles 245,760 gives 2,457, so about 614 slots on this host; the process's own value was not readable). No queue, no weight per request kind, fixed `Retry-After: 1`. `/healthz` and one status read are exempt.
3. **What bounds it.** The concurrent-request ceiling, not volume space and not uploads alone. The 507 refusals are a separate, smaller stream (`refused 200 write(s) with 507`, 14 GiB free; FS2/FO1 own that). Over the log (01:11 to 13:04 UTC): **21,633,458 refusals with 503 busy, 627 one-minute rows, peak 144,976 per minute (about 2,400 per second), every hour of the night**, and 22 handovers (a successor every 15 to 60 minutes: the cache memory hits its 3.84 GiB hard bound, then the new process re-reads its index at 33 to 66 entries per second while the storm goes on; 120k entries take 30 to 60 minutes). What holds the slots was not traced (the server has no per-request log): the visible candidates are an event loop starved at load 62 and GET misses that wait for the peer read-through (4 s timeout per peer). The storm itself costs the server work: each refusal made the client ask again.
4. **Why the land read Busy as "no worker".** Four steps in a row:
   - the content client spent its 3 attempts on the fixed 1 s hint (about 3 s) and threw code 14;
   - the checkout recovery wrapped only `missing` and `write`; `has`, `read`, `readActionResult` and the whole **result download** (`readOffloadOutputsV1(content,...)`) were not retried, so a 503 after the remote typecheck had run discarded the run (the typecheck message had no "Busy" text: a call without a body preview);
   - the offload `catch` turned any thrown error into `local("infrastructure")` with no `retryAfterMilliseconds`;
   - the land waits only for `no-idle-machine` and `queue-timeout`, and only with a predicted time, so `infrastructure` printed "no fleet worker verified it ... running here".

## The stage (12 files, base = live + FS1, FS2a, FS2c, FO1d composed by 3-way merge)
- **Server admission** (new `🌐️remote-cache/🚦️admission`, schema-first: `🧬️schema/🔣️.json` holds the policy, the en/de text and the typed `Busy` record): a request that finds every slot taken waits in one FIFO queue (as many places as slots) for at most 1.5 s; only one that finds the queue full or waited out is refused. The refusal is a typed 503: body starts `[busy {"version":1,"active":..,"queued":..,"ceiling":..,"retryAfterSeconds":..}]` then the sentence in English and German, and `Retry-After` = `ceil((queued+1) x hold / ceiling)` seconds from the smoothed time a slot is held, between 1 and 10 s. An aborted waiter leaves the queue. `🖥️server/🟦️.ts` uses it (option `admissionWaitMilliseconds` for tests); the status exemption and `onActivity` are unchanged.
- **Content client** (`🗄️content/🟦️.ts`): a 503 or 429 with `Retry-After` is backpressure, not a failed attempt: the client waits the named time (capped, spread upward by up to half so clients do not return together) until `busyBudgetMilliseconds` (10 s) is spent; the error then carries `retryAfterMilliseconds`. The outage wait never pauses less than that. Failures without a hint keep the count of retries.
- **Checkout client** (`🔌️client/🟦️.ts`): the recovery wrapper now also retries `has`, `read` and `readActionResult`, pauses at least the store's hint, and the result download goes through it; a busy store that stays busy ends as `infrastructure` **with** `retryAfterMilliseconds`.
- **Land** (`🛰️remote/🟦️.ts`): `infrastructure` with a Retry-After is waited for like `no-idle-machine` (inside `waitSeconds`); without one it runs here at once, as before.
- Tests (TDD, red then green): admission (5 tests, incl. 300 seeded runs against the independent Python simulation `🐍️.py`, which shares no code), server (typed refusal, and a new test that a waiter is served when a slot frees), content-retry (3 new, 1 changed), checkout-test `🚦️busy-store` (3), land `predicted-wait` (1 new).

## Measurements (before = FS1/FS2a/FS2c/FO1d overlay without CB1; after = with CB1; same machine and script `work/bench.ts`)
In-process server with 16 slots, 25 ms per read, 3,000 content `has` calls (the default client), nice 15, load 60:
| workers | before: failed calls / 503s / requests sent | after: failed calls / 503s / requests sent |
|---|---|---|
| 128 | 261 (8.7 %) / 1,610 / 4,349 (1.45 per call) | 0 / 672 / 3,672 (1.22) |
| 256 | 487 (16.2 %) / 2,640 / 5,153 (1.72) | 0 / 1,557 / 4,557 (1.52) |
A failed call is what the land saw as "Content store answered 503". Wall time was the same (10 s). The p99 per call rises (about 4 to 6.7 s after, from 3.7 to 3.9 s before) because the client now waits the hint instead of giving up; that wait is inside the gate's deadline.
Live host before the stage: the figures under answer 3. After landing, check the same log line: refusals per minute and handovers per day.

## Proof
- Overlay `~/.l-CB1` (APFS clone of the framework; every write checked by `realpath`; no live file written, no hard link). Chain applied in order by a 3-way merge per file (`work/chain.py`): FS1, FS2a, FS2c, FO1d, then CB1; the composed server, content and checkout client equal what the stage uses as base.
- Direct bun, `--timeout 120000`, pinned python 3.14.4, nice 15: admission + content-retry + busy-store + predicted-wait: 24 pass. Server test file 12 pass. Checkout-test suites 50 pass, 2 skip. Red before: with the three source files of the base, 6 of the new tests fail (`Expected: 1000, Received: undefined`, no `retryAfterMilliseconds`, 1 pause instead of 3), the rest pass.
- Precheck (`conflicts.py`, with the queue line added): `CB1 OK`. A first version based on the FS2c tree printed `chain-conflict:🖥️server@CB1` because the live healthz line sits next to the replaced block; the bases are now the composed bytes.
- tsc over the 10 TS files: see the line at the end of this file.

## Not done
- ST1 `repo stage chain` (two cold overlay builds, boot and chain, 44 min each at this load).
- The refusal storm has more feeders that this stage does not touch: the unit-cache fleet client counts a 503 as `busy` without waiting on the hint, the peer read-through holds a slot up to 4 s per miss, and the index re-read speed after a handover. These need a trace of what the 614 slots hold (a per-request-kind gauge in the server status) before they are changed.
- CB1 is held by its predecessors: FS2c carries `HOLD-RS57` and FO1d `HOLD-RS51`.

## Final state (12/05 14:3x)
- tsc over the 10 TS files in the overlay: 1 error, in the untouched `📖️storybook/🧰️preparation/🕸️engines/🟦️.ts` (clone-only missing `.storybook` import, the known FX5 gap); 0 errors in the stage files. My tsc process was killed by its recorded pid after it had reported, when the proof-slot rule (14:35) arrived; no heavy run was started after it.
- Precheck on the real queue after queueing: `CB1 OK`. Overlay `~/.l-CB1` deleted (no mounts were made).
