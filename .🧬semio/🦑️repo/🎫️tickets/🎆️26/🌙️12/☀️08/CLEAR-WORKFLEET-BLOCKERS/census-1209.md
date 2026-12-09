# Fleet Failure Census 2026-12-09

Lane AU, read-only audit. No source edits, no builds, no sub-agents.

Snapshot: 2026-12-09T13:19:17Z (epoch 1796822357). Origins root: `/Users/Shared/semio-store/v1/origins/`.
The logs and JSON files are being rewritten live during the audit. Values below are the last read. Each citation is `file:line`. The JSON files are single-line, so their citations are `file:1` plus the field name.

Age = (snapshot minus `ready.json` `updatedMs`), in minutes, floored. "down" means age > 120 min.
Lag = for each worker, max over sources S of (head(S) minus the worker's cursor for S), in segments. head(S) is S's own cursor in `attest.json:1`.

## 1. Per-worker table

| Worker | State / stage / attempts | Age (min) | First error (file:line) | Replica lag / attest failures | Free memory MB (memory.json:1) | Free disk MB (root, failed log) |
|---|---|---|---|---|---|---|
| g1-m01 | ready (refreshing) / repo-mcp / 29 (`ready.json:1`) | 652, down | `ready-log-repo-mcp-failed.txt:3` "Cargo.lock ... cannot be refreshed: crate pin-project-lite is not in the shared registry and this build has no network grant" (02:20Z). Line 4 is a host-free refusal. | 1 (g1-m03, g1-m15, g1-m17). loop-blocked-in-file 57, last 2026-12-07T14:00Z (`attest.json:1`) | 6566 (snapshot 653 min old) | 9099 of 233702 (`:203`) |
| g1-m02 | running / repo-mcp / 64 | 0 | `ready-log-repo-mcp-failed.txt:87` `error[E0432]: unresolved import retirement::Hold` (12:13Z) | 0. error 2480 | 2926, warn, guard, hold=true | 33312 (`:203`) |
| g1-m03 | running / repo-mcp / 40 | 0 | `ready-log-repo-mcp-failed.txt:3` `error: could not compile semio-framework-repo-test-file-plan (lib)` (11:34Z). Live tail: "still working after 6111 s; last phase started: door.capacity" (`ready.json:1`) | 0. queueIncoming 3532; journal failures 503 (`attest.json:1`) | 3088, warn, guard, hold=true | 18711 (`:203`) |
| g1-m04 | running / repo-mcp / 13 | 1068, down | `ready-log-repo-mcp-failed.txt:157` `error[E0382]: borrow of partially moved value: self` (2026-12-08 19:20Z) | 1. loop-blocked-in-idle 318, last 2026-12-08T17:24Z (`attest.json:1`) | 9754 (snapshot 1068 min old) | no disk-facts line |
| g1-m05 (windows, native) | running / native / 36 | 0 | `ready-log-native-failed.txt:132` "Internal error: The lock file of dependency scope ... is out of date: Bun would refuse its frozen installation" (12:48Z) | 0. loop-blocked-in-follow 310 (`attest.json:1`) | 33742 of 65447 (observe mode, swap null) | no disk-facts line |
| g1-m06 | ready (refreshing) / repo-mcp / 33 | 0 | `ready-log-workspace-failed.txt:61` "Internal error: Original derivative source changed (reference b69b4646)" (09:36Z) | 8 (to g1-server). blocked 44601, error 67811, blocked-publish-lag 8715 (`attest.json:1`) | 3234, warn, guard, hold=true | 17851 (`:69`) |
| g1-m07 | running / repo-mcp / 36 | 0 | No error regex matched. `ready-log-repo-mcp-failed.txt:201` "ended with exit code 1". Line 152: "22610 diagnostic line(s) not shown", full log in an external cargo log (12:59Z) | 0. error 6511 | 7210 | 18713 (`:203`) |
| g1-m08 | running / repo-mcp / 26 | 0 | `ready-log-repo-mcp-failed.txt:87` `error[E0432]: unresolved import retirement::Hold` (12:10Z). Live tail: "waiting 748s ... nothing changed since the last line" (`ready.json:1`) | 0. error 1031 | 3086, warn, danger, hold=true | 15470 (`:203`) |
| g1-m09 | no ready.json | unknown | none. Only `fleet-auth.json` (Nov 14) exists | unknown (no attest.json) | unknown | unknown |
| g1-m10 | running / repo-mcp / 50 | 0 | `ready-log-repo-mcp-failed.txt:15` `error[E0432]: unresolved import semio_framework_native_image_attach` (13:18Z) | 0. error 2671 | 6653 | 25125 (`:203`) |
| g1-m11 | running / repo-mcp / 156 | 0 | `ready-log-repo-mcp-failed.txt:14` `error[E0432]: unresolved import semio_framework_native_image_attach` (13:18:40Z). Live tail: "still running after 580 s" (`ready.json:1`) | 0. error 3112 | 6927 | 38228 (`:203`) |
| g1-m12 | running / repo-mcp / 47 | 0 | `ready-log-repo-mcp-failed.txt:85` `error[E0432]: unresolved import retirement::Hold` (12:08Z). Live tail: "waiting 1107s ... need 2048 MB; -441 MB spare" | 0. error 3062 | 6674 | 26240 (`:203`) |
| g1-m13 | ready (refreshing) / workspace / 0 | 5436, down | `ready-log-dependencies-failed.txt:3` "Unexpected error: stat .../b/d/m/j: no such file or directory" (2026-12-05 18:11Z, stale) | 43 (to g1-m06). attest.json:1 is 5436 min old | 3109 (snapshot 5436 min old), warn, danger, hold=true | 46061 (2026-12-05 log, `:5`, stale) |
| g1-m14 | running / repo-mcp / 37 | 0 | `ready-log-repo-mcp-failed.txt:83` `error[E0432]: unresolved import retirement::Hold` (12:20Z) | 0. error 2052 | 6855 | 26300 (`:203`) |
| g1-m15 | running / repo-mcp / 44 | 0 | `ready-log-repo-mcp-failed.txt:87` `error[E0432]: unresolved import retirement::Hold` (12:16Z) | 0. error 2218 | 6750 | 21517 (`:203`) |
| g1-m16 | running / repo-mcp / 10 | 0 | `ready-log-repo-mcp-failed.txt:6` `error[E0616]: field stops of struct Link is private` (12:01Z) | 0. error 1257 | 6832 | 24634 (`:203`) |
| g1-m17 | backoff / repo-mcp / 204, exit 1, refresh-exhausted | 0 | `ready-log-repo-mcp-failed.txt:15` "Internal error: Native Cargo owner preparation failed status=1 ... Cargo workspace member has a missing or duplicate name" (13:16Z) | 8 (to g1-server). blocked 5717553, error 1278213, refused 1344 | 6642 | 27878 (`:41`) |
| g1-m18 | running / repo-mcp / 1 | 0 | `ready-log-repo-mcp-failed.txt:18` `error[E0432]: unresolved import semio_framework_native_image_attach` (13:08Z). Live tail: "waiting 188s ... short by 2369 MB" | 0. refused 24 | 6669 | 39389 (`:203`) |
| g1-m19 | running / repo-mcp / 14 | 1046, down | `ready-log-repo-mcp-failed.txt:160` `error[E0382]: borrow of partially moved value: self` (2026-12-08 19:22Z). Also `ready.json:1` fault "could not compile semio-framework-repo-cli (lib)" | 1 | 7852 (snapshot 1046 min old) | 96065 (`:203`) |
| g1-server | no ready.json. sidecars.json:1 gate healthy, all roles running | 0 (attest fresh) | no failed log | 1 (to g1-m17). apply-stalled 1 at 1796821211289 | 14318 of 32768 | unknown |

Notes on the table:
- Attempts are as of the snapshot. `ready.json:1` changes live, so attempt numbers can move between reads (g1-m11 went 155 to 156 during the audit).
- Memory "warn/guard/hold" comes from `memory.json:1` (`pressure`, `level`, `hold`). Only g1-m02, g1-m03, g1-m06, g1-m08 and g1-m13 are holding now. The others are calm.
- Disk comes only from "disk facts" lines in failed logs. Root volume is `/Users/ueli/Documents/semio`, given in MB. No origin records disk in `memory.json`.
- g1-m13 log: `dependencies-failed` is the newest failed log, but `ready.json:1` says stage workspace. Both are stale (Dec 5).

## 2. Root-cause clusters, ranked by workers blocked

Blocked means "not ready" in `ready.json` or no ready record. Workers with `ready:true` are g1-m01, g1-m06 and g1-m13. g1-m01 and g1-m13 are also down.

| Rank | Cause (first error, current log) | Workers | Count |
|---|---|---|---|
| 1 | `unresolved import retirement::Hold` (E0432), repo-mcp | g1-m02 (:87), g1-m08 (:87), g1-m12 (:85), g1-m14 (:83), g1-m15 (:87) | 5 |
| 2 | `unresolved import semio_framework_native_image_attach` (E0432), repo-mcp | g1-m10 (:15), g1-m11 (:14), g1-m18 (:18) | 3 |
| 3 | Unknown or no current error line | g1-m07 (exit 1, no error line), g1-m09 (no record), g1-m13 (stale Dec 5 log), g1-server (no record) | 4 |
| 4 | `borrow of partially moved value: self` (E0382) | g1-m04 (:157, stale), g1-m19 (:160, stale) | 2 |
| 5 | Source / lock divergence: g1-m05 "lock file of dependency scope is out of date" (native, windows). g1-m06 "Original derivative source changed" (workspace) | g1-m05, g1-m06 | 2 |
| 6 | Single-worker causes: g1-m01 offline Cargo.lock, pin-project-lite missing from shared registry (:3). g1-m03 test-file-plan compile error (:3). g1-m16 private field `stops` (:6). g1-m17 Cargo workspace member name missing or duplicate (:15) | g1-m01, g1-m03, g1-m16, g1-m17 | 4 |

Overlay, not a separate cluster: live capacity or memory waits. g1-m04 ("admitted run with 7 of 8 job(s): the host cannot carry more", `ready.json:1`), g1-m08 (waiting 748 s, nothing changed), g1-m12 (waiting 1107 s, need 2048 MB, short), and g1-m18 (waiting 188 s, short by 2369 MB) are all waiting on host capacity. Memory is in guard or danger hold on g1-m02, g1-m03, g1-m06, g1-m08 and g1-m13.

Totals check: 5 + 3 + 4 + 2 + 2 + 4 = 20 (19 workers + g1-server).

## 3. Down or stuck

Down (age > 120 min, from `ready.json:1` `updatedMs`):
- g1-m13: 5436 min. Last heartbeat Dec 5. Stale `attest.json:1` (wallMs 1796496156086).
- g1-m04: 1068 min.
- g1-m01: 652 min. It claims `ready:true`, but the heartbeat is stale.
- g1-m19: 1046 min. Fault at `ready.json:1` is "could not compile semio-framework-repo-cli".
- g1-m09: no `ready.json`, no `attest.json`, no `memory.json`. Only `fleet-auth.json` dated Nov 14. Treat as not running. Its age is unknown.

Stuck (no progress, from the live tails in `ready.json:1`):
- g1-m08: "waiting 748s ... nothing changed since the last line".
- g1-m12: waiting 1107 s on memory, behind 3 others.
- g1-m03: "still working after 6111 s; last phase started: door.capacity".
- g1-m14, g1-m15, g1-m16: all in door.capacity for 1010 s, 740 s and 260 s.
- g1-m17: attempts 204. Refresh has failed every time, and nextAttemptMs is 1796823399215 (about 17 min out).
- g1-m11: attempts 156 and climbing. Each retry fails with the same E0432.

"Same attempt" cannot be verified: each worker has one snapshot, so the attempt count is not compared over time. Those workers are unknown on that criterion.

## 4. Data gaps

- g1-m09 and g1-server have no `ready.json`, so their state and stage are unknown.
- g1-m09 has no `attest.json`, `memory.json`, failed logs or disk facts.
- g1-server has no failed logs and no disk-facts lines.
- g1-m05 (windows) has no disk-facts line. Its memory is in observe mode, so swap is null.
- g1-m04 and g1-m05 have no disk-facts line.
- g1-m13 disk is from Dec 5 and is stale.

## 5. Method

- Epoch from `date -u +%s` = 1796822357.
- Ready state from `ready.json:1`, with ages from `updatedMs`.
- Attest from `attest.json:1` `cursors` and `failures`. Lag is computed from those cursors.
- Memory from `memory.json:1` `host`. Snapshot ages from `atMs`.
- Sidecars from `sidecars.json:1` (present for 12 origins, absent for g1-m01, m03, m04, m06, m13, m17, m19, m09).
- collect-last: all origins done or refused, none failing now. g1-m06 and g1-m17 show refused (`collect-last.json:1`). g1-m09 absent. Not used as a blocker.
- First error: regex `^error|error\[E|panicked|Internal error|refused|could not compile|exceeds|SIGKILL|memory-low|host-free` on the newest `ready-log-*-failed.txt` (by mtime). g1-m07 had no match, so it was read by hand. g1-m13 uses its newest failed log, which is stale.
- Failed logs are being rewritten live. g1-m10 and g1-m11 changed between reads. Final line numbers are from the last read.
