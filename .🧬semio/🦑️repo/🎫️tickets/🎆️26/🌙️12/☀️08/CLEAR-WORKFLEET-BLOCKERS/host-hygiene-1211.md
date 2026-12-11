# 🧹 Host Hygiene 12/11 (host-hygiene-1211)

Lane HST, g1-server (this machine), taken about 12:55 to 13:10 on 2026-12-11. Read-only except for the five orphan kills listed under section 3. No git mutations, no sudo, no sub-agents.

## 0. Load snapshot

- `uptime` load about 28 on 10 cores at the start.
- Top CPU consumers at the time of sampling:
  - git status processes, see section 1 (peak 250% CPU per process, short-lived).
  - `/Applications/Antigravity.app/.../language_server` pid 18712: 106 to 118% CPU, 2.5 GB RSS, 11 h elapsed.
  - `WindowServer` pid 175: about 34% CPU.
  - Six concurrent `ugrep -rl` repo-wide searches from agent shells (pids 11008, 11276, 11666, 11693, 10875 and others), each 15 to 35% CPU.
  - Two nightly `cargo check` builds for `semio-framework-replica-git` and `semio-framework-replica-engine` (pids 11174, 11310), parent `repo cargo` processes 10811 and 11099 are alive, so they are not orphans.
  - Spotlight `mds_stores` (pid 257) about 5% and several `mdworker_shared` processes at 1 to 2% each.
  - `du -sh /Users/Shared/semio-store/v1` (pid 11465) from another lane, plus a `du` I started which I then killed.
  - `RustDesk` pid 1172 about 14% CPU, ppid 1, 10 h, a user app, not touched.

## 1. Git storm

Finding: the git processes come from the Claude Desktop Node utility helper, not from repo tooling.

- Parent chain for the dominant git processes: `git` pid 11774 (and 11786, 11798, 11799 in the same sample) has ppid 6828, which is `Claude Helper (Renderer)`/`Claude Helper.app ... --type=utility --utility-sub-type=node.mojom.NodeService`, whose parent is the main Claude Desktop process pid 2044.
- Their cwd is `/Users/ueli/Documents/semio` (the shared worktree). Their command line is `git -c core.quotepath=false -c safe.directory=* -c core.fsmonitor= -c index.threads=1 ... -c alias.remote-denied_by_claude_desktop.command= ... status --ignore-submodules=dirty --porcelain=v2 --branch -z`. The `alias.remote-denied_by_claude_desktop` override is the signature of Claude Desktop's git integration. It forces `core.fsmonitor=` (empty), so the fsmonitor daemon is bypassed and every call walks the whole shared worktree.
- Second source: the replica daemon `repo replica run --handover --worktree /Users/ueli/Documents/semio` (pid 80810, parent 63424, boot.mjs run, parent 21755 boot.sh) runs git with `core.excludesFile=` and `core.precomposeunicode=true`. It accounts for about 3 of every 20 seconds.

Rate, sampled 2026-12-11 12:55 to 13:00:

- Three samples 20 s apart: 2, 4 and 2 concurrent `git -c core.quotepath` processes (14 of 17 distinct PIDs from 6828 in a 20 s poll at 0.5 s steps, 3 from 80810).
- Distinct git PIDs seen in one 20 s window: 17 (lower bound, very short processes are missed by sampling), so the spawn rate is at least about 50 per minute.
- Each `status` costs 100 to 250% CPU for one to two seconds on this host, so the storm is roughly one to two full cores of sustained git work plus IO on the shared tree.

Likely cause (hypothesis, not verified): Claude Desktop is watching `/Users/ueli/Documents/semio` for several open sessions. Each replica write (about every second per the replication design) triggers a refresh, which runs `git status`, which adds more load and more replica churn. Only the parent PID is confirmed; the trigger loop is inferred from the timing.

Recommendations:

1. Close the Claude Desktop project or sidebar git panel that points at `/Users/ueli/Documents/semio`, or turn off its git status refresh for that path. Close duplicate Desktop sessions on the same repo. Re-run the 20 s poll to confirm the rate drops.
2. Do not fix this with git config changes inside the shared worktree. The `-c core.fsmonitor=` override from Desktop means fsmonitor settings are ignored for Desktop calls anyway, so only the Desktop side fixes it.
3. Reduce repo-wide `ugrep` fan-out: six concurrent agent searches over the full tree is the second largest CPU and IO source. Agents should scope greps to the member folder they touch.

## 2. Pid 3930 (bun, 10 h 22 m, about 2.4 GB at first sample)

It is not an unadmitted run. Full command:

`bun ./script.ts relay --peers g2=/Volumes/semio-peers/g2,g3=/Volumes/semio-peers/g3,g4=/Volumes/semio-peers/g4,g5=/Volumes/semio-peers/g5`

- cwd: `.../framework/products/repo/modules/shared-worktree/replica`.
- Parent: pid 1 (detached), started about 02:30 today.
- It is the replica peer relay for the 4 peer mounts `/Volumes/semio-peers/g2` to `g5`. It is a long-running daemon, so it was not killed.
- RSS: 2.48 GB at the first sample and 0.98 GB about 3 minutes later. CPU average 25%, currently about 13 to 16%. The RSS swing suggests transient buffers, not a fixed leak, but this is worth watching.
- Recommendation: replica owner to confirm that the relay is expected and why it is not in the admitted-run list. `repo fleet status` showing `unadmitted-run` for it looks like a registration gap, not a runaway process.

## 3. Orphans and zombies

Zombies (state Z): none.

Killed (SIGTERM, verified gone after 3 s). All were `bun` processes with ppid 1, 0% CPU, sleeping for 3.3 to 3.6 h, 14 to 16 MB RSS, no sockets, and their `/tmp/ro-*/service-env.json` fixture directories were already deleted:

| pid | ppid | elapsed | command |
|---|---|---|---|
| 52341 | 1 | 03:38 | `bun .../resident/tests/request-owner/env-probe.mjs /tmp/ro-eElvBG/service-env.json` |
| 72483 | 1 | 03:37 | same, `/tmp/ro-tyWHt4` |
| 86945 | 1 | 03:36 | same, `/tmp/ro-B9AEQR` |
| 95572 | 1 | 03:21 | same, `/tmp/ro-YTIwZA` |
| 96651 | 1 | 03:28 | same, `/tmp/ro-1KRMSI` |

Those are test probes whose harness exited without cleanup.

Left alone (ppid 1 but live or daemon-like):

- pid 43178, `bun .../process/build/host-capacity/warden/main.ts --handover 82283`, 2 h 22 m, idle (about 0.5% CPU). Fleet warden from the handover, not a dead build. Owner to confirm.
- pid 47417, `bun .../fleet/mesh/mesh.mjs serve`, daemon.
- pid 33224, `git fsmonitor--daemon run --detach`, 2 h 43 m. Git's own fsmonitor daemon for some repo. Idle, but left alone.
- pid 3930, see section 2.
- Cargo or rustc with ppid 1: none found. The live cargo checks have live parents.

## 4. Disk

- `df -h /`: 926 GiB volume, 161 GiB available (8% reported capacity, APFS container shared).
- `/Users/ueli/Documents/semio/.cache` (du -x, KB converted to GiB):
  - `b/` about 102 GiB total, with `b/r` 50.3, `b/d` 21.1, `b/p` 15.2, `b/g` 11.3, `b/t` 3.7, `b/n` 0.7, `b/o` 0.5.
  - `f/` about 5.0 GiB.
  - `command/` 6 MB, `boot-recovery/` 8 KB, `cargo-manifest-gate/` 12 KB.
- `/Users/Shared/semio-store`: not measured. My `du` on it stalled in the background and I killed it. Another lane is running `du -sh /Users/Shared/semio-store/v1` (pid 11465), so the owner can read that result.
- Ticket `🗑️generated` folders older than 3 days (by ticket day in the path; sizes via `du -sk`):
  - 🎆26/🌙10/☀️02 TEACHING-ARCHITECTURE-DEPLOY-READY `🔗️generated`: 32 KB.
  - 🎆26/🌙11/☀️09 SHARED-WORKTREE-FLEET-OVER-NFS `🗑️generated`: 452 KB.
  - 🎆26/🌙11/☀️13 FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION: `purge-generated` folders, 8 KB and 40 KB, these are test fixtures, not output.
  - 🎆26/🌙09/☀️01 SOURCING-END-TO-END: 0 KB.
  - 🎆26/🌙09/☀️02 PUZZLE-3D-END-TO-END `🗑generated` (no variation selector in name): 16 KB.
  - Source trees named `*generated` that are not output and must not be cleared: `GENERATED-RECORD-CODECS...` `🤖️generated` (8 KB), `GET-CODEBASE-RUNNING-END-TO-END-AGAIN/.../src/generated` (2 x 260 KB).
  - Current ticket `CLEAR-WORKFLEET-BLOCKERS/🗑️generated`: about 0.91 GiB, 5,802 files, written by other lanes. Not touched.

Conclusion: the old generated folders are negligible. The disk pressure is `.cache/b` (about 102 GiB, mostly `r/` and `d/`) and the active ticket's `🗑️generated` (about 0.9 GiB).

## 5. Recommendations (summary)

1. Git storm: the Claude Desktop git refresh on `/Users/ueli/Documents/semio` is the largest avoidable load. Close that project in Desktop or turn off its git status refresh, and close duplicate sessions.
2. Antigravity `language_server` (2.5 GB, 110% CPU) plus Spotlight indexing of the repo: quit Antigravity when idle, and add `/Users/ueli/Documents/semio` to Spotlight's privacy list (user action in System Settings).
3. Agent `ugrep` fan-out: scope searches to member folders; cap concurrent repo-wide searches.
4. Replica relay pid 3930: replica owner to confirm the registration gap and watch its RSS.
5. `.cache/b` at 102 GiB: use the build tool's cache GC plan (`repo fleet run cache-gc plan`) rather than manual deletion.
6. Ticket `🗑️generated` for CLEAR-WORKFLEET-BLOCKERS (0.9 GiB, 5,802 files): lanes should clear their own outputs when done.

## 6. Files

- This report: `host-hygiene-1211.md` in the ticket root.
- Scratch outputs I created: `🗑️generated/git-sample.txt` and `🗑️generated/git-pids-20s.txt`, deleted at the end of this lane.
