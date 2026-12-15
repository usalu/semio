# WRV drafts (nothing applied to the product; apply only after `FLIGHT 85 VIEW READY`)

- `apply-rebaseline.py`: mesh gate verb `rebaseline` (arguments none or `cancel`), idempotent, asserts every anchor. Touches schema (Verb, Policy.verbs, Policy.rebaseline, Fixture.rebaseline), `🟨️.mjs` (marker, verb, dispatch, verdict), `🟨️.d.mts`, `🦀️.rs` (`cancel-word`, `rebaseline_marker`), fixture (4 gate cases, 2 marker cases), TS tests (marker fixture + behaviour), Rust test, Python oracle.
  Dry run on a copy: applies to 8 files, second run changes 0, the independent Python oracle passes 76 checks 0 mismatches, `node --check` ok, JSON ok. Cargo and bun tests not run (freeze).
  No new Messages: the gate's generic `gate.done` en/de notice carries the JSON result; progress is the replica's own `progress stage rebaseline` and `status.resync`.
- `snapshot-timeout.md`: cause and patch of the snapshot "never settles" test (settle gets no `now`/`sleep`; 120000 ms real wait).
Apply: `python3 -I apply-rebaseline.py`, then the one-line patch of `snapshot-timeout.md`, then `repo typecheck`, then after LANDED `cargo test -p <mesh crate>`.
