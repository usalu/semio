# Release Cohort Acceptance (2026-12-05/06) - interim, build still queued

## Verdicts so far

| Task | Verdict |
|---|---|
| 1. Smoke on live 6033 (din4108 + en1992, en + de) | PASS: `repo test-file`, 7 pass, 0 fail, 0 skipped, 0 not run (23:35:58). 6033 untouched. |
| 2. Release cohort build (5 components, lean, from a frozen snapshot) | NOT DONE: waiting for the 4096 MB `command` grant (3,842 s at 03:59, "not enough free memory", position 1). |
| 3. Isolated serve (6053) + 15-route suite en+de + EN 1992 joint Apply/Undo | NOT RUN (needs 2). Scripted: `run-release-suite.sh`. |
| 4. Five-component profile-independence | NOT RUN (needs 2). Scripted: `run-release-independence.sh`. |

## What happened to the build

1. Attempt 1 (snapshot `6a18650b4171`): exit 75. The snapshot's `Cargo.lock` was behind its manifests; the descriptor emitter prerequisite refreshed the live lock and asked for a rerun. Other agents edit manifests continuously, so a lock captured earlier drifts.
2. Attempt 2 (snapshot `c0d386f013a2`): exit 75, same cause, after a 6,700 s grant wait.
3. My own `capture-release-snapshot.ts` failed (exit 1): `captureCheckoutSnapshotV1` now runs a Cargo lock settle step that needs an issued resource control (`Live Original resource control issuance required`). The build script now captures through the repo's own `checkout-snapshot/📜️script.ts capture`, which succeeded (`/Users/ueli/.l/3f08/c/97c1ad16f1be`, 02:53). The script also got a `--queued-since` probe from another editor (kept).
4. Current attempt: grant wait for 4096 MB. native-exec requires the grant to cover the policy command size, so the request cannot be lowered.

## Armed automation (nohup, independent of the session)

`chain-release.sh`: after `release-live-build exit=0`, runs `run-release-suite.sh` (serve 6053 under `SEMIO_AGENT=norm-release` from the same snapshot with replay profile release, three batches of 5 with up to 3 attempts, then the joint probe), `stop-release-server.sh`, then `run-release-independence.sh`. Verdicts append to `🗑️generated/release-verdicts.txt`.

## Risks not yet exercised

- Serving release through the replay staging path is untested; it needs every module to attest the snapshot.
- Profile-independence compares against prototype descriptors built earlier from a different tree state; it may need a prototype rebuild from the same snapshot.
