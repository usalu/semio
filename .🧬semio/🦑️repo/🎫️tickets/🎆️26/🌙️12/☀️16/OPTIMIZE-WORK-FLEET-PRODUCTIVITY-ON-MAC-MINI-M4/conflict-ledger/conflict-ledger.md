# Conflict ledger for the Rust engine

## Next install (not in this one)
- Pressure notice in `repo replica status`, `touch` and `repo replica conflicts`: patch `/Users/ueli/.cache/semio/conflicts-scratch/command-pressure.diff` (35 lines, file `🔁️replica/⌨️command/🟦️.ts`, owner of the replica command); tested in the ticket folder `conflict-ledger/pressure.scratch.test.ts` against a patched copy; the matching test block is already in the batch version of `📣️conflicts/🧪️tests/🟦️.ts` and needs the patch to pass. Without the patch that block must stay out of the landed test file.
- README "Lost edits are reported": `/Users/ueli/.cache/semio/conflicts-scratch/readme.diff` (16 lines); it mentions the notice, so it lands together with the command patch.
- The two ack points (JS swallows a publish failure, Rust returns an error although the local ack is done): neither can lose a record.

## Contract
- Rust `semio-framework-replica-conflicts` (`🔁️replica/📣️conflicts/📦️packages/🦀️rust`): `record_conflict(&Home,&Input)->Result<Recorded,Error>`, `acknowledge`, `read_local`, `read_ack`, `read_store`, `list_store`, `conflict_hashes`, `retrieve`, `append`, `ledger_json`. JS twin `recordConflictStoredV1` (same contract, throws `ConflictLedgerErrorV1` with code full|mismatch|store|local|cancelled).
- Ok only when (1) the losing bytes are a verified blob in the shared store, (2) the record (retrievable) is in the local ledger `<worktree>/.cache/f/conflicts.json` (temp, fsync, rename, directory sync), (3) `origins/<origin>/conflicts.json` is replaced atomically. Idempotent on path + winner hlc + loser sha. An error means the caller replaces nothing; a record may already be in the local ledger and the same call again completes it (blob and publish are re-done when missing).
- Records and ledgers are byte-identical in both engines (key order fixed; vectors `🧪️tests/🧫️fixtures/📝️wire.json` against the Python oracle `🧪️tests/🐍️.py`). Additive schema fields: `record.reason` (clash, stale-file, replayed-history), `ledger.ackedMs`, `ledger.pressure`.

## Limits
Soft 1000, hard 5000 (schema `Limits`). Past the soft limit the oldest acknowledged record leaves first; an unacknowledged record never leaves, the ledger grows. At 5000 unacknowledged records `record_conflict` refuses (`Error::Full`, nothing stored, nothing replaced) and still publishes the ledger with `pressure.full=true`; `conflictPressureV1(store)` lists the origins under pressure, the EN/DE texts are `conflicts.pressure` and `conflicts.full`. The notice/finding that shows it in `repo replica conflicts` and fleet status lives in `⌨️command` and the fleet status code (not mine): open point for the owner.

## Acknowledgement
`--ack` writes `conflicts-ack.json` locally (the notice stops) and publishes `ackedMs` in the ledger of this origin, so the fleet sees which records may leave first and the hard limit counts only the unacknowledged ones. Protection: the reclaim keeps the blob of every retrievable record that is still in a published ledger, acknowledged or not (unchanged code, `conflict_hashes` in both engines). An acknowledged record's blob may go only after the record has left the ledger (past 1000 records), and then only after the usual reclaim safety age. Restart: the ack file and the ledger are durable; leftovers of a crash (temporary files) are ignored.

## Crash and damage
Crash between blob and record: the blob is orphaned (the reclaim safety age protects it) and the retry stores it again. Crash between local record and publish: the retry publishes. A torn or foreign local ledger is renamed to `conflicts.json.torn-<ms>` (never deleted) and rebuilt from the published copy; a missing local ledger is rebuilt from the published copy.

## Tests
Rust crate 15 passed (scratch workspace), compaction crate 18 passed (with a real reclaim), TS conflicts tests 13 passed live plus the CLI scratch test, TS compaction reclaim scratch test passed. Batch of files to land: `/Users/ueli/.cache/semio/conflicts-scratch/batch` (manifest `/Users/ueli/.cache/semio/conflicts-scratch/batch-files.txt`).

## Open points
- Wiring of callers (other agent), workspace member line and Cargo.lock (coordinator), the two dev-dependency lines in 🗜️compaction Cargo.toml are in the batch.
- JS `acknowledgeConflictsV1` swallows a publish failure (the ack stays local and the next publish carries it); Rust `acknowledge` returns the error although the local ack is done.
- README "Lost edits are reported" should mention reason, ackedMs, the 1000/5000 limits (not mine).
