# TH3: cheap and decisive fleet attempts in the land gate dispatch

## What changed (stage `/Users/ueli/semio-wave-sp/1207/TH3/a`, id TH3a, deps TP1c,TH2a, 9 paths)
- **Circuit breaker per gate run** (`land/🛰️remote/🛑️circuit/🟦️.ts`, new): `landFleetCircuitV1(limit)`. N consecutive answers `unavailable/infrastructure` open it; it stays open for the run. Any other real answer (verdict, no-idle-machine, queue-timeout, no-capable-worker, ...) resets the count; `cancelled`, `circuit-open`, `disabled` are ignored. N is schema-declared: `gates.fleetCircuit.infrastructureRefusals` (land schema, required, min 1; policy value 2).
- **Gate wiring** (`🔬️gates`): one `circuit` and one `stop` AbortController per `landRunGatesV1`. `fleet()` returns `circuit-open` at once (no upload, no wait) when open, and aborts every in-flight fleet request of the sibling gates when it opens (one bilingual notice `remote.circuit`, en/de). A failed gate of a `failFast` run (TP1c) aborts the requests of the gates it skips (the three up-front `pendingTypecheck/Law/Tests` TH1 found uploading for nothing). The gate cause of a `circuit-open` local run reads `fleet`.
- **One attempt per gate**: a gate whose up-front attempt was answered without a verdict is not offered to the fleet file by file again (`offloadOf(id)` returns undefined for it); a gate nobody asked still is.
- **Fleet port** (`🛰️remote`): the first refusal of a test file aborts the requests of the sibling files (own controller joined to the caller's signal) and is the answer (`refused??=`, never a later `cancelled`). The typecheck path and the sleep keep the caller's signal as is.

## Proof
- Red `1207/TH3/a0` (tests only on live): `Cannot find module '../../🛰️remote/🛑️circuit/🟦️.ts'`, 0 pass 1 fail.
- Green `repo capacity run --memory=3584 --lang=en -- repo stage test TH3/a`: new file 7 pass 0 fail, land tests 78 pass 0 fail; extra named run (fleet-run tests 9, baseline tests 16) pass. Oracle: `🧪️tests/🛑️fleet-circuit/🐍️.py` (stdlib only, latched counter) agrees with TS on 13 fixture cases (`🔣️.json`). Tests: circuit opens/aborts sibling/asks no more (limit 1), below limit keeps the sibling and a verdict resets, refused gate not offered per file, fail-fast abort (and none without it), fleet port sibling abort, schema value and en/de text.
- `stage typecheck`: 1 error, `ports.failFast` does not exist on live (TP1c adds it). Resolved by the declared dep TP1c; nothing else.
- Precheck: `TP1c OK, TH2a OK, TH3a OK` at queue head. My hunks avoid TP1c's (one line in `timed`) and TH2a's files; the schema property sits next to `affected`, not on the `remote` line RX3f edits.

## Incomplete fleet observation: root cause
Thrown by `replica/🟦️.ts` `workers()`: `collectReadyWorkersV1` did not hand over a complete snapshot of the readiness store within `wait.replicaMilliseconds` (`cause.unanswered`, which happens when store reads stall under host load 14-24 and the 9 concurrent offload attempts per run each re-read the whole fleet) or returned an empty list (`cause.empty`). Already fixed by queued RX3f (3 retries with pauses, cause kept in the log line) and RX3g (1200-char detail). What TH3 adds is the load side: fewer concurrent attempts (siblings aborted, no per-file retry, no attempts after the circuit opens), so fewer simultaneous full-fleet reads. Not done: a shared per-process observation memo across the concurrent attempts (same replica file as RX3f; follow-up after it lands).

## Wait saved (from land logs, no timestamps exist)
64 `land-B*.txt` logs: 590 fleet attempts sent, 176 ended `infrastructure`; counting consecutive refusals without run boundaries, 109 of them are beyond the second in a row and would be answered at once (or aborted while uploading) instead of paying an observation (up to the replica wait x 3 retries of RX3f) plus an upload up to 60 s. Seconds cannot be measured from these logs; at 5-60 s per avoided attempt that is 0.2-1.8 h per day of gate wall. Per-file offload retries of refused gates (several `remote.waiting`/offload offers per gate after `grantWait.offloadAfterMilliseconds` 45 s) are removed on top.

## Notes
- Policy N=2 with three concurrent up-front attempts: the third is aborted, so a run pays at most two infrastructure attempts.
- Not touched: RX3a/f/g worker eligibility, fleet-first `measure` of the baseline.
