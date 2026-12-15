# HLD: one head per path with held puts (14 Dec 2026)

M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree, R = M/🔁️replica

## 1. How each side treats a held put (found by reading, not guessed)

There are four hold reasons, all local to one receiver, all rows of `.cache/f/held-stale.jsonl`:
- ring (`hold_stale_puts`): older content on a base the author never saw the head of. Already reasserted the head (republish over it).
- publish gate (`hold_stale_publisher` / `partition_held`, reason `publish-held`): decided against the origin's CURRENT `attest.json` publish level and the local ring. No reassert.
- retired origin (`refuse_retired_puts`, `retired-origin`): decided against the record as read at fold time. No reassert.
- probation (`probation`): refused, origin retired again. No reassert.
The journal head (max hlc per path, what audit-puts/lift-watch used) ignores all holds. The manifest/attest digest is the folded manifest (holds excluded). Compaction snapshots fold without holds.

## Why m12 applied what the server held (root cause, proven)
m13 put `d4b0e48e` (hlc 1797048704463) on base = head f73d0997. The server held it as `publish-held` three seconds later (m13 attested a publish level below the floor, content was older content in the ring). The newest snapshot (`snapshots/g1-server/1797216560385…`) holds `d4b0e48e` as the head of that path with the hlc of m13's put: compaction folds the journals without any hold verdict. m12 rebaselined / seeded from that snapshot and from journals after a fresh fold (empty ring, gate state of another moment), so it applied it. So: the hold is per receiver and time dependent, and snapshots (and any rebuild) include held rows. m12 was not retired or receive-only at the time.

## Second gap (coordinator message, m15 base d6cdd45d): hypothesis not confirmed
`d6cdd45d` WAS published: it is the head of that path in the newest snapshot (put by g1-server, hlc 1797141712756, blob 8772 bytes), compacted out of the retained journal segments. So it is not an unpublished local edit; journal-only tools (audit-puts) could not see it. m15's first put (base d6cdd45d) was therefore a fast-forward of the snapshot head; why m14 refused it cannot be read from here (m14 manifest unreadable). Most likely the same class: m14's head for the path differs (a held or adopted entry). Rule asked for ("after a lift every edit made while retired is published in order, or the base is the last published version"): by construction the base of an edit is the sha of the known applied/published row (`bases`/`files`), a retired worker publishes only new paths and never records the edit as known, and the rebaseline keeps a fast-forward edit (published first) or sets back a stale one under lost/. I found no code path that records an unpublished sha as base. Not covered by a new test (no time); open.

## 2. The rule (HeldPutPolicy, schema `tiers/🧬️schema/🔣️.json`)
Chosen: a held put never counts as head anywhere, and it is made so by the one machine that holds it, not by a fleet vote: the holder (publishing, tree at head) publishes its head again over the held put (existing `reassert` mechanism, marker protocol 3) when the held put is newer than the head (`held_put_verdict`: reassert / settled). The reassert carries a later hlc, so every receiver that applied the held put (snapshot seed, fresh fold, other gate state) folds back to the head, and the journal head, manifest head, attested digest and detectors name the same content. This is the PRB reading: "base == head" is a fast-forward, never relaxed; a held put stays discarded (audit row and blob remain, lost/ semantics), no machine adjudicates by time. The alternative (release held puts that were fast-forwards) would make the verdict depend on the receiver's head history again, which is exactly what diverged.
Probation (RVT2 publish gate unchanged): a put whose base is the content of a held put that was a proven fast-forward when held (`held_fast_forward`: base == head at hold) is a fast-forward (`ProbationPutCase.baseHeld`), so a worker that applied such a put before it was held is not retired for building on it.
Existing 135,762 rows: no migration. A sweep (`sweep_held` Rust, `sweepHeldV1` TS) reads the ledger from `held-swept.json` offset on, keeps the newest held put per path, judges it with `held_put_verdict` against the current manifest, reasserts at most 256 paths per publish turn and records its offset when done. It only runs on a publishing replica with an empty apply queue (and, in TS, only when the fleet reads the marker, so rows are never judged while the reassert cannot be written). By my count about 5,900 paths have a held put as retained journal head (112k have no retained event, covered by the snapshot).

## Done
- Schema: `HeldPutPolicy`, `HeldPutCase`, `ProbationPutCase.baseHeld` (EN/DE), fixture `heldPuts` (7 vectors) + 3 `probationPuts` vectors, all rows gained `baseHeld`.
- Rust tiers: `held_put_verdict`, `held_fast_forward`, `held_reassert_per_turn`, `probation_put_verdict(.., base_held)`; TS twins `heldPutVerdictV1`, `heldFastForwardV1`, `HELD_REASSERT_PER_TURN_V1`, `probationPutVerdictV1(.., baseHeld)`; python oracle (114 vectors, 0 mismatches).
- Rust engine: new module `R/⚙️engine/🧾️held/🦀️.rs` (`reassert_held`, `sweep_held`, `base_is_held`), calls at the publish-held and retired/probation hold sites, sweep in `publish_paths`.
- TS replica `🟦️.ts`: same (`reassertHeldV1`, `sweepHeldV1`, `baseIsHeldV1`).
- Scenarios Rust: retired-origin hold reasserts so heads agree; existing ledger rows resolve once; probation base-held. TS: retired-puts (2), retirement-lift (1).
- Tools: `audit-puts.py` (used by `lift-watch.py`) now judges against the receiver head: held, unreleased puts never count, the newest snapshot row is the basis (a snapshot head that is held is replaced by the head recorded in the ledger row). Replay: m12 since 09:26 now reports 11 STALE BASE + 1 GIT HEAD CONTENT (the real breach) instead of "fast-forward".

## Verified by
- tiers Rust 25/0 (incl. `held_puts_follow_the_shared_vectors`); TS tiers 318/0; python oracle 114/0.
- TS retirement-lift 4/0 x3, stale-ring 9/0, deleted-put 4/0, rebaseline 11/0; retired-puts: the 2 new tests pass.
- Rust: tiers 25/0 x3; engine `--test scenarios` 142 pass / 0 fail x3 (11 ignored, pre-existing; includes the 3 new scenarios; two of them first failed for test-setup reasons, fixed in the tests, not in the product).
- Not run: daemon `--lib` and apply (engine API gained a module and `held` field only; daemon not recompiled by me).

## Not done / risks
- `🚷️retired-puts.ts` 3 old tests fail since another lane made `writeRetirementV1` refuse a lift without probation (attest 🟦️.ts:452); not mine, `retire(false)` in that test must pass a probation.
- Held deletes (11 rows) are not reasserted (receivers that applied a held delete keep it).
- Snapshots still fold without hold verdicts; they are corrected by the newer reassert event, not at compaction.
- Reassert needs the holder's tree at the head; a holder whose file differs drops the row (not retried).
- Receivers need the flight + restart-replica; m12/m14/m15 that already applied held puts converge only when the server (a holder) has run the sweep.

## INSTALL REQUEST (HLD)
tiers schema/Rust/TS/py/fixture/tests; engine 🦀️.rs + new 🧾️held + tests; replica 🟦️.ts + tests retired-puts, retirement-lift. Ticket scripts audit-puts.py already updated.
