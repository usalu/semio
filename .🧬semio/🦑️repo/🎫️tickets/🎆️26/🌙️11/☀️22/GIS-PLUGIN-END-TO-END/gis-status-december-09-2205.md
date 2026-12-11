# GIS Status on December 9 at 22:05 CET

## Progress

The signed release Hub restarts at 22:00 on a fresh cut. The previous run lost about 17 hours:

1. At 04:09 the build stalled at 1,967 units. The broker counted a 4,281 MB grant for `xlsx_base` with no process behind it.
2. From about 04:40 every file access below `~/Documents` failed with EINTR, which blocked `repo`, the replica, the loop and every agent.
3. The retained cut 6df86a5d278c expired while `repo` could not renew its hold.

Everything after the link is still unproven end to end: retained font and component preparation, catalog publication, Hub readiness, the s shell, and the `shell-first`, `shell` and `shell-index` browser stages. The Hub binary itself compiled and linked three times (Dec 7 19:07, Dec 8 02:56 and Dec 8 16:45).

## Time to Finish

| Step | Estimate |
|---|---|
| Capture the cut and compile about 2,150 units (3 jobs, local, cold lane) | 4–5 h |
| Retained preparation, Hub readiness, s shell | 1 h |
| Three browser acceptance stages | 30–60 min |

The earliest end-to-end result is about 04:00–06:00 CET on December 10. It needs three things: no new peer breakage in the live tree, no repeat of the TCC outage, and the leaked-grant broker bug not recurring. The run relaunched on the code that still has that bug.

## Problems Since the December 8 12:25 Report

| # | Problem | Fix or state |
|---|---|---|
| 28 | `semio-s-artifact-stdio-binary-editor` and its siblings waited over 20 min for admission at about 9.8 GB | 8-unit codegen overrides; profile tests pass 23 of 23 |
| 29 | Dependency GC reclaimed a generation that `🌎️hub/node_modules` still linked into | `repo dependencies sync --scope 🌎️hub`, plus an agent GC fix ([dependency-generation-gc.md](dependency-generation-gc.md)) |
| 30 | Peer edit: unsorted ui-contract `inputPatterns` in `🔣️taxonomy.json` | Sorted |
| 31 | Peer half-landed the admission `retryable` change; the declared protocol digest was stale | `protocol` in the admission `Cargo.toml` set to the computed `85301744de4f…` |
| 32 | Broker leaked a grant: it counted a running unit that had no process, and 5 wrappers deadlocked | Run restarted. A fix agent was started but was interrupted by #33; still open |
| 33 | **macOS TCC outage (about 04:40 to before 21:58)**: the kernel logs `(Sandbox) watchdog expired for approval entry … kTCCServiceSystemPolicyDocumentsFolder`. Every open below `~/Documents` and `~/Desktop` failed with EINTR, including launchd jobs. Killing the user `tccd` did not help; the root daemons need an admin. Same symptom as the 7 h replica outage on Nov 25 | Recovered by itself. Root cause recorded in the fleet-worker memory |
| 34 | Held cut 6df86a5d278c lapsed during the outage, and its 14 GiB lane `qb594d1` was orphaned; disk dropped to the hard watermark (14 GiB) | Lane removed (no open files), disk at 25 GiB; fresh cut |
| 35 | My TCC watcher ran as a session background task and died with the session | The loop now runs detached with `nohup` |

## Anticipated Risks

- **TCC outage repeats.** Twice in two weeks, the second time for about 17 h. The cause is a system-level privacy approval queue, outside the repository.
- **Broker leaked grant (#32).** It can stall the build again at any unit. The loop does not detect a stall, only an exit.
- **Disk.** At 25 GiB, right at the soft watermark. A full cold lane needs about 14 GiB, so reclaim pressure returns in the second half of the build.
- **Post-build stages.** They have never completed in a real run.

## Resource Use

- **CPU and memory:** 3 Cargo jobs at 4,096 MB is the practical ceiling on this 16 GB Mac. About 7.8 GB is available, and heavy units need 5–10 GB alone. A second compiler workload would starve the critical path.
- **Agents:** the leaked-grant fix agent is the only one open, and it was interrupted by the outage. During the outage no agent could do anything, since every file open failed.
- **Fleet:** offload stays disabled (`SEMIO_OFFLOAD=never`), because the sandbox input root lacks the repository-root markers (#25).
- **Honest assessment:** the machine sat idle for about 17 h. No tool could reach the repository, and the one recovery path (an admin restart of `sandboxd`/`tccd`) needs a password.

## Long-Term Speed Improvements

These add to the December 7, December 8 02:25 and December 8 12:25 reports.

1. **Move the worktree out of `~/Documents`.** TCC protects `~/Documents` and `~/Desktop`, so every process in the repository depends on a kernel-to-`tccd` approval path that has failed twice. A worktree at `/Users/Shared/semio` or `~/semio`, or Full Disk Access granted to the fleet runtimes, removes that dependency entirely. This is the cheapest high-value fix.
2. **Cut holds that survive outages.** A hold should be a lease with a long grace period, and reclaim should never evict the cut of a running supervisor or loop. Better: key the unit cache by content, so a new cut reuses units regardless of its digest (see December 8 item 4).
3. **Broker liveness.** Every grant should carry the holder pid and start time. The broker should revoke grants whose process is gone, at admission time, before deciding to wait. A stall watchdog in the supervisor should report "no unit progress for N min" as a typed failure.
4. **Supervisors as launchd jobs.** Long-running drivers should be launchd agents owned by `repo`, with typed state on disk, not session-bound shell loops. Agents then resume them and never re-create them.
5. **Disk budget for cold builds.** Before starting, admission should check that free disk exceeds the lane forecast plus the soft watermark, and reclaim orphaned lanes (cut gone, no open files) first. Today it starts and gets reclaimed mid-build.
