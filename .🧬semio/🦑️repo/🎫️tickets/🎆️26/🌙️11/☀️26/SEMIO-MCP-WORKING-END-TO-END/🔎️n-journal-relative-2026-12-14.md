# n journal: relative directories (2026-12-14)

## Finding
- The journal codec (`storage/📜️journal/🟦️.ts`) was changed to relative child directories but its writer (`encodeNativeStorageJournalLineV1`) threw for anything outside the image root `.cache/b/n/m`.
- Funded children are by design siblings `<parent dir>-<hash>` (`📍️sibling`, `requireNativeStorageSiblingV1` in `withNativeStorageFundedChildReservationV1`), i.e. always outside the root. So the new writer would have failed on every funded child: genuine bug.
- The n journal: 949 lines, 240 child directories; lines 3-817 under root (206), lines 820-948 siblings (34). Live at the end: 7 allocations, 1544290304 charged bytes; 3 live siblings (n-...b930da, n-...aa6480, n-...876f77), 31 sibling dirs already gone.

## Fix (code)
- The codec now writes/reads one extra form: `../../<parent name>-<hash>` for exactly the funded sibling of the root's parent directory (validated with `nativeStorageSiblingHashV1`). Everything else outside the root, any other `..`, absolute or malformed form stays refused.
- Test corpus `🧪️tests/🚚️journal-relocation/🔣️.json` and test extended: sibling event is byte-identical at both roots, projects to the machine's sibling, extra refused forms.

## Repair (data, once)
- `🐍️n-journal-repair.py` rewrote all 240 directories (206 strip root prefix, 34 become `../../n-<hash>`); no event dropped, nothing else changed (verified by sed-equivalence).
- `🟦️n-journal-check.ts` (bun): before (absolute, old semantics) vs after (relative, new reader): sequence 949, 7 allocations, charged 1544290304, peak 1544290304; projections identical.
- Backups: `🗑️generated/flight67-backup/n-journal/` (`storage-events.jsonl.orig`, `repaired.jsonl`, `.native-birth-*.jsonl` copies, untouched). Birth records keep absolute paths (not journal codec data).

## Status
- Repaired journal installed atomically (no holder per lsof). `repo run semio-hub-note-component:component:prototype` currently stops earlier with an unrelated peer breakage ("Import refused: replica/newer-code imports replica/adopt/ which is not there", exit 75), so the journal read after it was not yet re-observed end to end.
