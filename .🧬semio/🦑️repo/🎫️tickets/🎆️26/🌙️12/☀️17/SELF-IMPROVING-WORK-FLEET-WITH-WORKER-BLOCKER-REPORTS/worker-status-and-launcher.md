# Worker status start, launcher refusal and the remaining expired workers

Snapshot 2026-12-18 about 18:10 local. Blockers: g1-m03-61 (worker status), g1-m14-70 (missing export).

## 1. Worker status service "did not answer" (m03, m07)

Both ready logs (`ready-log-worker-status-failed.txt`) show the install ran the full 180 s wait (16:45:48 to 16:48:49) and then, with no previous service, removed the agent. The stage is a first install on a machine that is busy (promotion in flight, builds running), and m03 passed the stage on its next attempt (it is at stage 5/6 now), so the silence is a slow first start, not a broken service: the same service answers on this machine and the run log of the service shows no crash.

Code (`shared-worktree/worker-status`):

- `settleWorkerStatusV1` takes `answerMilliseconds`; new `bootWorkerStatusV1` (`🟨️status.mjs`, typed in `🟨️status.d.mts`) starts the service with `start(attempt)` and, while it stays silent, starts it again after a doubling backoff. Policy in `🧬️service.json#/$defs/lifecycle`: `attempts` 3, `backoffMilliseconds` 10000, `retryAnswerMilliseconds` 60000 (worst case about 6 min, stage budget is 1 h).
- macOS `boot` records the launchctl trouble of every attempt (`launchctl bootstrap 5: ...` and kickstart) and the notice (EN/DE) names it, so the next report says why instead of only "did not answer". `start` shows it too.
- A first install that stays silent no longer removes the agent: it stays loaded, launchd keeps it alive (`KeepAlive SuccessfulExit=false`) and the next ready attempt installs again. With a previous pair the old behaviour (`restored`) stays.
- Tests `🧪️lifecycle.test.ts`: the "removed when there is none" case now expects the agent kept and loaded, a new test pins the late first answer (one 10 s backoff) and the named refused `bootstrap` (backoffs 10 s, 20 s).
- Not changed: the Linux unit (`🐧️linux`) keeps its removal; it has the same shape and can use `bootWorkerStatusV1` next. I could not read the service log of m03/m07 (mesh `log` serves replica logs only), so a refusal by launchd on a headless account is not excluded; the new notice will show it.

## 2. "refused by the launcher check (stage-failed)" (m13, m16)

The "launcher check" text is the generic rendering of the `refusal` field of `ready.json`. The ready loop writes `refusal` `stage-failed` ("retrying with back-off") together with `state: waiting`, `degraded` and the full `fault` while it retries. The why-not-ready decision (`fleet-status/🩺️why-not-ready`) put any refusal before the stage, so a normal retry looked like a permanent launcher refusal and hid the fault, unlike m18 (same fault, no refusal code) which showed "working in stage native: ...".

Fix: schema policy `retryRefusalCodes` (stage-failed, stage-timeout, stage-stalled, stage-stall-exhausted, stage-step-overdue, stage-holder-silent, spawn-failed, source-transient, source-in-flux, interrupted). A refusal of those codes that has a fault (`fault` or `lastFault`) is a `stage` blocker with the fault; without a fault it stays a refusal. Applied to the TypeScript, Python and Rust implementations (`🟦️.ts`, `🐍️.py`, `🦀️.rs`) and a shared case in `🧪️cases.json`. Real refusals (supervisor-code-stale, disk-unfit, stale-launcher, loop-failed, status-invalid) are unchanged. The Rust test was not run (cargo lane belongs to another agent).

## 3. `nativeDirectoryRefreshAgeV1` (m14)

Real symbol absent from the whole tree (`git grep` finds no definition and no import); the `📏️usage/🟦️.ts` module loads cleanly. It was a half-landed peer edit (import before export) that is reverted/finished now; m14 reported it twice around 16:00 UTC. The source-in-flux gate classifies this "export not found in semio-source" fault as in flux once the workers run the new code; nothing to fix. Blocker g1-m14-70 can be resolved.

## 4. Expired records

| Worker | Finding | Action |
|---|---|---|
| g1-m04 (linux) | `ready.json` is 66 min old, state running, stage native. Replica boot loop: `early: exit 70` and `exit 137 (event loop blocked for 121 s)`, 6 attempts, no native binary in the store, rebaseline pending, 441 lost-file rounds. | Nothing a verb fixes: restarts churn an already looping daemon. Waits for the replica to catch up. |
| g1-m05 (windows) | `ready.json` 12 h old. The replica runs the sealed snapshot since 14:45Z: `the worktree code does not start: Cannot find module .../cargo-closure/preparation/🟦️.ts` (the file exists in the current tree, so the replica tree was incomplete then). Following with lag 43 ms, rebaseline pending, `boot-fault.json` count 6 (exit 137, watchdog silent). | `repo fleet mesh call g1-m05 restart-replica` sent: answered ok but pid stayed 23432 (before = after), so the daemon did not restart; no `rebaseline` (needs the operator's cancel word). Re-check after the next boot attempt. |
| g1-m01 | Replica 13 events behind (`replica-catching-up`), record 37 h old. | Waits for the replica. |
| g1-m02 | Roster entry stale (`restart-mesh`), no verb reaches it. | Operator only. |
