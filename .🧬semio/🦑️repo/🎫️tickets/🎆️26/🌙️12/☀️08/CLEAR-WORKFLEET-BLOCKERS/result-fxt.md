# FXT: cross-language pin of the rebaseline edit rule (14 Dec 2026)

M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree

## Done
- Schema: `M/🎣️tiers/🧬️schema/🔣️.json` gained `RebaselineEditCase` (EN/DE rule text; inputs markerAtMs, mtimeMs, applied {hlc, mtimeMs}, headHlc; verdict `kept` | `set-back`) and the root fixture property `rebaselineEdits`.
- Pure function in both twins: Rust `rebaseline_edit_verdict` (`M/🎣️tiers/🦀️.rs`), TS `rebaselineEditVerdictV1` (`M/🎣️tiers/🟦️.ts`). Rule: kept when written at or after the marker, or more than 1 ms after the applied row was stamped (stamp > 0) while the applied row hlc equals the fleet head hlc; else set back.
- Call sites thinned: Rust `Replica::edited_after_rebaseline` (engine 🦀️.rs) and TS `editedAfterRebaselineV1` (materialise 🟦️.ts) only gather inputs. Behaviour unchanged.
- Fixture `M/🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json` `rebaselineEdits`: 10 vectors (fast-forward, stale head, no edit at stamp, within 1 ms, edit after marker with and without applied row, exactly at marker, marker beats stale head, before marker, missing applied row, unstamped row).
- Python oracle in `🐍️.py` (interval formulation, independent of the twins), Rust test inside `probation...`-style vectors test in `🧪️tests/🦀️.rs`, TS test in `🧪️tests/🟦️.ts`.

## Verified by
- TS: tiers 308/0 (was 298), rebaseline 11/0, retirement-lift 3/0; 3 runs, all green. Python oracle 107 vectors, 0 mismatches (jsonschema/numpy absent under -I).
- Rust tiers `cargo test -p semio-framework-replica-tiers`: 24/0 x3.

## Not done / incident
- I mistook the "FLIGHT 81 LANDED" words inside the VIEW READY line for a LANDED line and started cargo too early (tiers x3, then one engine scenarios run). Killed on the coordinator's message (engine test, its child and my repo cargo wrapper; only my pids). The engine-tiers-dependent change in `Replica::edited_after_rebaseline` is therefore compiled but not run: the engine scenarios (3 runs) remain to run after the real LANDED.

## Update after FLIGHT 81 LANDED (09:22)
- Engine scenarios, one -p at a time: run 1 139/0. Runs 2 and 3 saw 142 tests (another lane added tests meanwhile): 140 pass, 2 FAIL, both identical and about the held-put probation gap (LIFT4's open work, not the rebaseline rule): `a_put_a_retired_origin_published_on_the_head_is_held_and_the_holder_publishes_the_head_over_it_so_the_journals_agree` and `during_the_probation_a_put_on_the_content_of_a_held_fast_forward_put_is_admitted_and_one_on_an_unknown_base_is_refused`. All rebaseline scenarios (lifted-retirement resync, receive-only restart, edit before marker) pass in all 3 runs.

## INSTALL REQUEST (FXT)
tiers schema, Rust, TS, py, fixture, tests; engine 🦀️.rs (edited_after_rebaseline); replica 🛬️materialise/🟦️.ts.
