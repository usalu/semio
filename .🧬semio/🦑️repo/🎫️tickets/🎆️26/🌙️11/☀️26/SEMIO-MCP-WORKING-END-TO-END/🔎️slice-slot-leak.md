# Slice pool: a dead worker kept its slot (phantom busy worker)

## Symptom
Pool of 1 worker reported "1 of 1 workers busy, 2 loads ahead ... reported nothing for 2856 s" and a run-alone load "waits until the 0 other loads have ended" for 45+ minutes, while no `worker.ts` process existed (the warden had SIGKILLed pid 46117).

## Mechanism
The slot (`active`) is released only in the `finally` of `execute`, after `await work`. `work` settles only through `finish`, and `finish` was reachable for a dead worker only through the child `exit` event, and after it was heard through two unbounded waits:
1. `createProcessWorkerV1` (`🧵️process`): the `exit` listener waited for `Promise.all([drained,stderr])` where `drained=race(close,disconnect)` had no bound. The warden kills the worker pid alone; farm children that inherited the stderr/IPC pipe keep `close` and `disconnect` from firing, so the listener never called `finish`.
2. `execute` (catch): `await error?.gone` waited on `worker.terminate()`, which resolves only on the same `exit` event. No bound.
Nothing derived the slot from the live process: no pid liveness check existed in the pool.

Run-alone follows from the same leak. `aloneBy` is released only in the `finally` of the turn that owns it. When that turn is stuck behind the phantom worker, every other load loops in `alone-waiting` (`used: running.size`, which is 0 because `running` is cleaned in `finish`, hence "0 other loads") and the alone load itself waits on `aloneBy!==me`. The gate logic itself (`running.size>0`) is correct: with 0 others it passes at once, which a test now pins.

A warden hold (SIGSTOP, "held by the host") of a worker is not the cause by itself: SIGKILL ends a stopped process; it only kept the progress text at "held by the host" because no further message came.

## Fix
- Schema first: `sliceWatchdog` in `🧬️schema/🔣️.json` (`deadMilliseconds` 3000, `goneBoundMilliseconds` 15000, `exitDrainBoundMilliseconds` 2000) and the message `host-slice-worker-lost` in English and German.
- `slice-pool/🧵️process/🟨️.mjs`: new `alive()` on the handle (handle exit state and `processPidExistsV1(pid)`); the `exit` listener's drain is bounded by `exitDrainBoundMilliseconds`.
- `slice-pool/🟨️.mjs`:
  - option `alive(worker)` (default: the handle's `alive()`, a handle without it counts as alive) and option `watchdog`.
  - `watchLife()` runs in the per-load `guard` interval (every `sampleMilliseconds`): when the pid is not alive for `deadMilliseconds`, `lost()` logs `host-slice-worker-lost` in en and de and `finish`es with the same typed error as a SIGKILL from outside (`slice-killed`, `restart:true`), so the existing restart path frees the slot (or keeps it through a cut) and requeues the load with its memo (cut level, measured peak, regrants, alone state) kept in the turn. `terminate()` is not sent to a vanished pid (pid reuse).
  - `bounded()` caps the wait for `terminate()` inside `finish` at `goneBoundMilliseconds`, so `await error.gone` and the slot release cannot hang on a lost `exit`.
  - Wait loops (`queued-pool`, `predecessor`, `warden-held`, `alone-waiting`, `alone-granting`) already re-check every heartbeat; they now cannot be stranded by a stale owner because the owner's turn always ends.
- `.d.mts` of both modules updated.

## Tests
`resident/🧪️tests/🪦️slice-slot-leak/` (`🔣️.json` language-agnostic scenarios + `🟦️.ts`), the warden state injected (`wardenHold`, `hostPressure`, `awaitCalm`, reaper, claims), fake workers whose `exit` never fires and whose `terminate()` never resolves:
- SIGKILL mid-load, pool of 1, one load queued: slot freed, both loads finish, `busy()` 0, 3 workers started.
- killed mid-handover: slot freed, both loads rejected with the handover error, `busy()` 0.
- en/de text equals the schema text.
- run-alone with 0 others starts within 1 s; a killed alone worker is replaced; the load behind waits for the alone load and then starts.
Results (bundled bun, one file per process): slice-slot-leak 4 pass (twice); neighbours slot 2, slice-concurrency 1, slice-run-alone 5, reservation 8, slice-coalesce 8, restart 8, reap-service 3, cancel 37, worker-error 4, host 39 all pass. `🗣️restart-cause`: 11 pass, 3 fail ("service-failure.txt" ENOENT in the fleet-store failure writer): not touched by this change, not investigated.
No independent third-party oracle was added: the cases are process-lifecycle behaviour, not a pure function.

## Not done
No real SIGKILL end-to-end run (no `repo run` allowed). The pid check is a kill-0 probe; a zombie not yet reaped by the parent counts as alive until Node reaps it (it does so on SIGCHLD). The ticket was not reopened or closed through the repo MCP.
