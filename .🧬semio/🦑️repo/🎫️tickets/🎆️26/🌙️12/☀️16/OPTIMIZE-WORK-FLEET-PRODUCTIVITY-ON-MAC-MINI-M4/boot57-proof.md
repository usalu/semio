# Raising bootVersionV1 to 57: reach, scratch proof, one-worker path

Everything ran in `proof/` (scratch entry and mesh dirs copied from the installed 56 entry and the sealed gate 36, scratch worktree and store; no service started, installed entry and real store untouched; the adopt restart was a fake function). Scripts: `proof/trial.py`, `t_fail.py`, `collect.mjs`, `adopt.mjs`, `mk57.mjs`, `ask.sh`.

## 1. Reach of a raise (from code)
- Path A, worktree: `maintainEntryV1` (🥾️entry/🟦️.ts:58), called by `keepEntry` in 🟦️.ts:4433 at daemon start and every `entryMilliseconds` = 3 600 000 ms, only when the running code is in the worktree. It runs the worktree's own boot program `install`. Needs the file in the worktree, so it follows sync.
- Path B, store: `publishCodeSnapshotV1` (🛡️resilience/🟦️.ts) publishes a snapshot per code digest (daemon, after `publishCodeMilliseconds` 600 s and quiet) and PINS it (`pinEventVersionV1`). The code digest covers the entry program (proved: pinned 56 snapshot 1449c7e4d82a, same tree with 57 gives c9dff290006f), so a raise makes a new digest, a new snapshot and a new pin. Then (i) the boot channel of every worker (`bootChannelV1`, every 300 s, independent of sync) installs a pinned snapshot with a higher bootVersion, (ii) the healer adopts the pinned snapshot on peers whose gate-reported bootVersion is lower (`healAdoptVerdictV1` reason `boot`, pin stable 900 s).
- (a) synced: A within 1 h (+ sync lag), B in about 10 to 25 min. (b) receive-only rebaseline (m13, m15, m01, m06, m07, m08, m18): nothing in `keepEntry` or the channel looks at the rebaseline, same as (a). (c) paused (sync off or parked): their worktree does not follow, so A brings nothing; B does not look at `sync.json`, so they get it through the channel and the healer anyway.
- After an install the running boot stage sees a higher manifest version and an intact entry (`bootRefreshDueV1`, checked every `SEMIO_FLEET_ENTRY_REFRESH_MS` = 60 s) and stops the daemon and exits; the shim starts the new boot program. So a raise restarts every daemon within a minute of its install.

## 2. Scratch install of 57 over 56 (proof/entry56, mesh56)
- `install` answered `{"action":"installed","version":57,"gate":{"action":"refreshed"}}` (13 s; the self-test is run inside `installV1` and must pass, else `refused-selftest`).
- entry.json bootVersion 57, boot.mjs fc0a018ba2eb, boot.prev.mjs = old e327f21b44ed, `verify` ok; sealed gate `<entry>/gate` 37 (verified.json new), installed mesh.mjs 37, schema gateVersion 37.
- New gate vs scratch worktree with made-up rounds: `lost` list answered 7 rows incl. broken ones, `after`/`limit` paged with `next`, read gave verified bytes and refused a link round, a link kept file, `../x`; `read` of the other verb still `protected`; the OLD gate 36 answers `verb-unknown`.
- Simulated full disk (24 GiB floor, free 2 GiB), same 7 rounds, all older than 2 days: OLD gate removed 4 (including unpublished work); NEW gate removed only the round whose digest is a `put` event in the journal, kept blob-only, never published, no manifest rounds, and logged why in EN and DE.

## 3. Failure paths (each in a fresh copy of 56)
| case | result | worker keeps |
|---|---|---|
| boot program does not parse | no JSON, exit 1, nothing written | old program and gate |
| self-test fails | `refused-selftest`, nothing written | old program and gate |
| gate does not start (throws) / shell verb enabled | boot `installed` 57, gate `refused` ("does not answer a local status" / "shell verb not disabled") | NEW boot, OLD gate 36 in the mesh dir and in `<entry>/gate` |
| crash before entry.json (simulated) | boot.mjs replaced, manifest 56, `verify` says `boot.mjs differs`; old program kept as boot.prev.mjs; the shim tries boot.mjs then boot.prev.mjs; next `install` repairs | both programs |
| install killed during the gate step (SIGKILL at 6 s) | boot 57 intact, gate still 36, `.tmp-*` left over; the next install answers `current` and refreshes the gate (37 sealed and installed) | consistent |
Important consequence: boot and gate are separate steps. When the gate step is refused the boot program is still installed, the daemon restarts within a minute, and the restart's disk check runs the OLD sealed gate. `meshAdoptV1` restarts after any install that is not `refused-downgrade` or `current`, also when the gate was refused.

## 4. Restart and cleanup
Install does not restart by itself; the 60 s refresh check (path A and the channel) or the restart of adopt does. `freeDiskInBackgroundV1` runs at the start of every boot loop, starts the sealed `<entry>/gate/🟨️.mjs collect` at once (new state, no wait) when free space is below the floor, so on m13 and m15 the cleanup starts at that restart. It is the NEW cleanup if the install refreshed the gate before (sealed 37 in the scratch run), the OLD one if the gate step was refused or has not run yet.

## 5. One worker first, tree stays 56
Yes: adopt of a sealed snapshot that carries 57, built outside the live tree and kept in a SCRATCH store (not the real store, so no pin moves and no other worker sees it).
1. Build: `bun proof/mk57.mjs <pinned snapshot dir> <scratch store>/v1/bootstrap/code` copies the pinned snapshot (49 MB), raises only the entry program in the copy, updates its seal row, computes the true code digest (`codeDigestV1`), writes sealed.json and moves it to `<digest>`; `verifyCodeSnapshotV1` answers null. Proved digest: c9dff290006fb22a9864257ae311a2330a91ba0dc766bf33b9e43d1befa165e4 (for the snapshot 1449c7e4... of 19:17; rebuild if the pin or the tree moved).
2. The scratch store also needs the roster: copy `<real store>/v1/fleet/mesh` to `<scratch>/v1/fleet/mesh`.
3. Send: `mesh.mjs call g1-m13 adopt <digest> --store=<scratch store>` (the equals form is required; `--store <path>` breaks the argument split). The installed `mesh.mjs` of the sender uses its own keys.
4. Receiver proved in scratch with the OLD gate 36 receiving: files 3978, install `installed` 57, gate `refreshed`, sealed and installed gate 37, boot.prev kept, restart called once (faked).
5. Verify on the worker: `mesh call g1-m13 status` shows `bootVersion` 57; `mesh call g1-m13 lost` answers (gate 36 says `verb-unknown`).
6. Side effects: the worker's hourly `maintainEntryV1` from its 56 tree answers `refused-downgrade`, which is noted once as an `entry-boot:update` error finding until the tree reaches 57; healer verdict stays null (57 is not older than the pin).
7. Way back: none needed for the gate (higher version is kept); the old boot is `boot.prev.mjs`.
Residual risk: the restart after adopt happens even if the gate step is refused (section 3), then with the old sealed cleanup. The gate candidate check is deterministic for the same program and runtime; to remove the doubt, try the same adopt first on a worker above the floor.
