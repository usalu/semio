# Unknown Workers Diagnosis (unk-1211)

Read-only triage by lane UNK, 2026-12-11, snapshot taken 13:01 local. Sources: `/Users/Shared/semio-store/v1/origins/<origin>/` (ready.json, phase.json, head.json, replica-errors.json, newer-code.json, refused.json, ready-log-*, service-failure-*, mesh.json, fleet-auth.json) and `SEMIO_LANGUAGE=en repo fleet status --origin=<origin>`. No file was edited, deleted or moved. No ticket was opened or closed.

Correction to census-1211.md: m15 and m18 are not "stale beat, no current fault". Both have current faults (stuck loop, replica more than 5 million events behind, silent readiness supervisor). m05 is not stale at all: it is alive and retrying.

## g1-m05 (windows, host DESKTOP-6NSLEUO, pid 5384): LIVE, looping on host lock

- Liveness: alive. ready.json beat 7 to 12 s old at 13:01:54. head.json segment 71 at 13:01:44. phase.json `publish:observe` at 13:01:55. It is making progress.
- Stage and loop: native (1/5), attempt 39, state `running`, reason `previous-failed` ("Stage native failed before; retrying after the back-off"). Fleet line: last 12 h in this stage shows 2 failed and 3 stopped as stalled.
- Error text, last hard failure (ready-log-native-failed.txt, 11:39): `error: could not remove 'rustup-bin' file: 'C:\Users\Ueli\.cargo\bin\rustup.exe': Access is denied. (os error 5)`, then `rustup-init.exe failed with exit code 1`, thrown at `🔩️native/🥾️bootstrap/🔵️.ps1:436`. Every attempt reaches this same rustup.exe lock, so the native stage never completes.
- Stall error (ready-log-native-stalled.txt, 11:29): stage process 24048 left no exit file; supervisor 5384 stopped its tree for reason `stall`. Shared bun.exe runtime locks were held at the time.
- Current 13:01: `[repository:command] still running after 3230 s`, with exclusive waits on `dependencies:store-ownership:readText` and `:frontier`. Capacity is not the block: 3443 MB admitted, 28 GB available.
- Replica: replica-errors.json at 13:01 shows `blocked:publish-lag` x16 and `blocked-long:publish-lag` x37 ("the manifest can no longer be trusted"), plus `stale-base-write` on five RASTER and DRAW ticket files (base from g1-server).
- Mesh: `mesh.sshd-missing` on windows (no sshd in System32 or Program Files\OpenSSH), so this host cannot accept mesh connections. g1-server is unreachable ("Connection timed out during banner exchange"), and so is g1-m01.
- Waiting on: nothing external. The retry loop is blocked by the rustup.exe file lock, probably a running rustup, cargo or rust-analyzer process, or antivirus, holding `C:\Users\Ueli\.cargo\bin\rustup.exe`.
- Most likely code-side cause: the Windows bootstrap re-runs rustup-init over an existing install and does not release or skip the existing `rustup.exe` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1:436`). The stall and publish-lag texts come from `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts`.
- Host-side check, not run: list processes holding rustup.exe, then retry the native stage once the lock is free.

## g1-m09 (no readiness record): ENROLLED, NEVER STARTED

- Files present in `/Users/Shared/semio-store/v1/origins/g1-m09/`: only `fleet-auth.json` (mode 644, mtime Nov 14 02:13).
- fleet-auth.json is a valid registration: `originId` g1-m09, `group` g1, `sequence` 1, `createdAtMs` 1794618785499 (about 2026-11-13), a full key set (`cache-read`, `cache-write`, `submit`, `worker`), and a `signature`. So enrollment succeeded.
- Missing: ready.json, head.json, addresses.json, attest.json, sidecars, segments, any log (ready-log-*), mesh.json, phase.json. Nothing has ever been written by the worker itself. The worker has never reached its first beat, so this is "never started", not "failed to enroll".
- Fleet reports `no record, stage -, nothing published yet`. The fleet warns about registered-but-silent origins in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts` (around line 677, silent-origin filter; around line 709, fleet-auth.json enumeration). That is why it shows up at all.
- Most likely cause: the launcher on the m09 machine was never started or was blocked before its first write. Checks, none run here: whether the launcher or `semio-fleet-replica` ever ran on that host (for example `~/Library/Logs/semio-fleet-replica.log` on a macOS host), and whether it hit a macOS Files and Folders consent prompt. The 07:18 entry in coordination.md shows boot blocking on that consent on another macOS host, so this is a plausible candidate.
- Next step: start the boot once from a permitted terminal on the m09 machine and check that a ready.json appears within 2 minutes.

## g1-m15 (macOS, host uelis-mini-6, pid 44101): STALLED, replica far behind

- Last ready beat: 00:55 on Dec 11 (ready.json, record 12.1 h old in fleet). Stage repo-mcp (2/5), attempt 4, state `ready` with `refreshing` (serves, but stage inputs changed).
- Last published head: head.json segment 15, Dec 10 07:42 (about 29 h ago). It has not published since.
- Loop: phase.json shows `loop:switch` open since 10:54:41 (latest phase write). The loop has not moved for about 2 h.
- Code upgrade stuck: newer-code.json `recovering`, attempt 1, step `fetch`, reason `snapshot-upgrade: b595b4277fb0 -> b7591a9a9977`, at 09:28:02, snapshot null. No later update, so the fetch never completed.
- Replica: fleet warns `replica g1-m15 is 5656487 events behind (bound 2000)`, busiest source 42 percent. replica-errors.json at 10:54: `blocked:publish-lag` x2305, plus `blocked:event-source-dead` ("the file event source delivered no event for 2 canary probes: edits are found by the recency-first scans only"). sidecar-code.json at 00:55 has all roles `current: false`.
- Disk is not the cause: about 29 GB free on the repo volume (29341 MB of 233752 MB free in the workspace log). The stage needs no more than that.
- Service failure, Dec 10 19:06 (service-failure-b2849610.txt): `HostCapacityRefused: graph-plan needs at least 2048 MB, but the enclosing command build holds 413 MB of this machine and itself waits for this command ... it would wait for itself for ever`. This is a self-wait in the capacity gate, not a resource shortage. Old, but it names the same stage.
- Stale refusals: refused.json (05:53) lists `self-check exited with 1: Export named 'codeSharingQuietV1' not found in module ... 🤝️shared-worktree/🛡️resilience/🟦️.ts` from Dec 10 16:22. The export exists in the source now (`🛡️resilience/🟦️.ts:780`). These refusals are from an older torn snapshot and are no longer a live fault, but the worker still runs mixed code (sidecar-code current false).
- Most likely code-side cause: the snapshot upgrade fetch (newer-code step `fetch`) never completed, so the loop sat in `loop:switch` while replica catch-up fell behind. Emitters: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts` (share condition near line 3967, which uses `codeSharingQuietV1`), and `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts:824` for the HostCapacityRefused self-wait.
- Next step: restart this origin's replica daemon once the snapshot upgrade is fetched, then let it catch up. The 5.6 M event backlog should drop below the bound of 2000 before its next publish.

## g1-m18 (macOS, host Mac.fritz.box, pid 45989): SUPERVISOR SILENT SINCE 02:42, LOOP PAUSED ON PUBLISH-LAG

- Last ready beat: 02:42:36 (ready.json, state `ready`, stage workspace 5/5, `refreshing: true`, fleet record 10.3 h old). Last beat text: "Reading the project graph slice (41 s, expected 3600 s): reading the owners (round 1)". ready-log-workspace.txt has not grown since 02:42.
- Earlier wedge: ready-wedge.json at 01:51:37, supervisor silent for 2868 s (95 missed beats) while the store answered. g1-server then issued a directed restart at 02:42:43 (supervisor-outcome `restarted`, reason "MESH: tree caught up (10 queued) but the daemon started before fleet-mesh reached it", drainMs 30000). After that restart the readiness supervisor has written nothing.
- Loop: phase.json `loop:pause` open since 10:53:02 (turns 44772, queued 10). replica-errors.json at 10:53: `blocked:publish-lag` count 39010. The loop is paused on publish-lag.
- Code upgrade: newer-code.json `recovering`, step `restart`, snapshot-upgrade c565b09e61d2 -> b7591a9a9977, at 10:32:31. No later update, so the restart step never finished.
- Head: last published head.json at Dec 10 18:19 (segment 4, 3632 events). The replica is 5,447,596 events behind (fleet warning). converge.json at 12:55 says `converged` with no items, so the convergence check is not the blocker.
- Disk: about 9.7 GB free (ready-log-workspace.txt, /Users/ueli/Documents/semio: 9768 of 233752 MB). Not the cause.
- Most likely cause: a store-write wedge in the readiness supervisor again (as at 01:51, with the same pattern), plus a paused loop on publish-lag. The workspace "reading the owners" call is either still running silently or dead, and nothing can tell which without checking pid 62983 (last pid in phase.json) and the process tree.
- Emitters: the readiness supervisor sidecar under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts`; publish-lag classification as wait in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔏️trust/🟦️.ts:45`.
- Next step: check whether pid 62983 is alive and what it is waiting on. If the supervisor is wedged again, a directed restart from g1-server is the same fix as at 02:42.

## Summary

| Worker | Current state | Blocker | Code-side pointer |
|---|---|---|---|
| g1-m05 | live, retrying native | rustup.exe file lock on Windows | `🔩️native/🥾️bootstrap/🔵️.ps1:436` |
| g1-m09 | enrolled (fleet-auth.json), never started | launcher never ran or was blocked before first write (hypothesis: macOS consent) | `🤝️shared-worktree/🩺️attest/🟦️.ts:677,709` |
| g1-m15 | stalled since 10:54, replica 5.6 M events behind | snapshot fetch never completed, loop:switch stuck | `🤝️shared-worktree/🔁️replica/🟦️.ts`, `🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts:824` |
| g1-m18 | supervisor silent since 02:42, loop paused | store-write wedge, publish-lag 39010 | `🚦️ready/🟦️.ts`, `🔏️trust/🟦️.ts:45` |

None of the four is blocked by disk, memory or replica catch-up alone. m05 is the only one with a live retry loop. m15 and m18 need a daemon restart after their snapshot or store wedge is cleared. m09 needs a first boot on its host.
