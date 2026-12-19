# Expired readiness workers (m01 m02 m06 m21 m09 m17 m04)

Evidence: `repo fleet why-not-ready`, `/Users/Shared/semio-store/v1/origins/<origin>/{ready,sidecars,activity,retired,supervisor-*}.json`, `repo fleet mesh reach|call <origin> status|log`. Snapshot 2026-12-18 about 11:2x local.

## Root cause shared by m01, m06, m21 (expired record)

`ready.json` is written by the `ready` role, a child of `build-agent` (`🛰️sidecar/👷️agent`). The replica daemon's sidecar healer (`🧷️sidecars/🟦️.ts`, `sidecarStaleNoteV1`) ends a child whose declared heartbeats are stale, but a fresh own beat of the agent process (`agent-beat.json`) short-circuits the verdict ("proof of life"). The beating agent therefore masked a dead or crash-looping readiness role for ever (fixture cases 57 and 90 even pin that). The role itself is the only writer of the record, and when its import fails (half-replicated tree) the process dies before its loop can say why, so the record just aged.

| Worker | Finding | Action |
|---|---|---|
| g1-m01 | `ready.json` last written 2026-12-17 04:46 (31 h old), `memory.json` too. Replica healthy and idle (9/9, mesh `status`: daemon pid 917, boot code 73527fd9a4f3, started 06:10 local). `build-agent` alive and restarting on code edits, but no `ready` role start line after the handover; nothing noticed because of the beat mask. | New expiry rule below. Replica restart through the mesh (`restart-replica`) is needed once so its healer loads the new rule (see Status). |
| g1-m06 | `ready.json` backoff `loop-failed` since 12-17 (22 h, TypeError in the Texts schema, an old code generation). Now `build-agent` crashes 57 times in a row: `Export named 'machineResolvedPathV1' not found in machine-state/🟦️.ts` (its replica still absorbs 59 200 events, so the tree is older than the code that imports it). The export exists in the current tree. | Crash record (below) keeps the record fresh and honest meanwhile. Self-resolves when the replica has caught up; no restart helps before. Mesh `status` shows resync `rebaseline` pending. |
| g1-m21 | Replica at apply 438 227 / 438 160 events. `build-agent` role crash loop: `Cannot find module './🩹️torn/🟦️.ts'` imported from `storage/🧹️cleanup/🎛️command/🟦️.ts`. That directory is also missing in this checkout (storage partition work of another agent, not touched). Mesh roster entry stale (`restart-mesh`, not reachable by a verb). | Same as m06. |
| g1-m02 | Replica dead for 7 h: `activity.json` wall 04:21 UTC+1, attest 04:21; machine is off, asleep or the boot stage is gone. A directed `adopt-store` restart was ordered by heal-g1-m10 (`supervisor-restart.json`, 11:16) but nobody consumes it. Mesh `stale-entry`. | Operator: power on / restart the mesh service. Nothing to do through the closed verb set (the gate is down). |
| g1-m09 | Only `fleet-auth.json` (14 Nov), never enrolled in the mesh (`never-enrolled`). | Operator: enrol or drop. Filed as blocker. |
| g1-m17 | `SEMIO_INSTALLED_DRIFT`: the sealed loader baked `typescript@absent`, typescript was installed meanwhile; the front door refused, withdrew the snapshot and ended with exit 75, and the stage counted that as a failed attempt. m17 meanwhile moved on (dependencies running). m10 and m20 hit the same after their node_modules links were healed. | Fix in the trampoline (below). |
| g1-m04 (linux) | Bootstrap logged `Root privileges are not available` then `native toolchain install through pacman failed`; it already continues, and the stage is now running. Cause: the package install ran although nothing was missing. | Only missing packages are installed; nothing when complete (below). |

## Fixes in code

1. Expiry rule (schema `Expiry`, `Protocol.expireMilliseconds` 30 min, `sidecarRecordAgeV1`, `sidecarRecordExpiredNoteV1`, hooked into the healer loop; Rust twin `expired_note`; language-agnostic fixture kind `expired` with 5 cases, Python oracle). A running `build-agent` whose `ready.json` is older than 30 min is ended and restarted with the typed note `record-expired ready.json N s old, bound N s`, even while its own beat ticks. New test in `🧪️tests/🟦️.ts` plus fixture agreement (TS, Python; Rust test dispatch added, not compiled here).
2. Crash record (`publishReadyCrashV1` in `🚦️ready/💓️beat/📖️watch-status`, wired in `superviseGraphChildV1`): when the ready child ends with a non-zero status other than 75, the existing record is rewritten as `backoff` / `loop-failed` with the exit status, crash count and next start, and `updatedMs` is renewed. Workers with a half-replicated tree now show the real reason instead of "expired". Test `🚦️ready/🧪️tests/🩺️crash-record/🟦️.ts`.
3. Trampoline (`🏛️sealed/🚦️trampoline/🟦️.ts`): a front door that does not start (installed-drift, torn snapshot) withdraws the snapshot and now promotes again and starts once inside the same command (`SEMIO_SEALED_START_RETRY=1` marks the retry), instead of exit 75 and a failed stage. Test of the torn snapshot now expects the heal in the first run.
4. Bootstrap (`🔩️native/🥾️bootstrap/🐚️.sh`): `missing_linux_packages` (dpkg-query, pacman -Qq/-Qqg, rpm -q) filters the list; with nothing missing no privileges are needed and no failure is logged. Test added in `🧪️tests/🛡️system-packages`.

## Repo generation per worker

No worker runs the local binary generation `516bbe88…` (readiness digests differ per worker; mesh `status` reports the replica boot code `73527fd9a4f3` for m01 and m06, the same on both). The mesh closed verb set has `adopt <digest>` for replica code snapshots only, no verb installs a repo generation. The fixes above reach workers through replication of the tree and the next role/replica restart; m01 gets the new healer after `restart-replica`.

## Status / verification

See the chat report for test results. Not done: mesh verbs on m02 and m21 (stale roster entries, gate down), operator items m09, m02.
