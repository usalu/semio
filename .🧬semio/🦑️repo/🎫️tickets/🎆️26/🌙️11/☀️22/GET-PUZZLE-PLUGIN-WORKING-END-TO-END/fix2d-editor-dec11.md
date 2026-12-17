# fix2d editor, publication and store group (2026-12-11)

## 1. paid_play_publication_preserves_original_and_moves_the_exact_arc (FIXED, verified)
- Cause: an uncommitted Dec 9 performance change gave `Puzzle2dPlaySnapshot` three eagerly allocated derived-form cells (`projection`, `entity_index`, `handle_count`, three `Arc` allocations, 360 bytes). The paid header handoff quotes zero capacity, so the heap law saw (360, 0) instead of (0, 0).
- Fix: one lazily created `OnceLock<Arc<Puzzle2dDerivedForms>>` replaces the three eager cells. Construction, `from_typed` and the funded handoff allocate nothing; the forms appear on first read; a clone made after the first read shares them; `forget_derived` resets the cell. The hot-path-cost laws (share projection, share entity index, forget on in-place change) hold by construction (every clone in them follows a read).
- Verification: `-p semio-s-artifact-puzzle-2d-mut-any-10 --lib publication` 1 passed (log `🗑️generated/e2d-1.log`).
- Touched: `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📸️snapshot/🌱️play-snapshot-authority/🦀️.rs`.

## 2. registered_owned_json_accepts_the_actual_play_store_authority (FIXED, verified)
- Cause: observed (40, 360) vs receipt (40, 0): the 360 released bytes are the three derived-form Arcs of the play snapshot dropped inside the observed turn. Same fix as 1.
- Verification: `-p semio-s-artifact-puzzle-2d-text-inverse --test owned-text` (log `🗑️generated/e2d-6.log`): accepts_the_actual_play_store_authority ok, registered_json_route_exposes_its_owned_serializer ok.

## 3. registered_owned_json_converts_cancels_and_keeps_the_same_store_live (NOT fixed, diagnosed)
- Symptom (e2d-6.log): "one finite operation protocol-turn stock; close-store ... phase=Backbone ... active_demand copy 1 depth 7 ... advancing=127995". The final `close_store` drains the Store disposer's Backbone phase in single-item steps of 1 copy byte; 127995 advancing turns consume the whole 128000-item operation stock (law fixture `operationSource.maximumItems`).
- Prime suspect (unverified, needs one instrumented run): a no-drop `PagedList<u8>` (not created through `PagedListRetirement::from_octets`) that the Dec 9/10 `retirement_cold_bytes` filter `<= PAGE_BYTES` (4096) in `♻️retirement/🦀️.rs` made non-cold; the non-octet `discard_plain_tail` then spends one grant item per element instead of the previous single cold release (or page discard). Proper fix: retire plain typed lists page-wise (`discard_plain_tail_page`) for every no-drop element type, or give the owner `from_octets`; either keeps every turn below 4096 bytes without spending items per element.

## 4. original snapshot source custody: close quote exceeds one 4096-byte turn (fix applied, verification queued)
- Cause (typed-json: `concrete_kinds_round_trip_through_the_central_applier`, `puzzle2d_typed_mutation_fixture_and_refusal_law`): `retire(..)` in the typed-json oracle admits `ArcLease<Puzzle2dSnapshot>` as an original source. `ArcLease<T>` quotes its cold close as Arc allocation + T cold bytes and did not inherit T's `cold_ceiling = 4096`, so the compact cold close quoted copy 16 + release 4790 (4096 plus the Arc/header shell). First attempt (container delegation, below) was not sufficient; the log e2d-7.log still showed 4787.
- Fix: `retirement_cold_ceiling` delegates to the element type for `ArcLease`, `Vec`, `VecDeque`, `Option`, `Box`; `ArcLease`'s cold quote is filtered by that ceiling; the collection cold slice is bounded by the element ceiling; `Puzzle2dMutation` gets `#[retire_owned(cold_ceiling = 4096)]`. A quote above the ceiling is no longer cold and closes through the staged cursor in turns that each fit.
- Touched: `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🦀️.rs`, `.../♻️retirement/🦀️.rs`, `.../♻️retirement/📋️collection/🦀️.rs`, `2d/.../🧬️schema/🧬️mutations/🦀️.rs`.
- Verification: queued, `-p semio-s-artifact-puzzle-2d-mutations --test typed-json`, log `🗑️generated/e2d-9.log` (ends with `done9 <exit>`).

## 5. fill_run_start_complete_finalize_is_one_undo_entry (fix applied, verification queued)
- Cause: after the pump, the test restores the full caller grant. The testkit `settle` loop then runs maintenance and publication of the undo at that full ceiling; the tool run's closing step records its actual caller grant (16.7M items) as its receipt, and the fixture law requires a tool run receipt within `policy.maintenance` (64 items). The receipt law is right; the testkit drove the tool-run publication under the wrong authority.
- Fix: `settle` funds maintenance and publication with `grant.restricted_by(policy.maintenance)` while a tool run exists, as the fill pump already does.
- Touched: `2d/.../✏️editor/🧪️tests/🧰️testkit/🦀️.rs`.
- Verification: queued, `-p semio-s-artifact-puzzle-2d-history-edit-runtime-tests --lib fill_run_start_complete_finalize`, log `🗑️generated/e2d-8.log` (`done8`). Previous run `e2d-4.log` (before the fix) reproduces the failure exactly; 11 of 13 fill tests pass there.

## 6. a_hundred_placement_fill_is_one_history_entry_that_undoes_and_redoes (NOT fixed, diagnosed)
- e2d-4.log: stage Finalizing, 100/100 placed, 200 retained operation rows, no job, pump pays 8.0M items in the 120 s stall window while the presence tuple never changes; maintenance demand is zero. The finalize path is `prepare_finalization` (`⏯️tool-run/🎞️tick/🎮️operations/🦀️.rs`), which decodes and closes one retained wire row per many staged steps. Either it livelocks (a Dec 9/10 retained-clone/record-cursor change in the row projection) or it needs more wall time than the 120 s stall detector allows on this loaded machine (load 8 to 12). Not distinguished; needs an instrumented run printing `output.len()` and `self.phase` per 100k steps. Note the stall detector keys on presence only; tracking `output.len()` would separate the two cases.

## 7. original_node_emission_publishes_and_undoes_with_exact_receipts (NOT fixed)
- Run queued (e2d-5.log, `done5`); blocked behind the shared artifact-directory lock for over an hour at the time of writing. The Dec 8 analysis (`PUZZLE-PLUGIN-PERFORMANCE-END-TO-END/heap2d-report.md`) stands: the 2D kit preparation (`✏️editor/🧰️kit/🦀️.rs`) runs `inverse`, `apply_diff_cold` and `prepare_one_item` and posts `RetainedCloneProgress::default()`; roughly 14K of real heap is unpaid in publication turn 0, and turn 1 then differs because `flush_announcements` encodes the interaction store log unpaid. The derived-form fix removes 360 bytes per snapshot of the delta but the law needs the funded apply cursor (`fund2d-report.md`, steps 1 to 4) or a framework-paid announcement flush. A measure-and-report patch in the kit (what heap2d did) was deliberately not reapplied: it is a test-observer hack.

## Lingering jobs
Chains `e2d-all.sh` (e2d-5), `e2d-fill.sh` (e2d-8) and `e2d-fix2.sh` (e2d-9) were left queued; their logs end with `doneN <exit>`.
