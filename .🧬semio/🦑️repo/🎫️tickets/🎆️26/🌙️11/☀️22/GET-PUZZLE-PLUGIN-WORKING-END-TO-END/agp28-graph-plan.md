# AGP28 - graph-plan diagnosis (read-only)

Date sampled: 2026-12-15 14:46-14:48 CET. Ticket: GET-PUZZLE-PLUGIN-WORKING-END-TO-END.

## Verdict
NOT looping, NOT blocked on a lock. The slice worker is computing and making slow, real progress.
The process named "Planning 1 targets" is a two-level tree:

- PID 1510688 (bun, `... loader.js f59b... service host run`, the graph-plan coordinator, ~59 min old).
  State S, wchan do_epoll_wait, 23 threads, RSS ~296 MB. Its utime+stime moved 32848 -> 33401 ticks in 60 s (~9% CPU).
  It is idle-waiting on its child and on IPC, which is expected for a coordinator.
- PID 1520719 (bun slice-worker, `--semio-role=slice-worker`, child of 1510688, ~55 min old).
  State R, 27 threads, RSS 3.6 -> 4.2 GB (fluctuates; 3.7 GB at the last check).
  utime+stime moved 465621 -> 475646 ticks in 60 s (~167% CPU, the main thread and HeapHelper threads busy).
  This is where the time goes.

## Progress evidence
Log: $T/🗑️generated/main-act2d-3.log (1.0 MB, growing).
- Slice line `Reading the project graph slice (N s): 6330 inventory records and fleet records verified; taken X of 1299`.
  The verified count went 6119 -> 6330 and `taken` went 1199 -> 1244 -> 1245 over the sampled window. Each heartbeat is 2 s apart.
- The counter moves steadily but slowly (about 0.5 records/s recently). It is not stuck, but the 1299-item slice is far from finished.
- Other lines in the same log (`(190 s ... round 1)`, `(246 s ...)`) come from a different, earlier slice run that writes to the same file. The log is interleaved, so read only the `(N s)` lines with N >= 3000 for the current run.
- The main-process heartbeat `[repo] still working after N s; last phase started: graph.host.plan` is the expected message while the plan phase runs. Its N is about 3500 s, so the 60-minute mark is real elapsed time, not a restart.

## Locks and leases (`repo leases status --language=en`, run at 14:46)
- Coordinator 1510688 holds `shared native-fixed-image:/home/deck/semio/.cache/b/t` (3534 s).
- Slice worker 1520719 holds:
  - `shared native-fixed-image:.../b/g` (3187 s)
  - `shared repository-graph-facts:/home/deck/semio:shard:59` (3186 s)
  - `exclusive build-graph-state:.../b/g/m:scope:1853` (3186 s), status "progressing", "started by 1510688".
- Another process 36733 (`script.ts dev mcp stdio`) holds a shared native-fixed-image lease for 121210 s.
  It is not part of this chain. It does not block the worker.
- No waiting leases, 0 deadlock cycles.

Capacity (`graph-plan` grant): GRANTED 5125 MB reserved, 3576 MB used at 3201 s. Machine: 2346 MB spare above a 3169 MB floor.
Queued behind it: `command` 1560048 (needs 4500 MB, 1393 s, "not enough free memory") and `command` 1560458 (needs 5000 MB, 1378 s).
They wait for memory and for the earlier-priority request. They are not blocked by a lock held by this process.

## Open files of the slice worker
- Many `.cache/b/l/m/data/claims/*.sqlite` (lease/claim DBs) and `.cache/b/g/m/optional*.sqlite`.
- `/tmp/semio-projects-G8Q9AT/projects.bin`.
- Several sockets, eventpoll/eventfd, /dev/null, /dev/urandom.
- No progress file of its own. Progress goes to the ticket log through the coordinator's stderr.

## Source responsible
Graph-plan request owner (host capacity):
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts` ~line 362: `operation:"graph-plan"`, `priority:"interactive"`, `retainReservation:true`, `label:"graph-plan"`.
- Schema: `...🏗️build/🌡️host-capacity/📖️texts/🔣️.json` (`graph-plan-wait-cancelled`), `...🏡️resident/🧬️schema/🔣️.json` (`host-graph-plan-too-heavy`, `host-graph-plan-held`, `host-graph-plan-resumed`).
Slice-pool host and worker that spawns 1520719:
- `...🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/native.ts` (line 75: checks `row.operation==="graph-plan"` and `retainReservation`).
- `...🏗️composition/🌐️host/👷️slice-pool/👷️worker.ts` (heap statistics comment near line 21).
- `...👷️slice-pool/🧱️limit`, `🌡️pressure`, `🪟️recheck`, `🧹️reap` (memory limit, pausing, reap of the worker).
Slice progress text ("reading the owners", "inventory records ... verified", "taken N of M") is written in the `🧠️memory/📋️slice-report` module (tests `read-steps`, `verified-progress`).
Plan phase timing: `...🏗️build/🏛️sealed/📥️execution/🟦️.ts` (`source.served` profile mark).

## Risks and what to watch (no action taken)
1. RSS is near the 5125 MB reservation (4.2 GB peak seen). The code has a "held" path (`host-graph-plan-held`) that pauses the worker rather than killing it when memory is short. Check the log for `graph: the slice worker holds ...` before concluding it is stuck.
2. At ~0.5 records/s the 1299-item slice still needs roughly 2 to 40 minutes, depending on whether the rate slows. Re-sample with the same two-sample method: `awk '{print $14+$15}' /proc/1520719/stat` 60 s apart, plus the last `taken` value in the log. If CPU rises and `taken` moves, let it run.
3. If `taken` does not change for several minutes while utime still rises, the worker is looping on one record. That would be a real bug in the slice reader, not a lock. Escalate with the log lines and this file.
4. Queued commands (1560048, 1560458) will not start until this grant is released, because this grant uses most of the spare memory.

No files were modified other than this report. No signals were sent to any process. No ticket tools were used.
