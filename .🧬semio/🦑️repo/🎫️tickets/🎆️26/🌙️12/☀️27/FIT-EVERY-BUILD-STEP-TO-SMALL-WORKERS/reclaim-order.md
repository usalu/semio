# 🧹 Clean-up order under disk pressure: design (not built except where marked)

`M` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh`. Line numbers are of the live files.

## Stages

| Stage | Content | State |
| --- | --- | --- |
| `emergency-ends-fleet-jobs-only-stage` | no process is ended for space; lands first, on live | built, not run |
| `partition-use-stage` | `partitionUseV1` | built, not run |
| `retained-births-stage` | set-aside folders: 24 h, listed with origin (`retained-births.md`); after `partition-use-stage` | built, not run |
| `partition-use-mesh-stage` | the mesh calls it and drops its copies | built, not run |
| `reclaim-report-stage` | goal out of reach: no whole partition, one report | built, not run |
| order, age rule, 8 GiB limit, 4 GiB rule | below | design only; the main session sees it first |

## 1. Age

A thing's age is the time since the newest **file** below it was written, **without** bookkeeping files: `coldFiles` of `🗃️unit-cache/🧹️gc/🔮️growth/🔣️.json` and `lane.forecast-inodes` (plus `fill.jsonl`, as `partitionUseV1` does). The folder's own time never counts. A time ahead of the clock is "now".

Today: `rust-contents` sorts by the folder time (`M/🚨️emergency/🧽️reclaim/🟨️.mjs` l. 229), rejects by the folder time (l. 234) and its newest-file walk (l. 236) counts `lane.size`. So every lane looks just used after a size measurement. `freshWriteV1` of `partitionUseV1` is the rule to reuse.

## 2. Order

1. Old things by their own age rules (logs, seals, views, caches, retired images), as today.
2. **Gentle step:** inside partitions, unheld and quiet entries, oldest first (today's `rust-contents`, step 12, moves before step 11).
3. **Whole partition last,** only below the new limit (8 GiB proposed, to be set after the measurement), and never while `partitionUseV1` answers anything but `free`. After a rename the second question passes `writesSinceMs`.
4. Goal out of reach: no whole partition, one report (built).

## 3. Inside a single lane with only current units

Cheapest to lose first, each only while no compiler holds the lane: Cargo incremental sessions; compiler temporaries; target directories of profiles not built within a day; unit hashes a newer unit of the same crate replaced; then units by last use, newest variant of a crate last (the collector's existing budget ladder). The lane folder, the seed and the lock files stay. This is the collector's work, not the mesh's. On a plain store the native stage cannot do it yet: it reads the free space of the host volume (`cargo-stores.md`); it needs a bound mode in a new native binary.

## 4. Below 4 GiB free

**Target rule:** only builds the fleet itself sent may be ended. The line says which build, why, and "to be repeated elsewhere"; the requester gets that outcome, never a failed test. Builds of a person or an AI session, `mcp stdio` servers, daemons and foreign programs are never ended.

**Stage one (`emergency-ends-fleet-jobs-only-stage`) ends nobody**, fleet jobs included. Found: (a) no record on the machine lists the running fleet jobs with their processes: the pids live only in the worker's memory (`remote-execution/👷️worker/🟦️.ts`, `meter.attach`), and the capacity grant carries the worker's pid, not the job's; (b) no channel leads from the mesh to the worker to stop one job; the fleet lease (`🛰️agent/🎟️lease/🟦️.ts`) does not pass the grant's `preempted` signal to the task, and the gate's preempt mark would end every child of the worker; (c) sandboxed jobs write in private work roots, so ending them frees no partition of the workspace (inferred from the sandbox; checkout tests run in the checkout). Stage two needs: a job record written by the worker, a cancel request the worker reads, the outcome `refused` with a disk reason, and SIGTERM, grace, same-process check, SIGKILL.

**Live code goes further** (`M/🧬️schema/🔣️.json` `critical` from l. 683; `M/🚨️emergency/🟨️.mjs` `emergencyClassifyV1` l. 40, kill l. 210-219):

| Today | Where | Against the target |
| --- | --- | --- |
| Ends `repo` processes of anybody: bun of the repository runtime, the build scheduler, cargo/rustc naming the workspace, test binaries, scripts of the workspace | `roots` l. 688, `identities` l. 693 | a person's or a session's build is ended unless an ancestor is in `foreign` |
| `foreign` is a list of names: claude, codex, Terminal, iTerm, Xcode, Cursor, zed, vim, emacs, subl, Electron, sshd, mesh | l. 711 | a build from Ghostty, kitty, WezTerm, Alacritty, Warp, a Linux terminal or under tmux is not protected (inferred from the list) |
| `git diff\|log\|blame\|show\|status` of any repository, and any linker or wasm tool, count as ours | l. 696 and the two tool patterns below it | foreign programs can be ended |
| `never` names the warden, sidecars, execution servers, replica, fleet entry only | l. 704 | other daemons of the repository (run by its bun) are not protected (inferred) |
| Fleet-sent builds run under a sidecar, which is in `never` | l. 704 | the one kind that may be ended is protected today |
| SIGTERM, then SIGKILL after 5 s; an audit line, no hand-back | l. 215-219 | no "to be repeated elsewhere" |

To build it, ending must start from the list of fleet jobs the machine is running (their process trees), not from command patterns.

## Report built now: what it does and does not know

- "At most Y": sizes of the files a dry run of the emergency step would remove. Hard links are counted per link and APFS clones in full, so what deleting frees can be less. No cheap measure of the real figure exists here, so none is promised.
- Both shortfalls are said: to 24 GiB (work) and to 32 GiB (goal).
- "Goal" is the collect target (32 GiB), as ordered. Consequence: at 22 GiB free with 5 removable (which would reach 27, above the 24 for work) the partition is now kept and the machine stays not ready. Confirmed: the goal stays 32 GiB; below the new limit only the whole partition goes.
- m15's rounds are the fixture. The 09:15 round began before the log: its free space is unknown and it is treated as before (partition taken).
