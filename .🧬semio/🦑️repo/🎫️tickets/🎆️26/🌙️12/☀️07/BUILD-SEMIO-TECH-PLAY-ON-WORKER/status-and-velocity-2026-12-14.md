# Status and Velocity, 2026-12-14

## Progress

No play release exists yet. The best earlier attempt (2026-12-12) completed 29 of 30 tasks. Every attempt since then has failed in or before graph planning, either on peer source churn or on host resources.

| Time (PST) | Event |
|---|---|
| 12-13 15:49 | Release attempt `a2f500c6` started (snapshot `a7c1a94e`, 192,678 files) |
| 12-13 15:55 | The graph slice outgrew its grant (3,977 of 3,413 MB). The gate reported 1,421 MB available and still granted 6,420 MB. A burst of about 1,640 `hdiutil`/`diskutil` spawns followed, and userland stopped (SSH accept, bun, git) |
| 12-13 16:26 | First manual power cycle. The release LaunchAgent (`RunAtLoad=true`) restarted the build on unfixed code; it was stopped with SIGINT and `RunAtLoad` set to false |
| 12-13 16:41 | Second outage. No build was running, but `hdiutil`/`diskutil` spawned at 120–317 per minute during test and agent activity. Reboot at 16:43 |
| 12-13 16:43 → 12-14 09:56 | Idle. The coordinating session and all agents died with the host |

Evidence: [freeze forensics](worker-freeze-2026-12-13.md).

## Fixed or in progress

| Problem | State |
|---|---|
| The capacity gate lends unrealized grants to graph plans, so it over-grants beyond measured memory | Fix written: `settleGraphPlanDecisionV1` caps grants at the paid decision. Tests are pending. [Audit](graph-growth-overgrant.md) |
| A slice growth request can wait without bound, and the worker state reads "no process data" | Fix written: a bounded denial goes to the existing cut/alone/refuse path, the pid is carried in progress, and the warning guard compares against min(grant, plan). Tests are pending |
| `hdiutil`/`diskutil` spawn storm on the sampling and admission path, against DMG-backed caches served by userspace `diskimagesiod` | In progress: in-process mount facts, plus one cross-process, kill-on-timeout runner. Disk-probe-storm.md is pending |
| A ticket LaunchAgent auto-started a heavy build after an unexpected boot | Disabled (`RunAtLoad=false`) |

## Next

1. Both fixes pass their tests, run serially.
2. Restart the release through the LaunchAgent (`arm-retry`, then `kickstart`), with a monitor on milestones and failures.
3. Repair source-churn failures in the later jobs as they appear. The earlier run reached 29 of 30.

An ETA depends on graph planning, which takes about 20 minutes or more, and on the job graph, which took hours in earlier runs. The earliest realistic finish is several hours after the fixes land, provided no new peer breakage appears.

## Resource Use

Utilization was deliberately not saturated. This 16 GiB worker froze twice under concurrent load: the build, the resident graph service, the replica at about 1.8 GB, desktop apps and test runs. Parallel heavy agents on this host are the failure mode rather than the remedy. Agents now run tests one file at a time. Reasoning-only work (audits, code reading) runs in parallel.

## Long-Term Velocity Proposals

1. **Plan the graph once per fleet, not once per worker.** A 192k-file graph plan needs 4–7 GB and more than 20 minutes on each 16 GiB worker. A large builder should seal it once per source digest and publish it through the remote cache. Workers verify the seal and never re-plan.
2. **Run no subprocesses on hot paths.** Read memory, swap, mounts and free space in process (Mach and `getmntinfo`/`statfs`, with Rust and TS twins), and give every remaining external tool one serialized, kill-on-timeout runner. That removes the storm class entirely.
3. **Replace DMG-backed caches** with APFS volumes with quotas in the boot container, provisioned once with admin rights, or with plain directories plus an in-process disk budget. A userspace block device under memory pressure is a whole-host wedge risk.
4. **Gate landings on compile and import closure.** Most failed release attempts came from half-landed peer edits: missing files, stale callers, mismatched arities. Make `repo land` (atomic changeset plus check) the only path for multi-file edits, so a snapshot is always internally consistent.
5. **Make work durable across agent and host death.** Long jobs run under launchd with checkpoints, and resume only when health is good, never blindly at boot. Agent sessions should record their plan in the ticket so a successor can resume in minutes.
6. **Add remote recovery.** Use a hardware or software watchdog, or a smart-plug API, to reboot a wedged worker without a human. Persist Warden per-process samples to disk as a flight recorder, since forensics lacked them.
7. **Curate the ticket folder.** This ticket holds more than 230 files. One maintained status file per ticket, plus topic files linked from it, would cut agent onboarding time sharply.
