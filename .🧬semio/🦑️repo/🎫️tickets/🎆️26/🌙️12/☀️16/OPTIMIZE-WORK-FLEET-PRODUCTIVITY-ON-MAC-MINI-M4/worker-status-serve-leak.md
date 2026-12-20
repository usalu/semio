# Worker status serve process grows to 9.5 GB (g1-m16, g1-m20)

## Evidence
- `memory.json` of g1-m16 / g1-m20: `bun ./📜️script.ts serve --client .../SemioWorkerStatus...` 9367 / 9705 MB after 33 h, only ~1400 s CPU: the growth is retained data, not work. The warden stays in hold (available 3.2-4.6 GB).
- Measured with `serve-leak-measure.ts` (plain `readWorkerStatusV1` in a loop, 3000 reads): RSS plateaus at ~97 MB, heap returns to 2 MB after GC. The read path does not leak.
- Measured with `serve-leak-harness.ts <read|stall|churn> <seconds> <watchMs>` (real server, copied gate journals, appends every 200 ms): a client that connects with `op: watch` and stops reading makes the heap and external memory grow linearly (about 5 MB/s at watchMs 50; reading client and connection churn stay flat). Each refresh builds a full snapshot (~1 MB for 2000-5000 rows) and `connection.write` queues it in user space without limit. At the real 5 s refresh a stalled client is 720 MB/h; a client (the Swift app, which itself leaked until the autorelease fix and sleeps in App Nap) that stalls for part of 33 h explains 9.5 GB. fs.watch events of the `gate*` journals additionally recomputed a snapshot per event with no coalescing.

## Root cause
`serveWorkerStatusV1` (`👷️worker-status/🟨️status.mjs`) wrote watch snapshots to a socket without backpressure or deadline and had no resident bound: a stalled watch client retained every snapshot until the connection died.

## Fix
- Schema `🧬️service.json#/$defs/bounds`: `watchBacklogBytes` 2 MiB, `watchStalledMilliseconds` 30 s, `watchMinimumIntervalMilliseconds` 500, `residentBudgetMegabytes` 768, `residentCheckMilliseconds` 30 s, `recycleExitCode` 75 (merged into `workerStatusPolicyV1`).
- `🟨️status.mjs`: pure `decideWatchBacklogV1` (send / hold / close) used for every watch send (no snapshot while the backlog is above the bound, connection closed after the deadline, notice `status.watch-stalled`), journal-change sends coalesced per connection to one per minimum interval, pure `decideResidentV1` checked by an unref'd timer: above the budget the service drains (clients, client app, socket) and ends with 75 (`status.recycling`, English and German; injectable `resident()`).
- `📜️script.ts`: `serve` now uses the socket of its `environment` (it used the process environment, so a test or second environment attached to the real service).
- Restart: the service is restarted by its supervisor, the client app is a child of the service. macOS `KeepAlive true` (lifecycle test asserts it), Linux `Restart=always`: both restart after any exit; the new service starts the app again, the app reconnects its watch every 5 s (`startWatch`). No Swift change needed. Windows task has `RestartCount 3` only: exit 75 counts as failure and is restarted, but only 3 times (not changed; Windows has no known leak report).
- Warden: the existing relaunchable-service watch (`🧹️relaunchable-services`, ends a listed process of the warden's user with SIGTERM then SIGKILL after the grace through the signal guard, at guard/danger level, mode enforce) gets a second entry `worker-status-serve` selected by an anchored `commandPattern` (bun + `./📜️script.ts serve --client <...>/worker-status/SemioWorkerStatus.app/`), threshold max(1024 MB, 6.25 % of RAM) = 1024 MB on 16 GB, above the service's own 768 MB budget (a test asserts that). Rule in TS, independent Python oracle extended, schema text en/de updated.

## Tests (all green)
- `👷️worker-status/🧪️bounds.test.ts` 8 pass (schema bounds = policy; 12 vectors of `🧪️bounds.json` equal Python oracle `🧪️bounds.py`; stalled client closed with bounded received bytes; 6 s of watch ticks retain < 48 MB heap/external; coalescing; recycle exit 75 with notices; no recycle at the budget; script socket).
- Existing worker-status suites: 45 pass in total with bounds (status, lifecycle, identity, topology, activity, machines, linux, windows).
- `🧹️relaunchable-services/🧪️tests/🟦️.test.ts` 11 pass (9 new vectors incl. g1-m16 9367 MB, 1023 stays, 1024 ends, other user, other script, other folder, 64 GB host; new watch test SIGTERM then SIGKILL); warden memory-safety 9 pass.

## Not done
Windows `RestartCount`; rollout needs the next worker-status install (the running 33 h processes keep the old code until the warden's backstop ends them or they are restarted).

Scripts: `serve-leak-measure.ts`, `serve-leak-harness.ts` (inputs, kept).

## Follow-up 2026-12-20: g1-m16 readiness `worker-status` "did not answer" (ECONNREFUSED, nothing logged)
- Socket resolution is not the cause. The agent plist sets only `SEMIO_WORKSPACE_ROOT`, `SEMIO_LANGUAGE`, `SEMIO_HOST_CAPACITY` (no socket or folder key); serve, install and probe all resolve `<HOME>/Library/Application Support/semio/fleet/worker-status/status.sock` from the same `HOME`. My `script.ts` change (`socket: workerStatusSocketV1(environment)` with `environment = process.env`) equals the earlier default in the real service; it only mattered for callers with a custom environment (tests).
- Real defect found next to it: `serveWorkerStatusV1` defaulted `socket` and `meshDirectory` from `process.env`, not from its own `environment` parameter. Fixed (destructuring order, defaults read `environment`).
- Both the new and the restored previous process (pids 41305 and 45581, same symptoms) were `running`, never exited, with a stale socket file (ECONNREFUSED) and no log line: they had not reached `listen`. The new code reaches `listen` in about 0.3 s locally, with the bare `bun` and through `repo ./📜️script.ts serve`, with a minimal environment. The identical symptom of the old restored build points at the slow or blocked launcher/start on the loaded host (that host peaked at 6.7 GB during the compile stage), not at the bounds code; the bounds code runs only after bind (timer, per-watch checks) and cannot delay it. I could not read the agent log of m16 (mesh `log` call timed out); the next failure will now say more.
- Added: first logged line `status.starting` (pid, socket) before anything else, so "nothing written" means the process never ran its code. English and German.
- Test `🧪️bounds.test.ts`: renders the real macOS agent plist, takes exactly its environment keys plus HOME, asserts no socket key is written, serve binds the path the probe resolves, identity answers on it and the log starts with `status.starting`, `status.listening`. Worker-status suites: 46 pass (9 files).
