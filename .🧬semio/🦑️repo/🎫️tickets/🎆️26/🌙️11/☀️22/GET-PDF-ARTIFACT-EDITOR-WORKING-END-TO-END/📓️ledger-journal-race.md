# Ledger journal race

Root cause: `optional()` in `🏗️build/📥️inputs/💾️storage/📒️ledger/🟨️.mjs` (line 39) called `regular()` on `optional.sqlite-journal`, and `bounds()` (line 43) does so around every write transaction. SQLite's rollback journal (`journalMode` DELETE) is created and unlinked per transaction, so an lstat can observe `nlink` 0 mid-unlink. `regular()` refused with `reason: link-count`.

An earlier fix already treated an unlinked sidecar as absent, but it did so with two lstat calls (one in `optional`, one in `regular`). The journal could change between them, so the race remained.

Fix: one lstat per leaf. `optional` stats once, returns absent for a sidecar (`-journal|-wal|-shm`) with `nlink` 0, otherwise hands that same row to `regular(file, maximum, row)`. The main databases and gate databases still refuse `nlink` 0. Symlinks, hardlinks (`nlink` 2), other devices and oversized sidecars are still refused.

Regression law: `🧪️tests/📒️ledger/🔎️observation/🟦️.ts` asserts exactly one lstat per `optional` call for every case in `🧫️fixtures/🔎️observation.json` (`unlinkedLeaves`: unlinked journal, wal, shm, gate journal absent; main databases and hardlinked journal refused).

Risks: a journal unlinked after the single stat is caught by the next `bounds()` call, which sees ENOENT and treats it as absent. The SQLite journal mode stays DELETE, so no other sidecar can appear.
