# Orphaned fleet-upload worker (2026-12-13)

## Cause
`startUploaderV1` spawns `bun script.ts --semio-unit-cache fleet-upload --root <image>/u` detached, with cwd = the root (inside the rust image). `drainPassV1` (fleet/uploader) only ended on: empty spool for `idleMilliseconds`, abort, or a newer identity file. Three unbounded paths:
1. Client state `down` with no running job: `quietSince` was reset every poll, so the idle end never came (a retired machine whose cache never returns stays down forever).
2. Spool jobs waiting for a due time kept it alive until `maximumJobAgeMilliseconds` (24 h).
3. Any hop outside `withDeadline` (root hint, offer HEAD, release) or the shutdown (`allSettled`, key-sample publish) could await a never-answering remote forever.
Its cwd on the image made the image permanently busy.

## Fix (schema-first)
- `fleet/🧬️schema/🔣️.json` `uploader`: `taskMilliseconds` 300000, `silenceMilliseconds` 3600000, `settingsCheckMilliseconds` 5000, `finishMilliseconds` 30000.
- `fleet/📤️uploader/🟦️.ts`: every job bounded by `taskMilliseconds` (whole task, not just the PUT); drainer ends when settings/identity are absent or changed (re-read every `settingsCheckMilliseconds`), or when no job finished for `silenceMilliseconds` and none runs; shutdown steps bounded by `finishMilliseconds`. Jobs stay in the spool and the sidecar restarts a worker whenever the spool holds jobs, so nothing is lost. `drainUploadsV1` takes `bounds` to override policy for tests.
- Holding the image: the worker's cwd stays the root by design (see `uploaderSpawnOptionsV1`); the hold is now bounded by the above instead of being open-ended.
- Not done (item 3): signalling an idle foreign holder from the image-detach check; not cleanly doable without a pid/kind registry.

## Tests
New test in `fleet/📤️uploader/🧪️tests/🟦️.ts` (never-answering remote, stays-down cache, absent identity: all end within bounds, lock released, job kept). `bun test` of that file: 16 pass, 0 fail. (`repo test-file` currently fails in tool code owned by others: `rules.pool.variables` undefined.)
