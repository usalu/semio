# Snapshot false churn (2026-12-15)

## Symptom
`110687 files kept changing while they were read (first: 🧰️framework/landings.md; reason: file-churn)`; three full re-reads (~200 s).

## Root cause
Earlier today the snapshot identity became `max(mtime, ctime)` in the inventory (Rust, macOS bulk read, Windows), the TS `snapshotChangedNsV1` / `snapshotStatV1` and the TS single-file copy. The native batch copy (`📸️snapshot/🪟️copy/batch.rs`, the path used for cohorts of 64+ files) was missed: its `fingerprint` still formatted `facts.modified` (mtime only).

Every file copied through the batch path was recorded with an mtime-only identity, while the next inventory/recheck observes `max(mtime, ctime)`. For every file whose ctime is later than its mtime (all replicated files: ctime is the replication time) the identities differ, so every round re-queued ~110k files as changed until the round limit.

Reproduction on `🧰️framework/landings.md`: mtime 1795355094.423461338, ctime 1795355094.424313294; batch recorded `...:1795355094423461338:...`, inventory/TS observed `...:1795355094424313294:...`. The bulk CHGTIME offsets (36/52/68/72/80), units (sec + nsec) and the TS/Rust inventory twins were verified consistent; they were not the cause.

## Fix
- `🧰️framework/🔨️modules/📁️filesystem/📝️workspace/🦀️.rs`: new `EntryFacts::changed_ns()` (max of mtime and change time, ns; Unix ctime, Windows ChangeTime ticks converted to Unix ns).
- `📸️snapshot/🪟️copy/batch.rs`: `fingerprint` uses `changed_ns()`; unused `UNIX_EPOCH` import removed.
- Corpus pin: `🪟️copy/🧪️tests/batch-files.json` row `ordinary.txt` gets `modified: 978307200` (mtime 2001, ctime now, so they differ); `batch-files-oracle.py` applies it with `os.utime` and its independent fingerprint is `max(mtime, ctime)` on POSIX (mtime on nt, like the inventory oracle).
- `🪟️copy/🧪️tests/batch-files.test.ts`: new test asserting the batch identity of that file equals `snapshotFingerprintV1(snapshotStatV1(...))` and carries `ctimeNs`, with `ctime > mtime`.

## Verification
See the final message of the session for test results and capture numbers (memory-starved host: capacity grants queued).
