# 🔎️ Half-Landed Peer Import Fails the Build

## What happened

A peer created `…/📤️publication/🩺️installer/🟦️.ts` importing `./🧬️schema/🔣️.json` before the schema file replicated. The private Nx engine closure (`nxBuildEngineSourceFileV1`, library `🟨️.mjs`) threw `PrivateEngineImportMissingError` inside the slice worker. Logs: `🗑️generated/gw-component-build21.txt`, `scheduler-rust-test.txt`.

## Root cause

1. The error name is in `loadFailure.names` of the format-stamps protocol, so the worker ended with exit code 75 ("restart me"), but with the plain text `Private Nx engine import missing: …`. Only owner-source failures (`ownerBoundaryFailureV1`) and the `replicaUnsettled` flag produce the `replica not settled: ` prefix the slice pool waits on.
2. The pool (`👷️slice-pool/🟨️.mjs`) therefore treated the text as one deterministic cause. It restarted after the 250 ms backoff (shown as "0 s"), counted `sameCause` 1, 2, 3 and refused with `host-slice-worker-failing` within seconds. The wait for quiet (`awaitImplementationQuietV1`) only reacts to cause texts with a drift marker, and this text has none. Nothing observed the missing path.
3. The refusal never said who wrote the importer.

## Why the engine closure read the live tree

`computeNxBuildEngineClosureV1` walked the tree with `lstatSync` and `readFileSync` (through the references memo). Its in-process memo was keyed on live file stamps and recomputed on any change, which is the opposite of a pin. `nxBuildEngineInputsV1` calls it for every family, although it only needs the npm package names. The revision module's captured images cover the files a bundle imports, not this string-scanned closure (the `.json` and `file-url` references), so the walk could not be served from them. A command runs inside `withImplementationPinV1`, but nothing in the closure consulted the pin, so a peer's edit after capture changed the answer mid-run.

## Fix

- `🏗️build/🧷️format-stamps/🧬️schema/🔣️.json` (`loadFailure.importMissing`): the cause pattern and the resolution suffixes, one schema source for the engine and the waiter (`🟨️.d.mts` typed).
- Library `🟨️.mjs`: `nxBuildEngineSourceFileV1` reads the suffixes from the schema and attaches `importer`, `specifier` and `target` to the error. `nxBuildEngineClosureV1` inside a pin reads once per pin through `pinnedAuthorityReadV1` and returns copies of that first reading; outside a pin the stamp memo is unchanged. The `🏗️build/📥️inputs/🔏️revision` module and the Bun closure loader are untouched.
- `👷️slice-pool/🔕️quiet/🟨️.mjs`: `missingImportOfV1` (parse the cause), `missingImportLandedV1`, `awaitMissingImportV1` (poll the exact path; outcomes `landed`, `gone`, `settled`, `exhausted`, `aborted`) and `lastChangeOfV1` (ctime, plus a read-only `git log` author when this machine has one).
- `👷️slice-pool/🟨️.mjs`: a cause naming a missing import is never counted as the same failure. The pool waits for that path, bounded by `sliceRestartSettleMilliseconds` (900 s) across restarts, and continues the moment it appears. It announces `host-slice-owners-import-waiting` (importer, missing file, time waited). It refuses with `slice-import-missing` only when the importer and the directory of the missing file stayed unchanged for the quiet window (`sliceRestartQuietMilliseconds`, 60 s) and the file is still absent, or when the budget is spent.
- `🏡️resident/🏛️service/🌐️host/🟨️.mjs`: the refusal is answered as `stale`, retry later.
- `🏡️resident/🧬️schema/🔣️.json`: en/de texts `host-slice-owners-import-waiting`, `host-slice-import-missing` (names importer, missing file, change time and author) and `host-slice-import-missing-unattributed`.

## Tests

- `🏡️resident/🧪️tests/⏳️import-landing/` : `🔣️.json` (language-agnostic: parser rows and timeline scenarios), `🟦️.ts`, and the independent Python oracle `🐍️.py` for the parser. Importer first and file a few ticks later converges (2 starts); a file that never appears is refused only after the quiet window, with and without a known author, in both languages.
- `🏗️build/🧪️tests/🕸️graph/📌️engine-closure-pin/🟦️.ts`: the closure is the first reading inside a pin; the missing-import error carries importer, specifier and target and lands as soon as the file exists.

## Limits

- The first closure read inside a pin is still live; a peer edit that lands before it throws and is waited for as above.
- The author is only known where a `.git` history exists on the machine (it is not replicated); otherwise the unattributed text names the change time.
