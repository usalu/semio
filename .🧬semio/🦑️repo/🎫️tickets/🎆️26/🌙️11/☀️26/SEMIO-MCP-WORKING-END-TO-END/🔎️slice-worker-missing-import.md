# Slice worker exits 75 on a momentarily broken import

## Cause
The pool already waits for a peer's half-landed import (`missingImportOfV1` / `missingModuleOfV1`, `awaitMissingImportV1`, 900 s settle window, `sameCause` reset while a missing import is known). It never ran, because the cause was not recognised:
- `workerCauseV1` cut the cause line at 300 characters. With the emoji folder names the importer path is longer, so the closing quote / importer was cut off and no pattern matched.
- `MODULE_MISSING_PATTERN_V1` knew only Bun's `Cannot find module 'x' from 'importer'`; the loader message of Node, `Cannot find module 'x' imported from <importer>` (importer unquoted), matched nothing.
An unrecognised cause counts as an ordinary same-cause failure: restarted in 0 s, 3 identical, plan fails.

## Change (`📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/`)
- `🧵️process/🟨️.mjs`: a cause line naming a missing module keeps up to 2048 characters (others 300).
- `🔕️quiet/🟨️.mjs`: `missingModuleOfV1` reads `from '<importer>'`, `imported from '<importer>'` and `imported from <importer>` (unquoted, to the end of the line).
So a missing module now takes the existing path: wait for importer and target folder to be quiet (bounded by the settle window), not counted toward the 3-strike limit, restart when it landed or the importer is gone, `slice-import-missing` only after the replica settled.

## Snapshot-bound worker (not done)
The graph read's project source is bound to the held snapshot (`snapshotWorkerV1`: `sourceRoot`), but the worker script (`workerUrl`) and the repo tooling it imports (the failing `owner-checkpoint`, `surface` modules) load from the live checkout of the service generation. Freezing the tooling needs an implementation snapshot per service generation (copy of the tooling closure, ~2900 files, resident service and worker on the same copy); the service generation does not pin one today. That is a separate change; the early import-closure gate plus this wait cover the observed failures.

## Tests
`🏡️resident/🧪️tests/🪞️snapshot-missing-module`: fixture `🔣️.json` got Node-format, unquoted-importer-with-spaces, relative-importer causes; the Python oracle `🐍️.py` uses the same regular expression semantics; new pool test: a Node message with an importer path above 300 characters on the live tree waits for the replica, the worker starts once, ends with `slice-import-missing` naming the importer.
