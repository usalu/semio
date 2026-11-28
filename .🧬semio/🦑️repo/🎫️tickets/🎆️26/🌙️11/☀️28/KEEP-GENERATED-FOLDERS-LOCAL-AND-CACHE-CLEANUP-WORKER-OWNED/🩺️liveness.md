# Workers: how they can get stuck, and what was added

Reviewed: the warden (`🏃️process/🏗️build/🌡️host-capacity/🛡️warden`), the capacity gate (`🎫️gate`, `⛓️hold-and-wait`, `🙋️asks`), the readiness supervisor and its silence watchdog
(`remote-execution/🛰️sidecar/🚦️ready/💔️silence`), and the background sweep of the sidecar.

## Already covered (read in code, not changed)

| Risk | Mechanism |
|---|---|
| Process suspended and never resumed | The warden resumes all it suspended when it stops (`resumeAll`), a successor reads `suspended` of the predecessor state and sends `SIGCONT` (log line "left"), and a suspension past the hard maximum cancels the process (`warden.log`: "stayed suspended beyond the hard maximum"). |
| Warden dies or is replaced | `--handover <pid>`: the successor waits for the lock up to `handoverWaitMilliseconds` and the machine is never unguarded. |
| Waits without a deadline in the gate | `memoryNeverFits`, `memoryStarved`, `memoryWaitedOut`, `memoryUnreachable`, `ancestorHolds` end a hopeless wait with a bilingual error; hold-and-wait preempts holders; waiter files age out (`staleMilliseconds`); an orphaned client (broken stdout pipe) gives its grant back. |
| Silent supervisor | The launcher ends a readiness child that missed three beats (`readySilenceChildWatchV1`). |

## Gaps found

1. **The sweep had no deadline and a hold that could not lift.** `tick()` kept `running = true` while one sweep ran; a removal on a hung volume, a hung `lsof` or `ps` would stop every later sweep. The old
   sweep also walked up to 4 000 000 entries with no time bound.
2. **The sweep could block the event loop of `ready`** if its helpers were synchronous (the new holder check would have been, with `spawnSync`).
3. **The readiness supervisor is ended with SIGKILL (status 137) every ~5.5 minutes** and cuts the worker in flight. The silence watchdog works as designed; the cause of the silence is not established: the beat
   comes from timers on the event loop, so the loop is blocked or the process is stopped for 90+ seconds. Candidates (not verified): memory pressure (swap 400 MB/s in the warden alarms around 05:00–09:50), a
   synchronous step of the supervisor. No fix was attempted without the cause (open point).

## Added

- `sweepDeadlineMilliseconds` (300 s): a sweep stops between folders when its time is up, keeps the rest as `unknown` and says so in English and German (`sweep.deadline`).
- `createTicketGeneratedSweepV1`: a sweep that outlives twice its deadline is abandoned (abort signal, bilingual line `sweep.abandoned`) and the next tick starts afresh; the worker signal reaches the running sweep (cancellation).
- All process lookups of the worker are asynchronous with a time limit (`holderTimeoutMilliseconds`), so a slow `ps` or `lsof` cannot silence the heartbeat; an unanswered lookup counts as "held" (safe) and is audited.
- Throughput: the walk is unchanged (one folder at a time, yielding every 1000 entries); the process lookups run only for folders that are already eligible, and the process table is read once per eligible folder, nothing is serialised beyond that.

Tests: `🧹️ticket-generated/🧪️tests/🟦️.ts` (deadline, abandonment, cancellation), `🏠️local-outputs/🧪️tests/🟦️.ts`.
