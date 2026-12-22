# 🚪 Install-door stalls of the readiness stage `repo-mcp` (R8, blocker g1-server-1192), round 11

Read-only research, 12-21 (times UTC unless noted). Nothing was built, edited or run on workers. Scratch: `/private/tmp/claude-501/s/894398857286/scratchpad/install-door/timings.txt` (all `ready-timings.json` rows of the five origins).

## Answer in short

- **What the stage waits for:** the machine-wide advisory lock `reinstall.lock` (an `flock` taken with `File::try_lock`) in the installation root of the worker. Every external `repo run repo-mcp:install` goes through this door. One process holds it and installs. Every other caller polls `try_lock` every 200 ms and prints `Waiting for the repo install, N s elapsed` every 10 s.
- **Who held it:** on g1-m16, where most of the records survive, the holder was usually the **same readiness role's own green-heal install**. The heal watcher (`🩹️green-heal`) runs the very same command, `repo run repo-mcp:install` (with `SEMIO_REPO_INSTALL_SOURCE=heal`), as a detached child of the role. It starts in the 30 s back-off gap when no stage is in flight. The readiness loop knows nothing about it, so it then starts the `repo-mcp` stage, and that stage queues behind its own role's heal at the door. 4 of the 9 g1-m16 stalls overlap a live g1-m16 heal claim, 3 of them starting 1 to 4 min after the claim (table below). At least one more holder looks like an **orphaned heal install**: a claim with no outcome, whose role died, kept installing until about 22:01 and then activated a generation that a waiting stage took over.
- **Correct wait or leak:** mostly a **correct wait that the supervisor judges wrong**. A real install holds the door and is using CPU. That is why none of the 5 logs has the door's own `STALLED`/`QUEUED` line, which appears only after 300 s with no CPU. The supervisor still stops the waiter, because:
  - the door's wait line names no holder and has no progress signal: after normalisation it is the same line every 10 s;
  - the line matches no `holderNamedPatterns`/`waitPatterns`;
  - the holder is outside the stage's process tree (a detached process group), so its CPU never counts for the stage.

  After 600 s (`stallStopMilliseconds`) the waiter gets SIGINT and prints `The repo install was cancelled`, exit 130, peak 34 to 72 MB (only the waiting `repo`). Then come the 30 s back-off and the next identical wait. The heal itself is cancelled on every role restart (`the role stops`), so neither side finishes: a **livelock between two consumers of one door inside one role**, plus a supervisor with no way to see a door wait.
- **Fix:** (1) one install owner per role: the heal runs *as* the `repo-mcp` stage run and is never a second process at the door. (2) The door becomes a named, judged holder wait for the supervisor (holder pid, command, start, bound, progress). (3) No detached heal child can outlive its role. (1) and the supervisor half of (2) are TypeScript and JSON that Rust does not include, so they can land now. The Rust door text and holder record, and the readiness schema, are frozen.

## 1. The code that prints the wait, the condition it polls, and the holder

- Text: `WAITING` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs:15`. `CANCELLED` is at line 23, and exit 130 comes from `exit_code` (`Outcome::Cancelled => 130`).
- Entry: `guard()` (same file, about line 307). It applies to every `run repo-mcp:install` unless the caller is the holder's own install child (`must_fly`: nonce in `SEMIO_REPO_INSTALL_FLIGHT` proven by the live holder as ancestor).
- Loop: `single_flight()` in `…/🔁️reinstall/✈️flight/🦀️.rs` (about lines 440 to 500). It opens `<installation_root>/reinstall.lock` (`lockFile` of `⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json`) and loops on `file.try_lock()`:
  - `Ok`: this process becomes the holder. It writes `{"pid","nonce"}` into the lock file (`record_holder`) and runs the install child under `install_with_recapture`. A watcher thread (`watch_progress`) samples the CPU of the child's subtree every 5 s into `reinstall-progress.json` (`pid, sinceMs, cpuMs, atMs, waitingForCapacity`). The `Held` guard truncates and unlocks on every exit path.
  - `WouldBlock`: this process is a waiter. Per look it runs `step()`: cancelled, then hand-off when `active_installation()` shows another generation than at the start, then time-out at `maximumWaitSeconds` = 3600. Then it runs `refusal()`: holder is an ancestor, the holder pid is gone, or the progress record is fresh and shows no CPU for `stuckSeconds` = 900. It prints `WAITING` every `progressSeconds` = 10, and prints `STALLED`/`QUEUED` (with the pid) only when `judge_holder` says the progress record is fresh *and* there has been no CPU step for `stallSeconds` = 300.
- **What holds the wait:** the process that holds the `flock` on `reinstall.lock`. The kernel releases it when that process ends; Rust opens files `O_CLOEXEC`, so no child inherits it. Candidates on a worker:
  - (a) the readiness green-heal install: `🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️green-heal/🔌️real/🟦️.ts` `runGreenHealBuildV1`, spawned `detached: true`, with the command from `readyStageCommandV1(healStage)` where `healStage = "repo-mcp"` (`🩹️green-heal/🧬️schema/🔣️.json` `command.stage`), wired in `🚦️ready/🟦️.ts:2417`;
  - (b) the background heal flight of a stale `repo` call (`heal()` → `Detached` → `background_command`, `process_group(0)`), for example from agent MCP sessions on the worker;
  - (c) any other external install (session hook, launcher, a person).
- **Why the supervisor calls it a stall:**
  - `🚦️ready/🌲️process-tree/🟦️.ts` `readyStallTrackerV1`: a line that changes only a seconds counter is not new;
  - `readyStalledV1` stops at `stallStopMilliseconds` = 600000 (`🌲️process-tree/🧬️schema/🔣️.json`);
  - the door line matches neither `waitPatterns` nor `holderNamedPatterns`, which cover only the dependency store, so `readyHolderCustodyV1` never judges it;
  - CPU liveness is measured on the stage tree only, and the holder is in another process group.

  Durations match: 10.2, 10.6, 11.9 min, and 7 min after adoption for g1-m16 00:52, where the stall clock restarts at the adoption.

## 2. Evidence in the store

The installation root, `reinstall-run.log`, `reinstall-progress.json` and the green-heal `install.log` are machine-local on the workers and are not in the store. The five R8 logs (`/Users/Shared/semio-store/v1/origins/<origin>/ready-log-repo-mcp-stalled.txt`):

- g1-m16 00:52:22–01:19:20: 161 wait lines;
- g1-m03 12:06:49–12:18:42: 71;
- g1-m12 14:53:33–15:04:09: 63;
- g1-m10 07:32:59–07:43:12: 61.

All of them contain only `WAITING` lines, then `CANCELLED`, then `Stopped by this readiness supervisor …: stall`. None has `STALLED`, `QUEUED`, `GONE`, `STUCK` or `ANCESTOR`. So the holder was alive and either its install tree gained 2 s of CPU every 300 s, or it had no fresh progress record (a holder phase with no install child: `quiet()` up to 300 s, transient retry pause up to 300 s, snapshot). The current g1-m07 `-stalled` file is a later `restart` stop (02:08–02:38), not R8. The only door lines that name a pid are on g1-m17 12-15 (process 16917, STALLED/QUEUED alternating), outside the window.

The fleet green-heal records (`/Users/Shared/semio-store/v1/fleet/green-heal/darwin-arm64/<set>/claim-*|beat-*|outcome-*`) against the g1-m16 stage timings (`ready-timings.json`):

| g1-m16 stage `repo-mcp` (stalled, exit 130) | g1-m16 heal claim at the same time | reading |
|---|---|---|
| 12-20 20:50:27–21:02:51 | none surviving | unknown holder |
| 21:03:26–21:13:47 | set 8c68225e #0001, claimed 21:03:09, last beat 21:14:05, **no outcome** | heal claimed in the 35 s back-off gap after the previous stall, stage started 17 s later and queued behind it; role died about 21:14 without an outcome: heal install probably orphaned |
| 21:25:44–21:37:18 | 8c68225e #0002, 21:17:23–21:32:36, `cancelled: the role stops` | overlaps; the new heal itself queued behind the orphan of #0001 |
| 21:41:56–21:52:40 | none (next claim #0003 at 21:54:39) | holder not a live claim: consistent with the orphan of #0001 still installing |
| 21:59:40–22:01:30 **ok, 111 s, peak 42 MB** | #0003 21:54:47–21:58:06 cancelled | the waiter got a **hand-off**: some install activated a generation at about 22:01. A complete install ran about 21:03→22:01 (58 min, like the full compiles of that night) |
| 22:57:42–23:09:38 | 8a5942fe #0001, 22:56:52–23:05:17, cancelled `the role stops` | stage queued behind its own role's heal |
| 23:15:48–23:27:51 | 8a5942fe #0002, 23:12:20–23:40:08, cancelled | same |
| 00:27:46–00:39:05 | none on g1-m16 (g1-m02 #0006 failed for capacity) | unknown holder |
| 00:52:22–01:19:20 (adopted 01:12:13) | #0007 cancelled 00:52:02; wedge of supervisor 34371 at 00:56 (`ready-wedge.json`) | holder unknown; the role restarted twice in this window |

Other facts:

- Claims with a beat but no outcome (role gone without stopping its heal): 8c68225e #0001 (g1-m16), 8a5942fe #0004 (g1-m02), e50cd0e8 #0001 (g1-m11). In 9 claims of set 8a5942fe, none was published. Seven were `cancelled: the role stops` and one `failed` for capacity. Roles restart often: event-loop stalls of 5 to 25 s are in `g1-m16/sidecars.json`, and `ready-wedge.json` shows the launcher ending silent supervisors.
- g1-m07 11:02–12:07: 6 stalls in a row (611 to 631 s each, 30 s apart). The next stage, at 12:08, got the door and compiled for 4120 s (3157 MB). So something held the door for about 65 min and released it at about 12:08. No heal records of that contract set survive (old sets are pruned), so the holder is unproven.
- g1-m03, g1-m10, g1-m12: the same signature, and no surviving heal or holder record for those hours.
- The readiness loop has no knowledge of the green-heal build. `runReadyV1(ports, signal)` gets no heal port (`ports.heal` at `🟦️.ts:887` is the disk heal). The heal's eligibility (`ready()` at `🟦️.ts:2417`: no stage in flight) is checked only at the claim, never again later.

## 3. Verdict

1. **A correct wait, judged as a stall** (all 5 logs). A live holder that kept using CPU held the door. The supervisor's rule is wrong for this wait: the door gives no holder identity and no progress signal, and the holder's work is outside the stage tree.
2. **The same role contends with itself** (proven by timing for 4 of 9 g1-m16 stalls, likely for a 5th). The heal watcher and the `repo-mcp` stage are two consumers of one door with no coordination. Each stop of the waiter is wasted, and each role restart cancels the heal. That is a livelock: no generation is published, and the stage never verifies.
3. **Leaked holders** (inferred, not proven): `runGreenHealBuildV1` spawns the install `detached`, in its own group, and the role writes no outcome when it is killed instead of stopped. So the heal install outlives its role and keeps the door with nobody to publish, beat or record it. The door's `GONE` check does not help, because the holder process is alive. It is only orphaned from its owner.
4. **Gaps in the door's own signal** (latent): `judge_holder` is `Quiet` whenever no progress file exists (holder in `quiet()`, a retry pause, snapshot or closure walk), so the waiter cannot tell those phases from a stuck holder.

## 4. Clean long-term fix

**A. One install owner per role (TypeScript, can land now).**
- The heal is not its own process. When `greenHealDecideV1` says `claim`, the heal watcher asks the readiness loop for a *heal run of the `repo-mcp` stage*: the same stage runner, with `SEMIO_REPO_INSTALL_SOURCE=heal` in its environment.
- The run is supervised, contained and **adopted across role restarts** like every stage (supervisors already adopt stage processes, for example `adopted by supervisor 1271`). So it is never orphaned, and the stall, capacity and holder rules apply to the actual compile.
- Beat and outcome of the claim are written from the stage's result by whichever supervisor owns the stage. The adopting supervisor continues the beat of an adopted heal run.
- While a heal run is in flight, the loop does not start a second `repo-mcp` run. The heal *is* that run, and a success records the stage as done for the new generation.
- `runGreenHealBuildV1`'s detached spawn goes away.
- Files: `🚦️ready/🩹️green-heal/🟦️.ts`, `🚦️ready/🩹️green-heal/🔌️real/🟦️.ts`, `🚦️ready/🩹️green-heal/🧬️schema/🔣️.json` (not included by Rust), `🚦️ready/🟦️.ts` (decision input `heal` / inflight row with source, wiring at line 2417), `🚦️ready/🩹️green-heal/🐍️.py` (model), and `🧪️vectors.json`.

**B. The door is a named holder wait the supervisor judges.**
- *Supervisor side (TypeScript, can land now).* A door-wait custody, `readyInstallDoorCustodyV1` in `🌲️process-tree/🟦️.ts`.
  - It reads the door's own files, named by `lockFile` / `progressFile` / `stallSeconds` / `stuckSeconds` / `progressSampleSeconds` of `🔁️reinstall.json`, imported read-only like `🏥️compile-health/🏃️round/🟦️.ts` already does: the holder `{pid}` in `reinstall.lock` and `reinstall-progress.json`.
  - From these plus the process table it gives the verdicts of `readyHolderCustodyV1`:
    - `progressing`: fresh record with a CPU step within `stallSeconds`, or `waitingForCapacity`;
    - `silent`: no fresh record for `holderSilentMilliseconds`, or no CPU step;
    - `gone`;
    - `bound`: `maximumWaitSeconds`.
  - A `progressing` door wait is exempt from `stallStopMilliseconds`, the way the capacity wait is. The others stop the stage with a typed reason that **names the holder pid and its command line**, and the command line also tells which of (a), (b) or (c) it was.
  - The door's `WAITING`/`Warte auf die repo-Installation` lines go into `waitPatterns` so they are never progress, and an `installDoor` block goes into the process-tree policy.
  - Files: `🌲️process-tree/🟦️.ts`, `🌲️process-tree/🧬️schema/🔣️.json` (not included by Rust), `🌲️process-tree/🧪️tests/🐍️.py`, and the call site in `🚦️ready/🟦️.ts` where the stall stop is decided (around lines 1190 to 1207). If a new `ReadyCodeV1` refusal text is wanted in `🚦️ready/🧬️schema/🔣️.json`, that file is **frozen**: Rust `include_str!`s it in `🚢️fleet-status/📥️readers/🩺️workers/🦀️.rs:25` and `🚢️fleet-status/🩺️why-not-ready/🦀️.rs:16`. Reuse `stage-holder-silent` / `holder-silent` until the freeze ends.
- *Door side (Rust, frozen now; land after the freeze).*
  - The holder record in `reinstall.lock` adds `startedMs` (so a reused pid is told apart), `command` and `phase` (`quiet`, `retry-pause`, `install`, `recapture`).
  - `watch_progress` runs for the holder's whole hold, not only while the child runs. That removes the `Quiet` blind spot of §3.4.
  - `WAITING` becomes the named holder line: `Process <pid> (<command>) holds the repo install since <iso> (<phase>, last progress <s> s ago); waiting for it (<s> s of at most <limit> s)` in EN and DE, matched by `holderNamedPatterns`.
  - All door texts move from `const`s in Rust into `🔁️reinstall.json` (schema-first).
  - Files: `⌨️command/🛂️admission/🔁️reinstall/🦀️.rs`, `…/🔁️reinstall/✈️flight/🦀️.rs` (**Rust, frozen**) and `⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json` (**`include_str!` at `🔁️reinstall/🦀️.rs:12`, frozen**).

**C. No heal child outlives its role.** A is the real fix: the heal is a stage and is adopted, not orphaned. Until A lands, the role's stop path must await the tree termination of the heal install before it exits. Today `terminateOwnedProcessTreeGracefullyV1` is fired with `void`, and a hard kill leaves a detached group behind. The outcome of the claim must also be written by the next role when it finds a claim of its own origin with a stale beat (outcome `abandoned`).

Not proposed: raising `stallStopMilliseconds`, adding the WAITING text as "progress", or lowering `maximumWaitSeconds`. Those are ad hoc patches, and each one hides a real stuck holder too.

## 5. Language-agnostic test and independent oracle

**Vectors.** A new folder `🚦️ready/🌲️process-tree/🧪️tests/🚪️install-door/🔣️.json` with cases of:

- `lines` (rounds of stage log tail);
- `lock` (holder JSON or null);
- `progress` (record or null);
- `table` (`ps -A -o pid=,ppid=,lstart=,time=` text);
- `nowMs`;
- `expect`: `progressing` / `silent` / `gone` / `bound` and `stop: true|false`.

They cover a live CPU-gaining holder (no stop at 600, 1200, 1800 s), a capacity-queued holder (no stop), a holder with no CPU for `stallSeconds` (stop, `silent`, names the pid), a dead pid with the lock still held by a survivor (`gone`), a reused pid (`gone`), `maximumWaitSeconds` spent (`bound`), and a door line that only counts seconds (never progress).

Second file, `🚦️ready/🧪️tests/🚪️heal-door/🔣️.json`: loop scenarios. A heal claim while idle must give a heal run *of the stage* and no second `repo run repo-mcp:install`. A role restart during a heal run must give adoption, beats continued, and exactly one outcome. The heal success must record stage `repo-mcp` done for the new generation. A replay of the g1-m16 21:03 sequence (stall end, 30 s back-off, heal claim) must end with zero stage stops.

**Runners.** The TypeScript runner (`🟦️.ts`) runs the vectors, and the existing `🐍️.py` model files run them too.

**Independent oracle (third-party).**
- Python `psutil` computes liveness, `create_time` (pid reuse) and subtree CPU from the live system.
- `filelock`/`portalocker` hold a real advisory lock on a temp `reinstall.lock`.

**End-to-end check** in a temp installation root (`SEMIO_REPO_SELF_REINSTALL` root override):
1. Start a holder that takes the lock with `portalocker`, writes the holder and progress records, and spawns a CPU-burning child.
2. Run the supervisor custody against a real waiter.
3. Assert that psutil's verdict (alive, subtree CPU grew ≥ `progressCpuMilliseconds` within `stallSeconds`) equals the custody verdict for each phase: burning, then a SIGSTOP'd child, then the holder killed while a forked survivor keeps the fd.

**Door side, after the freeze.** The same vectors are run by a Rust test in `🔁️reinstall/✈️flight/🧪️tests/` against `judge_holder`/`refusal` and the new named line, so TypeScript, Python and Rust agree on one JSON.

## Open points

- The holder of the stalls not matched to a live heal claim (g1-m16 20:50, 21:41, 00:27, 00:52, 10:11; and all of g1-m07, g1-m03, g1-m10, g1-m12) cannot be named from the store. The door keeps holder identity only on the worker. Fix B makes every future stop name it.
- That the orphan of claim 8c68225e #0001 was the install that activated at about 22:01 is an inference from timing (no outcome, beat stopped, a hand-off 58 min after the claim), not a logged fact.
