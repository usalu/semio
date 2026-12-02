# A29 audit: fleet state at 15:00 (12/01), read-only

Snapshot 15:00 to 15:01 CET. Sources: `repo fleet status --json` (summary, memory, runs, workers, findings, offload), `S/origins/<o>/ready.json`, `converge.json`, `attest.json`, newest `ready-log-*.txt` (last 60 min), `S/origins/g1-m04/converge.json`, `.cache/f/graph-server/read-record.json` and `read.log`, `ps`, `uptime`, `vm.swapusage`, `df`, `W/coordination.md` (lines 14:00 onward), `W/audit-A28-fleet-0710.md` (baseline).

## Verdict

- **Not Ready. 5 of 16 worker origins are Ready (g1-m01, m03, m04, m10, m11).** A28 (07:10) had 6 (m01, m04, m06, m10, m11, m13). Net -1: m03 became Ready, m06 and m13 dropped back to running in the workspace stage. Twelve-plus landings since 07:10 have not moved the count up.
- **The two dependency blockers are gone, but Ready did not follow.** H433 landed 13:19 and H409 landed 14:18 (coordination 14:22). m02 has left the dependencies stage (now in `workspace`, reason `inputs-changed`). m12 is the remaining dependencies case, but it is offline (no record for 7.4 h), so it cannot leave the loop.
- **The new binding constraint is memory and swap on the coordinator and workers.** Coordinator swap is 18.7 GB of 20.5 GB used (1.4 GB free). The fleet reports `spareMegabytes -7867` and 9 capacity waiters. 85 `[capacity] waiting` lines in the last 60 min. Workspace stages on m02, m06, m07, m08, m10, m13, m14, m15, m16 are waiting for memory or inside a long graph slice. No lane owns this.
- **Load is down a lot.** Coordinator load 34.7 / 36.1 / 34.9 (1/5/15 min) on 10 cores, against 72 / 59 / 55 at 07:10. The scheduled graph-server read has been stopped and restarted under H433's bounded code.
- **m04 (Linux) has not passed native retirement on the machine.** H429 landed 07:54 and "unblocks g1-m04", but m04 still runs digest `51e42b` (the minority digest, not `f445ef`). Its `converge.json` is `blocked` with `code-adopting` (auto) and `view-differs`. It is Ready, but it is refreshing its workspace stage. So the code is landed, the machine has not adopted it.
- **Regressions from landed stages: one unclear hit.** One "Complete qualified current dependency links required" line appears in the 60-min window (reference bNfN, from `g1-m02` or `g1-m12`). I could not place its timestamp against H409's 14:18 landing, so it is marked "check", not "regression". No "Current Graph record format" refusals (H408), no `Native terminal manifest bound exceeded` (m04) in the last hour.

## OPEN-NO-LANE (ranked by dev-speed impact)

1. **Memory and swap starvation (coordinator and workers).** Coordinator swap 18.7 / 20.5 GB, `spareMegabytes -7867`, 9 capacity waiters, 2 grants. Lands wait 5000-7500 s for `test-file` capacity (H380 15:48 "please free memory", H431 INFRA rounds on H406r, H409d, H434b). Workers m02 (3.0 GB available, swap 9.5 GB, level danger), m14 (2.9 GB, swap 13.2 GB, level danger), m15 (danger), m06 and m08 show the same pattern. Mapped to: queued stage H380/H384/H393/H394 chain (W/coordination.md 15:02 to 15:48). Owner: none. Coordinator asked for it at 15:48.
2. **Workspace stage on 9 workers does not finish.** Stages run 4000 to 17746 s (m07 "still working after 17746 s; last phase source.served", attempts 24; m06 "command still running after 4021 s"; m08, m13, m15 slices waiting for host capacity). This is the stage Ready depends on. No lane owns workspace throughput under memory pressure.
3. **Unrecorded stage kills (SIGKILL without exit record).** m04 13:45 (`workspace-failed`, stage pid 26442 gone, "no exit file and no signal recorded"), m10 13:30 (`workspace-failed`, containment), m14 13:59 (`workspace-failed`, Wächter aborted stage pid 9231 under critical memory). Likely memory pressure (same as A28 #7). Mapped to H80/H76 (restart policy) only partially. No lane.
4. **g1-m12 offline 7.4 h.** Last record `backoff`, stage `dependencies`, 70 attempts, exit 1. Finding `worker-offline-down`. Replica 23542 events behind (bound 2000). Machine off, asleep, logged out or restarted; needs a human check. No lane. Keeps the fleet at 14 of 16 present.
5. **g1-m05 (Windows) tools stage loop.** `tools-failed` 13:48, `tools-containment` 13:49, "Another process kept editing ... watch-policy roots while this command read it". Stage restarted at 15:00 with `previous-failed`, attempts 7, disk 15.3 GiB free of 784 GiB (below 24 GiB, finding `worker-disk-low`). One of 16 workers is not usable. Same as A27 #4 and A28 #4, still no lane.
6. **g1-m09 absent.** Origin folder holds only `fleet-auth.json`, no ready, attest or refusal records. Open since A27 #2. No lane.
7. **Remote cache unreachable.** `Warning: the remote cache http://192.168.178.70:6094 is unreachable or refuses access; this run uses the local cache only` on m02 and m15 (ready-log-tools, ready-log-workspace). Remote-cache herd is in H410's scope, but H410 landed (06:34). Status "check": adoption and reachability not confirmed. Mapped: landed H410, not confirmed. Fleet source `fleet` reader failed (`did not answer within 5 s`).
8. **Host disk budget over by 182 GiB** (finding `disk-over-budget`, warn). Cas used 26.8 GB, cap 256 GiB, effective cap 60 GiB, high watermark 54 GiB, `overBytes` 182 GiB on the machine. Host free 130 GB, so no full-image risk now. No lane owns budget enforcement.
9. **Duplicate host names.** `repo fleet hostname apply` needed on m03, m06, m13, m14, m15 (finding `worker-host-name-duplicate`, warn). Cosmetic for Ready, but it confuses host-level attribution. No lane seen.

## Blocker census, last 60 min (14:00 to 15:00)

Test-pollution strings excluded as specified.

| Class | Origins | Count (60 min) | Mapped to | Verdict |
|---|---|---|---|---|
| `[capacity] waiting` / capacity-grant timeout | m02, m06, m07, m08, m10, m13, m14, m15, m16 (ready logs); coordinator land gates | 85 | Queued stages H380, H384, H393, H394, H406r, H409d, H434b (W/coordination.md 14:40 to 15:48) | OPEN-NO-LANE (memory and swap, item 1) |
| `workspace-failed` / `workspace-containment` / `workspace-stalled` | m04 13:45, m10 13:30, m11 13:34, m14 13:59 | 8 | SIGKILL and memory kill, no exit record | OPEN-NO-LANE (item 3) |
| `tools-failed` / `tools-containment` | m05 13:48, 13:49 | 2 | Windows watch-policy race | OPEN-NO-LANE (item 5) |
| `dependencies-failed`, exit 1 | m02 13:18, m12 (stale) | 2 | H409 (landed 14:18) for m02; m02 has since left the stage | Landed (H409); m02 cleared. m12 OPEN-NO-LANE (item 4) |
| `Complete qualified current dependency links required` | one hit (ref bNfN) | 1 | Landed H409 14:18 | check (timestamp not placed) |
| `still running after N s` (long stages) | m06 4021 s, m07 17746 s, m15 480 s | 3 | Workspace stage (item 2) | OPEN-NO-LANE (item 2) |
| `remote cache ... unreachable` | m02, m15 | 2 | H410 (landed) | check |
| `plan-grant-unfundable`, `memory-low`, `inputs-changed` | m14 (memory-low, attempts 46 at 15:00), m02 (inputs-changed) | not counted (state read at 15:00, not a 60-min count) | H416 landed 08:07 for grant; memory-low is item 1 | Landed for grant; memory-low OPEN-NO-LANE |
| `Current Graph record format` (H408), `Native terminal manifest bound exceeded` (m04) | none in window | 0 | H408 and H429 landed | No regression found |

## Ready delta vs A28 (6 of 16 at 07:10)

- Gained: m03 (ready, digest `f445ef`).
- Lost: m06 (now `running`, workspace, `adopted`, attempts 3), m13 (now `running`, workspace, `adopted`, attempts 3).
- Unchanged Ready: m01, m04 (on `51e42b`, refreshing), m10 (refreshing), m11 (refreshing).
- Blocked from Ready: m02 (workspace, inputs-changed), m05 (tools loop), m07, m08, m14 (memory-low), m15, m16 (workspace), m12 (offline), m09 (absent).
- Ready flag is set for m04, m10, m11 while the stage refreshes in the background; these count as Ready but are not steady.

## Per-origin table (15:00)

Columns: state, ready flag, code digest (ready.json, first 6), stage and attempts, heartbeat age (ready.json updatedMs), refusal or reason, converge/attest status. Source: `S/origins/<o>/ready.json`, `converge.json`, `attest.json`.

| Origin | Platform | State | Ready | Digest | Stage (attempts) | Hb age | Refusal / reason | Converge | Notes |
|---|---|---|---|---|---|---|---|---|---|
| g1-server | macos (coordinator) | attest sync | n/a | `e378d6` (attest code) | n/a | attest 15:00 | n/a | waiting, code-adopting (older replica code) | load 34.7, swap 18.7/20.5 GB |
| g1-m01 | macos | ready | yes | f445ef | none | 5 s | none | n/a | |
| g1-m02 | macos | running | no | f445ef | workspace (0) | 2 s | inputs-changed; capacity waits | waiting, code-adopting | left deps stage; swap 9.5 GB, level danger |
| g1-m03 | macos | ready | yes | f445ef | none | 97 s | none | n/a | newly Ready; host name duplicate |
| g1-m04 | linux | ready (refreshing) | yes | 51e42b | workspace (12) | 0 s | refreshing | blocked: code-adopting, view-differs | H429 landed, machine not adopted |
| g1-m05 | windows | running | no | 275e12 | tools (7) | 3 s | previous-failed | n/a | `still working` 10 s after restart; disk 15.3 GiB free |
| g1-m06 | macos | running | no | f445ef | workspace (3) | 4 s | adopted; command 4021 s | n/a | dropped from Ready |
| g1-m07 | macos | running | no | f445ef | workspace (24) | -2 s (clock) | adopted; still working 17746 s, source.served | n/a | longest stage stall |
| g1-m08 | macos | running | no | f445ef | workspace (11) | 0 s | adopted; verifying build tools 3328 entries | n/a | |
| g1-m09 | ? | absent | no | n/a | n/a | n/a | only fleet-auth.json | n/a | absent since A27 |
| g1-m10 | macos | ready (refreshing) | yes | f445ef | workspace (4) | 3 s | refreshing; waiting for host capacity | n/a | diverged tree |
| g1-m11 | macos | ready (refreshing) | yes | f445ef | workspace (5) | 0 s | refreshing; waiting for slice worker | n/a | |
| g1-m12 | macos | backoff (offline) | no | f445ef | dependencies (70) | 26792 s (7.4 h) | stage-failed, exit 1 | converged 06:37 (stale) | machine down or asleep |
| g1-m13 | macos | running | no | f445ef | workspace (3) | 2 s | adopted; run-many waiting for memory | n/a | dropped from Ready; swap 13.9 GB |
| g1-m14 | macos | waiting | no | f445ef | workspace (46) | 31 s | memory-low (2801 MB free, 1310 MB needed) | n/a | swap 13.2 GB, level danger |
| g1-m15 | macos | running | no | f445ef | workspace (5) | 2 s | adopted; still running 480 s | n/a | level danger; remote cache unreachable |
| g1-m16 | macos | running | no | f445ef | workspace (25) | -1 s (clock) | adopted; graph slice 272 s | n/a | |

Heartbeat ages use `updatedMs` against wall clock at 15:00; small negatives are clock skew between machines.

## Coordinator (g1-server)

- Load: 34.66 / 36.11 / 34.85 (1/5/15 min), 10 cores. A28 had 72.2 / 58.7 / 54.7.
- Swap: `vm.swapusage` used 19100 MB of 20480 MB (1380 MB free). Fleet reports `swapUsedMegabytes 18672`.
- Memory: 6072 MB available of 32768 MB, floor 4096, spare -7867, pressure `warn`, 2 grants admitted 6656 MB, observed 4283 MB, under-reserved 1211 MB.
- Disk: `/` 129 GiB free of 926 GiB. Cas `usedBytes` 26.8 GB, `effectiveCapBytes` 60 GiB, `lastCollection` 183 s ago, holder `unreferenced` 24.7 GB. Host free 139.7 GB against floor 16.1 GB.
- Images: `bazel.slots 0`, `fullImages []`. No full cache image.
- Graph-server read: `.cache/f/graph-server/read-record.json` status null, runner 65692, read 65698, `beatMs` 15:00:52. `read.log` last line 15:00:53, "owners 3865 of 5153 done" (75.0 %). Progress in the last lines moves in steps of 1 to 30 owners. `fleet status` ETA 2340 s at 15:00. The read is live, bounded by H433 (landed 13:19), not stalled. Old-code read (pid 92856) was stopped 11:13 and killed 13:24.
- Cache server RSS: child of the `repo cache` supervisor (pid 39496, RSS 9 MB, etime 6 h 42 min) is pid 80953, RSS 2395216 KB (2.4 GB), etime 1 h 52 min. A second `repo cache gc --idle` (pid 21879, RSS 54 MB) and a stale process 51580 (RSS 38 MB, etime 29 min) are running.
- Stale cargo pid 24443 still listed as `running`, `who -`, `what cargo`, age 473317 s (about 5.5 days). Carried from A28 #2, no owner.

## Coordination state (W/coordination.md, 14:00 onward)

- H409 LANDED 14:22 (coordinator 14:18). H433 LANDED 13:19. H416 LANDED 08:07.
- H431 retired 14:33; H435 took over 14:40, running H381b, H387b, H434b, H436 partner.
- H418 chain (H418 to H420 to H422 to H430) queued after H409. H430 is the one that moves Linux retirement manifest streaming onto workers (H426 amended). Chain still held at 15:20.
- H380 land (H379/stage) red twice on suite-law `capacity`; retrying 15:48.
- H426 (archivist) is the successor for train restages; no lane for memory pressure.

## Open questions for the coordinator

1. Who owns memory and swap pressure on g1-server and the workers? Item 1 has no lane.
2. Does H430 (Linux manifest streaming) need m04 to re-adopt code? Its converge shows `code-adopting` blocked.
3. m12 and m09: power or login check on the machines, or retire them from the fleet count.
