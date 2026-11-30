# Time-travel lib tests and the resident-cut law (2026-11-29)

## 1. `semio-framework-time-travel --lib` compiles and passes
Cause: the retirement APIs now take an original effect (`close_step(body, effect)` returning a poll, `reserve_step(effect)`,
`reserve_one(effect)`, `PagedListEditCursor::step(owner, item, effect)`, queue `admit_typed_retirement` / `step(body, effect)`),
so all 42 errors were in `🧰️framework/🔨️modules/⏪️time-travel/♻️retirement/🧪️tests/🦀️.rs`.

Fix (test only, no shim): the file now includes the shared fixture `🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs` by path (same
as tool-run) and has two helpers, `fx(grant, run)` (one actual original effect, heap observed inside it) and `polled(poll)`.
Every call site runs under `fx`; `drive_discard` owns the closing/validating/commit choice and returns its heap. Two assertions
adapted to the new contract, not weakened:
- Discard denial grants are only asserted as "no progress" when the quote for the denied body still exceeds the denied grant
  (`close_step` now quotes with the granted copy bytes as its body, so a smaller copy grant is a smaller chunk, not a denial).
- The paged insertion walks its quoted steps (bind, then place) with a denial per step; the completing step's `placed_bytes`
  is `>=` the draft size because the funded receipt now also carries the edit's own state bytes.

Run (`repo capacity run --memory=2000 --cpu=2 -- time-travel-lib-test.sh`, plain cargo, shared target dir):
`cargo test -p semio-framework-time-travel --lib`: 25 passed, 0 failed, including `every_scenario_replays` and
`every_context_reviews_as_the_fixture_says` (lifecycle law) and all 8 `original_retirement` tests.

## 2. The resident-cut law now reaches the interrupted-frame state
Native clock cuts, fuel and grant sweeps (about 8000 runs) only ever leave a construction in flight with its frame finished or
failed; none leaves the frame open (`recovering`, no source, not complete). A turn abandoned inside the constructor does
(the browser's deadline abandons the turn the same way), so the law cuts that way: the constructor never returns (a caught
unwind), which leaves `constructing` and an open frame.

- New product observer `OriginalConstructionAdmission::frame_interrupted()` (`🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs`):
  source absent, not complete, not failed, frame not empty; exactly the state `admit_original_construction` re-enters through `recovering`.
- `retire-tests.rs` now has two laws (script filter `a_resident_cut`):
  - `a_resident_cut_between_its_turns_keeps_the_quote_it_began_with`: the old clock sweep (157+ interrupted turns, quote kept).
  - `a_resident_cut_inside_its_constructor_settles_under_the_quote_it_began_with`: asserts `constructing` and `frame_interrupted()`
    after the cut, `in_flight() == demand`, and that `settle` is not refused as "beyond what the turn ceiling can ever issue".
- Honest limit: after the unwind the caller's stock claim is gone, so `settle` still fails natively (`original stock claim changed
  Source, order or held currencies`, raised after the quote check); the law pins state and quote, not completion. Completion
  of the resumed frame is only observable in the wasm journey.

Proof (script `history-replay-resident-test.sh`, filter `a_resident_cut`):
- fix in place: 2 passed, 0 failed; whole crate `semio-os-store-engine-replay --lib`: 5 passed, 0 failed.
- `settle` temporarily quoting `construction(RetirementDemand::default())`: law 1 ok, law 2 FAILED with
  `OwnershipLimit: original construction needs 5 items, 2873 copy bytes, 0 capacity bytes, 0 release bytes at depth 0 beyond what the turn ceiling can ever issue` (the browser's message).
- Restored (byte-identical to the fixed file, checked by diff); no temporary edits or `[DEBUG]` prints of mine remain
  (a peer's `[DEBUG] History publication reacquired ...` at `replay/🦀️.rs:191` is not mine and was left).

## Wasm
Time-travel changes are tests only. The `frame_interrupted` observer is product code in the job crate (read-only getter): no behavioural change, no wasm rebuild needed for these two items.

## Files
- `🧰️framework/🔨️modules/⏪️time-travel/♻️retirement/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs` (observer)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/retire-tests.rs`
- ticket script `time-travel-lib-test.sh`
