# Linux and Windows replica faults: g1-m04 boot loop, g1-m05 restart and incomplete worktree

Snapshot 2026-12-18 17:30 to 18:30 UTC. Evidence: fleet store `v1/origins/<origin>/`, mesh verbs `status`, `log`, `listing`, `adopt`. Scripts: `mesh-read.mjs` (this folder, calls a gate verb with stdin).

## What the machines showed

### g1-m04 (Linux, boot 50)

- `loop-blocked-restart.json` (served by the new `log` list): `count` 634, last end `lagMs` 120381 in activity `file`, `sample` null. 634 ends in about 31 hours: the boot stage ends the daemon at every 120 s block, the next start blocks again at the same point of the same work (`exits`: exit 70, exit 137 "event loop was blocked for 120 s in file", exit 70).
- The worktree code does not start (exit 70): `fixed-images/📜️script.ts` of the worktree imports `nativeDirectoryRefreshAgeV1`, which the replica copy of `directory/🟦️.ts` does not have. The current tree has neither the import nor the export: the worktree is a half-applied state of a peer edit that was reverted upstream, and only a daemon that lives long enough applies the revert.
- Sealed fallback code runs until the block ends it. Every cycle the apply restarts from the same cursor (`applyMs` p50 100.7 s, p95 113.8 s, below the 120 s limit only by luck), so the revert never lands.
- After 18:01 UTC the boot state stayed `starting/worktree` for 17+ minutes without an attempt: the ladder after a failed worktree start fetches the pinned sealed code from the store file by file (4089 files, each read bounded by 20 s, no bound for the whole fetch). The pin moved at 17:27 and 17:57 (`event-pins.json`), and the floor forbids every older seal, so the machine kept fetching a code that was replaced before it arrived.
- No stack evidence existed: `sampled` is macOS only, `log` served no Linux service log.

### g1-m05 (Windows, boot 48)

- Worktree `C:\semio` lacks whole folders (`cargo-closure/🛠️preparation`, `🧰️direct`, `🧬️schema`, ...; `listing` verb): the code cannot import, exit 70 at every start. The files are in the sealed code (4089 files, the pinned seal holds `🛠️preparation/🟦️.ts`).
- `restart-replica` at about 17:00 UTC: the gate read the pid from `daemon.lock` without a liveness check, ended the task, killed the daemon tree (pid 23432 died), started the task again and answered ok with `before` = `after` = 23432: the pid of a killed daemon stays in its lock, the new boot stage found no code that starts (worktree exit 70, no seal at or above the new pin floor) and no daemon came up. The verb did not do nothing, it ended the one running sealed daemon and reported success. After it the stage was `exhausted`, `ready.json` 12 h old.
- `status` showed `replicaPid` 23432 while `facts.lock.alive` said false.

## Root causes

1. A blocked-end loop without progress: a daemon whose work needs a block longer than `killMs` is ended at that limit, restarted at the same cursor, and ended again (634 times). The kill limit never changes and nothing records that it was the same end again.
2. No evidence of what blocks, on Linux and Windows (`sampled` darwin only), and no way to read the boot decisions through the gate (`log` had the macOS service log only).
3. A fetch of the fallback code that reads every file from the store, with no use of the bytes the machine already holds, longer than the life of a pin.
4. An incomplete worktree (files absent) is a start failure like any other for the boot stage: it falls back to a seal that is below the pin floor or cannot be fetched, so no daemon runs, so nothing fills the worktree.
5. `restart-replica` answered ok on an unchanged pid, read a dead pid as the daemon, and on Linux with no daemon had nothing to end.

## Fixes (boot, supervisor, mesh gate; the replica engine is untouched)

- Escalating kill limit (`🛟️supervisor`, twin in `🥾️entry/🟨️.mjs`): `blockKillLimitV1(killMs, readyMs, streak)` doubles the limit once per blocked end in a row (record `loop-blocked-restart.json` field `streak`, valid one hour), up to the ready limit. Schema `Policy.blockStreakWindowMs`, `blockMaximumDoublings`, `BlockKillCase`, fixture `blockKill` (14 rows) played by TypeScript, the Rust twin (`blocked_streak`, `block_kill_limit`) and the Python oracle.
- Evidence for every blocked end on every platform: `blockedEvidenceV1` writes the thread table and, on Linux, `/proc/<pid>/{status,io,stat}`, `/proc/pressure/*`, `/proc/loadavg` to `loop-blocked-<pid>.sample.txt` where `sample` was null.
- Fetch with donors: `fetchOffer` takes each file from the newest local seal that holds the same path with the same sha256 (verified), else from the store; a code that differs in a handful of files costs a handful of reads over the share.
- Incomplete worktree heals itself: a start failure that names a missing module or file (`incompleteWorktreeV1`) makes the stage write the receive-only marker `rebaseline.json` (`by: boot-hydrate`) and put the files the worktree lacks in place from the first intact green seal (`hydrateWorktreeV1`: create-only, never replaces or follows a link, sha256 checked, deadline), then start the worktree code again. The replica then compares with the mesh head and keeps differing files under `lost/`; no operator `rebaseline`. Schema `Hydration`.
- Boot decisions readable through the gate: `<entry>/attempts.txt` (attempts with outcome and the last output lines) and `<entry>/notes.txt` (the last 60 notices of the stage) plus `boot/loop-blocked-restart.json`, `boot/start-failure.json`, `newer-code.json` and `stall.json` are on the closed `log` list (`Policy.log`).
- `restart-replica` (`🕸️mesh/🟨️.mjs`): `replicaPid` answers only a living pid; Linux ends the boot stage (`state.json` pid) when no daemon lives; Windows ends the task, the daemon tree and the stage tree, waits until they are gone and runs the task; the verb answers ok only when a live daemon with another pid appears within the confirm window, else it fails with the boot phase, last outcome and reason in English and German (`meshRestartFailureV1`).
- Boot version 50 to 53.

## Tests

- Supervisor fixture and oracle (`🛟️supervisor/🧪️tests/🟦️.ts`, `🐍️.py`, `🦀️.rs`), schema constants tie.
- `🧪️tests/🛟️boot.ts`: the Linux failure mode as a test. A block that never ends is ended at 2.5 s with streak 1 and evidence; a block of 3.8 s (above the plain limit, below the doubled one) finishes on the next start with nothing ended; the third start is ended at the doubled limit with streak 2.
- `🥾️entry/🧪️tests/🐕️liveness.ts`: the same through the installed boot program (fake beat).
- `🥾️entry/🧪️tests/💧️hydrate.ts`: incomplete classification, create-only hydration (present, tampered, traversal, link, deadline), end to end boot heal (marker first, worktree code runs, not the seal), flux failure untouched, attempts and notes text, fetch with donors and tampered donor.
- `🕸️mesh/🧪️tests/🟦️.ts`: Windows restart (daemon and stage trees, wait until gone, new live pid), Linux stage fallback, failure answer with phase and outcome in both languages, unchanged pid fails.

## Operations

See the section Verification at the end.

## Verification (mesh verbs, 18:00 to 18:48 UTC)

- Tests (`SEMIO_LANGUAGE=en repo test-file`): mesh gate 55 pass, `🛟️boot.ts` 27 pass, entry `💧️hydrate.ts` 8 pass, `🐕️liveness.ts` 13 pass, supervisor fixture and Python oracle 8 pass. Not run: the Rust twin (`🦀️.rs` of the supervisor crate and its test; the cargo lane belongs to another agent). `🛡️resilience` has one failure, "a guard latched by leaked calls" (timing, load 10), in code this work does not touch.
- g1-m05: `adopt` of the pinned seal 84576b94 (boot 51) installed the new gate and boot program. `restart-replica` then answered `ok:false` with "no replica daemon lives 30 s after the restart (pid before none, after none): boot phase starting, last outcome early: exit 70" in both languages instead of ok. `adopt` of 68a4e39d (boot 53) wrote in `notes.txt`: "The worktree lacked 35 files of the sealed code 68a4e39db921; they were put in place and the replica receives only until it caught up"; the worktree start then failed one error later on a stale export (code in flux, not a missing file), the sealed code runs (`restart` answer `before null, after 1036, restarted true`), daemon 1036 alive and following with lag under 250 ms for 10+ min.
- g1-m04: boot 51 and 53 arrived by themselves through the running sealed daemon. The first block ended at the doubled limit (`streak` 2, `lagMs` 240567, `sample` written), `notes.txt` shows the pinned code fetched and started within seconds (donors), the daemon 2703934 runs the pinned code. At 18:47 its loop is blocked 472 s in activity `file` (limit 480 s, streak 3 next 900 s): the block is real, minutes long, and not fixed by this work. The thread table and counters of the next end are in `boot/loop-blocked-restart.json` plus the sample of the pid; from boot 54 (`boot/loop-blocked-sample.txt`, on the `log` list) they are readable through the gate once a sealed code that carries it is pinned.
- `ready.json` of both workers did not advance yet (m04 17:11 UTC, m05 05:45 UTC): it is written by the readiness loop, which needs the replica caught up and the worktree code starting.
- Blockers: g1-server-1051 (m04 blocked ends), g1-server-1052 (m05 restart and incomplete worktree), both open.

## Open

1. What blocks the daemon of g1-m04 in activity `file` for more than 8 minutes right after its first turn (`beginFileScanV1` and the file tier of `🔁️replica/🟦️.ts`, which the replica stale-overwrite agent owns): read `boot/loop-blocked-sample.txt` through `repo fleet mesh call g1-m04 log` after the next end on boot 54.
2. g1-m05 worktree code fails on a stale export (`nativePlatformExistingImageCustodyPublishedV1` of `native-build/💾️storage/🌐️platform/🟦️.ts`): heals when the daemon applies the events; the stage starts the worktree code by itself afterwards.
