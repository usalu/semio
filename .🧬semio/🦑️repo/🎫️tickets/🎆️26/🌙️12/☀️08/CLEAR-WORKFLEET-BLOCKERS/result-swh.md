# Lane SWH result (12/11 evening): blind puts on queued paths wait for the head

## Done (written, NOT yet run)
- Decision (coordinator): a put without a base on a path whose published head is not applied yet (path in the inbound/apply queue) is held until the head is applied, then judged as an ordinary local edit (identical content dropped, other content publishes with base = applied head and meets stale-base/concurrent-edit rules). Replaces last-writer-wins for that case.
- TS `🔁️replica/🟦️.ts`: `queuedHoldsV1` holds every queued untracked path except `.git/` and `.cache/f/` (those keep the old stale-copy check); `queuedUntrackedOlderV1` and its call removed (subsumed).
- Rust `🔁️replica/⚙️engine/🦀️.rs`: first guard of `publish_paths` retries every queued non-exempt path (ring/by_others guard stays for exempt paths).
- Bounded: the hold is only the path in the retry list plus the persisted queue; apply never consults it, so it cannot block or starve the apply; survives restart with the queue.
- Vectors: two scenarios appended to shared `⚙️engine/🧪️tests/🧫️fixtures/🧬️lineage.json` (consumed by Rust, TS, Python): blind put of head content held then dropped; blind put of new content held then publishes after head applies.
- Tests: Rust `a_blind_put_on_a_queued_path_waits_for_the_head_and_is_then_judged_as_an_edit_on_it` (replaces the SWD test); TS `🧪️tests/🚧️queued-publish.ts` +1 test and contract header.
- Docs: README bullet "A blind put waits for the head (2026-12-11)" in the lost-edits section.

## Verified-by
- Rust lib compiles with the change (cargo test build compiled the lib; only the test target failed).

## Not done / blocked
- Nothing ran green: TS tests fail to load (`🟦️.ts` line 67 imports non-existent `./🔬️profile/🟦️.ts`, another lane's half-edit); Rust test target fails to compile (`absorb_queued_loose` missing, fixture `⏳️inbound-slice.json` missing: another lane's half-edit). Waited ~20 min.
- TS test `🚧️queued-publish.ts` still holds the two SWD tests (foreign content / new content publishes within 3 turns); the second ("new content ... still publishes") expects publish within follow turns, which should still pass after apply but is unverified; the first two are expected to pass (0 published).
- Need re-run once peers land: queued-publish, follow tests, engine lib + daemon tests, oracle `🐍️.py`.

INSTALL REQUEST (SWH): TS replica daemon restart and native replica engine/daemon install, only after the re-run above is green.
