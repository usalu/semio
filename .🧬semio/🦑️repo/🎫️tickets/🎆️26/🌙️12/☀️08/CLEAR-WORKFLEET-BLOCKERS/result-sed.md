# SED: m08 seed that never shows progress, m14 heads stalled on reclaimed blobs (14 Dec 2026, 06:2x to 07:xx)

## Done / Verified by / Not done at the end of the file. No cargo ran (FLIGHT 80 not LANDED); Rust is written, not compiled.

## m08 (evidence, then cause)
- Gate `status` m08 (06:20): daemon pid 98178 alive 14 min (restarted again at 06:07, code b0d0f790d784), beat turns 14730, health failures 0, checkpoint 241 MB, `resync: rebaseline true, resynced false`, mounts the store over NFS (192.168.178.70). `activity.json`: stage pause, done 0 / total 1,100,000, progressMs == startedMs: no progress at all since the seed began. No gate verb reads a daemon log, so the daemon's own error text is not obtainable; what follows is derived from code and the store.
- The snapshot is readable: the newest snapshot (g1-server 1797216560385, 296 MB) parses (1,131,337 rows, 19 cursors) with a reference parser in 13 s. So "unparsable format" is ruled out; m12/m15 pass the same file.
- Seed progress is only counted when a whole batch of 4096 rows was taken over (`Seed.rows` in `drain`), and the reader thread has no sign of life of its own. A reader that hangs on the NFS share (open or read never returns, nothing can cancel a blocked read) or runs slowly is indistinguishable from a seed at 0 rows, and nothing ever ends it: the replica stays in `seed_active` (sync never complete, `sync_complete` false) for as long as the thread blocks. A `restart-replica` starts a new thread on the same hung share. This is the only path in the code that gives exactly "0 of 1,100,000 for hours, daemon healthy, loop turns normal".
- Attester silent: `Attester::tick` swallowed a refused write (`write_attestation(..).is_err() => Tick::Idle`): any optional field that the closed schema refuses (e.g. `manifestFinding` empty, a duplicate in `queue.blobs`, a bad `hlc`) made the machine write nothing, for ever, with no trace. m08's last attest is 13 Dec 21:30, before the schema gained `queue.blobs`/`publishGround`/`manifestJudged`. I could not read the refused value on m08 (not provable without its log), but the swallowing is the defect regardless of the field.

## m08 fixes (Rust)
1. Seed (`🧾️manifest-proof/🌱️seed/🦀️.rs`): the reader counts parsed rows and polls (every chunk) through `Reading`; `Seed::progress()` shows rows parsed, not batches taken over; `engine refold_progress` uses it, so activity moves at once. A reader with no sign of life (no chunk, no row taken over) for `STALL` (120 s) ends the seed as `failure`, cancels its flag; the existing failure path notes `manifest-unprovable`, a refold retries after a minute. New `start_with` takes any reader (testable without a store).
2. Attester (`🩺️attest/🩺️attester/🦀️.rs`): when the full record is refused, a plain record (required fields only, `sync: false`, failure `attest-refused`) is written instead, then with a derived hlc; `Attester::refusal()` keeps the reason. A seeding or otherwise odd worker is therefore always seen.
- Tests written: `🧾️manifest-proof/🌱️seed/🧪️tests/🦀️.rs` (3 tests, new `[[test]] seed` in the crate Cargo.toml): progress before the first batch, hung reader ends as failed, a slow reader that polls stays alive. Attest test `a_full_attestation_that_its_schema_refuses_is_replaced_by_the_plain_one_so_the_machine_stays_visible` in `🩺️attest/🧪️tests/🦀️.rs`.

## m14 (cause)
- m14 attest 06:25: sync false, queue.incoming 2, unappliable `result-aut.md` and `result-wmb.md` blob-missing, wants.json asks sha 76123a94 and 17a607b9. Those blobs and the entries of them exist in no journal and in no snapshot of the store (checked all 9 snapshots and every segment): only newer entries exist: aut = m01 put 1797186725410 sha 72c753d9 (blob present), wmb = g1-server 1797139371892 sha 3bb11fe8 (blob present). The server tree holds exactly these.
- The re-judge (BLB2) did find those candidates (newer hlc, blob present) but adopted them through `admit`, which first runs `hold_stale_puts` and `lineage::admit`. A candidate whose content is an older version of the path in the replica's ring/lineage (here: a stale blind republish like m01's) is held or refused again, the path is `settle`d (want released), the next apply misses the blob again and restarts the 10 min clock: an endless loop that matches "BLB2 re-judge did not clear them". Reproduced in the TS twin with a new shared case (red before the fix, green after).

## m14 fix
- Rust `Replica::adopt` (fold without stale-put hold and without lineage refusal) used by `rejudge_settle`; `admit` is `hold_stale_puts` + the shared `fold_admitted`. TS twin `ingest(..., adopting)` skips `holdStalePuts` and the stale marks; `rejudgeStrandedV1` passes `true`. Rationale: the stale verdicts protect a head that can still be applied; a head whose blob is gone fleet-wide cannot, so a newer entry with a blob must win.
- Shared fixture case added to `⚙️engine/🧪️tests/🧫️fixtures/🩹️rejudge.json` (v1, v2, blind republish of v1, v2 reclaimed: tree must become v1).

## Verified by
- bun `🔁️replica/🧪️tests/🩹️rejudge.ts`: 6 pass / 0 fail (5 before + the new case); with the TS fix reverted the new case fails (tree of c), restored it passes.
- Reference parse of the real snapshot with python (rows, cursors, timing); gate `status` of m08; store reads for m14.

## Not done
- No cargo: the three Rust changes (seed, attester, engine adopt) and the seed/attest/engine tests are written, not compiled or run. Install needs a flight and then `restart-replica` on m08 and m14.
- The m08 hang itself is not proven on the machine (no log verb); the 120 s stall bound and the visible progress make it visible and self-ending the next time. If after install m08 reports `manifest-unprovable ... no sign of life`, the NFS read of m08 is the cause and needs a person (check the `semio-store` mount on m08).
- TS attest twin still throws on a refused record (loud) and was not changed.
- No lift or retire of any worker.

INSTALL REQUEST (SED): 🧾️manifest-proof (seed 🦀️.rs, seed tests, crate Cargo.toml), ⚙️engine (🦀️.rs, 🩹️rejudge/🦀️.rs, 🧾️proof/🦀️.rs, fixtures 🩹️rejudge.json), 🩺️attest/🩺️attester/🦀️.rs + 🧪️tests/🦀️.rs, replica 🟦️.ts.
