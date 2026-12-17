# g1-m18 keeps stale bytes after a rebaseline (2026-12-16)

## Cause
`Replica::compare_step` (the content compare of a receive-only restart, marker `.cache/f/boot/rebaseline.json`) ran every follow turn even while a refold, seed or journal-gap jump rebuilt the manifest. It skips every row whose manifest entry is missing or older than the register hlc (the queue is meant to apply those), so on an empty or partial manifest it looked at nothing, reported `done`, and the marker was lifted after the refold without one byte compared. Every register row that claims the head but sits over stale bytes (snapshot-jumped, half-applied tree of a retired origin) stayed for ever; only paths the queue knew (new files) landed. Plain restarts never compare content. Verified: the new test fails without the gate (`compare_step` returned done at once).

## Fix
`Replica::manifest_settled()` (no refold, seed, jump, journal-gap finding); `compare_step` does nothing and reports not done until then. Test: `⚙️engine/🧪️tests/🦀️.rs` `the_content_compare_waits_for_a_refold_and_then_sets_every_stale_row_back` (passes; fails without the gate). The TS replica has no refold and compares in its publish round, so it has no twin of the hole.

## Rebaseline on the native daemon
- Boot stage writes the marker, restarts the daemon; the replica is receive-only, compares rows in path order (checkpoint `.cache/f/boot/compare.json`), requeues mismatches (stale bytes to `lost/<hlc>/`), lifts the marker after catch-up, compare done and an empty open queue.
- Store-visible signal: `origins/<o>/activity.json` shows `total` of the register size (hundreds of thousands) and rising `done` while the compare runs, and `attest.json` `sync:false`; a `total` equal to the queue peak means no compare runs. `supervisor-outcome.json` only says `restarted`.

## Live (g1-m18)
Order 1797376066 `mode: rebaseline` honored (restarted 00:07:56), but activity showed queue-sized totals within minutes and attest stayed on code b2466f32 (the old binary, with the race): the marker was lifted without a compare. The fix reaches m18 only with a native binary built from this source (the daemon sources differ from snapshot ff64fe35 only by this change); not built or aliased tonight (release build + sealed snapshot is the publisher's step).

## Next, for m18, m02, m10, m16, m07
1. After the fixed binary is published, alias it as in `native-five-levers.md` (`alias-native-snapshot.py`).
2. Once each runs it and its queue is ~0, order the compare: `restart-when-caught-up.py <store> 100 --mode=rebaseline <origins>`.
3. Watch `activity.json` (total large, done rising), then `sidecar-code.json` digests, `mesh.json` `diagnosis`, `repo fleet mesh call <origin> status`.
