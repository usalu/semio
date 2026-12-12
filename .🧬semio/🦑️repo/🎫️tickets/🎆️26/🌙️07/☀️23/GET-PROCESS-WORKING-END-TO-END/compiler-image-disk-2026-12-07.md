# Compiler image ENOSPC under concurrent cargo lanes (2026-12-07)

## Observed

- Rust image `.../b/r/m`: 40 GiB (`image.json` pins 42 949 672 960 B), 99 % full, host volume 80 % (about 41 GiB free).
- One lane (`u/l/pdc0b3d`, 16 GiB) lives in the home image; the other lane got its own 16 GiB shard image (`u/l/pd4e5a6`, born 17:13).
- `u/lane.peaks` shows per-affinity peaks of 10 to 90 GiB; the static cargo expectation of the admission is 4 GiB.

## Root cause

1. Disk admission (`awaitDiskWatermarkV1`) judged every heavy command alone against the free bytes of the image at that instant. N concurrent `repo cargo` all saw the same free bytes, all passed, and then all grew into it. Nothing remembered what the commands already admitted would still take. Capacity admission reserves memory only.
2. The need used for the judgement was the flat `4 GiB` of `expectedDiskGrowthBytesV1`, while real process3d/cad lane growth is 10 to 32 GiB.
3. A lane whose files already live in the home image never moves into its own image (`ensureLaneImageV1` returns `home`: mounting over files would hide them), so such lanes compete for the home image; the home image cannot simply grow, because `elasticGrowthCeilingV1` is capped by the measured macOS limit (2^35 B, `imageCapBytesV1`); this 40 GiB image is already above it. Elastic sizing already exists per lane (shards), so (a) was not the missing piece.
4. A collector protects a lane only while its marker, claim or compiler lock is live. A command queued in admission (before it enters the lane) has none of them, so `repo cache gc --reclaim` removed the completed units of a lane that was about to resume; when all remaining units are held the auto-reclaim honestly frees 0.0 GiB.

## Design (chosen: (b) plus the queued half of (c))

Disk ledger of the machine-wide capacity gate, `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/`:

- Every heavy command writes a row (class, image, workspace, projected bytes, image use at queue time, pid) before it waits for room, and removes it at the end of its run (also when admission throws).
- A command is only judged against the rows queued strictly before it (time, then id). So of two commands that queue together exactly one is ahead, a lone command is judged exactly as before, and two commands can never wait for each other (no deadlock, FIFO).
- Bytes ahead = sum of projections of the live earlier rows minus the growth the image showed since the oldest of them queued (all growth is credited to them; unrelated growth only makes the answer smaller, never larger).
- When something is ahead, the command needs `max(static need, its own projection)` on top of the hard mark, after the bytes ahead are subtracted: `image.free - ahead >= hard + projection`.
- Projection of a class = max(static expectation, 115 % of the largest growth recorded from solo runs), capped at 70 % of the image capacity so a lone command is never made to wait for more than the image can hold. History (`disk-growth.json`, 8 rows) is learned from runs that shared the image with nobody.
- The wait is also taken without a warden (previously `no-controller` returned at once) and is bounded by `admission.queuedMaximumWaitMilliseconds` (3 h) instead of 30 min, because a build ahead legitimately runs that long.
- Dead pids and rows older than 12 h are dropped on read.

Queued-lane protection (c): `profileLivePortV1` (used by the unit, temporary, incremental and lane collectors through `activeCompilerProfilesV1`) now also reports a lane live while a ledger row of its workspace (the command's directory or any directory above it, since the manifest root is one of them) exists, so reclaim never takes the finished units of a lane whose build waits for room. The collection order was already least recently used first (temporaries, incremental sessions, superseded runs, stale units, stale targets); it is unchanged.

Bilingual progress line `waitingQueued` added to the disk-watermark message catalogue.

## Files

New:
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts`, `🔣️.json` (policy), `🧬️schema/🔣️.json`
- `.../💽️disk-reservations/🧪️tests/🟦️.ts`, `🐍️oracle/🐍️.py`, `🧫️fixtures/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/⏳️queued-lane/🧪️tests/🟦️.ts`

Changed (library = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`):
- `library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` (`queued` port, queued need, queued limit, no-controller exception), `🔣️.json` and `🧬️schema/🔣️.json` (`queuedMaximumWaitMilliseconds`, `waitingQueued`), `🧪️tests/🟦️.ts` (queue test)
- `library/🏗️build/🌡️host-capacity/💽️disk/🟦️.ts` (`queued` port, `openBuildDiskQueueV1`)
- `library/🏗️build/🌡️host-capacity/🟦️.ts` (opens the queue for heavy admissions, releases in `finally` and on admission failure)
- `library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧱️units/🟦️.ts` (`queuedWorkspaceKeysV1`, queued lanes are live)

## Not done / follow-ups

- Idle lanes whose files already live in the home image are not migrated into their own image (needs a quiet image; unsafe while other agents compile). The ledger makes their concurrency safe by queueing instead; migration remains a separate change.
- The cap of 2^35 B on in-place growth is a measured platform limit and was left alone.
- The running image was not touched (cargo/rustc were running); no reset, no reclaim.

## Tests

Run through `repo test-file` / `repo typecheck --local` (logs in `🗑️generated/`):

- `💽️disk-reservations/🧪️tests/🟦️.ts`: 4 pass (policy and fixtures against the schema; projection and queued bytes equal the fixtures and the independent Python oracle; two queued commands in order, shared runs record no history, a solo run teaches the class; dead and old rows dropped).
- `🧹️disk-watermark/🧪️tests/🟦️.ts`: 36 pass, incl. the new queue test (waits for the bytes ahead without a controller, ends when they are gone, gives up at the queued limit).
- `🧹️gc/⏳️queued-lane/🧪️tests/🟦️.ts`: 1 pass (queued workspace makes its lane live, another workspace not, released again collectable).
- Neighbours unchanged and green: `💽️disk` 18, `🛂️admission` 8, `🧹️gc/🧱️units` 19, `🧹️gc` 19.
- Typecheck of the 5 touched sources and 85 importers: passed (3 errors elsewhere belong to other agents' edits).

## Follow-up: Nested Self-Deadlock (2026-12-07)

The first live run deadlocked. `repo capacity run -- repo cargo …` admits twice: the outer `repo cargo` and the inner one in the snapshot workspace. Each opened a ledger row, so the inner command waited for the outer's 4 GiB, which never grew. It waited 2,800 s, with 9.4 GiB free and no rustc running, and every later command queued behind it.

Fix: the admission exports the row id of its reservation as `SEMIO_DISK_RESERVATION`. `openBuildDiskQueueV1` opens no new row when that id names a live row on the same image, so a nested command is covered by its enclosing reservation. A stale id, from a released or dead row, does not shield the command.

- Files: `🌡️host-capacity/🟦️.ts` (export) and `🌡️host-capacity/💽️disk/🟦️.ts` (reuse; the queue returns its `id`).
- Test: `💽️disk/🧪️tests/🟦️.ts` gained the nesting test. 19 pass, 0 fail.
- Typecheck: passed, 72 files (69 importers). The 3 errors elsewhere belong to other agents.
