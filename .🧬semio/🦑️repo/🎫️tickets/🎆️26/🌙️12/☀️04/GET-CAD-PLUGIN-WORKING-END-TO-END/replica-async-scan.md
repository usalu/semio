# Replica tree scan: async-only stats

## Finding
The replica loop (`🔁️replica/🟦️.ts`) already runs the hot, sweep and file scans in slices (6/10 ms, duty cycles, resumable cursors `hot.cursor`, `sweep`, `file.index`). The blocking part was `StatBudgetV1` (`🐌️slow-fs/🟦️.ts`): it stated synchronously with `lstatSync` while the filesystem looked fast, and in async mode it still probed with a synchronous `lstatSync` every 32 chunks. One sync stat waiting for a page-in blocks the whole loop (heartbeat, applies, publish). Further sync fallbacks: `hotChanged`, `directoryMoved`, `sweptDriftV1` called `lstatSync` when no stat was passed.

## Change
- `StatBudgetV1` is async-only (libuv pool), no sync mode, no probe. Chunk width follows a moving average of wall time per path within [minimumChunk 16, maximumChunk 512]. `many(paths, signal)` checks the abort signal between chunks; the replica passes its shutdown signal.
- `hotChanged`, `directoryMoved`, `sweptDriftV1` take the stat result as a required argument; all `lstatSync` use is gone from the scan path (`lstatSync` import removed from the replica).
- Same change detection: the decisions use the same stats as before; only how they are fetched changed.
- Tests rewritten in `🐌️slow-fs/🧪️tests/🟦️.ts`: slow fake fs with heartbeats and applies advancing during the scan; fixture tree equals sync `lstatSync` reference and a Python oracle; abort stops the scan; chunk-width bounds; source contains no `*Sync`. `🧪️tests/🔏️trust.ts` passes async stats to `sweptDriftV1`.

## Evidence
After the all-clear, bun direct (`repo test-file` blocked on `snapshot-base-lock-busy`): slow-fs test 5 pass / 0 fail, `🧪️tests/🔏️trust.ts` 5 pass / 0 fail.

## Supervisor boot and fallback path (done)
`intact()` and `snapshotsOf()` in `🛟️supervisor/🟦️.ts` are async (promise `readFile`/`readdir`), take the shutdown signal (checked between files and entries), and are exported as `intactSnapshotV1` and `snapshotsOfV1`; `install`, `inProcess` and `supervise` await them and pass their signals. Tests: `🧪️tests/🛟️boot-async.ts` (slow `readFile` mocked: hashing 40 files at 25 ms keeps a 5 ms beat under 60 ms; sound/damaged/missing snapshots equal the sync semantics; abort stops hashing and the listing; ordering and refusal).

## How new code is picked up
Sanctioned reload exists: the replica runs the code attester (`createAttesterV1`, `watchRoot` = `SEMIO_FLEET_CODE_WATCH`); when the code digest changes and is stable it returns `restart`, the daemon says `{event:"restarting"}`, exits 0 and the supervisor starts a fresh child (reload receipt `ready.json`). No new reload mechanism was added.
Pid 5152 no longer exists; the current child is pid 63269 (started 2026-12-07 14:21, running sealed snapshot `.cache/f/code/75f...`). Whether it already runs the digest that includes this change is not provable from the process list; the attester replaces it once the digest is stable.

## Still sync by design
`ignoreWatchEventV1` (one `lstatSync` per untracked ignored-dir event), `readPackAuthorisationV1` (cached `statSync`), `readlinkSync` for symlinks, and small diagnostics cleanups (`readdirSync`) in the supervisor.
