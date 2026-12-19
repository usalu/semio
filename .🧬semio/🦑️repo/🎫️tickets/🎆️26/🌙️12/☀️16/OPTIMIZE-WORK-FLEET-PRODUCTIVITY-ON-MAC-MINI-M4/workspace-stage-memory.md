# Workspace stage never passes on 16 GB fleet workers

## Evidence
- `ready-timings.json` of g1-m11 and g1-m14: every `workspace` run of the last day ended `exit 143`, outcome `interrupted`, `sender: outside-child`, after 137 to 979 s. g1-m07 and g1-m03 never reached `workspace` in that window (they fail earlier in `native`), but their `ready-log-workspace-failed.txt` (Dec 16) shows the same sequence.
- 13 of 19 `ready-log-workspace-failed.txt` files (g1-m01, m03, m07, m08, m11, m12, m14, m15, m16 and others) contain the identical sequence:
  1. `Planning the selected targets ...`
  2. `[capacity] the build grant was cancelled after N s because a request of class interactive waited ... as speculative work (graph-plan)` (the speculative priority from the Dec 15 incident, working as designed)
  3. `SIGTERM received ... exits after 10 s at the latest.` / `Cancelled (SIGTERM); leases released.`
  4. `[capacity] running again after preemption (1/5)` and the run is admitted again, plans again
  5. `SIGTERM did not end this process within 10 s: it exits now.`
  6. `The graph plan request ended without an answer (exit code 143)`

## Root cause
The preemption reaches the run as SIGTERM. `createScriptTerminationGuardV1` (watchdog) arms a 10 s grace exit on the first signal. `rerunPreemptedV1` then correctly runs the invocation again in the same process, but nothing cancelled the armed timer. Ten seconds into the rerun (the graph read is far longer than 10 s on a 16 GB host) the stale timer calls `process.exit(143)`, so the preempted run is killed in the middle of the rerun that was meant to replace it. Each stage attempt therefore dies with 143, the supervisor records `interrupted`, and the stage never completes. The rerun budget (5, all counted whatever the attempt achieved) made it worse: a long preempted attempt was charged like an instant one.

The memory side (slice worker asks 4.9-5.7 GB, minimum 2.3-4.2 GB, with 0.2-3 GB above the 3276 MB floor while graph-service and cargo hold grants) makes the preemption and waiting frequent, but with the grace exit fixed a preempted run now continues instead of dying.

## Fix
- `watchdog/🟦️.ts`: guards register their pending grace timer in a per-process registry (`Symbol.for`, so duplicate module copies share it); new `reprieveScriptProcessTerminationsV1()` cancels all pending grace exits; a later signal arms a new grace.
- `host-capacity/🟦️.ts` `rerunPreemptedV1`: calls the reprieve before every rerun; an attempt that ran at least the preemption grace (30 s) is progress and is not charged against the 5 reruns (hard ceiling 4 x reruns attempts so it still ends).
- Tests: `host-capacity/🧪️tests/🔁️preempt-rerun/🟦️.ts` (progress vector, reprieve on a virtual clock), `watchdog/🧪️tests/🟦️.ts` (reprieve vector).

## Not changed
Speculative class of graph-plan is kept. Slice memory sizing (`slice-pool/🧱️limit`) was not touched; see the open point that the minimum booking can exceed what a 16 GB host can ever offer next to the graph service and a cargo grant.
