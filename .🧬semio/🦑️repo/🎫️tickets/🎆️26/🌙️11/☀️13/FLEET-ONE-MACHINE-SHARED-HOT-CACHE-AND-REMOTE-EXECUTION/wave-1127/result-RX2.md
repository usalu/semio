# RX2 (12/06): who floods the content store, why it answers 503 busy, why the gate upload times out

Stages: `/Users/ueli/semio-wave-sp/1206/RX2/{a,b,c,d,e}` (ids RX2a..RX2e). Tools: `/Users/ueli/semio-wave-sp/1206/RX2/{tips.py,fixbases.py,enqueue.py}`. Proof logs: `T/🗑️generated/RX2` (deleted at the end).

## 1. Who sends the requests (measured)

The sidecar is `startRemoteCacheServerV1` (`🌐️remote-cache/🖥️server/🟦️.ts`), listener :6094, one process. The sealed route (`POST /v1/fleet/sealed`) hides method and path from the server, and the live server has no per-peer or per-route counter, so the attribution is by connection (lsof of the listener) plus code reading.

`lsof -nP -iTCP:6094` at 12:25 UTC (the storm): 2 035 established connections. By remote address: 192.168.178.188 **936** (46 %), .163 355 (17 %), .93 230 (11 %), .143 123, .152 86, .169 84, .195 45, this machine (.70) 27 (24 of them one `unit-cache fleet-upload` process), the rest 2 to 20. The three largest machines hold 75 % of the connections. After the 12:31 restart: 1 360 connections, .188 384, .143 311, .163 302; in 10 s .188 opened 151 and .163 126 new connections (15 and 13 a second), so those clients reconnect all the time.

Rate per connection: 90 000 refusals a minute is 1 500 a second over 2 035 connections = 0.74 requests per connection per second, one every 1.35 s. That is exactly the cadence of the server's fixed `retry-after: 1` plus the client's 0 to 0.5 s spread: every connection sits in a retry loop and is refused again. It is not polling and not a fan-out of new work: it is the same few requests repeated.

Refusal timeline of the log (UTC, per minute, from the 60 s windows): 08-10 h 480, 10-11 h 1 600, 11-12 h 19 400, 12:00-12:27 46 900, 12:27-12:47 **66 700** (2.1 M since the process start), 12:47-13:00 6 700, 13:00-13:12 5 100. 507 refusals (`refused N write(s) with 507`): 2 000-5 000 a minute from 10:34, 100-500 a minute until 12:47, then none. The step at 12:47 UTC is the handover to the successor with OPS2a (landed in B113014 at 12:42 UTC): once the store accepted writes again (cap 1 GiB -> 64 GiB), the 503 rate fell tenfold and the connections of .188 from 936 to 176 within 25 minutes. So the 507 storm (OPS2) drove the 503 storm: every refused upload was retried by the outage retry (`retryStoreFull`, 507 is "the store collects room meanwhile"), each retry holding a slot while the server read and dropped the body.

Which code sends it (all of them go through `httpRemoteExecutionContentV1`, `🌐️remote-execution/🗄️content/🟦️.ts`):
1. **Existence scans** `content.missing`: one `HEAD /cas/<hash>` per digest, 32 in parallel per call, per process there is no bound across calls. Callers: worker (`👷️worker:402,519`, every action it receives), offload and gate shipping (`📜️action:96,129`: input tree, command, action, overlay files), scheduler input leases, graph generation exchange, store receipts.
2. **Whole-scan restart**: `outageTolerantRemoteExecutionContentV1.missing` wraps the whole scan in the outage retry. One 503 that survives the per-request retries fails the scan (siblings are aborted), and the outer retry starts over at digest 0. Under a 70 % refusal rate a scan of 10 000 digests never gets past its first few hundred; each restart costs at least 32 requests times up to 4 attempts.
3. **Per-request retry without coordination**: each request waits its own hint and tries again; a busy answer slows one request and leaves the thousand other requests of the process free. No process-wide pause, no adaptive limit.
4. Writes: 8 parallel `PUT` per shipped action (`📜️action:150`), uploads of generations and unit cache (`unit-cache fleet-upload`, `graph-server upload`), receipts: background traffic competing with gate traffic on the same ceiling.

Reproduced in a load model (test `🌐️remote-execution/🧪️tests/🚰️pressure`, real content client, 60 concurrent scans of 20 digests each against a store that runs 6 requests at once, hint 20 ms): without the shared pressure **34 097 to 40 414 requests, 32 897 to 39 214 refused (96.5 to 97 %)** for 1 200 digests needed (28 to 34 requests per digest; two runs); with it **1 244 requests, 44 refused (3.5 %)** (both runs), same answers. The run took 1.9 s without and 5.9 s with the pause (hint 20 ms in the model, the pause base is 100 ms): the pause costs wall time in a model with a 20 ms hint; with the server's real 1 to 2 s hint the pause is the hint.

## 2. Why the sidecar answers 503 busy

`🖥️server/🟦️.ts` `entry`: `ceiling = max(16, fileBudget / 4)` = 614 concurrent requests on this machine (`kern.maxfiles` budget). Above it every request is answered at once with `503 Busy`, `retry-after: 1` (flat, no queue, no share per peer, no class). The same log line counts the sealed memory refusal (`busy()` of the sealed handler) as "busy". It stays saturated because:
- ~2 000 connections against a ceiling of 614: three times oversubscribed by construction.
- Slots are held long: the process is starved (host load 67 to 94, swap 7 GB, the log shows "event loop stalled for 14189 ms, 1625 files open" and the heap swinging 0.7 to 4.9 GiB every 25 s with "admitting one sealed exchange at a time" above the hard bound). A request that waits on a stalled loop or a slow disk holds its slot for seconds.
- 507-refused uploads held slots while their bodies were read and dropped (OPS2, fixed by OPS2a at 12:47 UTC).
- The restarted successor reads its index at about 100 entries/s ("reading the index, 28 735 entries so far" 9 minutes after start): 5 000 refusals a minute remain until RC1d (snapshot) lands.

The structural remedies are already staged by RC1 and none had landed at 13:12 UTC: RC1a (admission queue, 25 % per peer, bulk share, jittered retry-after), RC1b (client down-record fix, memory measure), RC1c (client jitter), RC1d (index snapshot), RC1g (batched cache operations), RC1h/RC1i (healthy restart). They sit at the END of the queue (lines 331/332 for RC1a/RC1b). B132920 (RC1a, RC1b, RC1k, OV1b2, SW1, N4e) crashed at 13:29 CET before any gate ran: `Uncaptured implementation import refused: .../🚉️land/⌨️command/🟦️.ts` from the land tool image (not a stage fault); requeued 1/3.

## 3. Why the gate upload takes too long

`runBoundedOffloadPhaseV1` bounds the upload phase of a gate with a fixed `uploadMilliseconds` 60 000. In the chain the checkout-test client already scales it by blobs (`checkoutTestUploadMillisecondsV1`: base + a round of 10 s per eight blobs, FO1e/FQ1b2), but the remote-operation client (typecheck, suite law, doctor: `🛰️remote-operation/🔌️client/🟦️.ts`) still used the fixed 60 s (and reported `upload-timeout` with the fixed number). Under the storm the phase is not slow because of bytes (a gate request is the request file plus the changed files, a few hundred KiB at most) but because every one of its HEAD/PUT calls waits 1 to 4 s per refusal and the scan restarts; 60 s were gone after about 15 refused rounds. The upload is starved by the 503 storm, not by its size.

## 4. Fixes (each: test first, staged, proven, queued)

| stage | what | files | after |
|---|---|---|---|
| RX2a | **Shared pressure per endpoint** (`🌐️remote-execution/🚰️pressure`, schema first, en/de texts, Python oracle): one pause for all requests of a process after a busy answer (`max(hint, 100 ms x 2^(n-1))`, cap 5 s, +0..50 % jitter, honours Retry-After), AIMD limit (halve to 2 on a busy answer, +1 per 16 good answers back to 32), `foreground`/`background` classes (background held to 50 % while foreground runs or waits, foreground first), class in header `x-semio-priority`; wired into `httpRemoteExecutionContentV1` (option `priority`, `pressure:false` to bypass). **Resumable scan**: `🔭️scan` slices of 256 digests; the outage retry repeats one slice, never digest 0. | 9 | RC1c,FS2e,CB1c,OPS2b |
| RX2b | Server admission by class: `background` requests hold at most 50 % of the ceiling while foreground runs or waits, a waiting foreground request is served before an older background one (schema policy `backgroundPercentOfCeiling`, reason `background` en/de, Python oracle with 3 new vectors and 150 seeded scenarios incl. priority); refusal log names the **three machines refused most** per window (`most from: 10.0.0.1 x 4, ...`/`am meisten von:`) so the next storm is attributed by the server itself. | 7 | RC1a,RX2a |
| RX2c | The upload deadline of a remote operation is `checkoutTestUploadMillisecondsV1(files + 4)` like a checkout test. | 2 | FQ2c2,FO1e,FQ1b2,FV2b3 |
| RX2d | The class header is copied to the outer request of a sealed exchange (the admission decides before it opens the seal). | 2 | RX2a,CB2b,RC1e,RC1g,RC1m |
| RX2e | `entry` reads the class from the header, passes it to the admission (also on lease re-entry) and the peer to the refusal log. | 2 | RX2a,RX2b,RX2d,RC1m,RC1l,RC1g,RC1f,FS2e,HR1d,OPS1a,OPS2b |

Decisions: batching of existence checks is not duplicated: RC1g (`POST /v1/batch`, signed and sealed fetch coalesce concurrent HEADs, client falls back on 404/405/501) is queued and covers it; RX2a bounds and orders the HEADs that RC1g then coalesces. The Retry-After the server sends stays capped at 2 s (RC1a, the offload policy only honours that much); the extra spacing comes from the client escalation. Per-machine (cross-process) limits are not done: a process-wide limit does not stop 30 processes on one worker; the per-peer share of RC1a does.

The overlap with RC1/OPS2: RX2 changes none of RC1's files except admission and refusals (new fields only) and adds the shared client pressure RC1c's per-request jitter does not provide. OPS2a/OPS2b: RX2a is queued after OPS2b (content file), RX2e after OPS2b/OPS1a (server file). OPS2a landed in B113014 and is in live; nothing of RX2 touches its files.

## 5. Results

All five stages proven with `repo stage test` (proof stage per stage, chain bases from the queue) and queued (lines 338-342 of `H403/queue.txt`, appended after RS86a).

| stage | proof | result |
|---|---|---|
| RX2a | pressure wiring 4, pressure unit + oracle 8 (413 expects), scan 3, existing content-retry 16 | all pass (892 s) |
| RX2b | admission 6 (oracle vectors + 150 seeded scenarios), refusals 6 | all pass (96 s); first run caught a real bug (ranking dropped by `peers.delete` before the line was built), fixed |
| RX2c | upload-deadline 2 tests | pass (129 s); **structural** test (reads the client text and the checkout-test schema): a behavioural run needs 747 changed files, over the 512 proof-stage cap |
| RX2d | sealed priority header 1 | pass (79 s) |
| RX2e | server priority (real server, ceiling 4, background 25 %) 1 | pass (124 s) |

Earlier RX2b/d/e runs failed with "Bounded physical Source revision required: ...store/reservation" because that live file briefly had link count 2 (overlay/peer hard link); at rerun the count was 1 and all passed. Not an RX2 fault.

Precheck (`conflicts.py ./queue.txt 400`): RX2a-d OK; **RX2e reports `chain-conflict:server@RC1m`**: knock-on of RC1's unrestaged server chain (FS2e, RC1f, RC1g, RC1l, RC1m conflict among themselves); RX2e's base equals RC1m's intended content, so it needs a rebase when RC1 restages. RX2a-d are independent of that.

Recommendation to the coordinator: move RC1a/RC1b (queue tail, B132920 crashed on a land-tool import error, not a stage fault) to the front; RX2b depends on RC1a. Without RC1a the server still floods; RX2a alone already cuts client request volume ~28x in the load model.

## 6. Verification plan once RX2 (and RC1a) land
1. `grep 'refused .* 503' .cache/f/sidecars/build-cache.log | tail`: windows split by reason (`busy`, `peer`, `bulk`, `background`, `queue`, `memory`) and each carries `most from: <ip> x n`; expected: under 1 000 a minute, no machine above its share.
2. `lsof -nP -iTCP:6094 | awk ...` per remote address: no machine above about 150 connections; a land gate shows `ran on fleet worker <name>` instead of `no fleet worker verified it (infrastructure: Content store answered 503 ...)`; count in the next three land logs `T/🗑️generated/H403/land-B*.txt`: `grep -c "ran on fleet worker"` vs `grep -c "running here"`.
3. A gate with an overlay of 400 files: upload phase deadline 60 s + 50 x 10 s; `upload-timeout` must not appear while the store answers.
4. `repo fleet status --detail`: remote cache requests refused (RC1b counts 503/507) falls; scheduler `offloadRejected` stops growing by 20 to 40 a minute.
5. If 503 persist: read the `most from` line; a machine with a share above 25 % of the ceiling is a client that does not use the content client (unit-cache fleet client): then its client needs the same pressure (follow-up: `📡️client` of unit-cache with `pressureFetchV1`).

## 7. Not done / follow-ups
- Unit-cache fleet client (`🗃️unit-cache/📡️client`, cargo builds, the `fleet-upload` process) does not use the content client; it has its own breaker (RC1b) but no shared pause. Wrap its fetch in `pressureFetchV1` with `priority:"background"`.
- Graph remote-exchange, fleet-exchange and store-receipt clients should be created with `priority:"background"` (uncontested files, one option each); not done to keep the chain small.
- Sealed uploads still buffer (RC1e streams them, queued).
- The live sidecar was not restarted or measured with a client overlay: it needs the fleet identity; the measurement is the load model of section 1.
